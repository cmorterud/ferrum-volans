//! Deciding on a move while time nearly stands still (`mech_sim::commit`), as the player sees it. An experiment that
//! `--commit` turns on.
//!
//! The same inputs always lead to the same fight, bots included. So for as long as the player decides, the move is
//! played out on a copy with everybody else in it, again whenever the player wants something else. The line, the
//! ghosts and the word about the attack are all read off that copy, and letting go gives the fight the very order
//! that the copy was given: what was shown is what happens. That holds until the move is over. After that the
//! player does something else again, and nobody can know what.

use crate::Draw;
use crate::arms;
use crate::art::Drawn;
use crate::bindings::{Act, Bindings};
use crate::camera::ChaseCamera;
use crate::combat::{self, Quads};
use crate::controls::Controls;
use crate::finish::Finish;
use crate::hud::small;
use crate::look::art_shows;
use crate::sim::{PLAYER, Shown, Sim, vec3};
use crate::view_tuning::ViewTuning;
use bevy::app::{RunFixedMainLoop, RunFixedMainLoopSystems};
use bevy::camera::primitives::Aabb;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::view::ColorGrading;
use mech_art::shadows::Caster;
use mech_sim::{Buttons, EventKind, Input, Slot, Weapon, World as SimWorld};
use std::f32::consts::TAU;
use std::time::Instant;

/// The middle of a mech above its feet, where the line goes.
const MIDDLE: Vec3 = Vec3::new(0.0, 10.0, 0.0);
/// Ticks that a move takes at the very most.
const LONGEST: usize = 240;
/// A shot that comes no nearer than this to the way isn't shown, nor are more than so many.
const NEAR: f32 = 150.0;
const MOST_SHOTS: usize = 70;
/// How near to a place where the player is hurt the line is red. A distance, not a time: at the end of a move the mech is so slow
/// that a few ticks are hidden behind its ghost.
const REDDENS: f32 = 16.0;
/// Seconds on a clock on the wall that slowing down takes, and that a light takes along the line.
const SLOWS: f32 = 0.12;
const RUNS: f32 = 0.9;
/// The same for the camera to rise and the world to go dark, and for both to be back.
const RISES: f32 = 0.3;
const SINKS: f32 = 0.45;
/// How much darker the world is then, in stops, and how much of its color it keeps.
const DARKER: f32 = 1.7;
const COLOR: f32 = 0.85;

const OWN: Vec3 = Vec3::new(0.06, 1.0, 2.5);
const HURT: Vec3 = Vec3::new(4.0, 0.1, 0.03);
const THEIRS: Vec3 = Vec3::new(2.0, 0.6, 0.06);
const STRIKES: Vec3 = Vec3::new(2.6, 2.1, 0.7);

/// What the player is deciding on or has just decided on.
#[derive(Resource, Default)]
pub struct Plan {
    /// Whether it was being decided on in the last frame, and for how long on a clock on the wall.
    poised: bool,
    clock: f32,
    /// How far time is slowed down, from 0 to 1, and how far the camera has risen and the world gone dark for it.
    slow: f32,
    lift: f32,
    seen: Option<Seen>,
    /// The blocks that the player's mech and the one it goes for are made of, seen from where each stands.
    forms: Vec<(usize, Vec<Mat4>)>,
    /// How often it was looked ahead for this one, and the most milliseconds that took.
    looks: (u32, f32),
    /// How many moves were made.
    made: usize,
}

impl Plan {
    /// How far everything is slowed down, from 0 to 1.
    pub fn slows(&self) -> f32 {
        self.slow
    }

    /// How far the camera has risen to look down on it, from 0 to 1.
    pub fn lifts(&self) -> f32 {
        self.lift * self.lift * (3.0 - 2.0 * self.lift)
    }
}

/// What comes of an order, read off a copy.
struct Seen {
    order: Input,
    /// The tick that the copy was made at.
    tick: u32,
    /// Where the player's mech is after each tick, and the damage that it takes in that.
    path: Vec<(Vec3, f32)>,
    /// Which way it faces in the end.
    yaw: f32,
    /// Whom it goes for: who that is, where they are after each tick, and which way they face in the end.
    foe: Option<(usize, Vec<Vec3>, f32)>,
    shots: Vec<Flight>,
    /// The damage that its attack does before the move is over, and whether more of it is still in the air then.
    deals: f32,
    flies_on: bool,
}

/// A shot of somebody else's: where it is after each tick from this one on, and whether it strikes the player.
struct Flight {
    from: usize,
    places: Vec<Vec3>,
    strikes: bool,
}

impl Flight {
    /// How near it comes to the player, at the same moment.
    fn nears(&self, path: &[(Vec3, f32)]) -> f32 {
        let gaps = self.places.iter().zip(path.iter().skip(self.from)).map(|(shot, (own, _))| shot.distance(*own + MIDDLE));
        gaps.fold(f32::MAX, f32::min)
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Plan>()
        .add_systems(Startup, build)
        .add_systems(RunFixedMainLoop, decide.in_set(RunFixedMainLoopSystems::AfterFixedMainLoop))
        .add_systems(Update, (show, darken).in_set(Draw::Hud))
        .add_systems(Update, pose.in_set(Draw::Effects).before(combat::draw).run_if(art_shows));
}

/// Plays an order out on a copy, up to the moment that the player can do something else again.
fn foresee(sim: &Sim, order: Input) -> Seen {
    let (mut world, mut bots) = (sim.world.clone(), sim.bots.clone());
    let own = world.side(PLAYER);
    let yaw_of = |world: &SimWorld, mech: usize| f32::from(world.mechs[mech].body_yaw) / 65_536.0 * TAU;
    let slot = Slot::MOUNTS.into_iter().find(|slot| order.buttons.has(slot.button()));
    let weapon =
        slot.map(|slot| if world.mechs[PLAYER].blade.open() { Weapon::Blade } else { sim.player().loadout.weapon(slot) });
    let fired: Vec<u32> = world.projectiles.iter().map(|shot| shot.id).collect();
    let mut seen = Seen {
        order,
        tick: world.tick,
        path: Vec::with_capacity(80),
        yaw: 0.0,
        foe: None,
        shots: Vec::new(),
        deals: 0.0,
        flies_on: false,
    };
    let mut flights: HashMap<u32, Flight> = HashMap::default();
    for tick in 0..LONGEST {
        let mut inputs = vec![if tick == 0 { order } else { Input::default() }];
        inputs.extend(bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index + 1)));
        let before = world.mechs[PLAYER].armor;
        world.step(&inputs);
        let player = &world.mechs[PLAYER];
        let at = vec3(player.position);
        seen.path.push((at, (before - player.armor).to_num::<f32>().max(0.0)));
        if tick == 0 {
            seen.foe = player.commit.target.map(usize::from).filter(|foe| world.is_mech(*foe)).map(|foe| (foe, Vec::new(), 0.0));
        }
        if let Some((foe, places, yaw)) = &mut seen.foe {
            places.push(vec3(world.mechs[*foe].position));
            *yaw = yaw_of(&world, *foe);
        }
        for shot in world.projectiles.iter().filter(|shot| world.side(usize::from(shot.owner)) != own) {
            let flight = flights.entry(shot.id).or_insert(Flight { from: tick, places: Vec::new(), strikes: false });
            flight.places.push(vec3(shot.position));
        }
        for event in &world.events {
            match event.kind {
                EventKind::Hit { by: PLAYER, damage, weapon: with, .. } if Some(with) == weapon => {
                    seen.deals += damage.to_num::<f32>();
                }
                // Whatever is gone now and was right here a tick ago is what struck.
                EventKind::Hit { .. } if event.mech == PLAYER => {
                    let gone = flights.values_mut().filter(|flight| flight.from + flight.places.len() == tick);
                    let near = |flight: &Flight| flight.places.last().map_or(f32::MAX, |last| last.distance(at + MIDDLE));
                    if let Some(flight) = gone.min_by(|a, b| near(a).total_cmp(&near(b))).filter(|flight| near(flight) < 60.0) {
                        flight.strikes = true;
                    }
                }
                _ => {}
            }
        }
        if !world.mechs[PLAYER].commit.under_way() {
            break;
        }
    }
    seen.yaw = yaw_of(&world, PLAYER);
    let still = |shot: &mech_sim::Projectile| usize::from(shot.owner) == PLAYER && !fired.contains(&shot.id);
    seen.flies_on = world.projectiles.iter().any(|shot| still(shot) && Some(shot.weapon) == weapon);
    let mut shots: Vec<(f32, u32, Flight)> = flights
        .into_iter()
        .map(|(id, flight)| (if flight.strikes { 0.0 } else { flight.nears(&seen.path) }, id, flight))
        .filter(|(near, _, flight)| *near < NEAR && flight.places.len() > 1)
        .collect();
    shots.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    shots.truncate(MOST_SHOTS);
    seen.shots = shots.into_iter().map(|(_, _, flight)| flight).collect();
    seen
}

/// Slows time down for as long as the player decides, and keeps what they see up with what they want.
fn decide(
    sim: Res<Sim>,
    view: Res<ViewTuning>,
    finish: Res<Finish>,
    mut controls: ResMut<Controls>,
    mut plan: ResMut<Plan>,
    mut time: ResMut<Time<Virtual>>,
) {
    let commit = &sim.player().commit;
    if !commit.poised && !plan.poised && plan.slow == 0.0 && plan.lift == 0.0 && plan.seen.is_none() {
        return;
    }
    // What passed on a clock on the wall, unless it was paused.
    let seconds = time.delta_secs() / time.effective_speed().max(0.001);
    let begins = commit.poised && !plan.poised;
    plan.poised = commit.poised;
    if begins {
        (plan.clock, plan.seen, plan.looks) = (0.0, None, (0, 0.0));
        plan.forms.clear();
        (controls.attack, controls.order, controls.late) = (Buttons::default(), None, false);
    } else if commit.poised {
        plan.clock += seconds;
        controls.late |= plan.clock >= view.commit_decides;
    }
    if commit.poised && controls.scripted {
        play(&mut controls, plan.clock, seconds, plan.made);
    }
    let decides = commit.poised && controls.decides();
    if decides {
        let wish = controls.wish();
        if plan.seen.as_ref().is_none_or(|seen| (seen.tick, seen.order) != (sim.world.tick, wish)) {
            let from = Instant::now();
            plan.seen = Some(foresee(&sim, wish));
            plan.looks = (plan.looks.0 + 1, plan.looks.1.max(from.elapsed().as_secs_f32() * 1e3));
            controls.order = Some(wish);
        }
    } else if !commit.poised {
        controls.late = false;
        if controls.order.take().is_some() {
            plan.made += 1;
            let (looks, most) = plan.looks;
            info!(
                "a move decided on in {:.1} s by tick {}: {looks} looks ahead, {most:.1} ms at most",
                plan.clock, sim.world.tick
            );
        }
        // It stays up until the mech has flown it.
        if !commit.under_way() {
            plan.seen = None;
        }
    }
    // Not at once, but back to full speed in the very frame that the player lets go.
    let slow = if decides { (plan.slow + seconds / SLOWS).min(1.0) } else { 0.0 };
    // A cut that ends somebody has a pace of its own.
    if slow != plan.slow || slow > 0.0 && !finish.is_shown() {
        time.set_relative_speed(1.0 + (view.commit_slow - 1.0) * slow * (2.0 - slow));
    }
    plan.slow = slow;
    plan.lift = if decides { (plan.lift + seconds / RISES).min(1.0) } else { (plan.lift - seconds / SINKS).max(0.0) };
}

/// What a scripted run decides on, for whoever watches: from one side to the other, and then an attack.
fn play(controls: &mut Controls, clock: f32, seconds: f32, made: usize) {
    let side = if made.is_multiple_of(2) { 1.0 } else { -1.0 };
    let across = ((clock - 0.35) / 0.6).clamp(0.0, 1.0);
    let sweep = across * across * (3.0 - 2.0 * across);
    let turn = if (0.35..0.95).contains(&clock) { side * 0.5 * seconds } else { 0.0 };
    let attack = [Slot::RightHand, Slot::Shoulders, Slot::LeftHand][made % 3];
    let attack = if clock > 1.15 { attack.button() } else { Buttons::default() };
    controls.plays(Vec2::new(side * (1.0 - 2.0 * sweep), 0.55), turn, attack, clock < 1.75);
}

/// The way, what flies across it, and what comes of the attack. `own` is where the player's mech is drawn.
pub fn draw(plan: &Plan, own: Vec3, view: &Transform, glow: &mut Quads) {
    let Some(seen) = &plan.seen else { return };
    // What is on its way already only leaves a trace of it.
    // The dark takes some of it away again.
    let strong = if plan.poised { 0.5 + 1.8 * plan.lift } else { 0.5 + 0.7 * plan.lift };
    let thin = |at: Vec3, half: f32, share: f32| half.max(view.translation.distance(at) * share);
    let last = seen.path.len() - 1;
    let wounds: Vec<Vec3> = seen.path.iter().filter(|(_, damage)| *damage > 0.0).map(|(at, _)| *at).collect();
    let hurts = |at: Vec3| wounds.iter().any(|wound| wound.distance(at) < REDDENS);
    let line = |half: f32, share: f32, bright: f32| -> Vec<(Vec3, f32, Vec4)> {
        let point = |at: Vec3| {
            let (color, wider) = if hurts(at) { (HURT, 1.7) } else { (OWN, 1.0) };
            (at + MIDDLE, thin(at, half * wider, share * wider), (color * bright * strong).extend(1.0))
        };
        std::iter::once(own).chain(seen.path.iter().map(|(at, _)| *at)).map(point).collect()
    };
    // From close by, as when flying it, its shine would fill the picture.
    glow.band(&line(6.0, 0.016, if plan.poised { 0.22 } else { 0.05 }), 0.8, view);
    glow.band(&line(1.5, 0.0045, 1.0), 1.0, view);
    let end = seen.path[last].0 + MIDDLE;
    if let Some((foe, places, _)) = &seen.foe {
        let way: Vec<_> =
            places.iter().map(|at| (*at + MIDDLE, thin(*at, 0.4, 0.001), (THEIRS * 0.5 * strong).extend(1.0))).collect();
        glow.band(&way, 0.6, view);
        if let Some(there) = places.last().filter(|_| *foe != PLAYER && seen.order.buttons != Buttons::default()) {
            let to = *there + MIDDLE;
            let lands = if seen.deals > 0.0 { 1.0 } else { 0.25 };
            let point = |step: i32| {
                let at = end.lerp(to, step as f32 / 10.0);
                // In dashes, so that it isn't taken for a part of the way.
                let shows = if step % 2 == 0 { 1.0 } else { 0.35 };
                (at, thin(at, 0.5, 0.0013), (STRIKES * lands * strong * shows).extend(1.0))
            };
            glow.band(&(0..=10).map(point).collect::<Vec<_>>(), 0.7, view);
            if seen.deals > 0.0 {
                glow.spot(to, 9.0, view, (STRIKES * 0.7 * strong).extend(1.0));
            }
        }
    }
    if !plan.poised {
        return;
    }
    for wound in &wounds {
        glow.spot(*wound + MIDDLE, thin(*wound, 11.0, 0.03), view, (HURT * 0.5 * strong).extend(1.0));
    }
    for (mech, blocks) in &plan.forms {
        let (at, yaw, color) = match &seen.foe {
            _ if *mech == PLAYER => (seen.path[last].0, seen.yaw, if hurts(seen.path[last].0) { HURT * 0.6 } else { OWN }),
            Some((foe, places, yaw)) if foe == mech => (places[last], *yaw, THEIRS),
            _ => continue,
        };
        let stands = Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), at);
        draw_ghost(blocks, stands, color * 0.95 * strong, view, glow);
    }
    // A light runs along the way and one along each shot, all at the same moment, so that it shows who is where when.
    let now = (plan.clock / RUNS).fract() * last as f32;
    let at_moment = |places: &dyn Fn(usize) -> Option<Vec3>| {
        let (one, other) = (places(now as usize)?, places(now as usize + 1)?);
        Some(one.lerp(other, now.fract()))
    };
    if let Some(at) = at_moment(&|tick| seen.path.get(tick).map(|(at, _)| *at + MIDDLE)) {
        glow.spot(at, thin(at, 3.4, 0.012), view, (OWN * 1.6).extend(1.0));
        glow.spot(at, thin(at, 1.3, 0.005), view, Vec4::splat(5.0));
    }
    for shot in &seen.shots {
        let (color, bright) = if shot.strikes { (HURT, 0.9) } else { (THEIRS, 0.3) };
        let count = shot.places.len() as f32;
        let point = |(step, at): (usize, &Vec3)| {
            // It fades in from where the shot is now.
            let shows = 0.35 + 0.65 * (step as f32 / count);
            (*at, thin(*at, 0.22, 0.0008), (color * bright * shows * strong).extend(1.0))
        };
        let steps = shot.places.iter().enumerate().filter(|(step, _)| step % 3 == 0 || *step + 1 == shot.places.len());
        glow.band(&steps.map(point).collect::<Vec<_>>(), 0.4, view);
        if let Some(at) = at_moment(&|tick| shot.places.get(tick.checked_sub(shot.from)?).copied()) {
            glow.spot(at, thin(at, 1.3, 0.005), view, (color * 1.4 * strong).extend(1.0));
        }
    }
}

/// Takes down how both mechs stand once there is something to show, from the shapes that cast their shadows.
fn pose(
    mut plan: ResMut<Plan>,
    (drawn, shown): (Query<(Entity, &Drawn)>, Res<Shown>),
    children: Query<&Children>,
    shapes: Query<(&Aabb, &GlobalTransform, &InheritedVisibility), With<Caster>>,
) {
    let foe = match plan.seen.as_ref() {
        Some(seen) if plan.poised && plan.forms.is_empty() => seen.foe.as_ref().map(|(foe, ..)| *foe),
        _ => return,
    };
    let form = |mech: usize| {
        let (body, _) = drawn.iter().find(|(_, drawn)| drawn.mech == mech)?;
        // As good as still by now, so where it is drawn in this frame is where it was in the last one.
        let stands = shown.0[mech];
        let turn = Quat::from_rotation_y(stands.body_yaw);
        let own = Mat4::from_rotation_translation(turn, stands.position).inverse();
        let parts = children.iter_descendants(body).filter_map(|part| shapes.get(part).ok()).filter(|(.., shows)| shows.get());
        let parts = parts.map(|(block, at, _)| {
            let half = Vec3::from(block.half_extents) * 1.25;
            own * at.to_matrix() * Mat4::from_scale_rotation_translation(half, Quat::IDENTITY, block.center.into())
        });
        Some((mech, parts.collect()))
    };
    plan.forms = std::iter::once(PLAYER).chain(foe).filter_map(form).collect();
}

/// A mech made of light, standing here. Of each of its blocks only the sides that face the viewer are drawn.
fn draw_ghost(blocks: &[Mat4], stands: Mat4, color: Vec3, view: &Transform, glow: &mut Quads) {
    for block in blocks {
        let place = stands * *block;
        let middle = place.transform_point3(Vec3::ZERO);
        for axis in 0..3 {
            let [out, across, along] = [0, 1, 2].map(|step| place.col((axis + step) % 3).truncate());
            let out = if out.dot(view.translation - middle) < 0.0 { -out } else { out };
            // Lit from above, or it would be one flat patch.
            let lit = 0.55 + 0.45 * out.normalize_or(Vec3::Y).y;
            let paint = (color * lit).extend(1.0);
            let corner = |a: f32, b: f32| middle + out + across * a + along * b;
            glow.quad([corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)], (0.5, 0.5), (paint, paint));
        }
    }
}

/// The world steps back behind the line and the ghosts.
fn darken(plan: Res<Plan>, mut grading: Single<&mut ColorGrading, With<ChaseCamera>>) {
    let (exposure, color) = (-DARKER * plan.lifts(), 1.0 - (1.0 - COLOR) * plan.lifts());
    let global = &grading.global;
    if (global.exposure, global.post_saturation) != (exposure, color) {
        (grading.global.exposure, grading.global.post_saturation) = (exposure, color);
    }
}

#[derive(Component, Clone, Copy)]
enum Piece {
    /// Around it all.
    All,
    /// What is left of the time.
    Time,
    /// One of the attacks to pick from: its frame, and its name.
    Attack(usize),
    Name(usize),
    /// What comes of it.
    Says,
}

const ORDER: [Slot; 3] = [Slot::RightHand, Slot::LeftHand, Slot::Shoulders];
const PALE: Color = Color::srgb(0.6, 0.92, 1.0);
const DARK: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);
const PICKED: Color = Color::srgb(1.0, 0.86, 0.4);

fn build(mut commands: Commands) {
    let column = Node {
        position_type: PositionType::Absolute,
        top: percent(9),
        width: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(9),
        ..default()
    };
    commands.spawn((Piece::All, column, Visibility::Hidden)).with_children(|all| {
        all.spawn((Node { width: px(420), height: px(6), ..default() }, BackgroundColor(DARK))).with_child((
            Piece::Time,
            Node { width: percent(100), height: percent(100), ..default() },
            BackgroundColor(PALE),
        ));
        all.spawn(Node { column_gap: px(10), ..default() }).with_children(|row| {
            for index in 0..ORDER.len() {
                let frame = Node { padding: UiRect::axes(px(12), px(5)), border: UiRect::all(px(2)), ..default() };
                row.spawn((Piece::Attack(index), frame, BackgroundColor(DARK), BorderColor::all(Color::NONE))).with_child((
                    Piece::Name(index),
                    Text::default(),
                    small(18.0),
                    TextColor(PALE),
                ));
            }
        });
        all.spawn((Piece::Says, Text::default(), small(20.0), TextColor(PALE), TextLayout::justify(Justify::Center)));
    });
}

/// What is said of a move: what comes of the attack, and what the way there costs.
fn words(seen: &Seen, key: &str) -> (String, Color) {
    let attack = match seen.order.buttons == Buttons::default() {
        true => "PICK AN ATTACK, OR ONLY DASH",
        false if seen.deals > 0.0 => "IT HITS",
        // What happens to it then isn't known: the player does something else again.
        false if seen.flies_on => "STILL IN THE AIR AT THE END",
        false => "IT MISSES",
    };
    let costs: f32 = seen.path.iter().map(|(_, damage)| damage).sum();
    let hurt = if costs >= 1.0 { format!("YOU ARE HIT FOR {costs:.0}") } else { "NOTHING HITS YOU".into() };
    let color = if costs >= 1.0 { Color::srgb(1.0, 0.45, 0.35) } else { PALE };
    (format!("{attack}   {hurt}\nLET GO OF {key} TO DO IT"), color)
}

fn show(
    plan: Res<Plan>,
    sim: Res<Sim>,
    view: Res<ViewTuning>,
    controls: Res<Controls>,
    bindings: Res<Bindings>,
    mut pieces: Query<(
        &Piece,
        &mut Node,
        Option<&mut Visibility>,
        Option<&mut Text>,
        Option<&mut TextColor>,
        Option<&mut BorderColor>,
    )>,
) {
    let seen = plan.seen.as_ref().filter(|_| plan.poised);
    let keys = (!controls.on_pad).then_some(&*bindings);
    for (piece, mut node, visibility, text, color, border) in &mut pieces {
        if let (Piece::All, Some(mut visibility)) = (piece, visibility) {
            visibility.set_if_neq(if seen.is_some() { Visibility::Inherited } else { Visibility::Hidden });
            continue;
        }
        let Some(seen) = seen else { continue };
        let picked = |index: usize| controls.attack == ORDER[index].button();
        let say = |words: String, paint: Color| {
            if let (Some(mut text), Some(mut color)) = (text, color) {
                text.set_if_neq(Text(words));
                color.set_if_neq(TextColor(paint));
            }
        };
        match *piece {
            Piece::All => {}
            Piece::Time => node.width = percent(100.0 * (1.0 - plan.clock / view.commit_decides).clamp(0.0, 1.0)),
            Piece::Attack(index) => {
                let there = arms::called(&sim, ORDER[index], keys).is_some();
                node.display = if there { Display::Flex } else { Display::None };
                if let Some(mut border) = border {
                    border.set_if_neq(BorderColor::all(if picked(index) { PICKED } else { Color::NONE }));
                }
            }
            Piece::Name(index) => {
                if let Some((name, key)) = arms::called(&sim, ORDER[index], keys) {
                    say(format!("{key}  {name}"), if picked(index) { PICKED } else { PALE });
                }
            }
            Piece::Says => {
                let key = keys.map_or("L3 + R3", |bindings| bindings.label(Act::Reprisal).unwrap_or("THE KEY"));
                let (words, paint) = words(seen, key);
                say(words, paint);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Fight, Happened, step};
    use mech_sim::{Fp, Place};

    /// A duel in which every frame is one tick, and nobody at the controls but the test.
    fn duel(seed: u32, place: Place) -> App {
        let mut app = App::new();
        let mut tuning = crate::nerve::tuning(true);
        tuning.commit_on = Fp::ONE;
        let mut sim = Sim::new(place, Fight::Duel, tuning, &[default(); 2]);
        // On into the fight, to where there is something in the air.
        for _ in 0..400 + seed * 37 {
            let inputs = [Input::default(), sim.bots[0].think(&sim.world, 1)];
            sim.world.step(&inputs);
            let full = sim.world.tuning_of(PLAYER).armor_max;
            (sim.world.mechs[PLAYER].armor, sim.world.mechs[PLAYER].impact) = (full, Fp::ZERO);
        }
        sim.world.mechs[PLAYER].nerve.charge = Fp::ONE;
        app.insert_resource(sim)
            .init_resource::<Controls>()
            .init_resource::<Plan>()
            .init_resource::<Finish>()
            .init_resource::<ViewTuning>()
            .init_resource::<Time<Virtual>>()
            .add_message::<Happened>()
            .add_systems(Update, (step, decide).chain());
        app
    }

    fn hands(app: &mut App, stick: Vec2, attack: Buttons, holds: bool) {
        app.world_mut().resource_mut::<Controls>().plays(stick, 0.0, attack, holds);
        app.update();
    }

    #[test]
    fn what_is_shown_is_what_happens() {
        let mut struck = 0;
        for (seed, place) in [(0, Place::Colony), (1, Place::Glacier), (2, Place::Forge), (3, Place::Tether), (4, Place::Drum)] {
            let mut app = duel(seed, place);
            for _ in 0..12 {
                hands(&mut app, Vec2::ZERO, default(), true);
            }
            assert!(app.world().resource::<Sim>().player().commit.poised);
            hands(&mut app, Vec2::new(1.0, 0.2), Buttons::RIGHT_HAND, true);
            hands(&mut app, Vec2::new(-0.7, 0.7), Buttons::SHOULDERS, true);
            let seen = app.world_mut().resource_mut::<Plan>().seen.take().unwrap();
            let armor = |app: &App| app.world().resource::<Sim>().player().armor.to_num::<f32>();
            // The hands do something else in the very moment that they let go, and after it.
            for (tick, (at, damage)) in seen.path.iter().enumerate() {
                let before = armor(&app);
                hands(&mut app, Vec2::new(0.3, -1.0), Buttons::LEFT_HAND, false);
                let sim = app.world().resource::<Sim>();
                assert_eq!(vec3(sim.player().position), *at, "{place:?}, tick {tick}");
                assert!((before - armor(&app) - damage).abs() < 0.01, "{place:?}, tick {tick}");
                struck += usize::from(*damage > 0.0);
            }
            assert!(!app.world().resource::<Sim>().player().commit.under_way(), "it is over when that was said");
        }
        assert!(struck > 0, "nobody was hit in any of them, so this says little");
    }

    /// Nobody asked for such moves there with a switch, and the nerve fills by itself in the copy too.
    #[test]
    fn it_works_on_a_practice_range_as_it_is() {
        let mut app = duel(0, Place::Colony);
        app.insert_resource(Sim::new(Place::Colony, Fight::Practice, default(), &[default(); 2]));
        for round in 0..3 {
            for _ in 0..70 {
                hands(&mut app, Vec2::ZERO, default(), false);
            }
            for _ in 0..12 {
                hands(&mut app, Vec2::new(1.0, 0.2), Buttons::RIGHT_HAND, true);
            }
            let seen = app.world_mut().resource_mut::<Plan>().seen.take().expect("it is being decided on");
            for (tick, (at, damage)) in seen.path.iter().enumerate() {
                hands(&mut app, Vec2::ZERO, default(), false);
                let player = app.world().resource::<Sim>().player();
                assert_eq!((vec3(player.position), *damage), (*at, 0.0), "move {round}, tick {tick}");
            }
        }
    }

    #[test]
    fn it_goes_by_itself_once_the_time_is_up_and_leaves_time_as_it_was() {
        let mut app = duel(0, Place::Colony);
        for _ in 0..12 {
            hands(&mut app, Vec2::Y, default(), true);
        }
        let speed = |app: &App| app.world().resource::<Time<Virtual>>().relative_speed();
        app.world_mut().resource_mut::<Plan>().clock = 0.05;
        // A frame of a clock on the wall, however slow the fight is.
        let pass = |app: &mut App| {
            let mut time = app.world_mut().resource_mut::<Time<Virtual>>();
            let slowed = time.effective_speed();
            time.advance_by(std::time::Duration::from_secs_f32(slowed / 60.0));
            hands(app, Vec2::Y, default(), true);
        };
        (0..30).for_each(|_| pass(&mut app));
        assert!((speed(&app) - 0.04).abs() < 1e-4 && app.world().resource::<Plan>().slows() == 1.0);
        (0..100).for_each(|_| pass(&mut app));
        let commit = app.world().resource::<Sim>().player().commit;
        assert!(commit.under_way() && speed(&app) == 1.0, "{commit:?}");
    }
}
