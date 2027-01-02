//! What a squad of light mechs does that was sent somewhere, in a battle with something to fight over: it stands round the place
//! and shoots at whoever is near. Who is sent where is in contest/errands.rs.

use super::{Battle, FLOORS, SQUAD};
use crate::contest::{CELLS, Contest, Job};
use crate::math::{Fp, Vec3Fp, fp_int};
use crate::mech::forward;
use crate::tuning::Tuning;
use crate::units::Unit;

/// How far from the middle of a place they stand: round a relay, in a field among the cells, and round a gun of their own.
const ROUND_A_RELAY: Fp = fp_int(26);
const AMONG_CELLS: Fp = fp_int(24);
const ROUND_A_GUN: Fp = fp_int(48);

impl Battle {
    pub(crate) fn squad_count(&self) -> usize {
        self.squads.len()
    }

    /// The middle of a squad of this side, if anybody of it is left.
    fn middle_of(&self, squad: usize) -> Option<Vec3Fp> {
        let members = self.troops[self.members(squad)].iter().filter(|troop| troop.alive());
        let (sum, count) = members.fold((Vec3Fp::ZERO, 0), |(sum, count), troop| {
            let at = troop.position;
            (sum + Vec3Fp::new(at.x / SQUAD as i32, at.y / SQUAD as i32, at.z / SQUAD as i32), count + 1)
        });
        (count > 0).then(|| sum.scaled(Fp::from_num(SQUAD) / count))
    }

    /// Where a squad is that could be sent somewhere by this side. What flies over the ground goes where it likes.
    pub(crate) fn squad_at(&self, squad: usize, side: u8, in_space: bool) -> Option<Vec3Fp> {
        let one = &self.troops[self.members(squad).start];
        (one.side == side && (in_space || !one.kind.flies())).then(|| self.middle_of(squad)).flatten()
    }

    /// Does what this squad was sent to do, if it was.
    pub(super) fn carry_out(
        &mut self,
        squad: usize,
        contest: &Contest,
        first: usize,
        units: &[Unit],
        tuning: &Tuning,
        in_space: bool,
    ) -> bool {
        /// From one place in the ring to the next, and so much of a turn with each step of the squad.
        const APART: u16 = (65_536 / SQUAD) as u16;
        const SHIFT: i16 = 1_100;
        const MOST_SHIFT: i8 = 6;
        let Some((errand, middle)) = contest.squads[squad].zip(self.middle_of(squad)) else { return false };
        let members: Vec<usize> = self.members(squad).filter(|member| self.troops[*member].alive()).collect();
        let (side, fixed) = (self.troops[members[0]].side, first + self.troops.len());
        let (at, _) = errand.place(contest, tuning);
        let breaks = errand.job == Job::Break;
        // For a relay there are none that this could be.
        let cells = if breaks { fixed + usize::from(errand.place) * CELLS } else { fixed };
        let cells: Vec<usize> = (cells..cells + CELLS).filter(|cell| breaks && units[*cell].alive).collect();
        let foes = units[..fixed].iter().enumerate().filter(|(_, unit)| unit.alive && unit.side != side);
        let near: Vec<(usize, Vec3Fp)> = foes.map(|(index, unit)| (index, unit.position)).collect();
        let out = match errand.job {
            Job::Take | Job::Hold => ROUND_A_RELAY,
            Job::Break => AMONG_CELLS,
            Job::Guard => ROUND_A_GUN,
        };
        let plan = &mut self.squads[squad];
        plan.shift += plan.way;
        if plan.shift.abs() >= MOST_SHIFT {
            plan.way = -plan.way;
        }
        let turn = (i16::from(plan.shift) * SHIFT) as u16;
        plan.target = near.iter().min_by_key(|(_, foe)| (*foe - middle).length_squared()).map(|(index, _)| *index as u8);
        for (place, member) in members.into_iter().enumerate() {
            let troop = &mut self.troops[member];
            let own = troop.position;
            let foe = || near.iter().min_by_key(|(_, foe)| (*foe - own).length_squared()).map(|(index, _)| *index);
            // Whoever is in the field goes for the cells.
            let inside = !cells.is_empty() && (own - at).length() < contest.field;
            let target = if inside { Some(cells[place % cells.len()]) } else { foe() };
            troop.target = target.map(|target| target as u8);
            troop.sent = true;
            if troop.stays {
                continue;
            }
            let way = forward(APART.wrapping_mul(place as u16).wrapping_add(turn));
            let up = if in_space { FLOORS[(place + squad) % FLOORS.len()] / 2 } else { 0 };
            troop.post = at.with_flat(at.flat() + way.scaled(out)) + Vec3Fp::up(fp_int(up));
        }
        true
    }
}
