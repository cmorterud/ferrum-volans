# Rules of the simulation

What a change to `mech-sim` has to keep, and why. Back to the [guide](README.md).

The same start and the same inputs lead to the same fight, to the last bit, on Linux, macOS and Windows. [Online duels](../online.md) send
nothing but inputs, and go back and play some ticks again when the other pilot did something unexpected. Scripted runs, films and most
tests count on it as well. `World::checksum` sums a fight up in one number, and the tests compare it.

## What may be in a tick

- **Only whole numbers.** `Fp` has 16 bits before the point and 16 after. Write `fp_int(3)` and `Fp::lit("0.25")`. Clippy refuses floats in
  `mech-sim`, except in tests and in what reports numbers.
- **No clock, no hash maps, no chance from outside.** Clippy refuses the first two as well. What looks like chance is worked out from
  numbers in the `World`, such as a mission's `dice` or the number of the next shot.
- **No files and no settings.** Whatever a player can choose has to be in the `World` before the fight begins.
- **All that a later tick depends on is in `World`.** Nothing in a `static`, nothing kept by the app. A clone of a `World` has to play on exactly
  as the original does.

## Numbers

- Positions are in meters, speeds in meters a second. `per_tick` makes a speed into a step, `ticks` makes seconds into ticks.
- An angle is a `u16` with 65,536 to the full turn. 0 looks toward -z, and more turns left. `yaw_of` gives the angle of a direction and
  `cos_sin` goes the other way.
- An `Fp` ends at 32,767. The product of two distances of 200 m doesn't fit any more: use `wide_mul` for squares and `sqrt_wide` for the way back.
  Take a share as `mul(x, fp_int(percent) / 100)`, so that nothing large comes up in between.
- `mul` rounds toward zero. The `*` of `Fp` rounds down, which makes one direction a hair faster than the other, so
  use `mul` for whatever has a direction.
- Some ranges are `Fp::MAX` for "any distance". Compare with them, but never add to them or multiply them.
- A number that overflows stops a `dev` or `ci` build and wraps round silently in a `release` one. So test with `--profile ci`, and play once
  with a plain `cargo run` after a change here.
- At full launch a mech moves up to 11 m a tick, and shots go faster. Whatever is thin needs a test of the whole way from the last place
  to this one, not of where somebody ends up.

## The tuning

A number that shapes a fight is a line in `tuning!`: name, default, least, most, step, unit and a line of help. The F2 panel, `tuning.toml`, and the
tests over extreme values take it from there.

- Read a mech's own numbers from `World::tuning_of` or `World::rig`. `World::tuning` has the default mech's, before parts, weight and
  the blade. The numbers of one weapon, such as how much a shield takes, are in `World::rig(mech).weapons[mount]`.
- Rules that can be switched off have a switch in there: `nerve_on`, `commit_on`, `grab_on`, `joust_on`, `topple_on`, `limb_on`, `acts_on`, `parry_on`
  and more. They are 0 by default and in scripted runs, and on for whoever plays. In code, ask what the world says (`World::commits`,
  `World::rewards_nerve`, `World::topples`), since a practice range or a mission can decide it too.
- With `parry_on` at 0 the right button is a sweep, and a blade that is out guards by itself. Nobody who plays has that any more. It
  is there for the known checksums and for scripted runs, so that they stay comparable. `--parry` gives a scripted run what players have.
- Don't change `world.tuning` for the sake of one mission. The menu hands it on to the next fight. Let the mission answer instead, as
  `World::blades_last` does.
- `burn_speed` is also what the tanks of the missions are made for. To make a launch feel faster, use `burn_surge` and `burn_tap`.

## The checksum

- `Mech`, `Projectile` and their like are taken apart by name in `World::checksum`, so a new field doesn't compile until it is added.
- Groups of the tuning only count where they matter: `counts` in there says when, for instance that somebody carries the weapon. A
  group that isn't named there always counts, and so a new number in it moves every known checksum.
- The known checksums are in `tests/rules/determinism.rs` and in the tests of places, aces and some weapons. **The default mech with everything
  switched off has to play as it always did.** A new rule needs a switch, a weapon or a place that it depends on. When one of
  those tests fails and the change wasn't meant for everybody, the change is wrong, not the number.
- When it was meant, put the new number in, and say in the pull request that it moved and why. Look at every one that moved: a change to
  one weapon shouldn't move a fight without it.

## Fights over a network

After any change here, ask these:

1. Does something new in the `World` say whose it is, or whom it is after, by the number of a mech? Then swap it in `World::mirrored`.
   Each player is the first mech on their own screen, and in a battle for two both are on the same side. `cargo test -p mech-sim --test rules mirror::` compares both ways round.
2. Is there a new event that can't be taken back once somebody has seen it, such as a mech or a tower going down? Then it belongs in
   `is_final`, and is shown only once it is certain.
3. Is there a new choice that changes a duel or a battle for two? Then the host decides it for both, in `Rules`.
4. Is there a new button? It has to be in `Buttons::ALL`, or it is dropped on the way.
5. Would two versions of the game disagree without noticing? `mech_net::fingerprint` plays 15 seconds between two bots and four of a battle, and compares,
   along with the names of all parts and the defaults of the tuning. For a change that such a short fight doesn't show, raise `VERSION`.
6. Does it need slow time or a pause? There is neither in a fight over a network.
7. Does it make a tick of a battle dearer? After a late message up to 15 of them are played again within one frame.

Then run `cargo test --profile ci -p mech-net`. Balance can change freely: only two copies of the same version play each other.

## Who is who

- `World::mechs` has the full mechs. Light mechs come after them, and what is built into a mission's place comes last, from
  `World::first_fixture`. Locks, owners of shots and events count through all three, so check `World::is_mech` before you look in
  `World::mechs`, or ask `World::unit`.
- While the light mechs march and shoot, the battle is taken out of the `World`, so `World::first_fixture` is wrong in there. They are
  handed the number they need.
- In a mission, damage to the player goes through `World::counted`. What doesn't is as hard on easy as on hard.
- Whatever a bot does to hurt somebody asks `World::is_harmless` first, or it hurts on a practice range too.

## Ground, and none

- The ground isn't always at 0. Some places have crevasses, decks, ice that breaks, clouds or nothing at all. `Arena::ground_at`
  knows the ground of a place, and `Arena::deck_under` what is above the clouds.
- Whatever moves and can be stood on has to count as ground for the mech on it, or the energy doesn't come back as it should.
- Whatever falls or is thrown has to ask whether the arena has a `space`, where nothing falls.

## Bots

- A bot fills in an `Input`, and knows nothing a player couldn't see. How well it plays is its level, how it likes to fight its `Manner`.
- A style that keeps its mech in one place has to call `stand_firm`, or the bot takes itself for stuck and climbs, or dodges away.
- In space, up is a burst that costs energy. `space::steer` asks for it even for small corrections, so leave it out where a bot only
  has to bend round something.

## Fights are full of luck

Six fights, or even twenty, say nothing about who is stronger. Play 60 or more. A change anywhere shifts every fight after it, so a
scripted run that used to win can lose without being any harder. `random_play_survives_any_tuning` picks numbers by their place in the
list, and so a new one gives it a different game: when it fails, it may have found something old.
