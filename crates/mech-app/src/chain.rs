//! Lunges that follow right after one another look different: three cuts, each from where the last one ended. That is only
//! looks. Every one of them flies as far, takes as long and hits as hard, so nobody gains by clicking faster.

use crate::sim::{Happened, Sim};
use bevy::prelude::*;
use mech_art::blade::Slash;
use mech_sim::{EventKind, Strike};

/// The next lunge goes on from the last one if it is raised within so many ticks of it. Somebody who only clicks raises the next
/// one after 57 at a full mech, and after about half of that at a light one.
const GOES_ON: u32 = 84;

/// How the last lunge of each mech ends, in the simulation's order.
#[derive(Resource, Default)]
pub struct Chains(Vec<Link>);

#[derive(Clone, Copy, Default)]
struct Link {
    slash: Slash,
    /// When it was raised. Nothing if the arm has been somewhere else since then.
    raised: Option<u32>,
}

impl Chains {
    pub fn of(&self, mech: usize) -> Slash {
        self.0.get(mech).map_or(Slash::Down, |link| link.slash)
    }

    fn note(&mut self, mech: usize, kind: EventKind, tick: u32, heavy: bool) {
        if self.0.len() <= mech {
            self.0.resize(mech + 1, Link::default());
        }
        let link = &mut self.0[mech];
        match kind {
            EventKind::BladeRaised { strike: Strike::Lunge } => {
                let goes_on = link.raised.is_some_and(|last| tick.checked_sub(last).is_some_and(|ticks| ticks <= GOES_ON));
                link.slash = match link.slash {
                    Slash::Down if goes_on => Slash::Back,
                    // Where there are heavy strikes, those are what comes down from over the head.
                    Slash::Back if goes_on && !heavy => Slash::Over,
                    _ => Slash::Down,
                };
                link.raised = Some(tick);
            }
            EventKind::BladeRaised { .. } | EventKind::ParryRaised | EventKind::BladeLit | EventKind::Parried { .. } => {
                link.raised = None;
            }
            EventKind::Blocked { by, .. } | EventKind::Clash { with: by, .. } => {
                link.raised = None;
                if let Some(other) = self.0.get_mut(by) {
                    other.raised = None;
                }
            }
            _ => {}
        }
    }
}

pub fn follow(mut chains: ResMut<Chains>, mut happened: MessageReader<Happened>, sim: Res<Sim>) {
    for Happened(event) in happened.read().filter(|Happened(event)| sim.world.is_mech(event.mech)) {
        chains.note(event.mech, event.kind, sim.world.tick, sim.world.tuning.weighs_strikes());
        if let EventKind::Parried { by, .. } = event.kind {
            chains.note(by, event.kind, sim.world.tick, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LUNGES: EventKind = EventKind::BladeRaised { strike: Strike::Lunge };

    fn cuts(at: &[u32], heavy: bool) -> Vec<Slash> {
        let mut chains = Chains::default();
        let note = |tick: &u32| {
            chains.note(1, LUNGES, *tick, heavy);
            chains.of(1)
        };
        at.iter().map(note).collect()
    }

    #[test]
    fn three_in_a_row_are_different_and_a_pause_starts_over() {
        use Slash::{Back, Down, Over};
        assert_eq!(cuts(&[100, 157, 214, 271, 328], false), [Down, Back, Over, Down, Back]);
        assert_eq!(cuts(&[100, 130, 230, 260], false), [Down, Back, Down, Back]);
        // A fight that starts over begins at the first tick again.
        assert_eq!(cuts(&[500, 530, 10], false), [Down, Back, Down]);
        assert_eq!(cuts(&[100, 157, 214, 271], true), [Down, Back, Down, Back]);
    }

    #[test]
    fn whatever_else_the_arm_did_starts_it_over() {
        let mut chains = Chains::default();
        for between in [EventKind::ParryRaised, EventKind::BladeRaised { strike: Strike::Sweep }, EventKind::BladeLit] {
            chains.note(0, LUNGES, 100, false);
            chains.note(0, between, 120, false);
            chains.note(0, LUNGES, 150, false);
            assert_eq!(chains.of(0), Slash::Down, "{between:?}");
            chains.note(0, EventKind::BladeLit, 160, false);
        }
    }
}
