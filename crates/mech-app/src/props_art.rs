//! The detailed look of what breaks: a model over each plain box, and torn scraps over its pieces.
//! `props.rs` decides what stands and where pieces fly. This only covers its boxes.

use crate::Draw;
use crate::look::{Detailed, Look, Style, art_shows};
use crate::props::{Piece, Standing, lying};
use crate::rehearse;
use crate::sim::{Sim, vec3};
use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use mech_art::{
    glacier, ice,
    models::Workshop,
    places::{self, Block, drum::building_name},
    surfaces::{self, ColonyMaterial, FrostMaterial},
};
use mech_sim::{Place, PropKind, Solid, Stuff};
use std::f32::consts::{FRAC_PI_2, PI};

/// Models of scraps for each kind of thing.
const SCRAPS: usize = 3;

type Parts = Vec<(Handle<Mesh>, Handle<ColonyMaterial>)>;

/// The scraps of everything, by the name of what they come from.
#[derive(Resource)]
struct Scraps(Vec<(&'static str, Vec<Parts>)>);

/// On the parts of a model that stands: its paint whole and scorched, and which one shows.
#[derive(Component)]
struct Paints {
    prop: usize,
    both: [Handle<ColonyMaterial>; 2],
    scorched: bool,
}

/// On a plate of thin ice: how worn it looks, by its place in [`Worn`].
#[derive(Component)]
struct Thin {
    prop: usize,
    worn: usize,
}

/// What thin ice is made of, from whole to about to go.
#[derive(Resource)]
struct Worn([Handle<FrostMaterial>; 6]);

/// Covers one piece: which of its uses it was last dressed for.
#[derive(Component, Default)]
pub struct Cover(u32);

pub fn plugin(app: &mut App) {
    app.add_systems(Update, uncover.run_if(resource_changed::<Look>))
        .add_systems(Update, (cover, scorch, wear_out).after(Draw::Effects).run_if(art_shows).run_if(resource_exists::<Scraps>));
}

/// On a moon of ice, needles and sheets of it stand where the colony has masts and low walls.
pub fn is_ice(sim: &Sim, kind: PropKind) -> bool {
    sim.world.arena.ground == Stuff::Ice && matches!(kind, PropKind::Mast | PropKind::Barrier | PropKind::Crust)
}

/// Containers come in three colors. The sections of a ship have none, because mech-art puts those up.
fn model(kind: PropKind, index: usize) -> Option<&'static str> {
    Some(match kind {
        PropKind::Cargo => ["cargo_a", "cargo_b", "cargo_c", "cargo_b", "cargo_a"][index % 5],
        PropKind::Tank => "tank",
        // Only the pieces of a girder or a spar are ever seen here.
        PropKind::Mast | PropKind::Girder | PropKind::Spar => "mast",
        PropKind::Barrier => "barrier",
        PropKind::Gate => "gate",
        // It is only ever made of ice.
        PropKind::Crust => "ice",
        // Only their scraps. What stands has a model of its own size.
        PropKind::House | PropKind::Tower => "barrier",
        PropKind::Section => return None,
    })
}

/// Puts a model over every prop, and room for a scrap over every piece.
pub fn dress(
    mut commands: Commands,
    sim: Res<Sim>,
    mut workshop: Workshop,
    mut frost: ResMut<Assets<FrostMaterial>>,
    standing: Query<(Entity, &Standing)>,
    pieces: Query<Entity, With<Piece>>,
    old: Query<Entity, With<Cover>>,
) {
    // The pieces stay when the fight goes to another place, and are covered anew there.
    old.iter().for_each(|cover| commands.entity(cover).despawn());
    let ice = frost.add(surfaces::ice(&workshop.models.textures, &workshop.scars));
    let (textures, scars) = (&workshop.models.textures, &workshop.scars);
    let thin = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(|worn| frost.add(surfaces::thin_ice(textures, scars, worn)));
    let mut frosted = HashMap::default();
    for (entity, &Standing(index)) in &standing {
        let prop = &sim.world.arena.props()[index];
        let Some(name) = model(prop.kind, index).filter(|_| prop.kind != PropKind::Girder) else { continue };
        let size = vec3(prop.solid.max) - vec3(prop.solid.min);
        let building = matches!(prop.kind, PropKind::House | PropKind::Tower);
        let along = match prop.kind {
            // Those are made as they stand.
            _ if building || prop.kind == PropKind::Spar => false,
            PropKind::Barrier => size.z > size.x,
            _ => size.x > size.z,
        };
        // The box is a cube stretched to its size, so what hangs from it has to be shrunk back.
        let shrink = if along { Vec3::new(size.z, size.y, size.x) } else { size }.recip();
        let place = Transform {
            translation: Vec3::NEG_Y * 0.5,
            rotation: match prop.kind {
                PropKind::Spar => spar_turn(prop.solid),
                _ => Quat::from_rotation_y(if along { FRAC_PI_2 } else { 0.0 }),
            },
            scale: shrink,
        };
        if prop.kind == PropKind::Crust {
            let at = vec3(prop.solid.middle()).with_y(prop.solid.min.y.to_num());
            let mesh = workshop.later(move || glacier::plate(size, at));
            let place = Transform { translation: Vec3::NEG_Y * 0.5, scale: size.recip(), ..default() };
            let paint = MeshMaterial3d(thin[0].clone());
            commands.spawn((Detailed, Thin { prop: index, worn: 0 }, place, Mesh3d(mesh), paint, ChildOf(entity)));
            continue;
        }
        let cover = commands.spawn((Detailed, place, Visibility::default(), ChildOf(entity))).id();
        if prop.kind == PropKind::Spar {
            raise_spar(&mut commands, &mut workshop, &mut frost, &mut frosted, &sim, prop.solid, cover);
            continue;
        }
        if is_ice(&sim, prop.kind) {
            let flat = if prop.kind == PropKind::Mast { 0.0 } else { 0.9 };
            let make = move || ice::berg(shrink.recip(), 300 + index as u32, flat);
            let (mesh, face) = ice::Face::carve(&mut workshop, make);
            commands.spawn((Mesh3d(mesh), MeshMaterial3d(ice.clone()), face, ChildOf(cover)));
            continue;
        }
        // These are in the file of their place: the gate is a part of the fortress there.
        let own = match prop.kind {
            PropKind::Gate => workshop.pieces(name),
            _ if building => workshop.pieces(&building_name(size)),
            _ => None,
        };
        let parts = match own {
            Some(own) => own.into_iter().map(|(mesh, slot)| (mesh, workshop.paint(&slot))).collect(),
            None => workshop.prop(name),
        };
        for (mesh, material) in parts {
            let both = [material.clone(), workshop.scorched(&material)];
            rehearse::once(&mut commands, mesh.clone(), both[1].clone());
            let paints = Paints { prop: index, both, scorched: false };
            commands.spawn((Mesh3d(mesh), MeshMaterial3d(material), paints, ChildOf(cover)));
        }
    }
    commands.insert_resource(Worn(thin));
    let mut scraps = Vec::new();
    for name in ["cargo_a", "cargo_b", "cargo_c", "tank", "mast", "barrier"] {
        scraps.push((name, (0..SCRAPS).map(|i| workshop.prop(&format!("{name}_scrap{i}"))).collect()));
    }
    let lumps = (0..SCRAPS).map(|i| {
        let lump = ice::berg(Vec3::ONE, 700 + i as u32, 1.0).translated_by(Vec3::NEG_Y * 0.5);
        vec![(workshop.meshes.add(lump), workshop.paint("ice"))]
    });
    scraps.push(("ice", lumps.collect()));
    for (mesh, paint) in scraps.iter().flat_map(|(_, all): &(_, Vec<Parts>)| all.iter().flatten()) {
        rehearse::once(&mut commands, mesh.clone(), paint.clone());
    }
    let most = scraps.iter().flat_map(|(_, all): &(_, Vec<Parts>)| all).map(Vec::len).max().unwrap_or(0);
    let nothing = (Mesh3d::default(), MeshMaterial3d::<ColonyMaterial>::default());
    for entity in &pieces {
        let cover =
            commands.spawn((Detailed, Cover::default(), Transform::default(), Visibility::default(), ChildOf(entity))).id();
        for _ in 0..most {
            commands.spawn((nothing.clone(), ChildOf(cover)));
        }
    }
    commands.insert_resource(Scraps(scraps));
}

/// The barrels of the wreck's turrets point away from its middle. Every other spar is turned like the blocks around it.
fn spar_turn(solid: Solid) -> Quat {
    let block = Block { min: vec3(solid.min), max: vec3(solid.max), ice: false };
    if block.size().x > block.size().z {
        Quat::from_rotation_y(if solid.min.x < 0 { PI } else { 0.0 })
    } else {
        block.stand().rotation
    }
}

/// The model that a spar has in the file of its place, where most of what is around it is from too.
pub fn spar_name(place: Place, size: Vec3) -> String {
    match place {
        Place::Shipfall => places::shipfall::part_name(size),
        Place::Headlong => places::headlong::part_name(size),
        _ => places::refinery::part_name(&Block { min: Vec3::Y, max: Vec3::Y + size, ice: false }),
    }
}

fn raise_spar(
    commands: &mut Commands,
    workshop: &mut Workshop,
    frost: &mut Assets<FrostMaterial>,
    frosted: &mut HashMap<String, Handle<FrostMaterial>>,
    sim: &Sim,
    solid: Solid,
    cover: Entity,
) {
    let size = vec3(solid.max) - vec3(solid.min);
    let name = spar_name(sim.place(), size);
    let Some(parts) = workshop.pieces(&name) else {
        warn!("no model for {name}, which a blade cuts");
        return;
    };
    for (mesh, slot) in parts {
        let lit = matches!(slot.as_str(), "decal" | "lamp" | "heat" | "liner_lit" | "liner_glow" | "liner_heat");
        let mut part = commands.spawn((Mesh3d(mesh), ChildOf(cover)));
        if sim.place() == Place::Shipfall && !lit {
            let (textures, scars) = (&workshop.models.textures, &workshop.scars);
            let paint = frosted.entry(slot).or_insert_with_key(|slot| frost.add(surfaces::frosted(slot, textures, scars)));
            part.insert(MeshMaterial3d(paint.clone()));
        } else {
            part.insert(MeshMaterial3d(workshop.paint(&slot)));
        }
        if lit {
            part.insert(NotShadowCaster);
        }
    }
    if sim.place() == Place::Refinery {
        let mouth = Transform::from_xyz(0.0, size.y - 1.0, 0.0);
        commands.spawn((places::refinery::Flare::new(solid.max.x.abs().to_num()), mouth, ChildOf(cover)));
    }
}

/// A box with a model over it is drawn on no layer. Hiding it would hide the model too.
fn uncover(mut commands: Commands, look: Res<Look>, boxes: Query<Entity, Or<(With<Standing>, With<Piece>)>>) {
    for entity in &boxes {
        match look.shown {
            Style::Art => commands.entity(entity).insert(RenderLayers::none()),
            Style::Plain => commands.entity(entity).remove::<RenderLayers>(),
        };
    }
}

/// Something that has taken half of what it can looks it.
fn scorch(sim: Res<Sim>, mut parts: Query<(&mut Paints, &mut MeshMaterial3d<ColonyMaterial>)>) {
    for (mut paints, mut material) in &mut parts {
        let Some(prop) = sim.world.arena.props().get(paints.prop) else { continue };
        let armor = prop.kind.armor(&sim.world.tuning);
        let scorched = sim.world.props[paints.prop].damage * 2 > armor;
        if scorched != paints.scorched {
            paints.scorched = scorched;
            material.0 = paints.both[usize::from(scorched)].clone();
        }
    }
}

/// Thin ice shows how worn it is by its cracks, and near its end it sags and trembles.
fn wear_out(
    time: Res<Time>,
    sim: Res<Sim>,
    worn: Res<Worn>,
    mut plates: Query<(&mut Thin, &mut Transform, &mut MeshMaterial3d<FrostMaterial>)>,
) {
    let most = sim.world.tuning.crust_armor.to_num::<f32>();
    for (mut thin, mut place, mut material) in &mut plates {
        let Some(state) = sim.world.props.get(thin.prop) else { continue };
        let share = if state.fuse > 0 { 1.0 } else { (state.damage.to_num::<f32>() / most).min(1.0) };
        let step = (share * (worn.0.len() - 1) as f32).ceil() as usize;
        if thin.worn != step {
            thin.worn = step;
            material.0 = worn.0[step].clone();
        }
        let deep = sim.world.arena.props().get(thin.prop).map_or(1.0, |prop| (prop.solid.max.y - prop.solid.min.y).to_num());
        let shiver = (time.elapsed_secs() * 71.0 + thin.prop as f32).sin() * 0.05 * smoothstep(0.55, 1.0, share);
        let y = -0.5 - (0.35 * share * share + shiver) / deep;
        if (place.translation.y - y).abs() > 1e-4 {
            place.translation.y = y;
        }
    }
}

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Gives each piece that has just come loose a scrap of what it came from.
fn cover(
    sim: Res<Sim>,
    scraps: Res<Scraps>,
    pieces: Query<&Piece>,
    mut covers: Query<(&mut Cover, &mut Transform, &ChildOf, &Children)>,
    mut parts: Query<(&mut Mesh3d, &mut MeshMaterial3d<ColonyMaterial>)>,
) {
    for (mut cover, mut transform, parent, children) in &mut covers {
        let Ok(piece) = pieces.get(parent.0) else { continue };
        if piece.uses == cover.0 {
            continue;
        }
        cover.0 = piece.uses;
        let Some(kind) = piece.kind else { continue };
        let name = match kind {
            // Its plates come off like a tank's.
            PropKind::Gate => Some("tank"),
            _ if is_ice(&sim, kind) => Some("ice"),
            _ => model(kind, piece.of),
        };
        let Some((_, all)) = scraps.0.iter().find(|(of, _)| Some(*of) == name) else { continue };
        // A scrap is thin from top to bottom, and has to be thin where the piece is.
        transform.rotation = lying(piece.half).inverse();
        let scrap = &all[(parent.0.index_u32() + piece.uses) as usize % all.len()];
        for (index, child) in children.iter().enumerate() {
            if let Ok((mut mesh, mut material)) = parts.get_mut(child) {
                let (of, paint) = scrap.get(index).cloned().unwrap_or_default();
                (mesh.0, material.0) = (of, paint);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Fight;
    use mech_sim::MissionKind;

    #[test]
    fn what_broke_in_the_last_place_is_still_covered_as_what_it_was() {
        // Pieces outlive the place they broke in, and in the next one a ship's section, which has no scraps, may have
        // their number.
        for kind in MissionKind::ALL {
            let sim = Sim::new(kind.place(), Fight::Mission(kind), default(), &[default(); 2]);
            let count = sim.world.arena.props().len() + 1;
            let mut app = App::new();
            let scrap = vec![(Assets::<Mesh>::default().add(Cuboid::default()), default())];
            app.insert_resource(sim).insert_resource(Scraps(vec![("mast", vec![scrap])])).add_systems(Update, cover);
            let shown: Vec<Entity> = (0..count)
                .map(|of| {
                    let mut piece = Piece::default();
                    (piece.of, piece.kind, piece.uses, piece.half) = (of, Some(PropKind::Girder), 1, Vec3::ONE);
                    let piece = app.world_mut().spawn(piece).id();
                    let cover = app.world_mut().spawn((Cover::default(), Transform::default(), ChildOf(piece))).id();
                    let nothing = (Mesh3d::default(), MeshMaterial3d::<ColonyMaterial>::default());
                    app.world_mut().spawn((nothing, ChildOf(cover))).id()
                })
                .collect();
            app.update();
            for (of, shown) in shown.into_iter().enumerate() {
                assert_ne!(app.world().get::<Mesh3d>(shown), Some(&Mesh3d::default()), "piece of {of} in {}", kind.name());
            }
        }
    }

    #[test]
    fn everything_that_breaks_has_a_model_and_scraps() {
        let file = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../mech-assets/assets/models/props.glb")).unwrap();
        let length = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
        let text = std::str::from_utf8(&file[20..20 + length]).unwrap();
        let places = mech_sim::Place::ALL.map(mech_sim::Place::arena);
        for (index, prop) in places.iter().flat_map(|arena| arena.props().iter().enumerate()) {
            let Some(name) = model(prop.kind, index).filter(|_| prop.kind != PropKind::Crust) else { continue };
            assert!(text.contains(&format!("\"{name}\"")), "art/blender/props.py has to make {name}");
            for scrap in 0..SCRAPS {
                assert!(text.contains(&format!("\"{name}_scrap{scrap}\"")), "{name} needs scrap {scrap}");
            }
        }
    }
}
