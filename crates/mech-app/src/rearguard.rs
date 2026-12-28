//! The last stand at the foot of the tether, as it is drawn: what wades in to cut the cable and what is left of that, the
//! lift, the friend who comes back with an arm less, and what the camera shows of all that by itself.
//!
//! Everything here is where the simulation has it (`stand.rs` there). The guns, masts and stays are fixtures like any other
//! mission's, and drawn in `fortress.rs`.

use crate::Draw;
use crate::art::{Drawn, Root};
use crate::camera::ChaseCamera;
use crate::cinema::{self, Plays, Scenery, Shot, smooth};
use crate::combat::Combat;
use crate::design::{Design, Designs};
use crate::dust::Dust;
use crate::editor::Editor;
use crate::look::{Look, Style};
use crate::menu::{self, Menu};
use crate::scene::Sky;
use crate::sim::{Happened, Role, Shown, Sim, vec3};
use bevy::{light::NotShadowCaster, prelude::*};
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    models::Workshop,
    places::tether::Surging,
};
use mech_sim::{Crawler, EventKind, FixtureKind, MissionKind, Outcome, Place, Stand, StandPart, TICKS_PER_SECOND, World};
use std::{f32::consts::TAU, sync::LazyLock};

/// The one who comes back, by their place among the full mechs.
pub const FRIEND: usize = 1;
/// Where the axle of a crawler's saw is on it, and how fast that turns while it wades and while it cuts, in turns a second.
const SAW: Vec3 = Vec3::new(0.0, 18.0, -72.0);
const SPINS: (f32, f32) = (0.45, 2.2);
/// Where the smoke of its engines comes out, and the top of its mast from the middle of it.
const STACKS: [Vec3; 2] = [Vec3::new(-24.0, 47.0, 40.0), Vec3::new(24.0, 47.0, 40.0)];
const TOP: Vec3 = Vec3::new(0.0, 92.0, -6.0);
/// What the water throws up in this light.
const SPRAY: Vec3 = Vec3::new(0.62, 0.5, 0.47);
const SPARK: Vec3 = Vec3::new(0.5, 0.8, 2.4);

/// Seconds from the end of it to the words about that, for whoever is on the way up.
const ENDS: f32 = 15.0;
/// The cuts of that ride, in seconds from its end: from the deck, over the plain, and out of the air.
pub const CUTS: [f32; 3] = [0.6, 4.4, 9.2];
/// How high the lift is where the air begins to end, and where there is none left.
const AIR: (f32, f32) = (900.0, 3_300.0);

/// The two who break the line, both of the same make: slow, heavy, and in the colors of the machines that they came with.
static HEAVY: LazyLock<Design> = LazyLock::new(|| {
    Design::read(
        r##"
name = "Millwright"
[parts]
torso = "rampart"
arms = "stonemason"
legs = "buttress"
[paint]
armor = "#33363d"
accent = "#a8641e"
bone = "#15171b"
sensor = "#9ff2df"
wear = 0.5
weather = "soot"
"##,
    )
    .expect("it is a design")
});

/// A model that moves by itself here.
#[derive(Component, Clone, Copy, PartialEq)]
enum Part {
    /// The machine itself, and what is left of it.
    Hull(usize),
    Wreck(usize),
    Saw(usize),
    Lift,
}

#[derive(Resource)]
struct Wades {
    /// How far each saw has turned.
    saws: Vec<f32>,
    /// When there is more of each of these, in seconds.
    waves: f32,
    smoke: f32,
    sparks: f32,
    arcs: f32,
    /// Blasts that wait for their turn: where, how large and when.
    waiting: Vec<(Vec3, f32, f32)>,
    dust: Dust,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Wades {
        saws: Vec::new(),
        waves: 0.0,
        smoke: 0.0,
        sparks: 0.0,
        arcs: 0.0,
        waiting: Vec::new(),
        dust: Dust { tint: SPRAY, dice: Dice(67) },
    })
    .add_systems(Update, (place, maim).in_set(Draw::Mech))
    .add_systems(PostUpdate, muster)
    .add_systems(Update, look_back.in_set(Draw::Camera).run_if(not(menu::on_stage)))
    .add_systems(Update, (stir, wade, answer, burst, bleed).chain().in_set(Draw::Effects));
}

/// Where a crawler is between two ticks.
fn stands(crawler: &Crawler, part: f32) -> Transform {
    let at = vec3(crawler.at) - vec3(crawler.velocity) * ((1.0 - part) / TICKS_PER_SECOND as f32);
    Transform::from_translation(at).with_rotation(Quat::from_rotation_y(f32::from(crawler.yaw) / 65_536.0 * TAU))
}

fn is_going(crawler: &Crawler) -> bool {
    crawler.velocity.length() > 1
}

/// Puts all of it up. Runs when the place is built.
pub fn dress(mut commands: Commands, sim: Res<Sim>, root: Res<Root>, mut workshop: Workshop) {
    if sim.place() != Place::Moorings {
        return;
    }
    // Where nobody fights it is only looked at, and all of it stands where it starts.
    let begins;
    let world = if sim.world.last_stand().is_some() {
        &sim.world
    } else {
        begins = World::for_mission(MissionKind::Rearguard, default(), default(), default());
        &begins
    };
    let Some(stand) = world.last_stand() else { return };
    let each = (0..stand.crawlers.len()).flat_map(|index| {
        [("crawler", Part::Hull(index)), ("crawler_wreck", Part::Wreck(index)), ("crawler_saw", Part::Saw(index))]
    });
    for (name, part) in each.chain([("lift", Part::Lift)]) {
        let Some(pieces) = workshop.pieces(name) else {
            warn!("no model for {name}. art/blender/moorings.py makes it.");
            continue;
        };
        let (at, seen) = put(part, stand, 1.0, 0.0);
        let seen = if seen { Visibility::Inherited } else { Visibility::Hidden };
        let whole = commands.spawn((part, at, seen, ChildOf(root.0))).id();
        for (mesh, slot) in pieces {
            let paint = workshop.paint(&slot);
            let mut spawned = commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), ChildOf(whole)));
            if matches!(slot.as_str(), "grave_hot" | "warden_lit" | "lamp" | "decal" | "heat") {
                spawned.insert(NotShadowCaster);
            }
        }
    }
}

/// Where one of the models is, and whether it is there.
fn put(part: Part, stand: &Stand, between: f32, turned: f32) -> (Transform, bool) {
    match part {
        Part::Hull(index) => {
            let crawler = &stand.crawlers[index];
            (stands(crawler, between), crawler.blown.is_none())
        }
        Part::Wreck(index) => {
            let crawler = &stand.crawlers[index];
            (stands(crawler, between), crawler.blown.is_some())
        }
        Part::Saw(index) => {
            let crawler = &stand.crawlers[index];
            let axle = Transform::from_translation(SAW).with_rotation(Quat::from_rotation_x(turned * TAU));
            (stands(crawler, between) * axle, crawler.blown.is_none())
        }
        Part::Lift => (Transform::from_translation(vec3(stand.lift)), true),
    }
}

fn place(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    mut wades: ResMut<Wades>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility)>,
) {
    let Some(stand) = sim.world.last_stand() else { return };
    wades.saws.resize(stand.crawlers.len(), 0.0);
    for (turned, crawler) in wades.saws.iter_mut().zip(&stand.crawlers) {
        let fast = if crawler.cuts { SPINS.1 } else { SPINS.0 };
        *turned = (*turned - fast * time.delta_secs()).rem_euclid(1.0);
    }
    for (part, mut place, mut visibility) in &mut parts {
        let turned = if let Part::Saw(index) = part { wades.saws[*index] } else { 0.0 };
        let (mut to, seen) = put(*part, stand, fixed.overstep_fraction(), turned);
        // It goes up with whoever is on it.
        if *part == Part::Lift && rides(&sim.world).is_some() {
            to.translation = shown.player().position;
        }
        place.set_if_neq(to);
        visibility.set_if_neq(if seen { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Whoever the mission brings looks like that, whatever was picked for the rival.
fn muster(sim: Res<Sim>, editor: Res<Editor>, menu: Res<Menu>, mut designs: ResMut<Designs>) {
    let there = sim.world.last_stand().is_some() && !menu::on_stage(menu, editor);
    if there == designs.known.is_empty() {
        designs.known = if there { [0, 1].map(|place| (Role { side: 1, place }, HEAVY.clone())).into() } else { Vec::new() };
    }
}

/// The one who comes back left an arm in the ship that burned.
fn maim(sim: Res<Sim>, mut mechs: Query<(&Drawn, &mut mech_art::mech::Mech)>) {
    if sim.world.last_stand().is_none() {
        return;
    }
    for (_, mut mech) in mechs.iter_mut().filter(|(drawn, mech)| drawn.mech == FRIEND && mech.stump().is_none()) {
        mech.lose_an_arm();
    }
}

/// How hard what happens here shakes whoever is there.
pub fn shakes(kind: &EventKind, from: Vec3) -> f32 {
    let near = |at: Vec3, reach: f32| (1.0 - at.distance(from) / reach).max(0.0);
    match *kind {
        EventKind::CrawlerBlew { at, .. } => 0.35 + 0.65 * near(vec3(at), 900.0),
        EventKind::Slams { at } => 0.3 + 0.7 * near(vec3(at), 600.0),
        _ => 0.0,
    }
}

/// What happens is seen to.
fn stir(
    look: Res<Look>,
    mut happened: MessageReader<Happened>,
    mut wades: ResMut<Wades>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
    mut combat: ResMut<Combat>,
) {
    let wades = &mut *wades;
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::CrawlerBlew { at, .. } => {
                let at = vec3(at);
                let now = fx.now;
                // The current goes through it from one end to the other, and then all of it goes at once.
                for index in 0..26 {
                    let part = index as f32 / 26.0;
                    let off = wades.dust.dice.ball() * Vec3::new(34.0, 20.0, 58.0);
                    let size = wades.dust.dice.range(24.0, 48.0) * (1.0 + part);
                    wades.waiting.push((at + off, size, now + 0.9 * part * part));
                }
                combat.flash(at + Vec3::Y * 60.0, SPARK, 4.0e9, 0.3);
                if look.shown == Style::Art {
                    fx.explosion(at, 120.0, &mut wades.dust.dice);
                    ring(&mut wades.dust, &mut fx, at.with_y(3.0), 60, 130.0, 230.0);
                    wades.dust.debris(&fx, &mut loose, at, 26, 90.0, 6.5);
                }
            }
            EventKind::Slams { at } => {
                let at = vec3(at);
                combat.flash(at + Vec3::Y * 12.0, Vec3::new(1.0, 0.7, 0.4), 6.0e8, 0.3);
                if look.shown == Style::Art {
                    ring(&mut wades.dust, &mut fx, at + Vec3::Y * 2.0, 48, 120.0, 150.0);
                    column(&mut wades.dust, &mut fx, at, 30, 80.0);
                    wades.dust.debris(&fx, &mut loose, at, 18, 60.0, 3.0);
                }
            }
            _ => {}
        }
    }
}

/// A wall of water that runs out from a place, this fast and this far.
fn ring(dust: &mut Dust, fx: &mut Fx, at: Vec3, count: u32, speed: f32, reach: f32) {
    for index in 0..count {
        let turn = (index as f32 + dust.dice.range(-0.3, 0.3)) / count as f32 * TAU;
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        let up = Vec3::Y * dust.dice.range(3.0, 9.0);
        dust.puff(fx, at + out * 9.0, out * speed + up, Vec2::new(6.0, 21.0), reach / speed, 0.15);
    }
}

/// And one that goes up.
fn column(dust: &mut Dust, fx: &mut Fx, at: Vec3, count: u32, speed: f32) {
    for _ in 0..count {
        let way = dust.dice.ball() * Vec3::new(26.0, 0.0, 26.0) + Vec3::Y * dust.dice.range(0.3, 1.0) * speed;
        dust.puff(fx, at + way * 0.05, way, Vec2::new(6.0, 24.0), 2.2, 1.0);
    }
}

/// What goes on for as long as they are there: the wave ahead of each, the smoke of its engines, the sparks where it cuts,
/// and the fire in what is left of it.
fn wade(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    look: Res<Look>,
    sim: Res<Sim>,
    mut wades: ResMut<Wades>,
    mut fx: ResMut<Fx>,
    mut combat: ResMut<Combat>,
) {
    let Some(stand) = sim.world.last_stand().filter(|_| look.shown == Style::Art) else { return };
    let (now, wades) = (time.elapsed_secs(), &mut *wades);
    let due = |next: &mut f32, every: f32| {
        // Not all that was missed while nobody looked.
        let is = *next <= now || *next > now + 10.0;
        if is {
            *next = now + every;
        }
        is
    };
    let (waves, smoke) = (due(&mut wades.waves, 0.07), due(&mut wades.smoke, 0.34));
    let sparks = due(&mut wades.sparks, 0.03);
    let dust = &mut wades.dust;
    for crawler in &stand.crawlers {
        let on = stands(crawler, fixed.overstep_fraction());
        if waves && is_going(crawler) {
            for side in [-1.0, 1.0] {
                // Off the front of each track, and along it.
                let at = Vec3::new(side * dust.dice.range(20.0, 38.0), 2.0, dust.dice.range(-62.0, -50.0));
                let way = Vec3::new(side * dust.dice.range(9.0, 26.0), dust.dice.range(8.0, 22.0), dust.dice.range(-16.0, 2.0));
                dust.puff(&mut fx, on.transform_point(at), on.rotation * way, Vec2::new(5.0, 17.0), 1.5, 1.2);
                let at = Vec3::new(side * 38.0, 2.0, dust.dice.range(-45.0, 60.0));
                let way = Vec3::new(side * dust.dice.range(4.0, 11.0), dust.dice.range(2.0, 7.0), 0.0);
                dust.puff(&mut fx, on.transform_point(at), on.rotation * way, Vec2::new(4.0, 14.0), 1.3, 0.9);
            }
        }
        if smoke {
            let dark = Vec3::new(0.06, 0.05, 0.05);
            let burns = crawler.blown.is_some();
            let from = if burns { vec![Vec3::new(4.0, 18.0, 8.0), Vec3::new(-9.0, 14.0, -18.0)] } else { STACKS.to_vec() };
            for at in from {
                let (born, dice) = (fx.now, &mut dust.dice);
                let size = Vec2::new(5.0, 34.0) * if burns { 2.2 } else { 1.0 };
                let puff = Puff {
                    kind: Kind::Smoke,
                    born,
                    life: dice.range(4.0, 6.0) * if burns { 1.7 } else { 1.0 },
                    at: on.transform_point(at),
                    velocity: Vec3::new(9.0 + dice.spread(4.0), dice.range(17.0, 26.0), 5.0),
                    drag: 0.1,
                    size,
                    color: dark,
                    hide: 0.74,
                    seed: dice.unit(),
                    weight: 0.0,
                };
                fx.puff(puff);
                if burns {
                    let up = Vec3::Y * dice.range(14.0, 26.0);
                    let hot = Puff { kind: Kind::Fire, life: 1.1, size: Vec2::new(9.0, 24.0), color: Vec3::splat(1.1), ..puff };
                    fx.puff(Puff { velocity: up, hide: 0.8, ..hot });
                }
            }
        }
        if sparks && crawler.cuts && crawler.blown.is_none() {
            let at = on.transform_point(SAW + Vec3::new(dust.dice.spread(20.0), 8.0, -14.0));
            for _ in 0..3 {
                let way = (on.rotation * Vec3::Z + Vec3::Y * 0.8 + dust.dice.ball() * 0.6) * dust.dice.range(40.0, 95.0);
                let born = fx.now;
                fx.puff(Puff {
                    kind: Kind::Streak,
                    born,
                    life: dust.dice.range(0.4, 0.9),
                    at,
                    velocity: way,
                    drag: 0.4,
                    size: Vec2::new(0.9, 0.3),
                    color: Vec3::new(5.0, 2.6, 0.8),
                    hide: 0.0,
                    seed: dust.dice.unit(),
                    weight: 60.0,
                });
            }
            combat.flash(at, Vec3::new(1.0, 0.6, 0.25), 4.0e7, 0.06);
        }
    }
}

/// While the cable gathers itself and as its ring goes by, the current goes into the masts and down into the water beside
/// them. Where there is no mast any more it goes into the hull.
fn answer(
    time: Res<Time>,
    look: Res<Look>,
    surging: Option<Res<Surging>>,
    sim: Res<Sim>,
    mut wades: ResMut<Wades>,
    mut fx: ResMut<Fx>,
    mut combat: ResMut<Combat>,
) {
    let (Some(stand), Some(surging)) = (sim.world.last_stand().filter(|_| look.shown == Style::Art), surging) else { return };
    let now = time.elapsed_secs();
    if wades.arcs > now && wades.arcs < now + 1.0 {
        return;
    }
    wades.arcs = now + 0.05;
    let dice = &mut wades.dust.dice;
    let masts = sim.world.fixtures().iter().filter(|fixture| fixture.kind == FixtureKind::Mast);
    for (crawler, mast) in stand.crawlers.iter().zip(masts) {
        let on = stands(crawler, 1.0);
        let passes = surging.runs.is_some_and(|front| (on.translation.length() - front).abs() < 95.0);
        let strong = if passes { 1.0 } else { surging.gathers * 0.5 };
        if crawler.blown.is_some() || strong < 0.1 || dice.unit() > strong {
            continue;
        }
        let from = on.transform_point(if mast.standing() { TOP } else { Vec3::new(0.0, 36.0, -6.0) });
        let aside = Vec3::new(dice.range(38.0, 60.0) * if dice.unit() < 0.5 { -1.0 } else { 1.0 }, 1.0, dice.spread(60.0));
        let (born, seed) = (fx.now, dice.unit());
        fx.puff(Puff {
            kind: Kind::Arc,
            born,
            life: dice.range(0.08, 0.2),
            at: from,
            velocity: on.transform_point(aside) - from,
            drag: 0.0,
            size: Vec2::new(3.4, 1.4),
            color: SPARK * (1.2 + 2.0 * strong),
            hide: 0.0,
            seed,
            weight: 0.0,
        });
        fx.glow(from, 26.0, SPARK * strong);
        combat.flash(from, SPARK, 1.2e8 * strong, 0.08);
    }
}

fn burst(look: Res<Look>, mut wades: ResMut<Wades>, mut fx: ResMut<Fx>, mut loose: ResMut<Loose>, mut combat: ResMut<Combat>) {
    let now = fx.now;
    let Wades { waiting, dust: Dust { dice, .. }, .. } = &mut *wades;
    waiting.retain(|&(at, size, when)| {
        if when > now {
            return true;
        }
        if look.shown == Style::Art {
            fx.explosion(at, size, dice);
            for _ in 0..3 {
                let away = (dice.ball() + Vec3::Y * 0.7) * dice.range(50.0, 130.0);
                loose.throw(Thing::Shard, at + dice.ball() * 9.0, away, dice.range(3.0, 8.0), true, now);
            }
        } else {
            combat.explode(at, size / 4.0, Vec3::new(2.8, 1.4, 0.6));
        }
        combat.flash(at, Vec3::new(1.0, 0.6, 0.28), 6.0e5 * size * size, 0.4);
        false
    });
}

/// Sparks where the arm was.
fn bleed(time: Res<Time>, mut wades: ResMut<Wades>, mut fx: ResMut<Fx>, mechs: Query<(&Drawn, &mech_art::mech::Mech)>) {
    let dice = &mut wades.dust.dice;
    for (_, mech) in mechs.iter().filter(|(drawn, _)| drawn.present && drawn.mech == FRIEND) {
        let Some(at) = mech.stump().filter(|_| dice.unit() < time.delta_secs() * 9.0) else { continue };
        for _ in 0..4 {
            let born = fx.now;
            fx.puff(Puff {
                kind: Kind::Streak,
                born,
                life: dice.range(0.25, 0.6),
                at,
                velocity: mech.going + dice.ball() * dice.range(6.0, 16.0) + Vec3::Y * 4.0,
                drag: 0.6,
                size: Vec2::new(0.14, 0.05),
                color: SPARK * 2.4,
                hide: 0.0,
                seed: dice.unit(),
                weight: 22.0,
            });
        }
    }
}

/// What the camera shows of it by itself.
pub fn shot(world: &World) -> Option<Shot> {
    /// A moment begins within so many ticks of what it shows.
    const DUE: u32 = 20;
    let stand = world.last_stand()?;
    let since = world.tick - stand.since;
    if let Some(crawler) = stand.crawlers.iter().find(|crawler| crawler.blown.is_some_and(|blown| world.tick < blown + DUE)) {
        let (at, me) = (vec3(crawler.at), vec3(world.mechs[0].position));
        return Some(Shot {
            name: "it gets in",
            lasts: 3.0,
            blends: [0.0; 2],
            plays: Plays::HandsOff,
            view: Box::new(move |_, since| it_gets_in(at, me, since)),
        });
    }
    if since >= DUE {
        return None;
    }
    match stand.part {
        StandPart::Charge => {
            Some(Shot { name: "the charge", lasts: CHARGE, blends: [0.0, 1.3], plays: Plays::On, view: Box::new(the_charge) })
        }
        StandPart::Crawlers => Some(Shot {
            name: "what wades in",
            lasts: 4.6,
            blends: [0.0; 2],
            plays: Plays::HandsOff,
            view: Box::new(what_wades_in),
        }),
        StandPart::Friend => {
            let comes = world.arrivals().iter().find(|arrival| arrival.unit == FRIEND)?;
            let to = vec3(comes.place(comes.takes.into()));
            let lands = f32::from(comes.takes) / TICKS_PER_SECOND as f32;
            let me = vec3(world.mechs[0].position);
            Some(Shot {
                name: "the friend",
                lasts: (lands + 2.6).min(cinema::LONGEST),
                blends: [0.3, 0.8],
                plays: Plays::On,
                view: Box::new(move |scenery, since| the_friend(scenery, to, me, since, lands)),
            })
        }
        _ => None,
    }
}

const CHARGE: f32 = 6.6;

/// First what everybody runs for, behind the front row that runs at the camera, and then both armies from the side.
fn the_charge(scenery: &Scenery, since: f32) -> cinema::Frame {
    /// When it goes over to that.
    const OVER: f32 = 2.3;
    let me = scenery.shown.player().position;
    if since < OVER {
        let part = since / OVER;
        let eye = Vec3::new(me.x - 9.0 + 5.0 * part, 3.6, me.z - 58.0 - 16.0 * part);
        let at = Vec3::new(me.x + 7.0, 19.0 + 9.0 * part, me.z);
        return cinema::Frame { eye, at, lens: 56.0, shakes: 0.16 };
    }
    let part = smooth((since - OVER) / (CHARGE - OVER));
    // Where they meet.
    let middle = -608.0;
    let eye = Vec3::new(-178.0 + 34.0 * part, 18.0 - 9.0 * part, middle + 60.0 - 24.0 * part);
    cinema::Frame { eye, at: Vec3::new(6.0, 12.0, middle), lens: 66.0 - 12.0 * part, shakes: 0.05 + 0.15 * part }
}

/// From the water right ahead of the nearest: it comes at the camera, and there is no end to it.
fn what_wades_in(scenery: &Scenery, since: f32) -> cinema::Frame {
    let crawlers = scenery.sim.world.last_stand().map(|stand| &stand.crawlers[..]).unwrap_or_default();
    let on = crawlers.first().map_or(Transform::IDENTITY, |crawler| stands(crawler, 1.0));
    let part = smooth(since / 4.0);
    let eye = on.transform_point(Vec3::new(-52.0 + 22.0 * part, 0.0, -176.0 + 18.0 * part)).with_y(3.4);
    let at = on.transform_point(Vec3::new(0.0, 26.0 + 34.0 * part, -40.0));
    cinema::Frame { eye, at, lens: 52.0, shakes: 0.14 }
}

/// The current has got into one of them.
fn it_gets_in(at: Vec3, me: Vec3, since: f32) -> cinema::Frame {
    let way = (me - at).with_y(0.0).normalize_or(Vec3::Z);
    let side = way.cross(Vec3::Y);
    let eye = (at + way * (205.0 + 14.0 * since) + side * 70.0).with_y(9.0 + 3.0 * since);
    let shakes = (-since * 1.1).exp();
    cinema::Frame { eye, at: at.with_y(36.0 + 16.0 * since), lens: 50.0, shakes }
}

/// Up at the light that comes down out of the sky, and down with it to where it hits the ground, between the player and the
/// two who had them.
fn the_friend(scenery: &Scenery, to: Vec3, me: Vec3, since: f32, lands: f32) -> cinema::Frame {
    let way = (to - me).with_y(0.0).normalize_or(Vec3::NEG_Z);
    let side = way.cross(Vec3::Y);
    let him = scenery.shown.0.get(FRIEND).map_or(to, |friend| friend.position) + Vec3::Y * 9.0;
    let past = since - lands;
    let after = smooth((past - 0.3) / 1.8);
    let eye = to - way * (44.0 - 8.0 * after) + side * (24.0 - 10.0 * after) + Vec3::Y * (3.4 + 2.5 * after);
    let shakes = if past < 0.0 { 0.1 } else { (-past * 1.6).exp() };
    // Then past him, at them.
    let at = him.lerp(to + way * 40.0 + Vec3::Y * 12.0, after * 0.4);
    cinema::Frame { eye, at, lens: 58.0 - 8.0 * after, shakes }
}

/// Seconds that the player has been on the way up for, once it is won.
fn rides(world: &World) -> Option<f32> {
    let mission = world.mission.as_ref().filter(|mission| mission.outcome == Some(Outcome::Won))?;
    world.last_stand()?;
    Some((world.tick - mission.ended) as f32 / TICKS_PER_SECOND as f32)
}

/// Seconds from the end of it to the words about that, if there is more to see than usual.
pub fn ends(sim: &Sim) -> Option<f32> {
    rides(&sim.world).map(|_| ENDS)
}

/// Whether the camera follows the lift by itself.
pub fn is_outside(sim: &Sim) -> bool {
    rides(&sim.world).is_some_and(|since| since >= CUTS[0])
}

/// How far out of the air it is, from 0 to 1.
pub fn leaves(world: &World) -> f32 {
    let Some(stand) = world.last_stand().filter(|_| rides(world).is_some()) else { return 0.0 };
    smooth((stand.lift.y.to_num::<f32>() - AIR.0) / (AIR.1 - AIR.0))
}

/// The way up: the lift leaves the deck, all that is left in the cable runs out over the plain, and then there is no more
/// air, a low sun, and one small light that doesn't move.
fn look_back(
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    shown: Res<Shown>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    let Some(since) = rides(&sim.world).filter(|since| *since >= CUTS[0]) else { return };
    let since = since + fixed.overstep_fraction() / TICKS_PER_SECOND as f32;
    let me = shown.player().position;
    let (eye, at, lens) = if since < CUTS[1] {
        // It stays on the deck.
        let part = (since - CUTS[0]) / (CUTS[1] - CUTS[0]);
        (Vec3::new(27.0 - 3.0 * part, 92.6, 112.0), me + Vec3::Y * (9.0 + 4.0 * part), 62.0)
    } else if since < CUTS[2] {
        // Over the edge of the plate, at everything that was held.
        let part = (since - CUTS[1]) / (CUTS[2] - CUTS[1]);
        let turn = Quat::from_rotation_y(-0.35 + 0.5 * part);
        (me + turn * Vec3::new(9.0, 27.0, 33.0), me + turn * Vec3::new(0.0, -2.0, -6.0), 66.0)
    } else {
        // Behind them, with the sun and that light ahead, and up along the cable in the end.
        let part = smooth((since - CUTS[2]) / (ENDS - CUTS[2]));
        let eye = me + Vec3::new(6.0 - 19.0 * part, 9.0 - 3.0 * part, 29.0);
        // How far to the left of straight ahead it looks, and how far up: the cable stays on the right.
        let (left, up) = (0.36 - 0.12 * part, 0.03 + 0.12 * part * part);
        (eye, eye + Vec3::new(-left.sin(), up, -left.cos()) * 100.0, 56.0)
    };
    let force = 0.0025 * (1.0 - leaves(&sim.world));
    let shake = Quat::from_euler(EulerRot::YXZ, (since * 47.0).sin() * force, (since * 59.0).sin() * force, 0.0);
    let (mut transform, mut projection) = camera.into_inner();
    *transform = Transform::from_translation(eye).looking_at(at, Vec3::Y);
    transform.rotation *= shake;
    if let Projection::Perspective(perspective) = &mut *projection {
        perspective.fov = f32::to_radians(lens);
    }
    sky.translation = eye;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Fight;
    use mech_sim::{Bot, HEAVIES, Pilot};

    fn begins() -> World {
        World::for_mission(MissionKind::Rearguard, default(), default(), default())
    }

    /// They look like what they fight in.
    #[test]
    fn the_two_who_break_the_line_wear_what_the_simulation_gave_them() {
        let (world, fight) = (begins(), Fight::Mission(MissionKind::Rearguard));
        for (place, heavy) in HEAVIES.into_iter().enumerate() {
            assert_eq!(world.mechs[heavy].loadout, HEAVY.loadout);
            assert_eq!((fight.role(heavy).side, fight.role(heavy).place), (1, place));
        }
        assert_eq!(fight.role(FRIEND).side, 0);
    }

    /// Between two ticks nothing that is drawn jumps, and every moment of the camera comes once, in its order, and never
    /// from under the ground.
    #[test]
    fn the_whole_of_it_is_shown() {
        let mut world = begins();
        let (mut pilot, mut told) = (Pilot::new(1), Vec::new());
        let mut bots = [1, 2, 3].map(|mech| Bot::new(50 * mech, 0));
        let mut before: Vec<Vec3> = Vec::new();
        while world.mission.as_ref().is_some_and(|mission| mission.outcome.is_none()) && world.tick < 60 * 60 * 6 {
            if let Some(shot) = shot(&world)
                && !told.contains(&shot.name)
            {
                assert!(shot.lasts <= cinema::LONGEST && shot.blends.iter().sum::<f32>() < shot.lasts, "{}", shot.name);
                told.push(shot.name);
            }
            let mut inputs = vec![pilot.think(&world)];
            inputs.extend(bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index + 1)));
            world.step(&inputs);
            let now: Vec<Vec3> = world.last_stand().unwrap().crawlers.iter().map(|c| stands(c, 0.0).translation).collect();
            for (now, before) in now.iter().zip(&before) {
                assert!(now.distance(*before) < 1.5, "{before} to {now} at {}", world.tick);
            }
            before = world.last_stand().unwrap().crawlers.iter().map(|c| stands(c, 1.0).translation).collect();
        }
        assert_eq!(told, ["the charge", "what wades in", "it gets in", "the friend"]);
    }
}
