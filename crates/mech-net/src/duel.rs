//! What two people fight: one match after another in the same arena, each until one of them has won.

use mech_sim::{Bot, Buttons, Input, Loadout, Place, Strikes, Tuning, World, fp_int};
use std::sync::Arc;

/// Ticks at the start of a match in which nobody can do anything but look round.
pub const COUNTDOWN: u32 = 180;
/// Ticks from the end of a match to the next.
pub const REMATCH: u32 = 480;

/// What they agree on before it begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    pub place: Place,
    pub strikes: Strikes,
    /// How often somebody has to destroy the other to win a match.
    pub wins: u8,
}

impl Default for Rules {
    fn default() -> Self {
        Self { place: Place::default(), strikes: Strikes::default(), wins: 3 }
    }
}

impl Rules {
    /// Everything that whoever plays has on. Nobody's own settings count, or the two would play different games.
    pub fn tuning(&self) -> Tuning {
        let on = fp_int(1);
        let all =
            Tuning { nerve_on: on, commit_on: on, grab_on: on, joust_on: on, topple_on: on, limb_on: on, ..Tuning::default() };
        all.with_strikes(self.strikes)
    }

    fn world(&self, mechs: [Loadout; 2]) -> World {
        let mut world = World::with_loadouts(self.place.arena(), self.tuning(), &mechs);
        world.steady_ids();
        world
    }
}

/// How it stands between the two. Cloning it copies little: the arena is shared.
#[derive(Clone, Debug)]
pub struct Duel {
    pub rules: Rules,
    /// The match that is being fought.
    pub world: World,
    /// How every match begins.
    fresh: Arc<World>,
    /// Ticks since the first match began.
    pub tick: u32,
    /// How many matches each has won.
    pub won: [u16; 2],
    /// Ticks since this one was decided, and by whom. By nobody if both went down at once.
    pub over: Option<(u32, Option<usize>)>,
}

impl Duel {
    pub fn new(rules: Rules, mechs: [Loadout; 2]) -> Self {
        let world = rules.world(mechs);
        Self { rules, fresh: Arc::new(world.clone()), world, tick: 0, won: [0; 2], over: None }
    }

    /// What somebody does who does nothing.
    pub fn at_rest(&self, seat: usize) -> Input {
        let mech = &self.world.mechs[seat];
        Input { yaw: mech.aim_yaw, pitch: mech.aim_pitch, ..Input::default() }
    }

    /// Ticks until a match begins.
    pub fn counts_down(&self) -> u32 {
        COUNTDOWN.saturating_sub(self.world.tick)
    }

    pub fn step(&mut self, inputs: [Input; 2]) {
        self.tick = self.tick.wrapping_add(1);
        if self.over.is_some_and(|(since, _)| since >= REMATCH) {
            (self.world, self.over) = ((*self.fresh).clone(), None);
        }
        let still = self.counts_down() > 0 || self.over.is_some();
        self.world.step(&inputs.map(|input| allowed(input, still)));
        if let Some((since, _)) = &mut self.over {
            *since += 1;
            return;
        }
        let [one, other] = [0, 1].map(|seat| self.world.mechs[seat].kills);
        if one.max(other) >= u16::from(self.rules.wins) {
            let winner = (one != other).then_some(usize::from(other > one));
            if let Some(winner) = winner {
                self.won[winner] = self.won[winner].saturating_add(1);
            }
            self.over = Some((0, winner));
        }
    }

    pub fn checksum(&self) -> u64 {
        let over = self.over.map_or(0, |(since, winner)| u64::from(since) << 2 | winner.map_or(1, |winner| winner as u64 + 2));
        let rest = [u64::from(self.tick), u64::from(self.won[0]), u64::from(self.won[1]), over];
        rest.into_iter().fold(self.world.checksum(), mix)
    }
}

fn mix(sum: u64, value: u64) -> u64 {
    (sum ^ value).wrapping_mul(0x0100_0000_01B3).rotate_left(23)
}

/// What the game itself could have sent, whatever did: the rest of the bits mean nothing, and nobody looks straight up.
fn allowed(input: Input, still: bool) -> Input {
    const STEEPEST: i16 = 15_000;
    let look = Input { yaw: input.yaw, pitch: input.pitch.clamp(-STEEPEST, STEEPEST), ..Input::default() };
    if still {
        return look;
    }
    let (move_right, move_forward) = (input.move_right.max(-127), input.move_forward.max(-127));
    Input { move_right, move_forward, buttons: Buttons(input.buttons.0 & Buttons::ALL.0), ..look }
}

/// A number that two copies of the game only share if they play the same way: a few seconds of a fight with as much in
/// it as there can be, and what this crate sends. It takes some hundredths of a second.
pub fn fingerprint() -> u64 {
    let rules = Rules { strikes: Strikes::Parry, ..Rules::default() };
    let mut world = rules.world([Loadout::default(); 2]);
    let mut bots = [Bot::new(1, 0).with_blade(60), Bot::new(2, 0x8000).with_blade(60)];
    for _ in 0..900 {
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
    }
    let items = mech_sim::Slot::ALL.into_iter().flat_map(|slot| slot.choices()).flat_map(|item| item.id.bytes());
    let numbers = Tuning::PARAMS.iter().map(|param| param.get(&Tuning::default()).to_bits() as u64);
    let rest = items.map(u64::from).chain(numbers);
    rest.fold(mix(world.checksum(), crate::wire::VERSION.into()), mix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_match_is_won_and_another_one_begins() {
        let mut duel = Duel::new(Rules { wins: 1, ..Rules::default() }, [Loadout::default(); 2]);
        let forward = Input { move_forward: 127, ..Input::default() };
        for _ in 0..COUNTDOWN {
            let before = duel.world.mechs[0].position;
            duel.step([forward; 2]);
            assert_eq!(duel.world.mechs[0].position, before, "nobody can set off yet");
        }
        duel.step([forward; 2]);
        duel.step([forward; 2]);
        assert_ne!(duel.world.mechs[0].position, duel.fresh.mechs[0].position);
        duel.world.mechs[1].kills = 1;
        duel.step([forward; 2]);
        assert_eq!((duel.over, duel.won), (Some((0, Some(1))), [0, 1]));
        for _ in 0..REMATCH {
            duel.step([forward; 2]);
        }
        assert!(duel.over.is_some());
        duel.step([forward; 2]);
        assert_eq!((duel.over, duel.world.tick, duel.won), (None, 1, [0, 1]));
        assert_eq!(duel.world.mechs[1].kills, 0);
    }

    #[test]
    fn whoever_goes_down_with_the_other_has_not_lost() {
        let mut duel = Duel::new(Rules { wins: 1, ..Rules::default() }, [Loadout::default(); 2]);
        duel.world.mechs.iter_mut().for_each(|mech| mech.kills = 1);
        duel.step([Input::default(); 2]);
        assert_eq!((duel.over, duel.won), (Some((0, None)), [0, 0]));
    }

    #[test]
    fn the_fingerprint_is_always_the_same() {
        assert_eq!(fingerprint(), fingerprint());
    }
}
