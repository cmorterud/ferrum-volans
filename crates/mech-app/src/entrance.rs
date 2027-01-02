//! A look at a named rival as they come and as they go, from close by. A duel begins with one, and there is one in a mission
//! at the moment that they turn up. Nobody but them moves meanwhile, and nobody is hurt.
//!
//! How each of them comes and goes is in the simulation (`acts.rs`), and so is how long that takes. Here is where the camera
//! stands for it, which is somewhere else for each. What they throw up is in `flourish.rs`.
//!
//! In a mission it is a [`Shot`] like any other. A mission that shows by itself how its rival arrives calls that shot of its own
//! [`RIVAL`], and then this one isn't shown.

use crate::art::{art_of, floor_under};
use crate::camera::{ChaseCamera, clear_view};
use crate::cinema::{Frame, Plays, Shot, smooth};
use crate::menu;
use crate::scene::Sky;
use crate::sim::{self, Fight, Happened, PLAYER, Shown, Sim, vec3};
use crate::{Draw, Options};
use bevy::prelude::*;
use mech_sim::{Ace, Fp, Outcome, Rival, TICKS_PER_SECOND, Vec3Fp, fp_int};

/// Ticks that somebody who has come is still looked at. None of them does anything for that long.
pub const fn stays(ace: Ace) -> i32 {
    match ace {
        // The lens goes all the way up a rifle, or waits for a shield to open.
        Ace::Verdict | Ace::Vigil => 104,
        _ => 58,
    }
}
/// What the look at whoever turns up is called, for the first of their mechs in a fight and for those after it. Each is
/// seen once.
pub const RIVAL: &str = "rival";
const COMES: [&str; 3] = [RIVAL, "rival again", "rival once more"];
/// And what the look at whoever gets up again is.
const RISES: &str = "rival gets up";
const GOES: [&str; 3] = ["rival leaves", "rival leaves again", "rival leaves once more"];

/// How far from where they land the camera stands when there is nothing special about it, how high, and how much it takes in.
const BACK: f32 = 33.0;
const HIGH: f32 = 3.2;
const FOV: f32 = 46.0;
/// How far round it stands from the way they look, in degrees. The first with nothing in between it is.
const ROUND: [f32; 7] = [28.0, -28.0, 48.0, -48.0, 8.0, 75.0, -75.0];
/// How far round it stands from where it should, if that isn't clear. Less than nothing is the other side.
const ELSEWHERE: [(f32, f32); 9] =
    [(0.0, 1.0), (0.0, -1.0), (22.0, 1.0), (-22.0, -1.0), (45.0, 1.0), (-45.0, -1.0), (75.0, 1.0), (-75.0, -1.0), (120.0, 1.0)];
/// The middle of a mech over its feet.
const CHEST: f32 = 9.5;
/// So far over the ground a mech is up in the air, and not only on the way down.
const HIGH_UP: f32 = 24.0;
/// How much nearer it goes until the cut.
const CREEPS: f32 = 6.0;
/// How long the ground shakes under it, in seconds.
const SHAKES: f32 = 0.5;

pub fn plugin(app: &mut App) {
    app.add_systems(FixedUpdate, hurry.after(sim::step))
        .add_systems(Update, look.in_set(Draw::Camera).run_if(not(menu::on_stage).and_then(watching)));
}

/// In a scripted run with `--acts` nobody has to wait for half of a rival's armor to be gone, or for all of it.
fn hurry(mut sim: ResMut<Sim>, options: Res<Options>, mut since: Local<u32>, mut happened: MessageWriter<Happened>) {
    const CHANGES: u32 = 20;
    const ENDS: u32 = 130;
    const AGAIN: u32 = 260;
    /// Ticks after which somebody stands before a lamp of Hush's, and right under it.
    const SEES: u32 = 40;
    const WALKS_UP: u32 = 170;
    if !options.acts || options.autotest.is_none() {
        return;
    }
    let fights = |rival: &&Rival| rival.arrives == 0 && sim.world.mechs[rival.mech].alive();
    let Some(mech) = sim.foe().filter(fights).map(|rival| rival.mech) else {
        *since = sim.world.tick;
        return;
    };
    let world = &mut sim.world;
    if let Some((lamp, _)) = world.lamp() {
        let far = match world.tick.saturating_sub(*since) {
            SEES => 84,
            WALKS_UP => 26,
            _ => return,
        };
        world.mechs[PLAYER].position = Vec3Fp::ZERO.with_flat(lamp.flat()) + Vec3Fp::ints(0, 0, far);
        return;
    }
    let duels = world.mission.is_none();
    let half = world.tuning_of(mech).armor_max / 2 - Fp::ONE;
    match world.tick.saturating_sub(*since) {
        // Near enough for the player to see it.
        1 if duels => {
            let (at, _) = world.start_of(mech);
            let way = (world.start_of(PLAYER).0 - at).flat().normalized();
            world.mechs[PLAYER].position = at + Vec3Fp::ZERO.with_flat(way.scaled(fp_int(90)));
        }
        CHANGES.. if world.mechs[mech].armor > half => world.mechs[mech].armor = half,
        // Whoever is hunted gets up again after the first time.
        since if since >= ENDS && (since - ENDS).is_multiple_of(AGAIN) => {
            let before = world.events.len();
            world.beat_rival(mech);
            happened.write_batch(world.events[before..].iter().copied().map(Happened));
        }
        _ => {}
    }
}

/// A run condition.
pub fn watching(sim: Res<Sim>) -> bool {
    sim.watching().is_some()
}

/// Whether the camera shows a rival in the middle of a fight.
pub fn is_on(sim: &Sim) -> bool {
    sim.stage.has_the_screen()
        && sim.stage.now().is_some_and(|name| name == RISES || COMES.contains(&name) || GOES.contains(&name))
}

/// Where it all is that such a look is about.
#[derive(Clone, Copy)]
struct Stand {
    /// Where they come down, or were beaten, the way from there to whoever is to see it, and where those are.
    at: Vec3,
    ahead: Vec3,
    player: Vec3,
    /// The way the player's mech faces.
    faces: Vec3,
    /// The ground under them, which may be a long way down.
    ground: f32,
    /// How far round from the usual place the camera stands, and on which side.
    round: f32,
    side: f32,
}

impl Stand {
    fn new(sim: &Sim, at: Vec3, ahead: Vec3) -> Self {
        let player = sim.player();
        let faces = Quat::from_rotation_y(f32::from(player.body_yaw) / 65_536.0 * std::f32::consts::TAU) * Vec3::NEG_Z;
        // Whoever is high up is looked at from up there as well.
        let ground = if sim.in_space() { at.y } else { floor_under(sim, at) };
        let ground = if at.y - ground > HIGH_UP { at.y - 7.0 } else { ground };
        Self { at, ahead, player: vec3(player.position), faces, ground, round: 0.0, side: 1.0 }
    }

    /// A place so far ahead of them, to the right of that and over the ground.
    fn place(&self, ahead: f32, right: f32, up: f32) -> Vec3 {
        let turn = Quat::from_rotation_y(self.round.to_radians());
        let (along, across) = (turn * self.ahead, turn * self.ahead.cross(Vec3::Y) * self.side);
        (self.at + along * ahead + across * right).with_y(self.ground + up)
    }

    /// The same turned to where the camera sees them all along, by what `view` makes of these moments. Nothing if it is nowhere.
    fn clear(self, sim: &Sim, moments: &[f32], view: impl Fn(&Self, f32) -> Frame) -> Option<Self> {
        ELSEWHERE.into_iter().map(|(round, side)| Self { round, side, ..self }).find(|stand| {
            moments.iter().all(|moment| {
                let Frame { eye, .. } = view(stand, *moment);
                clear_view(sim, self.at + Vec3::Y * CHEST, self.at, eye)
            })
        })
    }

    /// The same, but not with the player's mech in the way either, and not straight into the sun if that can be helped.
    fn best(self, sim: &Sim, moments: &[f32], view: impl Fn(&Self, f32) -> Frame) -> Option<Self> {
        /// Room about the middle of the player's mech, and how near to the sun it looks, as a cosine.
        const ROOM: f32 = 13.0;
        const GLARE: f32 = 0.8;
        let (player, sun) = (self.player + Vec3::Y * CHEST, art_of(sim.place()).sun());
        let stands = || ELSEWHERE.into_iter().map(|(round, side)| Self { round, side, ..self });
        let free = |stand: &Self, glare: f32| {
            moments.iter().all(|moment| {
                let Frame { eye, at, .. } = view(stand, *moment);
                let way = at - eye;
                let along = ((player - eye).dot(way) / way.length_squared().max(1.0)).clamp(0.0, 1.0);
                (eye + way * along).distance(player) > ROOM
                    && way.normalize_or_zero().dot(sun) < glare
                    && clear_view(sim, self.at + Vec3::Y * CHEST, self.at, eye)
            })
        };
        [GLARE, 2.0].into_iter().find_map(|glare| stands().find(|stand| free(stand, glare)))
    }
}

/// How much of the picture's height something this tall has to fill, as an angle in degrees from so far off.
fn filling(tall: f32, far: f32) -> f32 {
    (2.0 * (tall / 2.0 / far.max(1.0)).atan()).to_degrees().max(1.6)
}

/// How hard the ground shakes so long after something heavy came down on it.
fn quake(since: f32, lasts: f32) -> f32 {
    if since < 0.0 { 0.0 } else { (1.0 - since / lasts).max(0.0) }
}

/// The look at somebody who comes. `t` is in seconds, and 0 is when they are there. `now` is where they are by then.
fn comes(ace: Ace, stand: &Stand, now: Vec3, t: f32) -> Frame {
    let chest = |at: Vec3| at + Vec3::Y * CHEST;
    let frame = |eye: Vec3, at: Vec3, lens: f32| Frame { eye, at, lens, shakes: 0.0 };
    match ace {
        // Right in front of where it will stop, with nothing to say that it will.
        Ace::Marrow => {
            let back = 5.0 * smooth((t + 0.25) / 0.8);
            let shakes = if t < 0.0 { 0.85 * (1.0 + t / 0.9).clamp(0.0, 1.0).powi(2) } else { quake(t, 0.6) * 0.85 };
            Frame { shakes, ..frame(stand.place(26.0 + back, 8.0, 2.4), chest(now) - Vec3::Y * 1.5, 54.0) }
        }
        // From where the player is, and then as near as the lens gets.
        Ace::Odile => {
            let side = stand.ahead.cross(Vec3::Y);
            let eye = stand.player - stand.ahead * 4.0 + side * 9.0 * stand.side + Vec3::Y * 17.0;
            let near = filling(25.0, eye.distance(stand.at));
            let lens = 40.0 * (near / 40.0).powf(smooth((t + 1.05) / 0.7));
            frame(eye, chest(stand.at).lerp(chest(now), smooth((t + 0.9) / 0.4)), lens)
        }
        // Over the shoulder of somebody who has been watching for a while.
        Ace::Hush => {
            let eye = stand.at - stand.ahead * (17.0 - 2.4 * smooth((t + 1.0) / 1.8)) + Vec3::Y * 15.5;
            let side = stand.ahead.cross(Vec3::Y) * 7.6 * stand.side;
            // And then whoever that is.
            let near = filling(120.0, eye.distance(stand.player)).min(36.0);
            frame(eye + side, stand.player + Vec3::Y * CHEST, 36.0 * (near / 36.0).powf(smooth((t + 0.1) / 0.6)))
        }
        // First the player, and then somebody else in the very same picture.
        Ace::Anneke => {
            let (feet, ahead) = if t < -0.5 { (stand.player, stand.faces) } else { (stand.at.with_y(stand.ground), stand.ahead) };
            let turn = Quat::from_rotation_y((28.0 * stand.side + stand.round).to_radians());
            let at = chest(feet) + Vec3::Y * 2.5;
            Frame { shakes: quake(t + 0.28, SHAKES) * 0.7, ..frame(feet + turn * ahead * 31.0 + Vec3::Y * HIGH, at, FOV) }
        }
        // There is nobody, until the camera looks up.
        Ace::Merrin => {
            let eye = stand.place(21.0, 6.0, 2.4);
            let level = stand.place(-60.0, 0.0, 15.0);
            frame(eye, level.lerp(chest(now), smooth((t + 1.45) / 0.6)), 62.0 - 18.0 * smooth((t + 1.2) / 1.4))
        }
        // A long way off through a long lens, on foot.
        Ace::Patience => frame(stand.place(62.0, 9.0, 2.2), chest(now) + Vec3::Y * 0.6, 23.0 - 1.5 * smooth((t + 2.0) / 2.6)),
        // From below, and round them while they come down.
        Ace::Volans => {
            let turned = Stand { round: stand.round + (30.0 - 22.0 * smooth((t + 2.4) / 3.2)) * stand.side, ..*stand };
            frame(turned.place(35.0, 0.0, 2.2), chest(now) + Vec3::Y, 45.0)
        }
        // Nothing but the ground, and then it is there.
        Ace::Penitent => {
            let near = smooth((t - 0.3) / 0.9);
            let at = (stand.at.with_y(stand.ground) + Vec3::Y * 15.0).lerp(chest(now), smooth((t + 0.12) / 0.22));
            Frame { shakes: quake(t, 1.0), ..frame(stand.place(66.0 - 30.0 * near, 9.0, 2.8), at, 46.0) }
        }
        // From the hem of the gown all the way up, and there is a lot of it. By then the collar is open.
        Ace::Verdict => {
            let up = smooth((t + 0.5) / 2.0);
            let eye = stand.place(24.0 + 9.0 * up, 9.0 - 3.0 * up, 2.2 + 5.5 * up);
            frame(eye, now + Vec3::Y * (2.5 + 13.5 * up), 40.0 + 4.0 * up)
        }
        // Nothing but a shut gate from close by. When it opens there is somebody behind it.
        Ace::Vigil => {
            let back = smooth((t - 0.3) / 0.9);
            let eye = stand.place(17.0 + 17.0 * back, 5.0 * back, 8.0 - 5.2 * back);
            frame(eye, now + Vec3::Y * (8.6 + 0.6 * back), 40.0 + 5.0 * back)
        }
        // Down its own lane and right up to the camera, and up go the lance and both standards.
        Ace::Marshal => {
            let up = smooth((t - 0.2) / 1.1);
            let eye = stand.place(24.0 + 14.0 * up, 10.0 - 2.0 * up, 2.4);
            let near = (1.0 - eye.distance(now) / 60.0).max(0.0) * (1.0 - up);
            Frame { shakes: 0.5 * near, ..frame(eye, chest(now) + Vec3::Y * 5.5 * up, 52.0) }
        }
        // It comes down with everything alight, and once it stands there the tiles close over that one by one.
        Ace::Cinder => {
            let near = smooth((t - 0.1) / 1.2);
            let eye = stand.place(48.0 - 20.0 * near, 17.0 - 6.0 * near, 3.0 + 4.0 * near);
            Frame { shakes: 0.5 * quake(t, 0.8), ..frame(eye, chest(now) + Vec3::Y * 1.2 * near, 50.0 - 8.0 * near) }
        }
    }
}

/// The look at somebody who goes, so many seconds after they were beaten, and how long it is.
fn goes(ace: Ace, stand: &Stand, now: Vec3, t: f32) -> Frame {
    let chest = |at: Vec3| at + Vec3::Y * CHEST;
    let frame = |eye: Vec3, at: Vec3, lens: f32| Frame { eye, at, lens, shakes: 0.0 };
    match ace {
        // It braces, and then it comes right over the player and the camera.
        Ace::Marrow if t < 1.05 => frame(stand.place(27.0, 10.0, 3.0), chest(now), 50.0),
        // If they are too far off for that, it is gone before it gets there.
        Ace::Marrow if stand.at.distance(stand.player) > 260.0 => frame(stand.place(27.0, 10.0, 3.0), chest(now), 50.0),
        Ace::Marrow => {
            let side = stand.ahead.cross(Vec3::Y) * stand.side;
            let eye = stand.player + stand.ahead * 7.0 + side * 13.0 + Vec3::Y * 4.0;
            let near = (1.0 - eye.distance(now) / 90.0).max(0.0);
            Frame { shakes: near, ..frame(eye, chest(now), 60.0) }
        }
        // It looks at the player all the way, and the lens stays on it for as long as it can.
        Ace::Odile => {
            let side = stand.ahead.cross(Vec3::Y);
            let eye = stand.player - side * 9.0 * stand.side - stand.ahead * -4.0 + Vec3::Y * 17.0;
            frame(eye, chest(now), filling(30.0, eye.distance(now)).max(filling(30.0, eye.distance(stand.at) + 190.0)).min(FOV))
        }
        Ace::Hush => frame(stand.place(36.0 - 7.0 * smooth(t / 2.6), 12.0, 3.4), chest(stand.at) - Vec3::Y, 46.0),
        Ace::Anneke => {
            let at = chest(stand.at).lerp(chest(now), 0.35 + 0.65 * smooth((t - 1.6) / 0.5));
            frame(stand.place(48.0, 6.0, 3.4), at, 48.0)
        }
        Ace::Merrin => frame(stand.place(25.0, 7.0, 2.4), chest(now), 58.0),
        Ace::Patience => frame(stand.place(50.0, 8.0, 2.4), chest(now), 28.0),
        Ace::Volans => {
            let turned = Stand { round: stand.round + (24.0 - 30.0 * smooth(t / 3.8)) * stand.side, ..*stand };
            frame(turned.place(37.0, 0.0, 2.4), chest(now) + Vec3::Y, 46.0)
        }
        Ace::Penitent => {
            let shakes = quake(t - 2.0, 0.8) * 0.8;
            Frame { shakes, ..frame(stand.place(36.0, 10.0, 2.4), chest(now), 48.0) }
        }
        // All there is to see in the end is its back.
        Ace::Verdict => frame(stand.place(34.0, 7.0, 3.0), chest(now) + Vec3::Y * 1.5, 44.0 - 12.0 * smooth((t - 1.8) / 2.0)),
        // It comes right by.
        Ace::Vigil => {
            let eye = stand.place(44.0, 13.0, 3.0);
            let near = (1.0 - eye.distance(now) / 40.0).max(0.0);
            Frame { shakes: 0.6 * near, ..frame(eye, chest(now), 46.0 + 12.0 * near) }
        }
        // A salute, and the lens goes up with it.
        Ace::Marshal => frame(stand.place(37.0, 8.0, 2.4), chest(now) + Vec3::Y * 4.0, 50.0),
        // Dark, until it lights up once more with its back turned.
        Ace::Cinder => frame(stand.place(33.0, 9.0, 3.2), chest(now), 46.0 - 8.0 * smooth((t - 2.3) / 1.4)),
    }
}

/// Seconds that the look at somebody who goes takes.
fn lasts(ace: Ace) -> f32 {
    match ace {
        Ace::Marrow => 2.6,
        Ace::Odile => 3.1,
        Ace::Hush => 2.3,
        Ace::Anneke => 2.9,
        Ace::Merrin => 2.1,
        Ace::Patience => 4.3,
        Ace::Volans => 3.3,
        Ace::Penitent => 3.6,
        Ace::Verdict => 3.9,
        Ace::Vigil => 4.1,
        Ace::Cinder => 3.7,
        Ace::Marshal => 3.1,
    }
}

/// Seconds before they are there that the look at them begins with, in the middle of a fight.
fn ahead_of(ace: Ace) -> f32 {
    match ace {
        Ace::Marrow => 1.3,
        Ace::Odile => 1.5,
        Ace::Hush => 0.95,
        Ace::Anneke => 1.7,
        Ace::Merrin => 1.7,
        Ace::Patience | Ace::Volans => 2.4,
        Ace::Penitent => 0.7,
        Ace::Verdict | Ace::Vigil => 0.6,
        Ace::Cinder => 1.2,
        Ace::Marshal => 1.1,
    }
}

/// Where the camera is in the usual look at somebody who lands at `start`, so far round.
fn stands(start: Vec3, ahead: Vec3, round: f32, part: f32) -> Vec3 {
    let way = Quat::from_rotation_y(round.to_radians()) * ahead;
    start + way * (BACK - CREEPS * part) + Vec3::Y * HIGH
}

fn clear_round(sim: &Sim, start: Vec3, ahead: Vec3, part: f32) -> Option<f32> {
    let clear = |round: &f32| clear_view(sim, start + Vec3::Y * CHEST, start, stands(start, ahead, *round, part));
    ROUND.into_iter().find(clear)
}

/// How somebody who comes is looked at from where they are to be, or in the usual way if there is no room for theirs.
fn entrance(sim: &Sim, ace: Ace, start: Vec3, ahead: Vec3) -> impl Fn(Vec3, f32) -> Frame + Send + Sync + use<> {
    let stand = Stand::new(sim, start, ahead);
    // Where they will be then: nobody is seen on the way.
    let hangs = if ace == Ace::Merrin { Vec3::Y * 34.0 } else { Vec3::ZERO };
    let moments: &[f32] = if ace == Ace::Anneke { &[0.0] } else { &[-1.0, 0.0, 0.6] };
    let own = stand.clear(sim, moments, |stand, t| comes(ace, stand, start + hangs, t));
    // Without any ground there is nothing to skid, walk or fall on.
    let own = own.filter(|_| !sim.in_space());
    // Both of those look across the whole arena.
    let own = own.filter(|stand| {
        let to = stand.player + Vec3::Y * CHEST;
        !matches!(ace, Ace::Odile | Ace::Hush) || clear_view(sim, to, stand.player, comes(ace, stand, start, 0.0).eye)
    });
    let round = clear_round(sim, start, ahead, 0.0).unwrap_or(ROUND[0]);
    move |now: Vec3, t: f32| match &own {
        Some(stand) => comes(ace, stand, now, t),
        None => {
            let eye = stands(start, ahead, round, smooth((t + 1.5) / 2.2));
            Frame { eye, at: now + Vec3::Y * CHEST, lens: FOV, shakes: quake(t + 0.28, SHAKES) * 0.7 }
        }
    }
}

/// Where a rival's mech is to stand once they are there, and the way they face then.
fn start(sim: &Sim, mech: usize) -> (Vec3, Vec3) {
    let (at, yaw) = sim.world.start_of(mech);
    (vec3(at), Quat::from_rotation_y(f32::from(yaw) / 65_536.0 * std::f32::consts::TAU) * Vec3::NEG_Z)
}

/// The look at a rival who is about to be there, or has just been beaten, in the middle of a fight.
pub fn cue(sim: &Sim) -> Option<Shot> {
    // In a battle there is too much else to see to.
    if !matches!(sim.fight(), Fight::Duel | Fight::Hunt(_) | Fight::Mission(_) | Fight::Run(_)) || sim.watching().is_some() {
        return None;
    }
    // Whoever was all that was left to beat is still seen off.
    let outcome = sim.world.mission.as_ref().and_then(|mission| mission.outcome);
    if outcome == Some(Outcome::Lost) || !sim.player().alive() {
        return None;
    }
    let rival = sim.foe()?;
    let (ace, mech) = (rival.ace, rival.mech);
    let ticks = |seconds: f32| (seconds * TICKS_PER_SECOND as f32) as i32;
    let seconds = |ticks: i32| ticks as f32 / TICKS_PER_SECOND as f32;
    let nth = |beaten: u32| (beaten.saturating_sub(sim.beaten_before()) as usize).min(COMES.len() - 1);
    if let Some(left) = sim.world.comes_in(mech) {
        // The first one of a duel was looked at before it began.
        let first = matches!(sim.fight(), Fight::Duel | Fight::Hunt(_) | Fight::Run(_)) && nth(rival.beaten) == 0;
        if first || left > ticks(ahead_of(ace)) || left < 0 {
            return None;
        }
        let (at, ahead) = start(sim, mech);
        let own = entrance(sim, ace, at, ahead);
        let before = seconds(left);
        return Some(Shot {
            name: COMES[nth(rival.beaten)],
            lasts: seconds(left + stays(ace)),
            blends: [0.0; 2],
            plays: Plays::HandsOff,
            view: Box::new(move |scenery, since| own(scenery.shown.0[mech].position, since - before)),
        });
    }
    if let Some(since) = sim.world.rises(mech) {
        return gets_up(sim, mech, since);
    }
    let since = sim.world.leaves_since(mech)? as i32;
    // The blast that beat them is seen from where the player is.
    if !(7..40).contains(&since) {
        return None;
    }
    let at = vec3(sim.world.mechs[mech].position);
    let ahead = (vec3(sim.player().position) - at).with_y(0.0).normalize_or(Vec3::Z);
    let stand = Stand::new(sim, at, ahead);
    // Two of them are seen from right beside the player.
    let clear = match ace {
        Ace::Marrow | Ace::Odile => stand.clear(sim, &[0.5, 2.0], |stand, t| goes(ace, stand, at, t)),
        _ => stand.best(sim, &[0.5, 2.0], |stand, t| goes(ace, stand, at, t)),
    };
    let stand = clear.unwrap_or(stand);
    let before = seconds(since);
    Some(Shot {
        name: GOES[nth(rival.beaten - 1)],
        lasts: lasts(ace) - before,
        blends: [0.0; 2],
        plays: Plays::HandsOff,
        view: Box::new(move |scenery, since| goes(ace, &stand, scenery.shown.0[mech].position, since + before)),
    })
}

/// The look at somebody whom losing all of their armor didn't stop, from low down in front of them.
fn gets_up(sim: &Sim, mech: usize, since: u32) -> Option<Shot> {
    if !(4..30).contains(&since) {
        return None;
    }
    let at = vec3(sim.world.mechs[mech].position);
    let ahead = (vec3(sim.player().position) - at).with_y(0.0).normalize_or(Vec3::Z);
    let view = |stand: &Stand, now: Vec3, t: f32| {
        let near = smooth(t / 1.8);
        let shakes = quake(t - 0.9, 0.9) * 0.6;
        let eye = stand.place(39.0 - 9.0 * near, 7.0, 2.4);
        Frame { eye, at: now + Vec3::Y * (8.0 + 3.5 * near), lens: 46.0, shakes }
    };
    let stand = Stand::new(sim, at, ahead);
    let stand = stand.best(sim, &[0.0, 1.8], |stand, t| view(stand, at, t)).unwrap_or(stand);
    Some(Shot {
        name: RISES,
        lasts: (mech_sim::RISES as u32 - since) as f32 / TICKS_PER_SECOND as f32,
        blends: [0.0, 0.3],
        plays: Plays::HandsOff,
        view: Box::new(move |scenery, since| view(&stand, scenery.shown.0[mech].position, since)),
    })
}

/// How a hunt for somebody who hides begins: with the lamp, and whoever is to walk up to it far behind.
fn at_the_lamp(sim: &Sim, lamp: Vec3, t: f32) -> Frame {
    let to = vec3(sim.player().position) + Vec3::Y * CHEST;
    let way = (to - lamp).with_y(0.0).normalize_or(Vec3::Z);
    let side = way.cross(Vec3::Y);
    let near = smooth((t + 3.0) / 4.0);
    let eye = lamp - way * (44.0 - 8.0 * near) + side * (13.0 - 3.0 * near) - Vec3::Y * 9.0;
    Frame { eye, at: lamp.lerp(to, 0.12), lens: 38.0, shakes: 0.0 }
}

fn look(
    sim: Res<Sim>,
    shown: Res<Shown>,
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    mut landed: Local<Option<f32>>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    let Some((mech, part)) = sim.watching() else { return };
    let feet = shown.0[mech].position;
    let now = time.elapsed_secs();
    let Frame { eye, at, lens, shakes } = match (sim.foe(), sim.world.comes_in(mech)) {
        (Some(rival), Some(left)) => {
            let (at, ahead) = start(&sim, mech);
            let t = (fixed.overstep_fraction() - left as f32) / TICKS_PER_SECOND as f32;
            if let Some((lamp, _)) = sim.world.lamp() {
                at_the_lamp(&sim, vec3(lamp), t)
            } else {
                entrance(&sim, rival.ace, at, ahead)(feet, t)
            }
        }
        _ => {
            let (start, _) = sim.world.arena.spawns[mech];
            let ahead = Quat::from_rotation_y(shown.0[mech].body_yaw) * Vec3::NEG_Z;
            let round = clear_round(&sim, vec3(start), ahead, part).unwrap_or(ROUND[0]);
            // The ground shakes as they touch it.
            let down = sim.world.mechs[mech].grounded;
            let since = if down { now - *landed.get_or_insert(now) } else { SHAKES };
            if !down {
                *landed = None;
            }
            let shakes = if part > 0.0 { 0.7 * quake(since, SHAKES) } else { 0.0 };
            Frame { eye: stands(vec3(start), ahead, round, part), at: feet + Vec3::Y * CHEST, lens: FOV, shakes }
        }
    };
    let force = 0.04 * shakes * shakes;
    let shake = Quat::from_euler(EulerRot::YXZ, (now * 61.0).sin() * force, (now * 73.0).sin() * force, 0.0);
    let (mut transform, mut projection) = camera.into_inner();
    *transform = Transform::from_translation(eye).looking_at(at, Vec3::Y);
    transform.rotation *= shake;
    if let Projection::Perspective(perspective) = &mut *projection {
        perspective.fov = lens.to_radians();
    }
    sky.translation = eye;
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::Place;

    #[test]
    fn there_is_a_clear_look_at_whoever_arrives_everywhere() {
        for place in Place::ALL {
            let sim = Sim::new(place, Fight::Duel, default(), &[default(); 2]).against(Some(Ace::Marrow), 0);
            let (start, ahead) = start(&sim, 1);
            let round = clear_round(&sim, start, ahead, 0.0);
            assert!(round.is_some(), "{}", place.name());
            assert_eq!(round, clear_round(&sim, start, ahead, 1.0), "it would jump at {}", place.name());
        }
    }
}
