//! The station that a blade cuts apart, as it is drawn: tells the art what is cut and what has broken away, and throws up
//! the fire where a blade is in the metal and where a piece of the arm is about to go.

mod life;

use crate::Draw;
use crate::camera::ChaseCamera;
use crate::cinema::{Frame, Plays, Shot, View};
use crate::combat::Combat;
use crate::look::{Look, Style};
use crate::menu;
use crate::scene::Sky;
use crate::sim::{Happened, PLAYER, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    places::halyard::{PARTS, Rending, Seam as Line},
};
use mech_sim::{
    EventKind, HALYARD_LEVEL as LEVEL, LEGS, Objective, Outcome, PAIRS, Rend, SEAM_PARTS, STAYS, STRAINS, Seam, TICKS_PER_SECOND,
    World, bends, goes_at, next_leg,
};

pub use life::scenes;

/// How far behind the blade what it cut goes up.
const TRAILS: f32 = 110.0;
/// How often that is, in seconds.
const GOES_UP: f32 = 0.24;
/// The most blasts that wait for their turn.
const MOST: usize = 60;
/// Seconds after the duel until its end is seen from far off, from then until the arm splits, and what each further piece
/// of it takes.
const CUTS: f32 = 4.4;
const SPLITS: f32 = 1.1;
const EACH: f32 = 0.34;
/// The same until the first of that.
pub const GOES: f32 = CUTS + SPLITS;
/// Seconds after the duel until the words about how it ended.
pub const ENDS: f32 = 12.0;
/// Seconds after the duel until the arm is seen to fall away under the rival.
const FALLS: f32 = 0.9;
/// A bend that changes the way by more than this, as the cosine of that, is marked on the hull.
const BEND: f32 = 0.55;
/// What a part of a trench says that isn't there any more, neither cut nor whole.
const NOTHING: f32 = -9.0;
/// For so many seconds the ends of the neck spit fire once it is through.
const SPITS: f32 = 26.0;
/// What was cut before anybody looked was cut this long ago, in ticks.
const LONG_AGO: u32 = 36_000;
/// For so many ticks from the beginning nobody has to be told how to get to the line.
const COMES_IN: u32 = 180;
/// The middle of the neck, where it is cut through.
const NECK: Vec3 = Vec3::new(0.0, LEVEL as f32, -300.0);

/// Since when what is broken is, in ticks.
#[derive(Resource, Default)]
struct Cuts {
    last_tick: u32,
    cut: Vec<[Option<u32>; PARTS]>,
    gone: Vec<Option<u32>>,
    /// Which pair of pieces each part of the long line lies on, leg after leg.
    pairs: Vec<[usize; PARTS]>,
}

/// Blasts that wait for their turn: where, how large and when.
#[derive(Resource)]
pub struct Blasts {
    waiting: Vec<(Vec3, f32, f32)>,
    /// When the next one goes up behind each of the blades.
    next: [f32; 2],
    dice: Dice,
}

impl Blasts {
    /// One that goes up in so many seconds, in any mission.
    pub fn add(&mut self, at: Vec3, size: f32, when: f32) {
        if self.waiting.len() < MOST {
            self.waiting.push((at, size, when));
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Cuts>()
        .insert_resource(Blasts { waiting: Vec::new(), next: [0.0; 2], dice: Dice(29) })
        .add_systems(Update, tell.before(Draw::Art).before(Draw::Effects))
        .add_systems(Update, look_back.in_set(Draw::Camera).run_if(not(menu::on_stage).and_then(outside)))
        .add_systems(Update, (react, strain, tumble, grind, spit, split, burst).chain().in_set(Draw::Effects));
}

/// Seconds since the end of the arm is seen from far off, if it is.
fn since_outside(world: &World) -> Option<f32> {
    world.arm_goes().map(|ticks| ticks as f32 / TICKS_PER_SECOND as f32 - CUTS).filter(|since| *since >= 0.0)
}

pub fn is_outside(sim: &Sim) -> bool {
    since_outside(&sim.world).is_some()
}

/// The moments that the camera shows by itself: the way in, the break, the arm as it rolls over, and the end of the duel.
pub fn shot(world: &World) -> Option<Shot> {
    let (mission, rend) = (world.mission.as_ref()?, world.rend()?);
    // A cue is there for a while, in case something else is on.
    let due = |since: u32, from: f32| (0..24).contains(&(since as i32 - (from * TICKS_PER_SECOND as f32) as i32));
    if let Some(since) = world.arm_goes() {
        return (mission.outcome == Some(Outcome::Won) && due(since, FALLS)).then(falls);
    }
    if world.tick < 24 {
        return Some(lands());
    }
    if due(world.tick - rend.parted?, 0.3) {
        return Some(breaks());
    }
    rolls_since(world).is_some_and(|since| due(since, 0.2)).then(rolls)
}

/// Ticks since the arm began to turn over with the first piece that went, until the next one goes.
pub fn rolls_since(world: &World) -> Option<u32> {
    let rend = world.rend().filter(|rend| rend.gone == 1)?;
    Some(rend.adrift_for(&world.tuning).saturating_sub(goes_at(0, &world.tuning)))
}

/// Whether it is turning over, far enough for whoever is on it to see.
pub fn is_rolling(world: &World) -> bool {
    rolls_since(world).is_some_and(|since| (90..500).contains(&since))
}

/// From the deck of the crown, as the blade comes in at full speed and goes into the metal right there.
fn lands() -> Shot {
    let eye = Vec3::new(31.0, LEVEL as f32 + 184.0, 3_655.0);
    let view: View = Box::new(move |scenery, since| {
        let me = scenery.shown.0[PLAYER].position + Vec3::Y * 9.0;
        let near = (1.0 - me.distance(eye) / 260.0).max(0.0);
        Frame { eye, at: me, lens: 44.0 + 22.0 * near, shakes: 0.15 + 0.75 * near + 0.1 * (since * 0.4).min(1.0) }
    });
    Shot { name: "lands", lasts: 3.7, blends: [0.0, 0.7], plays: Plays::On, view }
}

/// From beside the neck, as it breaks.
fn breaks() -> Shot {
    let view: View = Box::new(|_, since| Frame {
        eye: NECK + Vec3::new(-960.0, 470.0, 520.0) + Vec3::new(-24.0, 10.0, 26.0) * since,
        at: NECK + Vec3::new(0.0, -30.0, -40.0),
        lens: 50.0,
        shakes: 0.55 * (-since * 0.5).exp(),
    });
    Shot { name: "breaks", lasts: 2.8, blends: [0.0, 0.0], plays: Plays::HandsOff, view }
}

/// Down the whole arm from where its crown was, as the planet goes round it.
fn rolls() -> Shot {
    let view: View = Box::new(|_, since| {
        let eye = Vec3::new(118.0, LEVEL as f32 + 172.0, 3_360.0) + Vec3::new(3.0, 5.0, -9.0) * since;
        Frame { eye, at: Vec3::new(20.0, LEVEL as f32 + 190.0, 1_200.0), lens: 62.0, shakes: 0.35 * (-since * 0.6).exp() + 0.12 }
    });
    Shot { name: "rolls", lasts: 3.2, blends: [0.0, 0.0], plays: Plays::HandsOff, view }
}

/// From close by the rival, as what is left of the arm falls away under them.
fn falls() -> Shot {
    let view: View = Box::new(|scenery, since| {
        let them = scenery.shown.0[PLAYER + 1].position + Vec3::Y * 9.0;
        // From the side that the arm is on, and a little above, so that it is behind them and goes away from there.
        let axis = Vec3::new(0.0, LEVEL as f32, them.z.clamp(-200.0, 3_600.0));
        let out = (them - axis).with_z(0.0).normalize_or(Vec3::Y);
        let eye = them + out * (34.0 + 5.0 * since) + out.cross(Vec3::Z) * 22.0 + Vec3::Z * (46.0 - 4.0 * since);
        Frame { eye, at: them - out * 6.0, lens: 52.0, shakes: 0.5 * (-(since - 0.6).abs() * 1.4).exp() }
    });
    Shot { name: "falls", lasts: CUTS - FALLS, blends: [0.0, 0.0], plays: Plays::HandsOff, view }
}

fn outside(sim: Res<Sim>) -> bool {
    is_outside(&sim)
}

/// When a pair of pieces goes in the end, in seconds from when that is seen from far off, if so many have gone before.
fn splits_at(pair: f32, gone: usize) -> f32 {
    SPLITS + EACH * (pair - gone as f32)
}

/// The lines that can be cut, for the art to lay its trenches along.
pub fn seams(world: &World) -> Vec<Line> {
    let line = |(index, seam): (usize, &Seam)| {
        let (from, to, out) = (vec3(seam.from), vec3(seam.to), vec3(seam.out));
        let side = (to - from).normalize().cross(out);
        let bend = next_leg(index, true).filter(|next| index < LEGS && bends(index, *next, true).to_num::<f32>() < BEND);
        let bend = bend.map_or(0.0, |next| side.dot(vec3(world.seams()[next].heads(true))).signum());
        Line { from, to, out, leg: index < LEGS, bend }
    };
    world.seams().iter().enumerate().map(line).collect()
}

fn tell(sim: Res<Sim>, fixed: Res<Time<Fixed>>, mut cuts: ResMut<Cuts>, mut rending: ResMut<Rending>) {
    const { assert!(PARTS == SEAM_PARTS as usize) };
    let world = &sim.world;
    let Some(rend) = world.rend() else {
        if !cuts.cut.is_empty() {
            (*cuts, *rending) = default();
        }
        return;
    };
    let (tick, part) = (world.tick, fixed.overstep_fraction());
    if tick < cuts.last_tick {
        *cuts = default();
    }
    cuts.last_tick = tick;
    let since = if cuts.cut.is_empty() { tick.saturating_sub(LONG_AGO) } else { tick };
    cuts.cut.resize(rend.cut.len(), [None; PARTS]);
    for (since_when, bits) in cuts.cut.iter_mut().zip(rend.cut) {
        for (index, when) in since_when.iter_mut().enumerate() {
            *when = if bits >> index & 1 == 1 { when.or(Some(since)) } else { None };
        }
    }
    cuts.gone.resize(world.sections().len(), None);
    for (gone, (_, _, whole)) in cuts.gone.iter_mut().zip(world.standing_sections()) {
        *gone = if whole { None } else { gone.or(Some(since)) };
    }
    let seconds = |since: u32| ((tick - since) as f32 + part) / TICKS_PER_SECOND as f32;
    rending.cut = cuts.cut.iter().map(|line| line.map(|when| when.map_or(-1.0, seconds))).collect();
    rending.gone = cuts.gone.iter().map(|gone| gone.map(seconds)).collect();
    if cuts.pairs.is_empty() {
        let bounds: Vec<_> = (0..PAIRS).map(|pair| extent(world, pair * 2)).collect();
        let pair_at = |z: f32| bounds.iter().position(|(middle, half)| (z - middle.z).abs() <= half.z).unwrap_or(PAIRS - 1);
        let on = |leg: &Seam| {
            let (from, to) = (vec3(leg.from), vec3(leg.to));
            std::array::from_fn(|index| pair_at(from.lerp(to, (index as f32 + 0.5) / PARTS as f32).z))
        };
        cuts.pairs = world.seams()[..LEGS].iter().map(on).collect();
    }
    rending.ends = since_outside(world);
    // One of them goes before that, right under whoever lost.
    if let Some(since) = since_it_falls(world).map(|since| since + part / TICKS_PER_SECOND as f32).filter(|since| *since > 0.0) {
        rending.ends = Some(since.max(rending.ends.unwrap_or_default()));
        for half in 0..2 {
            let gone = &mut rending.gone[last_stand(world) * 2 + half];
            *gone = gone.or(Some(since));
        }
    }
    if let Some(since) = since_outside(world) {
        let since = since + part / TICKS_PER_SECOND as f32;
        // The last of it goes from the crown to the neck, and the trench flares up ahead of that.
        for (section, gone) in rending.gone.iter_mut().enumerate().take(STAYS) {
            let split = since - splits_at((section / 2).min(PAIRS) as f32, rend.gone);
            *gone = gone.or((split > 0.0).then_some(split));
        }
        for (age, pair) in rending.cut.iter_mut().flatten().zip(cuts.pairs.iter().flatten()) {
            let flares = since + 0.9 - splits_at(*pair as f32, rend.gone);
            if flares > 0.0 {
                *age = age.min(flares);
            }
        }
    }
    // The trench goes with what it is in.
    let rending = &mut *rending;
    for (age, pair) in rending.cut.iter_mut().flatten().zip(cuts.pairs.iter().flatten()) {
        if rending.gone[pair * 2].is_some() {
            *age = NOTHING;
        }
    }
    rending.parted = rend.parted.map(seconds);
    rending.stays = STAYS;
}

/// Seconds since the piece that the duel was won on goes, which is below 0 before that.
fn since_it_falls(world: &World) -> Option<f32> {
    let won = world.mission.as_ref()?.outcome == Some(Outcome::Won);
    world.arm_goes().filter(|_| won).map(|ticks| ticks as f32 / TICKS_PER_SECOND as f32 - FALLS - 0.5)
}

/// The pair of pieces that the duel ended on: the one that is closest to the rival, of those that are left.
fn last_stand(world: &World) -> usize {
    let (at, first) = (vec3(world.mechs[PLAYER + 1].position), world.rend().map_or(0, |rend| rend.gone));
    let far = |pair: &usize| (extent(world, pair * 2).0.z - at.z).abs();
    (first..PAIRS).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(PAIRS - 1)
}

/// The way out of what a mech's blade is in.
pub fn out_of_the_wall(world: &World, index: usize) -> Option<Vec3> {
    let drag = world.rend()?.drags.get(index).copied().flatten()?;
    Some(vec3(world.seams()[drag.seam].out))
}

/// How far along a line a mech is as this frame shows it, and the way of the line.
fn along(seam: &Seam, at: Vec3) -> (f32, Vec3) {
    let (from, to) = (vec3(seam.from), vec3(seam.to));
    let way = (to - from).normalize();
    ((at - from).dot(way).clamp(0.0, from.distance(to)), way)
}

/// How a mech stands while its blade is in the metal: with its feet to the wall and its face to where it goes.
pub fn stands(world: &World, index: usize) -> Option<Quat> {
    let drag = world.rend()?.drags.get(index).copied().flatten()?;
    let seam = &world.seams()[drag.seam];
    let way = along(seam, Vec3::ZERO).1 * if drag.ahead { 1.0 } else { -1.0 };
    Some(Transform::default().looking_to(way, vec3(seam.out)).rotation)
}

/// What the words under the orders say, and whether it is urgent.
pub fn says(world: &World) -> Option<(String, bool)> {
    let rend = world.rend()?;
    if let Some(left) = rend.next_goes(&world.tuning) {
        let left = left.div_ceil(TICKS_PER_SECOND as u32);
        return Some((format!("the next piece goes in {}:{:02}", left / 60, left % 60), left <= 6));
    }
    let Objective::Sever(first, end) = world.mission.as_ref()?.goal()?.objective else { return None };
    let lines = first..end;
    if first > 0 {
        let left = lines.clone().filter(|&line| !rend.is_through(line)).count();
        return Some((format!("{left} of {} supports hold", lines.len()), false));
    }
    // Of what has to be cut. The rest tears.
    let share = rend.wound().to_num::<f32>() * 100.0 / world.tuning.rend_spine.to_num::<f32>();
    let said = format!("{:.0}% cut", share.min(1.0) * 100.0);
    let held = rend.drags[0].is_some() || rend.comes.is_some() || world.tick < COMES_IN;
    Some((if held { said } else { said + ", get close to the line" }, false))
}

/// Where the lines are that still have to be cut: where to go into each of them from here.
pub fn marks(world: &World, me: Vec3) -> Vec<Vec3> {
    let goal = world.mission.as_ref().and_then(|mission| mission.goal());
    let (Some(rend), Some(Objective::Sever(first, end))) = (world.rend(), goal.map(|goal| goal.objective)) else {
        return Vec::new();
    };
    if first == 0 {
        return vec![goes_on(world, rend)];
    }
    let left = (first..end).filter(|&line| !rend.is_through(line));
    let place = |line: usize| {
        let seam = &world.seams()[line];
        let (from, to) = (vec3(seam.from), vec3(seam.to));
        let whole = |index: &usize| rend.cut[line] >> index & 1 == 0;
        let at = |index: usize| from.lerp(to, (index as f32 + 0.5) / PARTS as f32);
        // The nearer end of what is left of it, and what is left ahead of a blade that is in there.
        let ends = [(0..PARTS).find(whole), (0..PARTS).rev().find(whole)].map(|index| at(index.unwrap_or(PARTS / 2)));
        ends.into_iter().min_by(|a, b| a.distance(me).total_cmp(&b.distance(me))).expect("it has two")
    };
    left.map(place).collect()
}

/// Where the long line goes on: for a blade that is in there the next bend, or what comes after that if it is close, and
/// for one that isn't where it got to.
fn goes_on(world: &World, rend: &Rend) -> Vec3 {
    /// So far before a bend somebody has to know where it goes.
    const SOON: f32 = 330.0;
    let seams = world.seams();
    let ends = |leg: usize, ahead: bool| vec3(if ahead { seams[leg].to } else { seams[leg].from });
    if let Some(drag) = rend.drags[0] {
        let left = vec3(seams[drag.seam].at(drag.at)).distance(ends(drag.seam, drag.ahead));
        let mut leg = drag.seam;
        while let Some(next) = next_leg(leg, drag.ahead).filter(|_| left < SOON) {
            leg = next;
            if vec3(seams[leg].from).distance(vec3(seams[leg].to)) > SOON {
                // Not to its far end, which may be behind something.
                let along = ends(leg, !drag.ahead).move_towards(ends(leg, drag.ahead), SOON);
                return along + vec3(seams[leg].out) * 14.0;
            }
        }
        return ends(leg, drag.ahead) + vec3(seams[leg].out) * 14.0;
    }
    let leg = rend.goes_on_at().unwrap_or(LEGS - 1);
    let (from, to) = (ends(leg, false), ends(leg, true));
    from.lerp(to, rend.whole_from(leg).to_num())
}

/// Where a section is, as the middle of it and half its size.
fn extent(world: &World, section: usize) -> (Vec3, Vec3) {
    let (mut min, mut max) = (Vec3::MAX, Vec3::MIN);
    for solid in world.sections()[section].solids() {
        (min, max) = (min.min(vec3(solid.min)), max.max(vec3(solid.max)));
    }
    ((min + max) / 2.0, (max - min) / 2.0)
}

/// Whether what stands here still has the station under it.
pub fn carries(rending: &Rending, world: &World, at: Vec3) -> bool {
    let under = |section: &usize| {
        let (middle, half) = extent(world, *section);
        (at - middle).xz().abs().cmple(half.xz()).all()
    };
    let gone = |section: usize| rending.gone.get(section).is_some_and(Option::is_some);
    world.rend().is_none() || (0..world.sections().len()).filter(under).any(|section| !gone(section))
}

/// How hard something shakes the view of whoever is at this place.
pub fn shakes(world: &World, event: &EventKind, at: Vec3) -> f32 {
    match event {
        EventKind::BladeBites { .. } => 0.35,
        EventKind::CutThrough { seam } => 0.7 * (1.0 - vec3(world.seams()[*seam].middle()).distance(at) / 900.0).max(0.0),
        EventKind::ArmParts => 1.0,
        EventKind::PairStrains { pair } => {
            let away = extent(world, pair * 2).0.lerp(extent(world, pair * 2 + 1).0, 0.5).distance(at);
            0.45 * (1.0 - away / 700.0).max(0.0)
        }
        _ => 0.0,
    }
}

/// Somewhere along one of the neck's four sides, as seen from its middle, and the way out from there.
fn round_the_neck(dice: &mut Dice) -> (Vec3, Vec3) {
    let along = dice.spread(1.0);
    match (dice.unit() * 4.0) as u32 {
        0 => (Vec3::new(along * 255.0, 230.0, 0.0), Vec3::Y),
        1 => (Vec3::new(along * 255.0, -230.0, 0.0), Vec3::NEG_Y),
        2 => (Vec3::new(330.0, along * 185.0, 0.0), Vec3::X),
        _ => (Vec3::new(-330.0, along * 185.0, 0.0), Vec3::NEG_X),
    }
}

/// A line that is through goes up along its whole length, and when the last of them is, so does all of the neck.
fn react(sim: Res<Sim>, fx: Res<Fx>, mut happened: MessageReader<Happened>, mut blasts: ResMut<Blasts>) {
    let (now, Blasts { waiting, dice, .. }) = (fx.now, &mut *blasts);
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::CutThrough { seam } => {
                // All of the long line at once.
                let lines = if seam < LEGS { 0..LEGS } else { seam..seam + 1 };
                for seam in &sim.world.seams()[lines] {
                    let (from, to, out) = (vec3(seam.from), vec3(seam.to), vec3(seam.out));
                    let count = (from.distance(to) / if seam.length() > 700 { 180.0 } else { 70.0 }).clamp(1.0, 12.0) as usize;
                    for index in 0..count {
                        let at = from.lerp(to, (index as f32 + dice.unit()) / count as f32) + out * dice.range(0.0, 14.0);
                        waiting.push((at, dice.range(22.0, 46.0), now + dice.range(0.05, 0.7)));
                    }
                }
            }
            EventKind::ArmParts => {
                // All round the neck, and then out of the gap from the inside.
                for index in 0..46 {
                    let (at, out) = round_the_neck(dice);
                    let (at, size) = if index % 6 == 5 { (at * 0.45, 170.0) } else { (at + out * 12.0, 105.0) };
                    let when = now + 0.15 + index as f32 * 0.045 + dice.range(0.0, 0.12);
                    waiting.push((NECK + at + Vec3::Z * dice.spread(30.0), size * dice.range(0.55, 1.2), when));
                }
            }
            _ => {}
        }
    }
    let over = waiting.len().saturating_sub(MOST);
    waiting.drain(..over);
}

/// The next piece of the arm to go bursts along its edges, ever more often, until it does.
fn strain(time: Res<Time>, sim: Res<Sim>, fx: Res<Fx>, mut blasts: ResMut<Blasts>) {
    let world = &sim.world;
    let Some((rend, left)) = world.rend().and_then(|rend| Some((rend, rend.next_goes(&world.tuning)?))) else { return };
    if left > STRAINS || world.mission.as_ref().is_some_and(|mission| mission.outcome.is_some()) {
        return;
    }
    let near = 1.0 - left as f32 / STRAINS as f32;
    let Blasts { waiting, dice, .. } = &mut *blasts;
    let often = 1.5 + 7.0 * near * near;
    if dice.unit() > often * time.delta_secs() {
        return;
    }
    let section = rend.gone * 2 + usize::from(dice.unit() < 0.5);
    if section >= STAYS {
        return;
    }
    let (middle, half) = extent(world, section);
    // Along the joint to the next one, on top and outside, where it can be seen from there.
    let off = Vec3::new(dice.spread(1.0), if dice.unit() < 0.7 { 1.0 } else { dice.spread(1.0) }, dice.range(0.8, 1.0));
    waiting.push((middle + off * half, dice.range(9.0, 22.0) * (1.0 + near), fx.now));
}

/// As the arm rolls over, whatever floats about it doesn't: it goes past whoever is on it, the faster the further out.
fn tumble(
    time: Res<Time>,
    look: Res<Look>,
    rending: Res<Rending>,
    camera: Single<&Transform, With<ChaseCamera>>,
    mut blasts: ResMut<Blasts>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
) {
    let spin = rending.rolls();
    if spin.length() < 0.02 || look.shown != Style::Art {
        return;
    }
    let (now, dice) = (fx.now, &mut blasts.dice);
    let share = (spin.length() / 0.5).min(1.0) * time.delta_secs().min(0.05);
    let mut some = |rate: f32| (rate * share + dice.unit()) as usize;
    let (dust, scraps) = (some(170.0), some(20.0));
    for index in 0..dust + scraps {
        // In front of the camera, and clear of the metal.
        let at =
            camera.translation + camera.rotation * Vec3::new(dice.spread(190.0), dice.spread(110.0), -dice.range(40.0, 330.0));
        let from = (at - Vec3::Y * LEVEL as f32).with_z(0.0);
        if from.x.abs() < 230.0 && from.y.abs() < 175.0 {
            continue;
        }
        let velocity = spin.cross(from) + dice.ball() * 9.0;
        if index < dust {
            fx.puff(Puff {
                kind: Kind::Streak,
                born: now,
                life: dice.range(0.6, 1.6),
                at,
                velocity,
                drag: 0.0,
                size: Vec2::new(dice.range(0.1, 0.32), 0.1),
                color: Vec3::new(0.95, 0.85, 0.75),
                hide: 0.0,
                seed: dice.unit(),
                weight: 0.0,
            });
        } else {
            loose.throw(Thing::Chunk, at, velocity, dice.range(1.2, 6.0), dice.unit() < 0.2, now);
        }
    }
}

/// Fire, scraps and drops of metal come out of both ends of the neck for a while.
fn spit(
    time: Res<Time>,
    sim: Res<Sim>,
    look: Res<Look>,
    rending: Res<Rending>,
    mut blasts: ResMut<Blasts>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
) {
    let Some(t) = rending.parted.filter(|t| *t < SPITS && look.shown == Style::Art) else { return };
    if since_outside(&sim.world).is_some() {
        return;
    }
    let (now, left) = (fx.now, 1.0 - t / SPITS);
    let Blasts { waiting, dice, .. } = &mut *blasts;
    let station = rending.station();
    let mut some = |rate: f32| (rate * left * left * time.delta_secs().min(0.05) + dice.unit()) as usize;
    let (drops, scraps, bursts) = (some(90.0), some(9.0), some(2.6));
    for index in 0..drops + scraps + bursts {
        // Somewhere along one of its four sides, at the arm's end or at the station's.
        let (at, out) = round_the_neck(dice);
        let ours = dice.unit() < 0.5;
        let at = NECK + at + out * dice.spread(16.0);
        let way = (dice.ball() * 0.7 + if ours { Vec3::NEG_Z } else { Vec3::Z } + out * 0.3).normalize_or(out);
        let (at, way) = if ours { (at, way) } else { (station.transform_point(at), station.rotation * way) };
        if index < drops {
            fx.puff(Puff {
                kind: if index % 3 == 0 { Kind::Glow } else { Kind::Streak },
                born: now,
                life: dice.range(0.8, 3.0),
                at,
                velocity: way * dice.range(14.0, 90.0),
                drag: 0.1,
                size: Vec2::new(dice.range(0.5, 1.9), 0.2),
                color: Vec3::new(7.0, 2.7, 0.6),
                hide: 0.0,
                seed: dice.unit(),
                weight: 0.0,
            });
        } else if index < drops + scraps {
            loose.throw(Thing::Chunk, at, way * dice.range(8.0, 34.0), dice.range(1.5, 6.0), dice.unit() < 0.3, now);
        } else {
            waiting.push((at, dice.range(10.0, 34.0), now));
        }
    }
}

/// In the end what is left of the arm opens along its trench, seen from far off.
fn split(sim: Res<Sim>, fx: Res<Fx>, mut blasts: ResMut<Blasts>, mut went: Local<usize>, mut fell: Local<bool>) {
    let world = &sim.world;
    let (Some(since), Some(rend)) = (since_outside(world), world.rend()) else {
        *went = 0;
        // The one under the rival before that, along both of its ends and its middle.
        let falls = since_it_falls(world).is_some_and(|since| since > -0.25);
        if falls && !std::mem::replace(&mut *fell, falls) {
            let Blasts { waiting, dice, .. } = &mut *blasts;
            let (middle, half) = extent(world, last_stand(world) * 2);
            for index in 0..26 {
                let along = if index % 2 == 0 { (index / 2 % 2) as f32 * 2.0 - 1.0 } else { dice.spread(1.0) };
                let off = Vec3::new(dice.spread(210.0), half.y * dice.range(0.3, 1.05), along * half.z);
                let when = fx.now + index as f32 * 0.035 + dice.range(0.0, 0.1);
                waiting.push((middle.with_x(0.0) + off, dice.range(34.0, 88.0), when));
            }
        }
        *fell = falls;
        return;
    };
    let due = (rend.gone..=PAIRS).filter(|&pair| since > splits_at(pair as f32, rend.gone) - 0.12).count();
    let Blasts { waiting, dice, .. } = &mut *blasts;
    for pair in rend.gone + *went..rend.gone + due {
        // The last of them is the collar with what is left of the neck.
        let (middle, half) = extent(world, pair * 2);
        let last = pair == PAIRS;
        for index in 0..if last { 9 } else { 6 } {
            let off = Vec3::new(dice.spread(if last { 1.0 } else { 0.16 }), dice.range(0.2, 0.9), dice.spread(1.0));
            let size = if last { dice.range(140.0, 300.0) } else { dice.range(80.0, 190.0) };
            waiting.push((middle.with_x(0.0) + off * half, size, fx.now + index as f32 * 0.07 + dice.range(0.0, 0.08)));
        }
    }
    *went = due;
}

/// The camera is a few kilometres off at the end, and has all of it in view. The planet stays where it is there, so that
/// it is the arm that has rolled over.
fn look_back(
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    rending: Res<Rending>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    let Some(since) = since_outside(&sim.world) else { return };
    let since = since + fixed.overstep_fraction() / TICKS_PER_SECOND as f32;
    let (mut transform, mut projection) = camera.into_inner();
    let round = rending.rolled(0.0);
    let at = NECK + round * (Vec3::new(1_500.0, 760.0, 2_050.0) + Vec3::new(26.0, 9.0, 34.0) * since);
    let to = NECK + round * Vec3::new(0.0, -40.0, 560.0);
    let force = 0.006 * (since - SPLITS).clamp(0.0, 1.0) * (-(since - SPLITS).max(0.0) * 0.5).exp();
    let shake = Quat::from_euler(EulerRot::YXZ, (since * 61.0).sin() * force, (since * 73.0).sin() * force, 0.0);
    *transform = Transform::from_translation(at).looking_at(to, round * Vec3::Y);
    transform.rotation *= shake;
    if let Projection::Perspective(lens) = &mut *projection {
        lens.fov = 50_f32.to_radians();
    }
    sky.translation = at;
}

/// Everything that flies where a blade goes through metal at this speed.
fn grind(
    time: Res<Time>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    look: Res<Look>,
    mut blasts: ResMut<Blasts>,
    mut fx: ResMut<Fx>,
    mut combat: ResMut<Combat>,
) {
    let seconds = time.delta_secs().min(0.05);
    let Some(rend) = sim.world.rend() else { return };
    let now = fx.now;
    let Blasts { waiting, next, dice } = &mut *blasts;
    for (index, drag) in rend.drags.iter().enumerate() {
        // Nothing is cut on the way over an edge.
        let (Some(drag), Some(mech)) = (drag.filter(|drag| drag.hops.is_none()), shown.0.get(index)) else {
            next[index] = now + GOES_UP;
            continue;
        };
        let seam = &sim.world.seams()[drag.seam];
        let (far, way) = along(seam, mech.position);
        let (ahead, out) = (way * if drag.ahead { 1.0 } else { -1.0 }, vec3(seam.out));
        let side = ahead.cross(out);
        // The tip is a little behind the hand.
        let at = vec3(seam.from) + way * far - ahead * 9.0;
        let flicker = 0.85 + 0.3 * dice.unit();
        combat.flash(at + out * 9.0, Vec3::new(1.0, 0.6, 0.3), 1.1e8 * flicker, 0.05);
        if next[index] <= now {
            next[index] = now + GOES_UP * dice.range(0.7, 1.4);
            // Only where there is something cut already.
            let behind = if drag.ahead { far - TRAILS } else { far + TRAILS };
            if (0.0..vec3(seam.from).distance(vec3(seam.to))).contains(&behind) {
                let at = vec3(seam.from) + way * behind + out * 5.0 + side * dice.spread(9.0);
                waiting.push((at, dice.range(13.0, 27.0), now));
            }
        }
        if look.shown != Style::Art {
            continue;
        }
        fx.glow(at + out * 2.0, 9.0 * flicker, Vec3::new(7.0, 4.6, 2.6));
        fx.glow(at + out * 3.0, 34.0 * flicker, Vec3::new(0.9, 0.36, 0.1));
        let base = Puff {
            kind: Kind::Streak,
            born: now,
            life: 1.0,
            at,
            velocity: Vec3::ZERO,
            drag: 0.5,
            size: Vec2::ONE,
            color: Vec3::ONE,
            hide: 0.0,
            seed: 0.0,
            weight: 0.0,
        };
        let mut some = |rate: f32| (rate * seconds + dice.unit()) as usize;
        // On the side and the belly the view has less room beside the fire.
        let fires = if seam.out.y > 0 { 34.0 } else { 15.0 };
        let (sparks, gobs, fires) = (some(420.0), some(46.0), some(fires));
        // Sparks stand up out of the cut like the wake of a ship.
        for _ in 0..sparks {
            let to = if dice.unit() < 0.5 { -1.0 } else { 1.0 };
            let velocity =
                out * dice.range(40.0, 190.0) + side * to * dice.range(4.0, 74.0) + mech.velocity * dice.range(0.1, 0.62);
            fx.puff(Puff {
                at: at + ahead * dice.spread(4.0),
                velocity,
                life: dice.range(0.25, 1.1),
                size: Vec2::new(dice.range(0.14, 0.34), 0.06),
                color: Vec3::new(9.0, 4.6, 1.5),
                seed: dice.unit(),
                ..base
            });
        }
        // Drops of metal that go on glowing, and hang in the way of whoever comes back.
        for _ in 0..gobs {
            fx.puff(Puff {
                kind: Kind::Glow,
                at: at - ahead * dice.range(0.0, 14.0),
                velocity: out * dice.range(10.0, 60.0) + side * dice.spread(24.0) + mech.velocity * dice.range(0.0, 0.2),
                drag: 0.12,
                life: dice.range(1.2, 3.4),
                size: Vec2::new(dice.range(0.7, 2.1), 0.3),
                color: Vec3::new(6.5, 2.1, 0.45),
                seed: dice.unit(),
                ..base
            });
        }
        for _ in 0..fires {
            fx.puff(Puff {
                kind: Kind::Fire,
                at: at - ahead * dice.range(4.0, 26.0),
                velocity: out * dice.range(30.0, 95.0) + side * dice.spread(26.0) + mech.velocity * 0.18,
                drag: 1.6,
                life: dice.range(0.3, 0.75),
                size: Vec2::new(dice.range(2.0, 4.0), dice.range(9.0, 17.0)),
                color: Vec3::splat(1.2),
                hide: 0.7,
                seed: dice.unit(),
                ..base
            });
        }
    }
}

/// Whatever is due goes up.
fn burst(look: Res<Look>, mut blasts: ResMut<Blasts>, mut fx: ResMut<Fx>, mut combat: ResMut<Combat>) {
    let now = fx.now;
    let Blasts { waiting, dice, .. } = &mut *blasts;
    waiting.retain(|&(at, size, when)| {
        if when > now {
            // One from a fight before this one.
            return when < now + 10.0;
        }
        if look.shown == Style::Art {
            fx.explosion(at, size, dice);
        } else {
            combat.explode(at, size / 9.0, Vec3::new(1.0, 0.5, 0.2));
        }
        combat.flash(at, Vec3::new(1.0, 0.6, 0.3), 0.8e6 * size * size, 0.3);
        false
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Fight;
    use mech_sim::{MissionKind, Place};

    fn world() -> World {
        World::for_mission(MissionKind::Breakaway, default(), default(), default())
    }

    #[test]
    fn it_says_what_is_left_and_where() {
        let mut world = world();
        assert_eq!(says(&world), Some(("0% cut".into(), false)));
        let me = vec3(world.seams()[0].from);
        let first = marks(&world, me);
        assert!(first.len() == 1 && first[0].distance(me) < 40.0, "{first:?}");
        let mut pilot = mech_sim::Pilot::new(3);
        while world.rend().unwrap().cut[0].count_ones() < 32 {
            let input = pilot.think(&world);
            world.step(&[input, default()]);
            assert!(world.tick < 60 * 60, "it never cuts");
        }
        let share = world.rend().unwrap().wound().to_num::<f32>() * 100.0 / world.tuning.rend_spine.to_num::<f32>();
        assert_eq!(says(&world), Some((format!("{:.0}% cut", share * 100.0), false)));
        // Its mark is at the first bend, and once that is close somewhere along what comes after it.
        let bend = vec3(world.seams()[0].to);
        assert!(marks(&world, me)[0].distance(bend) < 20.0);
        while vec3(world.mechs[0].position).distance(bend) > 200.0 {
            let input = pilot.think(&world);
            world.step(&[input, default()]);
        }
        let next = marks(&world, me)[0];
        assert!(next.distance(bend) > 200.0 && next.x > 200.0, "{next}");
    }

    /// Which scripted run to have pictures of: when each goal is reached, and how it ends.
    #[test]
    #[ignore = "a tool: cargo test -p mech-app scripted_runs_along_the_station -- --ignored --nocapture"]
    fn scripted_runs_along_the_station() {
        std::thread::scope(|all| {
            for thread in 0..4 {
                all.spawn(move || (0..10).for_each(|run| println!("{}", follow(run * 4 + thread))));
            }
        });
    }

    fn follow(seed: u32) -> String {
        let fight = Fight::Mission(MissionKind::Breakaway);
        let tuning = crate::nerve::tuning(false);
        let mut sim = Sim::new(Place::Halyard, fight, tuning, &[default(); 2]).against(None, 0);
        let (mut pilot, mut goals) = (mech_sim::Pilot::new(seed), Vec::new());
        while sim.world.mission.as_ref().is_some_and(|mission| mission.outcome.is_none()) {
            let mut inputs = vec![pilot.think(&sim.world)];
            sim.stage.direct(&sim.world, None, true);
            sim.world.spared = sim.stage.now().is_some();
            if sim.watching().is_some() || sim.stage.has_hands_off() {
                let still = |mech: &mech_sim::Mech| mech_sim::Input { yaw: mech.aim_yaw, pitch: mech.aim_pitch, ..default() };
                inputs = sim.world.mechs.iter().map(still).collect();
            } else {
                inputs.extend(sim.bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&sim.world, index + 1)));
            }
            sim.world.step(&inputs);
            if sim.world.events.iter().any(|event| matches!(event.kind, EventKind::GoalReached { .. })) {
                goals.push((sim.world.tick, sim.world.mechs[0].armor.to_num::<i32>()));
            }
        }
        format!("{seed}: {:?} at {}, goals at {goals:?}", sim.world.mission.as_ref().unwrap().outcome, sim.world.tick)
    }
}
