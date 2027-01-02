//! Who goes where in a battle with something to fight over: which relay each bot and each squad of light mechs sees to, and who
//! goes for a siege gun or stays with one.
//!
//! It is worked out for a whole side at once, so that they don't all run to the same place. Only some of its full mechs are
//! sent: the others hunt for whoever they like, as in any battle. Nobody counts on a person, who goes where they want to. They
//! have an errand too, for when a bot flies in their place.

use super::{CELL_OUT, Contest};
use crate::cover::Cover;
use crate::math::{Fp, Vec3Fp, fp_int};
use crate::mech::Mech;
use crate::troops::Battle;
use crate::tuning::Tuning;

/// Ticks from one look at all of it to the next.
pub(super) const PLAN: u32 = 30;
/// Metres that going on with the same thing is worth.
const LOYAL: i32 = 120;

/// What to do at a place.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Job {
    /// Stand in the ring round a relay until it is ours, or for as long as it is fought over.
    Take,
    Hold,
    /// Get into the field of the other side's gun, and break its cells.
    Break,
    /// Stay with ours, and keep them out of there.
    Guard,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Errand {
    pub job: Job,
    /// Which relay, or whose gun.
    pub place: u8,
}

/// Something to see to, and for how many.
struct Task {
    errand: Errand,
    at: Vec3Fp,
    /// Metres that it is worth going for it.
    worth: i32,
    full: usize,
    squads: usize,
}

impl Errand {
    pub(super) fn number(self) -> i64 {
        (self.job as i64) << 8 | i64::from(self.place)
    }

    /// The middle of the place, and how near that whoever is sent has to get.
    pub fn place(self, contest: &Contest, tuning: &Tuning) -> (Vec3Fp, Fp) {
        let place = usize::from(self.place);
        match self.job {
            Job::Take | Job::Hold => (contest.relays[place].at, tuning.relay_ring - fp_int(8)),
            // Nearer than the field reaches, with the cells all round.
            Job::Break => (contest.guns[place].at, CELL_OUT + fp_int(12)),
            Job::Guard => (contest.guns[place].at, contest.field + fp_int(20)),
        }
    }
}

fn tasks(contest: &Contest, side: u8) -> Vec<Task> {
    let (own, other) = (usize::from(side), usize::from(1 - side));
    let mut tasks = Vec::new();
    if contest.guns[other].matters() {
        let errand = Errand { job: Job::Break, place: other as u8 };
        tasks.push(Task { errand, at: contest.guns[other].at, worth: 500, full: 1, squads: 1 });
    }
    if contest.guns[own].matters() {
        let errand = Errand { job: Job::Guard, place: side };
        tasks.push(Task { errand, at: contest.guns[own].at, worth: 350, full: 1, squads: 1 });
    }
    for (index, relay) in contest.relays.iter().enumerate() {
        let (job, worth, full) = match relay.owner {
            Some(owner) if owner != side => (Job::Take, 200, 1),
            None => (Job::Take, 200, 1),
            Some(_) if relay.there[other] > 0 => (Job::Hold, 260, 1),
            // Somebody small can stay there.
            Some(_) => (Job::Hold, 0, 0),
        };
        // From the one in the middle the way to everything else is short.
        let worth = if index == 1 { worth + 60 } else { worth };
        tasks.push(Task { errand: Errand { job, place: index as u8 }, at: relay.at, worth, full, squads: 1 });
    }
    tasks
}

/// Where each full mech goes now, and each squad.
pub(super) fn send_out(
    contest: &Contest,
    battle: &Battle,
    mechs: &[Mech],
    covers: &[Cover],
    in_space: bool,
) -> (Vec<Option<Errand>>, Vec<Option<Errand>>) {
    let (mut full, mut squads) = (vec![None; contest.full.len()], vec![None; contest.squads.len()]);
    for side in 0..2_u8 {
        let mut tasks = tasks(contest, side);
        let own = |index: usize| u8::from(index >= battle.first_side) == side;
        let bots = (0..mechs.len()).filter(|index| own(*index) && !covers.iter().any(|cover| cover.mech == *index));
        let bots: Vec<usize> = bots.collect();
        // Two of three go where they are sent.
        let mut left = (bots.len() * 2).div_ceil(3);
        let mut free: Vec<(usize, Vec3Fp)> =
            bots.into_iter().filter(|index| mechs[*index].alive()).map(|index| (index, mechs[index].position)).collect();
        while let Some((who, task)) = cheapest(&free, &tasks, &contest.full, |task| task.full, 2).filter(|_| left > 0) {
            full[free.remove(who).0] = Some(tasks[task].errand);
            tasks[task].full -= 1;
            left -= 1;
        }
        // Each of them by themselves, whatever the others do.
        for cover in covers.iter().filter(|cover| own(cover.mech) && mechs[cover.mech].alive()) {
            let free = [(cover.mech, mechs[cover.mech].position)];
            let all = self::tasks(contest, side);
            full[cover.mech] = cheapest(&free, &all, &contest.full, |task| task.full, 2).map(|(_, task)| all[task].errand);
        }
        let mut free: Vec<(usize, Vec3Fp)> =
            (0..squads.len()).filter_map(|squad| Some((squad, battle.squad_at(squad, side, in_space)?))).collect();
        while let Some((who, task)) = cheapest(&free, &tasks, &contest.squads, |task| task.squads, 1) {
            squads[free.remove(who).0] = Some(tasks[task].errand);
            tasks[task].squads -= 1;
        }
    }
    (full, squads)
}

/// Who should go where next, by their places in `free` and in `tasks`.
fn cheapest(
    free: &[(usize, Vec3Fp)],
    tasks: &[Task],
    before: &[Option<Errand>],
    room: impl Fn(&Task) -> usize,
    speed: i32,
) -> Option<(usize, usize)> {
    let pairs =
        free.iter().enumerate().flat_map(|(who, one)| tasks.iter().enumerate().map(move |(task, what)| (who, one, task, what)));
    pairs
        .filter(|(.., task)| room(task) > 0)
        .map(|(who, (number, at), index, task)| {
            let loyal = if before[*number].is_some_and(|errand| errand.place == task.errand.place && same(errand, task.errand)) {
                LOYAL
            } else {
                0
            };
            let far = (task.at - *at).flat().length().to_num::<i32>() / speed;
            (far - task.worth - loyal, who, index)
        })
        .min()
        .map(|(_, who, task)| (who, task))
}

/// Whether it is still about the same place, whatever there is to do there now.
fn same(one: Errand, other: Errand) -> bool {
    let relay = |errand: Errand| matches!(errand.job, Job::Take | Job::Hold);
    relay(one) == relay(other)
}
