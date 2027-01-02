//! What two people fight, at two copies of the game: a duel against each other, or a battle on the same side. Once one is
//! decided, the next begins in the same arena.

use mech_sim::{Army, Bot, Buttons, Input, Level, Loadout, Place, Strikes, Tuning, Vec3Fp, World, fp_int};
use std::sync::Arc;

/// Ticks at the start of each in which nobody can do anything but look round.
pub const COUNTDOWN: u32 = 180;
/// Ticks from the end of one to the next.
pub const REMATCH: u32 = 480;
/// The most full mechs and the most light ones that a side can have. More would take too long to play again within a frame.
pub const MOST: [u8; 2] = [6, 60];
/// How readily the bots of a battle draw their blades, from 0 for never to 100. The levels take some off that.
const EAGER: u8 = 30;

/// What they agree on before it begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    pub place: Place,
    pub strikes: Strikes,
    /// How often somebody has to destroy the other to win a duel.
    pub wins: u8,
    /// The battle that they are in together. Without it they are against each other.
    pub battle: Option<Together>,
}

/// A battle with both of them on the first side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Together {
    /// How many full mechs each side has, with the two of them among those of the first, and how many light ones.
    pub full: u8,
    pub light: u8,
    /// Whether there are relays and siege guns to fight over.
    pub goals: bool,
    /// How well everybody else plays, and how many of the enemy turn to the two.
    pub level: Level,
}

/// What the bots of a battle fly, by side and place in it. Both copies have to have the same: see [`fingerprint`].
pub type Hired = [[Loadout; MOST[0] as usize]; 2];

/// The default mech for each of them.
pub fn nobody() -> Hired {
    [[Loadout::default(); MOST[0] as usize]; 2]
}

impl Default for Rules {
    fn default() -> Self {
        Self { place: Place::default(), strikes: Strikes::default(), wins: 3, battle: None }
    }
}

impl Default for Together {
    fn default() -> Self {
        Self { full: 3, light: 15, goals: true, level: Level::Normal }
    }
}

impl Together {
    /// Whether both have a place in it, and it isn't too much.
    pub fn is_possible(&self) -> bool {
        (2..=MOST[0]).contains(&self.full) && self.light <= MOST[1]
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

    fn world(&self, mechs: [Loadout; 2], hired: &Hired) -> World {
        let (arena, tuning) = (self.place.arena(), self.tuning());
        let mut world = match self.battle {
            None => World::with_loadouts(arena, tuning, &mechs),
            Some(battle) => {
                let mut sides = *hired;
                sides[0][..2].copy_from_slice(&mechs);
                let [ours, theirs] = sides.each_ref().map(|side| &side[..usize::from(battle.full)]);
                let mut world = World::for_battle(arena, tuning, [ours, theirs], battle.light.into());
                world.field(Army::Mixed);
                if battle.goals {
                    world.stake_out();
                }
                battle.level_out(&mut world);
                world
            }
        };
        world.steady_ids();
        world
    }
}

impl Together {
    /// The same as in a battle for one: the enemy spares whoever is a person some of its fire, and of the friends that are
    /// left every other one is better than the rest.
    fn level_out(&self, world: &mut World) {
        world.cover_two(self.level);
        for mech in 2..world.mechs.len() {
            let better = mech < usize::from(self.full) && mech % 2 == 0;
            world.set_level(mech, if better { self.level.next() } else { self.level });
            // Near misses and speed are to make it no harder for the two.
            world.set_rewards(mech, Level::Normal);
        }
    }
}

/// How it stands. Cloning it copies little: the arena is shared.
#[derive(Clone, Debug)]
pub struct Bout {
    pub rules: Rules,
    /// The duel or the battle that is being fought.
    pub world: World,
    /// Who drives each full mech of a battle after the first two. What they have in mind belongs to the fight as much as where
    /// everybody is, or it couldn't be played again.
    minds: Vec<Bot>,
    /// How every one begins.
    fresh: Arc<World>,
    /// Ticks since the first one began.
    pub tick: u32,
    /// How many duels each has won, or how many battles each side.
    pub won: [u16; 2],
    /// Ticks since this one was decided, and by whom: by one of the two, or by a side. By nobody if both went down at once.
    pub over: Option<(u32, Option<usize>)>,
}

impl Bout {
    pub fn new(rules: Rules, mechs: [Loadout; 2], hired: &Hired) -> Self {
        let world = rules.world(mechs, hired);
        let mut bout = Self { rules, fresh: Arc::new(world.clone()), world, minds: Vec::new(), tick: 0, won: [0; 2], over: None };
        bout.make_up_minds();
        bout
    }

    /// Who drives the full mechs after the first two.
    pub fn minds(&self) -> &[Bot] {
        &self.minds
    }

    /// Other bots for every battle, so that the next one doesn't go like the last.
    fn make_up_minds(&mut self) {
        let world = &self.world;
        let mind = |mech: usize| {
            Bot::new(self.tick.wrapping_mul(31).wrapping_add(mech as u32), world.mechs[mech].aim_yaw).with_blade(EAGER)
        };
        self.minds = (2..world.mechs.len()).map(mind).collect();
    }

    /// What somebody does who does nothing.
    pub fn at_rest(&self, seat: usize) -> Input {
        at_rest(&self.world, seat)
    }

    /// Ticks until it begins.
    pub fn counts_down(&self) -> u32 {
        COUNTDOWN.saturating_sub(self.world.tick)
    }

    pub fn step(&mut self, inputs: [Input; 2]) {
        self.tick = self.tick.wrapping_add(1);
        if self.over.is_some_and(|(since, _)| since >= REMATCH) {
            (self.world, self.over) = ((*self.fresh).clone(), None);
            self.make_up_minds();
        }
        // After a battle those who are left go on, as they do in one for one.
        let begins = self.counts_down() > 0;
        let still = begins || self.over.is_some() && self.rules.battle.is_none();
        let mut all: Vec<Input> = inputs.into_iter().map(|input| allowed(input, still)).collect();
        for (mech, mind) in (2..).zip(&mut self.minds) {
            all.push(if begins { at_rest(&self.world, mech) } else { mind.think(&self.world, mech) });
        }
        self.world.step(&all);
        if let Some((since, _)) = &mut self.over {
            *since += 1;
            return;
        }
        if let Some(winner) = self.decided() {
            if let Some(winner) = winner {
                self.won[winner] = self.won[winner].saturating_add(1);
            }
            self.over = Some((0, winner));
        }
    }

    /// Whether it is over, and who has won.
    fn decided(&self) -> Option<Option<usize>> {
        if let Some(battle) = &self.world.battle {
            return battle.winner.map(|side| Some(side.into()));
        }
        let [one, other] = [0, 1].map(|seat| self.world.mechs[seat].kills);
        (one.max(other) >= u16::from(self.rules.wins)).then(|| (one != other).then_some(usize::from(other > one)))
    }

    /// What the bots have in mind isn't in it. Where that differs, they soon do something else.
    pub fn checksum(&self) -> u64 {
        let over = self.over.map_or(0, |(since, winner)| u64::from(since) << 2 | winner.map_or(1, |winner| winner as u64 + 2));
        let rest = [u64::from(self.tick), u64::from(self.won[0]), u64::from(self.won[1]), over];
        rest.into_iter().fold(self.world.checksum(), mix)
    }
}

fn at_rest(world: &World, mech: usize) -> Input {
    let mech = &world.mechs[mech];
    Input { yaw: mech.aim_yaw, pitch: mech.aim_pitch, ..Input::default() }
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

/// A number that two copies of the game only share if they play the same way: a few seconds of a duel and of a battle with as
/// much in them as there can be, what the bots fly, and what this crate sends. It takes about a tenth of a second.
pub fn fingerprint(hired: &Hired) -> u64 {
    let rules = Rules { strikes: Strikes::Parry, ..Rules::default() };
    let mut world = rules.world([Loadout::default(); 2], hired);
    let mut bots = [Bot::new(1, 0).with_blade(60), Bot::new(2, 0x8000).with_blade(60)];
    for _ in 0..900 {
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
    }
    let battle = Rules { battle: Some(Together::default()), ..rules };
    let mut battle = Bout::new(battle, [Loadout::default(); 2], hired);
    // Under way, and with the two of them right over the enemy.
    battle.world.tick = COUNTDOWN;
    for seat in [0, 1] {
        let foe = battle.world.mechs[usize::from(Together::default().full) + seat].position;
        battle.world.mechs[seat].position = foe + Vec3Fp::up(fp_int(60));
    }
    for _ in 0..240 {
        battle.step([0, 1].map(|seat| battle.at_rest(seat)));
    }
    let items = mech_sim::Slot::ALL.into_iter().flat_map(|slot| slot.choices()).flat_map(|item| item.id.bytes());
    let numbers = Tuning::PARAMS.iter().map(|param| param.get(&Tuning::default()).to_bits() as u64);
    let hired = hired.iter().flatten().flat_map(Loadout::code);
    let rest = items.chain(hired).map(u64::from).chain(numbers).chain([battle.checksum()]);
    rest.fold(mix(world.checksum(), crate::wire::VERSION.into()), mix)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::Slot;

    #[test]
    fn a_match_is_won_and_another_one_begins() {
        let mut bout = Bout::new(Rules { wins: 1, ..Rules::default() }, [Loadout::default(); 2], &nobody());
        let forward = Input { move_forward: 127, ..Input::default() };
        for _ in 0..COUNTDOWN {
            let before = bout.world.mechs[0].position;
            bout.step([forward; 2]);
            assert_eq!(bout.world.mechs[0].position, before, "nobody can set off yet");
        }
        bout.step([forward; 2]);
        bout.step([forward; 2]);
        assert_ne!(bout.world.mechs[0].position, bout.fresh.mechs[0].position);
        bout.world.mechs[1].kills = 1;
        bout.step([forward; 2]);
        assert_eq!((bout.over, bout.won), (Some((0, Some(1))), [0, 1]));
        for _ in 0..REMATCH {
            bout.step([forward; 2]);
        }
        assert!(bout.over.is_some());
        bout.step([forward; 2]);
        assert_eq!((bout.over, bout.world.tick, bout.won), (None, 1, [0, 1]));
        assert_eq!(bout.world.mechs[1].kills, 0);
    }

    #[test]
    fn whoever_goes_down_with_the_other_has_not_lost() {
        let mut bout = Bout::new(Rules { wins: 1, ..Rules::default() }, [Loadout::default(); 2], &nobody());
        bout.world.mechs.iter_mut().for_each(|mech| mech.kills = 1);
        bout.step([Input::default(); 2]);
        assert_eq!((bout.over, bout.won), (Some((0, None)), [0, 0]));
    }

    #[test]
    fn the_fingerprint_is_always_the_same() {
        let print = fingerprint(&nobody());
        assert_eq!(print, fingerprint(&nobody()));
        let mut others = nobody();
        let other = Slot::RightHand.choices().last().unwrap().id;
        others[1][2].set(Slot::RightHand, other).unwrap();
        assert_ne!(print, fingerprint(&others), "the bots would fly something else");
    }

    #[test]
    fn a_battle_is_won_by_both_and_the_next_one_has_other_bots() {
        let rules = Rules { battle: Some(Together { full: 2, light: 5, ..Together::default() }), ..Rules::default() };
        let mut bout = Bout::new(rules, [Loadout::default(); 2], &nobody());
        let rest = [0, 1].map(|seat| bout.at_rest(seat));
        assert_eq!([0, 1, 2, 3].map(|mech| bout.world.side(mech)), [0, 0, 1, 1], "the two are on the same side");
        assert!((0..2).all(|seat| bout.world.depth(seat).is_some()), "and both are spared some of the fire");
        let minds = bout.minds.clone();
        bout.step(rest);
        bout.world.battle.as_mut().unwrap().winner = Some(0);
        bout.step(rest);
        assert_eq!((bout.over, bout.won), (Some((0, Some(0))), [1, 0]));
        for _ in 0..=REMATCH {
            bout.step(rest);
        }
        assert_eq!((bout.over, bout.world.tick, bout.won), (None, 1, [1, 0]));
        assert_ne!(bout.minds, minds);
    }
}
