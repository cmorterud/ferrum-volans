//! How a mech stands and moves with its firebrand: its hands empty, the gills out, and the arm that swings the blade. What
//! hangs from what is in art/blender/blade.py, and where its guns go in burnt.rs.

use bevy::prelude::*;
use std::f32::consts::PI;

/// The pieces that only show while the armor is open, by what their names begin with.
pub(crate) const HIDDEN: [&str; 2] = ["emitter", "gill"];
/// The gills that hang from the shins of two legs.
pub(crate) const CALF: &str = "gill2";
/// Where the prongs of the torch end, from the middle of the fist.
const PRONGS: Vec3 = Vec3::new(0.0, 0.0, -3.9);
/// Where a gun hangs on the hips, from their joint, on the right.
const HUNG: Vec3 = Vec3::new(3.5, -0.1, -1.4);

/// Where the fist is and which way the blade points as it is held up across the front.
const GUARDS: (Vec3, Vec3) = (Vec3::new(4.6, 0.8, -3.4), Vec3::new(-0.7, 0.66, -0.28));

/// The ways in which a lunge can end. One after the other they run into each other: each begins where the last one stopped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Slash {
    /// From high on the right across the front, to low on the left.
    #[default]
    Down,
    /// Back up the way it came, from low on the left to high on the right.
    Back,
    /// From over the head on the left down through the front, to low on the right.
    Over,
}

impl Slash {
    pub const ALL: [Self; 3] = [Self::Down, Self::Back, Self::Over];

    fn held(self, done: f32) -> Held {
        match self {
            Self::Down => through(done),
            Self::Back => rising(done),
            Self::Over => falling(done),
        }
    }
}

/// What the arm with the blade is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Swing {
    /// Held low and to the side.
    #[default]
    Low,
    /// Drawn back for a sweep, or for a lunge that ends like this.
    Raised,
    Draws(Slash),
    /// Going up high over the head for a heavy strike, from 0 to 1, where it waits.
    Gather(f32),
    /// Flying at somebody, with the blade held out where that cut begins.
    Lunge(Slash),
    /// The cut that a lunge ends in, from 0 to 1.
    Through(Slash, f32),
    /// A cut all round the front, from 0 to 1.
    Sweep(f32),
    /// Held up across the front, to catch another blade.
    Guard,
    /// The same, snapped up there to turn a strike aside. From 0, where it holds, to 1 it beats that away.
    Parry(f32),
    /// Thrown back up and to the right by the blade it met, from 0 to 1.
    Thrown(f32),
    /// From high over the head straight down in front, from 0 to 1.
    Cleave(f32),
    /// The cut that ends somebody, from 0 to 1: from `across`, over `ahead`, to the other side. Both are ways in the mech's own
    /// space, at right angles to each other, and the arm and the blade stay in the plane of the two. Below 0 it is drawn
    /// back for it. `body` is how far the rest of the mech is, which goes first, and `firm` how closely the arm follows, from
    /// 0 to 1.
    Sever {
        ahead: Vec3,
        across: Vec3,
        done: f32,
        body: f32,
        firm: f32,
    },
    /// Down through what the mech flies along, and a little behind it.
    Drag,
    /// Into the wall that it flies along on the right, with a stiff arm.
    Rip,
}

/// Where the fist is and how it is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Held {
    /// From the shoulder, without the turn of the mech.
    pub fist: Vec3,
    /// The blade points along -z of this, and cuts along y.
    pub turn: Quat,
}

impl Default for Held {
    fn default() -> Self {
        Swing::Low.held(0.0)
    }
}

impl Swing {
    /// Where the arm wants to be. `fast` is how fast the mech goes, from 0 to 1.
    fn held(self, fast: f32) -> Held {
        let place = |fist: Vec3, way: Vec3, edge: Vec3| Held { fist, turn: Transform::default().looking_to(way, edge).rotation };
        match self {
            // Out to the side, and it trails as the mech picks up speed.
            Swing::Low => {
                let fist = Vec3::new(2.5, -4.6, -1.6).lerp(Vec3::new(3.0, -3.6, 2.2), fast);
                place(fist, Vec3::new(0.7, -0.16, -0.7).lerp(Vec3::new(0.62, 0.02, 0.78), fast), Vec3::Y)
            }
            Swing::Draws(Slash::Down) => place(Vec3::new(2.9, 1.2, 3.0), Vec3::new(0.62, 0.62, 0.48), Vec3::Y),
            // What comes next starts from where the arm is.
            Swing::Draws(slash) | Swing::Lunge(slash) if slash != Slash::Down => slash.held(0.0),
            Swing::Raised => sweeping(0.0),
            Swing::Gather(done) => gathering(done),
            Swing::Draws(_) | Swing::Lunge(_) => place(Vec3::new(3.6, -0.6, 3.0), Vec3::new(0.9, 0.2, 0.42), Vec3::Y),
            Swing::Through(slash, done) => slash.held(done),
            Swing::Sweep(done) => sweeping(done),
            Swing::Cleave(done) => cleaving(done),
            Swing::Sever { ahead, across, done, .. } => severing(ahead, across, done),
            // Two that face each other like this cross over their heads, where neither hides it.
            Swing::Guard => place(GUARDS.0, GUARDS.1, Vec3::new(0.0, 0.4, -1.0)),
            // Out of the way that it came, and up: nothing of it goes round the front as a cut does.
            Swing::Parry(done) => place(
                GUARDS.0.lerp(Vec3::new(5.4, 2.6, -2.2), done),
                GUARDS.1.lerp(Vec3::new(0.62, 0.74, -0.24), done),
                Vec3::new(0.0, 0.4, -1.0),
            ),
            Swing::Thrown(done) => through(0.46 - 0.4 * done),
            Swing::Rip => place(Vec3::new(5.6, -2.0, 0.4), Vec3::new(0.95, -0.12, 0.28), Vec3::NEG_Z),
            Swing::Drag => place(Vec3::new(2.6, -5.0, 0.6), Vec3::new(0.16, -0.84, 0.52), Vec3::new(0.0, -0.52, -0.85)),
        }
    }

    /// How far the chest turns to help the arm, in degrees. Up is to the left.
    pub(crate) fn twist(self) -> f32 {
        match self {
            Swing::Low => -10.0,
            Swing::Draws(Slash::Down) => -48.0,
            Swing::Draws(slash) => Swing::Through(slash, 0.0).twist(),
            Swing::Gather(done) => -48.0 + 26.0 * done,
            Swing::Lunge(slash) => Swing::Through(slash, 0.0).twist(),
            Swing::Through(Slash::Down, done) => -42.0 + 100.0 * done,
            Swing::Through(Slash::Back, done) => 54.0 - 102.0 * done,
            Swing::Through(Slash::Over, done) => 16.0 - 46.0 * done,
            Swing::Raised => 52.0,
            Swing::Sweep(done) => 52.0 - 110.0 * done,
            Swing::Cleave(done) => -22.0 + 40.0 * done,
            Swing::Sever { across, body, .. } => across.x.signum() * (-44.0 + 96.0 * body),
            Swing::Guard => -14.0,
            Swing::Parry(done) => -14.0 - 26.0 * done,
            Swing::Thrown(done) => -10.0 - 30.0 * done,
            Swing::Drag => -24.0,
            Swing::Rip => -34.0,
        }
    }

    /// How far the body leans into it, in degrees, and how far the right leg is ahead of the left one, from -1 to 1: only
    /// the cut that ends somebody takes all of it. `much` is how much of its body it puts into any other.
    pub(crate) fn leans(self, much: f32) -> (f32, f32) {
        let (leans, strides) = match self {
            Swing::Sever { across, body, firm, .. } => {
                return ((26.0 * body - 9.0) * firm, across.x.signum() * (2.0 * body - 1.0) * firm);
            }
            // Back, with the right leg behind, until all of it comes down.
            Swing::Gather(done) => return (-15.0 * done, -0.7 * done),
            Swing::Cleave(done) => (45.0 * done - 15.0, 1.4 * done - 0.7),
            // The arm that cuts takes its side of the body along, and the leg under it.
            Swing::Draws(Slash::Down) => (-9.0, -0.6),
            Swing::Lunge(Slash::Down) => (-4.0, -0.6),
            Swing::Through(Slash::Down, done) => (27.0 * done - 9.0, 1.2 * done - 0.6),
            Swing::Draws(Slash::Back) | Swing::Lunge(Slash::Back) => (15.0, 0.5),
            Swing::Through(Slash::Back, done) => (15.0 - 19.0 * done, 0.5 - 0.9 * done),
            // The last of three has all of its weight behind it.
            Swing::Draws(Slash::Over) | Swing::Lunge(Slash::Over) => (-9.0, -0.4),
            Swing::Through(Slash::Over, done) => (33.0 * done - 9.0, done - 0.4),
            Swing::Raised => (4.0, 0.4),
            Swing::Sweep(done) => (4.0 + 9.0 * done, 0.4 - 0.9 * done),
            Swing::Guard => (6.0, -0.3),
            Swing::Parry(done) => (6.0 - 10.0 * done, -0.3),
            Swing::Thrown(done) => (-18.0 * done, -0.5 * done),
            Swing::Low | Swing::Drag | Swing::Rip => (0.0, 0.0),
        };
        (leans * much, strides * much)
    }

    /// How far the body goes to the right, up and back over its feet, in meters.
    pub(crate) fn shifts(self) -> Vec3 {
        // Down in the middle of a cut, and only half of the way up after it.
        let sinks = |done: f32, deep: f32| deep * (0.35 + 0.65 * (PI * done.clamp(0.0, 1.0)).sin());
        match self {
            Swing::Low => Vec3::new(0.0, -0.25, 0.0),
            Swing::Draws(Slash::Down) => Vec3::new(0.35, -0.5, 0.7),
            Swing::Lunge(Slash::Down) => Vec3::new(0.2, -0.6, 0.2),
            Swing::Through(Slash::Down, done) => Vec3::new(0.35 - 0.8 * done, -sinks(done, 1.2), 0.7 - 1.7 * done),
            Swing::Draws(Slash::Back) | Swing::Lunge(Slash::Back) => Vec3::new(-0.45, -0.9, -0.5),
            Swing::Through(Slash::Back, done) => Vec3::new(1.0 * done - 0.45, 0.8 * done - 0.9, -0.5 - 0.3 * done),
            Swing::Draws(Slash::Over) | Swing::Lunge(Slash::Over) => Vec3::new(0.0, 0.1, 0.7),
            Swing::Through(Slash::Over, done) => Vec3::new(0.2 * done, 0.1 - 1.5 * done, 0.7 - 1.9 * done),
            Swing::Raised => Vec3::new(-0.4, -0.5, 0.2),
            Swing::Sweep(done) => Vec3::new(0.9 * done - 0.4, -sinks(done, 1.1), 0.2 - 0.8 * done),
            Swing::Gather(done) => Vec3::new(0.2, 0.15, 0.8) * done,
            Swing::Cleave(done) => Vec3::new(0.2 - 0.2 * done, 0.15 - 1.9 * done * done, 0.8 - 2.0 * done),
            Swing::Guard => Vec3::new(0.0, -0.7, 0.3),
            Swing::Parry(done) => Vec3::new(0.3 * done, 0.4 * done - 0.7, 0.3 - 0.7 * done),
            Swing::Thrown(done) => Vec3::new(0.4, -0.5, 1.1) * done,
            Swing::Sever { .. } | Swing::Drag | Swing::Rip => Vec3::ZERO,
        }
    }

    fn haste(self) -> f32 {
        match self {
            Swing::Low => 9.0,
            Swing::Raised | Swing::Draws(_) | Swing::Drag | Swing::Rip | Swing::Gather(_) => 24.0,
            Swing::Lunge(_) => 34.0,
            Swing::Guard | Swing::Thrown(_) => 42.0,
            // Up over the head is a long way, and it takes its time for that.
            Swing::Cleave(0.0) => 20.0,
            Swing::Through(..) | Swing::Sweep(_) | Swing::Cleave(_) | Swing::Parry(_) => 70.0,
            // From wherever it was, until it is exactly where the cut is.
            Swing::Sever { firm, .. } => 9.0 * 45.0_f32.powf(firm),
        }
    }
}

/// From behind on the left, round the front, to behind on the right.
fn sweeping(done: f32) -> Held {
    let angle = (0.72 - 1.44 * done) * PI;
    let (sin, cos) = (angle * 0.6).sin_cos();
    let way = Vec3::new(-angle.sin(), 0.16 - 0.3 * done, -angle.cos());
    let edge = Vec3::new(angle.cos(), 0.0, -angle.sin());
    let fist = Vec3::new(-1.6 - 4.6 * sin, 0.2 - 1.6 * done, -4.6 * cos);
    Held { fist, turn: Transform::default().looking_to(way, edge).rotation }
}

/// From behind on the right to straight up over the head, where everybody can see it.
fn gathering(done: f32) -> Held {
    let done = done * done * (3.0 - 2.0 * done);
    let fist = Vec3::new(2.9, 1.2, 3.0).lerp(Vec3::new(-0.6, 5.6, 0.6), done);
    let way = Vec3::new(0.62, 0.62, 0.48).lerp(Vec3::new(0.16, 0.96, 0.24), done);
    Held { fist, turn: Transform::default().looking_to(way, Vec3::NEG_Z).rotation }
}

/// From behind over the head, round the front, to low in front of the feet.
fn cleaving(done: f32) -> Held {
    let angle = (-0.3 + 1.02 * done) * PI;
    let (sin, cos) = angle.sin_cos();
    let (way, edge) = (Vec3::new(0.12, cos, -sin), Vec3::new(0.0, -sin, -cos));
    let (sin, cos) = (angle * 0.7).sin_cos();
    let fist = Vec3::new(-1.6 - 0.8 * done, 5.6 * cos - 0.4, -1.2 - 4.8 * sin);
    Held { fist, turn: Transform::default().looking_to(way, edge).rotation }
}

/// From high behind on the right, over the front, to low on the left.
fn through(done: f32) -> Held {
    let angle = (1.22 * done - 0.62) * PI;
    let way = Vec3::new(-angle.sin(), 0.55 - 1.05 * done, -angle.cos());
    let edge = Vec3::new(-angle.cos(), -0.5, angle.sin());
    let (sin, cos) = (angle * 0.65).sin_cos();
    let fist = Vec3::new(-1.4 - 4.4 * sin, 1.6 - 4.0 * done, -4.4 * cos);
    Held { fist, turn: Transform::default().looking_to(way, edge).rotation }
}

/// The same way back, and a little steeper: from low on the left, over the front, to high behind on the right.
fn rising(done: f32) -> Held {
    let angle = (0.6 - 1.2 * done) * PI;
    let way = Vec3::new(-angle.sin(), 1.1 * done - 0.45, -angle.cos());
    let edge = Vec3::new(angle.cos(), 0.5, -angle.sin());
    let (sin, cos) = (angle * 0.65).sin_cos();
    let fist = Vec3::new(-1.4 - 4.4 * sin, 3.8 * done - 2.2, -4.4 * cos);
    Held { fist, turn: Transform::default().looking_to(way, edge).rotation }
}

/// From behind over the head, leaning to the left, down through the front to low on the right.
fn falling(done: f32) -> Held {
    /// How far from upright, in radians.
    const LEANS: f32 = 0.56;
    let angle = (1.02 * done - 0.28) * PI;
    let (sin, cos) = angle.sin_cos();
    let lean = Quat::from_rotation_z(LEANS);
    let (way, edge) = (lean * Vec3::new(0.0, cos, -sin), lean * Vec3::new(0.0, -sin, -cos));
    let (sin, cos) = (angle * 0.7).sin_cos();
    let fist = Vec3::new(1.4 * done - 1.6, 5.4 * cos - 0.6, -1.2 - 4.6 * sin);
    Held { fist, turn: Transform::default().looking_to(way, edge).rotation }
}

/// How far to its side the blade is at this point of a finishing cut, in radians. 0 is straight ahead.
pub fn severs_at(done: f32) -> f32 {
    (0.6 - 1.2 * done) * PI
}

fn severing(ahead: Vec3, across: Vec3, done: f32) -> Held {
    let angle = severs_at(done);
    let on = |angle: f32| ahead * angle.cos() + across * angle.sin();
    // The right arm has a little further to go to the left.
    let fist = on(angle * 0.62) * 4.7 - across * across.x.signum() * 1.3;
    Held { fist, turn: Transform::default().looking_to(on(angle), on(angle - PI / 2.0)).rotation }
}

impl Held {
    /// Goes on toward where the swing wants the arm.
    /// `hurry` is how fast it does, which the arm keeps for it.
    pub(crate) fn follow(&mut self, swing: Swing, fast: f32, crowds: Crowds, dt: f32, hurry: &mut f32) {
        /// How fast an arm that has nothing left to strike at gets going, and how far ahead of the body it goes round it.
        const GATHERS: f32 = 26.0;
        const ROUND: f32 = 0.35;
        let mut want = swing.held(fast);
        // The cut that ends somebody goes exactly where they are.
        let ends = matches!(swing, Swing::Sever { .. });
        if !ends {
            want.fist = crowds.past(want.fist);
        }
        if swing == Swing::Low {
            // It has to stop first, and swings down and round in front.
            *hurry = if *hurry > swing.haste() + 1.0 { 0.0 } else { (*hurry + GATHERS * dt).min(swing.haste()) };
            want.fist.z -= ROUND * (want.fist.x - self.fist.x - 1.0).max(0.0);
        } else {
            *hurry = swing.haste();
        }
        let share = 1.0 - (-*hurry * dt).exp();
        self.fist = self.fist.lerp(want.fist, share);
        if !ends {
            self.fist = unfolded(self.fist);
        }
        self.turn = self.turn.slerp(want.turn, share);
    }
}

/// What of a mech is in the way of the arm with the blade, more than on most.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Crowds {
    /// Hammers on its forearms, or a coil and a gun on its shoulder.
    pub shoulder: bool,
    /// Barrels bolted to its chest.
    pub chest: bool,
    /// Legs that stand far out.
    pub four: bool,
}

impl Crowds {
    /// Where the fist goes instead of `fist`, so that neither it nor the forearm goes through the mech's own body: out to the side of the
    /// shoulder as it is up there, and further ahead of the chest as it reaches across that.
    fn past(self, fist: Vec3) -> Vec3 {
        let more = |on: bool, by: f32| if on { by } else { 0.0 };
        let raised = smooth(-0.5, 3.0, fist.y) * smooth(-3.5, 0.5, fist.z);
        let across = smooth(-1.0, -4.5, fist.x);
        let low = smooth(-0.5, -3.0, fist.y);
        fist + Vec3::new(3.5 + more(self.shoulder, 1.5), 1.0, 0.0) * raised
            + Vec3::new(0.0, 0.3 + more(self.chest, 3.0), -2.8 - more(self.shoulder, 2.0) - more(self.chest, 1.2)) * across
            + Vec3::new(3.0, 3.5, 0.0) * more(self.four, low)
    }
}

/// An arm that is folded up has its forearm in its own shoulder. No fist is nearer to that than this, in meters.
const FOLDED: f32 = 5.0;

fn unfolded(fist: Vec3) -> Vec3 {
    let far = fist.length();
    if far > 0.1 && far < FOLDED { fist * (FOLDED / far) } else { fist }
}

/// How far out a gill or the torch has come, from 0 to 1, when the armor is this far open.
pub(crate) fn out(base: &str, bare: f32) -> f32 {
    if base == "emitter" { smooth(0.4, 0.75, bare) } else { smooth(0.05, 0.4, bare) }
}

/// How far a gill has swung up, in radians. They open from the top down, with some weight.
pub(crate) fn swung(base: &str, bare: f32) -> f32 {
    let (most, from) = match base {
        "gill0" => (2.15, 0.15),
        "gill1" => (1.45, 0.25),
        _ => (1.0, 0.3),
    };
    let open = smooth(from, from + 0.6, bare);
    most * (open + 0.1 * (open * PI).sin() * open)
}

/// Where it starts out from, inside the armor, next to where it ends up.
pub(crate) fn inside(base: &str) -> Vec3 {
    if base == "emitter" { Vec3::Y * 2.4 } else { Vec3::NEG_Z * 1.3 }
}

/// A gun on the hips, next to them, while both hands hold what was handed to them: the barrel runs back past the leg. `wide` is how much wider than two legs
/// the hips are, in metres.
pub(crate) fn holster(left: bool, wide: f32) -> (Vec3, Quat) {
    let side = if left { -1.0 } else { 1.0 };
    let at = HUNG + Vec3::X * wide;
    (at * Vec3::new(side, 1.0, 1.0), Quat::from_rotation_y(-0.1 * side) * Quat::from_rotation_x(-2.84))
}

/// How far both arms have let go of what they hold, how much of that has burned away, and how far the arm is on its way to
/// the blade.
pub(crate) fn stowed(bare: f32) -> f32 {
    smooth(0.0, 0.65, bare)
}

pub(crate) fn burnt(bare: f32) -> f32 {
    // A moment is left before the blade is lit in the same hand, and no more, or that looks empty.
    ((bare - 0.02) / 0.8).clamp(0.0, 1.0)
}

pub(crate) fn drawn(bare: f32) -> f32 {
    smooth(0.3, 0.9, bare)
}

/// Where the blade starts from, next to the torch.
pub(crate) fn root() -> Vec3 {
    PRONGS
}

fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let x = ((at - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sweep_goes_round_the_front_from_left_to_right() {
        let way = |done| sweeping(done).turn * Vec3::NEG_Z;
        assert!(way(0.0).x < -0.5 && way(0.0).z > 0.3, "it starts behind on the left: {}", way(0.0));
        assert!(way(0.5).z < -0.9, "the middle of it is straight ahead: {}", way(0.5));
        assert!(way(1.0).x > 0.5 && way(1.0).z > 0.3, "it ends behind on the right: {}", way(1.0));
    }

    #[test]
    fn a_lunge_ends_in_a_cut_from_right_to_left_and_down() {
        let way = |done| through(done).turn * Vec3::NEG_Z;
        assert!(way(0.0).x > 0.5 && way(0.0).y > 0.2, "{}", way(0.0));
        assert!(way(0.5).z < -0.9, "{}", way(0.5));
        assert!(way(1.0).x < -0.5 && way(1.0).y < -0.2, "{}", way(1.0));
    }

    #[test]
    fn each_cut_of_three_begins_where_the_last_one_ended() {
        let way = |slash: Slash, done| slash.held(done).turn * Vec3::NEG_Z;
        for (slash, next) in [(Slash::Down, Slash::Back), (Slash::Back, Slash::Over), (Slash::Over, Slash::Down)] {
            let (ends, begins) = (way(slash, 1.0), way(next, 0.0));
            // The arm goes the rest of the way over the shoulder as it is drawn back.
            let far = if next == Slash::Back { 0.3 } else { 1.9 };
            assert!(ends.angle_between(begins) < far, "{slash:?} ends at {ends}, {next:?} begins at {begins}");
        }
        for slash in Slash::ALL {
            // Through the front, and each across the view from behind, where a stab could not be seen.
            let ahead = (0..=20).map(|step| way(slash, step as f32 / 20.0)).min_by(|one, other| one.z.total_cmp(&other.z));
            assert!(ahead.unwrap().z < -0.85, "{slash:?}");
            let across = way(slash, 1.0) - way(slash, 0.0);
            assert!(across.xy().length() > 1.2, "{slash:?}: {across}");
        }
    }

    #[test]
    fn a_parry_stands_across_the_front_and_never_goes_round_it() {
        let way = |done: f32| Swing::Parry(done).held(0.0).turn * Vec3::NEG_Z;
        assert!(way(0.0).x < -0.5 && way(0.0).y > 0.5, "from the right hand up to the left: {}", way(0.0));
        assert!(way(1.0).x > 0.4 && way(1.0).y > 0.5, "and then up to the right: {}", way(1.0));
        for step in 0..=20 {
            assert!(way(step as f32 / 20.0).y > 0.5, "a sweep is level: {}", way(step as f32 / 20.0));
        }
    }

    #[test]
    fn a_cleave_comes_down_from_overhead() {
        let way = |done| cleaving(done).turn * Vec3::NEG_Z;
        assert!(way(0.0).y > 0.5 && way(0.0).z > 0.3, "it starts behind the head: {}", way(0.0));
        assert!(way(0.8).z < -0.9, "it comes down in front: {}", way(0.8));
        assert!(way(1.0).y < -0.4 && way(1.0).x.abs() < 0.2, "{}", way(1.0));
    }

    #[test]
    fn a_finishing_cut_stays_in_its_plane_from_one_side_to_the_other() {
        for across in [Vec3::new(0.8, 0.6, 0.0), Vec3::new(-0.98, 0.2, 0.0).normalize()] {
            let out = Vec3::NEG_Z.cross(across);
            for step in 0..=20 {
                let held = severing(Vec3::NEG_Z, across, step as f32 / 20.0);
                assert!(held.fist.dot(out).abs() < 1e-3 && (held.turn * Vec3::NEG_Z).dot(out).abs() < 1e-3, "{step}: {held:?}");
            }
            let way = |done| severing(Vec3::NEG_Z, across, done).turn * Vec3::NEG_Z;
            assert!(way(0.0).dot(across) > 0.9 && way(0.5).z < -0.99 && way(1.0).dot(across) < -0.9);
        }
    }

    #[test]
    fn the_arm_can_reach_every_stance() {
        let swings = [Swing::Low, Swing::Raised, Swing::Guard, Swing::Drag, Swing::Rip];
        let lunges = Slash::ALL.into_iter().flat_map(|slash| {
            let through = (0..=10).map(move |step| Swing::Through(slash, step as f32 / 10.0));
            [Swing::Draws(slash), Swing::Lunge(slash)].into_iter().chain(through)
        });
        let gathers = (0..=10).map(|step| Swing::Gather(step as f32 / 10.0));
        let (ahead, across) = (Vec3::NEG_Z, Vec3::new(0.8, 0.6, 0.0));
        let done = (0..=10).map(|step| step as f32 / 10.0);
        for swing in swings.into_iter().chain(lunges).chain(gathers).chain(done.flat_map(|done| {
            [
                Swing::Sweep(done),
                Swing::Cleave(done),
                Swing::Thrown(done),
                Swing::Parry(done),
                Swing::Sever { ahead, across, done, body: done, firm: 1.0 },
            ]
        })) {
            for fast in [0.0, 1.0] {
                let held = swing.held(fast);
                assert!(held.fist.length() < 7.2, "{swing:?} is {} m from the shoulder", held.fist.length());
                assert!(held.turn.is_finite() && held.turn.is_normalized(), "{swing:?}");
            }
        }
    }

    #[test]
    fn the_arm_is_never_folded_into_its_shoulder_and_a_finishing_cut_stays_where_it_is() {
        const DT: f32 = 1.0 / 60.0;
        let (mut held, mut hurry) = (Held::default(), 0.0);
        let sweep = [Swing::Raised, Swing::Sweep(0.5), Swing::Sweep(1.0), Swing::Low];
        let three = Slash::ALL.map(|slash| [Swing::Draws(slash), Swing::Through(slash, 0.5), Swing::Through(slash, 1.0)]);
        for swing in
            sweep.into_iter().chain(three.into_iter().flatten()).chain([Swing::Gather(1.0), Swing::Cleave(1.0), Swing::Low])
        {
            for _ in 0..20 {
                held.follow(swing, 0.0, Crowds::default(), DT, &mut hurry);
                assert!(held.fist.length() > FOLDED - 0.01, "{swing:?}: {}", held.fist);
            }
        }
        let ends = Swing::Sever { ahead: Vec3::NEG_Z, across: Vec3::X, done: 0.5, body: 0.5, firm: 1.0 };
        (0..60).for_each(|_| held.follow(ends, 0.0, Crowds { chest: true, four: true, shoulder: true }, DT, &mut hurry));
        assert!(held.fist.distance(ends.held(0.0).fist) < 0.01, "{}", held.fist);
    }

    #[test]
    fn nothing_of_it_shows_until_the_armor_opens() {
        for base in ["emitter", "gill0", "gill1", "gill2"] {
            assert_eq!((out(base, 0.0), swung(base, 0.0), out(base, 1.0)), (0.0, 0.0, 1.0));
        }
        assert_eq!((stowed(0.0), drawn(0.0), stowed(1.0), drawn(1.0)), (0.0, 0.0, 1.0, 1.0));
        assert_eq!((burnt(0.0), burnt(1.0)), (0.0, 1.0));
    }
}
