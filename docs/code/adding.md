# Adding things

Every place to touch for something new, in an order that works. Back to the [guide](README.md).

Most of these begin with a new entry in an `enum`. The compiler then names every `match` that has to say something about it, so
these lists leave most of those out, and have what the compiler doesn't tell.

The [rules of the simulation](simulation.md) hold for all of them, and names, shapes and words have to be our own. When it is done, say
what a player should know on the fitting page in `docs/`, and [look at it](testing.md#look-at-it).

- [An arena](#an-arena)
- [A mission](#a-mission)
- [A weapon or a part](#a-weapon-or-a-part)
- [A mech that comes with the game](#a-mech-that-comes-with-the-game)
- [A rival](#a-rival)
- [A light mech](#a-light-mech)
- [A key or a button](#a-key-or-a-button)
- [An option or a setting](#an-option-or-a-setting)
- [A word on the screen, a radio line, a camera shot](#a-word-a-radio-line-a-camera-shot)
- [A sound or a song](#a-sound-or-a-song)

## An arena

In the simulation:

1. A new `Place`, its name, `Place::holds_battles`, and `Place::arena`. It goes in `Place::ALL`, or in `Place::OF_MISSIONS` if only a mission
   goes there.
2. A file in `places` that makes an `Arena` out of blocks and props. A place for duels lists its near side, and
   `Solid::across_the_middle` and `props::both_sides` make the far one, so that nobody starts with the better ground.
3. A hazard is a file of its own with one optional field on `Arena`. Its numbers are a group of the tuning, which counts in the
   checksum only where that field is set.
4. For places with towers or bridges to bring down, `Arena::with_landmarks`.

In the art:

1. The same `Place` in `mech-art`, and the line between the two in `art_of`.
2. A file in `places` with its paint, its sky, its sun and its `raise`, and what only it loads in `Place::own`.
3. Models are made by a script in `art/blender`, which reads the blocks from the simulation's code. New names of
   materials go in `SLOTS` of `kit.py`, and the new file in `export.py`. See [Models and art](../../art/README.md#change-it).
4. Every model and picture is named in the list in `mech-assets/src/lib.rs`. A new material goes in `mech-paints`, with its shader and
   its `MaterialPlugin` in the lists of `mech-paints/src/lib.rs`, and `rehearse.rs` [draws it once while the place loads](drawing.md#freezes). Tests notice if one is missing.
5. If something lies there or falls, such as snow, `Mantle::of`. Mechs and the ground then carry it by themselves.

Around it:

1. Its entry in `showing` in the menu: name, a line about it, where it is seen from, and two pictures that
   [`--tour`](../development.md#the-menu-the-hangar-and-the-way-into-a-fight) takes.
2. The flight there: `Goal::of` in `mech-art`.
3. A hazard should be heard and felt: loudness in `director.rs`, the rumble in `camera.rs`.
4. If there is something to see far off, its scenes in `mech-app/src/background`.
5. [Arenas](../arenas.md).

What makes a good one:

- 45 m clear round both starts. A place for battles needs room for 18 mechs a side.
- Room for an afterburner to run, something to put between you and a shot, and something to stand on.
- Without gravity at least 24 m between any two wrecks, or light mechs get stuck.
- It costs no more to draw than the colony. No more than two lights from far off, and only one of them casts shadows.
- Use `Place::index` for its place in a list. The order in the `enum` is another one.

`cargo test --profile ci -p mech-sim --test places places::` has bots fight in it, `--test enemies battle::` whole battles. In the app, a test wants a model for
every block. A new place also wants a known checksum in `tests/places/places.rs`.

## A mission

A mission is two files with the same name and a line in the campaign:

1. A `MissionKind`, and a `Plan` in `mech-sim/src/mission`: the place, the goals in order, what stands there, who comes, and how hard
   it hits. What it leaves out is as in `USUAL`. Its place is in `Place::OF_MISSIONS`.
2. Rules that only it has go in a file of their own, with a field on `Mission` or `World` that is empty in any other fight. `mission.rs`
   never asks which mission it is.
3. How the scripted `Pilot` flies it, so that tests, balance tables and films have somebody to fly it. Begin with that early: without it nothing
   can be measured.
4. A `Show` in `mech-app/src/mission`: marks, warnings, the end, the camera's moments, the radio, the music, the background. What it
   leaves out is as in `SHOWN`.
5. Its briefing in the menu (`menu/view.rs`) and its place in `ACTS`. `ORDER` in `tests/missions/campaign.rs` has the same order once more.
6. Its story in [Missions](../missions.md).

What the ones that are there have in common:

- Every goal is another thing to do. Nothing to shoot at is only a lot of armor: it moves, opens, turns or has to be reached.
- Nobody appears out of nothing. Reinforcements fly in from 700 m away or come through a door (`arrivals.rs`, `World::door`).
- A large moment is shown: something opens, turns, falls. `cinema.rs` has how. It takes 8 seconds at the most.
- A goal can be lost for a reason that was on the screen.
- What hurts the player goes through `World::counted`, so that the three `counts` of the plan, for easy, normal and hard, set how hard
  it is.

To see how hard it is:

```bash
ONLY=landfall cargo test --release -p mech-sim --test missions campaign::table -- --ignored --nocapture
ONLY=landfall LEVEL=normal COUNT=120 cargo test --release -p mech-sim --test enemies aces::level_table -- --ignored --nocapture
```

The first also says how much harder everything could hit before half of the flights are lost, how long nothing goes on, and how many
hits a target takes. If the pilot never wins, look at where it gets stuck before you change a number. It is usually the pilot.

## A weapon or a part

A part is one entry in `ITEMS`: what it fits, what it weighs, and how it differs from the default in the tuning. Loadouts, saved designs, the
hangar and most tests take it from there. It needs a model, or `Kit` gives it the default's.
A test wants every part to improve something that the hangar shows.

To take a part out of the hangar's lists, wrap its entry in `put_away`. Never delete one: finished mechs, aces and what players have saved
wear it. A test wants at least one of the finished mechs or aces to wear whatever is put away.

A weapon with rules of its own:

1. A `Weapon` **at the end** of its `enum`, since its number is in the checksums, and an entry in `ITEMS`.
2. Its numbers as a group of the tuning, with a line in `counts` in `World::checksum`, so that fights without it stay what they were.
3. **A way out for whoever it is fired at.** A heavy gun glows, flashes, and then its aim stands still: `tell_of` has the times, and
   `tests/weapons/tell.rs` plays a dash on the flash. Whatever is stranger than that says so in `World::alarm`. The
   heavier it hits, the longer the flash: from 0.1 s for plasma to 0.4 s for the rifle.
4. Where it points: `Weapon::points` (whether steepness binds it), `World::aim`, and the end of the drawn barrel as its muzzle.
5. What it does to shields if it isn't a flying shot (`World::meets_a_shield`), to what is built into a mission (`on_what_is_built`), and
   in one hand if it is made for two.
6. How a bot uses it, and how the missions' `Pilot` does. A gun that has to be charged, or that fires once per pull, needs a line in both.
7. How it looks: the shot in flight, the blast at the muzzle and the hit (`shots.rs`, `impacts.rs`). A beam goes in `GUNS` of
   `art/barrels.rs`, which measures that it leaves the drawn barrel.
8. Its bar beside the fight (`entry` in `arms.rs`), its sounds (`sounds_of`), and a line in `SAID` for the hangar.
9. A held gun burns away as the blade is drawn. That works by itself if it hangs from a hand, is no longer than 26 m ahead of it and
   14 m behind, and is in the `HELD` table of the test in `mech-art/src/mech.rs`. Guns point toward -z.

Balance, with the ids of the items:

```bash
ONLY=stampede,thresher cargo test --release -p mech-sim --test weapons loadout::balance_table -- --ignored --nocapture
```

Between 45 and 55 % against the default mech is where most of them are.

## A mech that comes with the game

1. A file in `designs`, and its line in `BUILT_IN` in `design.rs`. The keys for paint and marks are all optional, and have to stay so: players
   have files of their own.
2. If it has pieces of its own: a script in `art/blender`, its model file in the list of `mech-assets/src/lib.rs`, and a line in `APART` in
   `kit.rs`, so that it is only loaded once somebody wears it. A mech whose every piece is made around one idea is also in
   `SIGNATURE` in `design.rs`.
3. Look at it from all sides, in every pose:
   `cargo run --release -p art-viewer -- shot NAME out.png`, with `-back`, `-blade`, `-burns40` and more after the name.
4. If it has a big gun, add it to `art/clearance.rs`, which plays 17 scenes and measures whether an arm goes through the gun.
5. `lineup_table` in `tests/weapons/guard.rs` has the ready-made mechs fight each other.

The pieces of a mech are told apart by name: engines bring all of their petals, shields and fins move by theirs. Copy the names from a
script that makes something alike. In the paint, `heat` glows only with thrust, and `sensor` always. Slow mechs need less `climb_drain`, or they never get up.

## A rival

`git show 3870c6a --stat` is the last but one that was added, start to finish.

1. An `Ace`, and whether they play a mission on hard as on normal (`Ace::in_a_mission`). That is for those who fight from afar.
2. How they fight: a `Manner`, and what they do on top of it in `style.rs`. Everybody has a tell and an opening, so that they can be learned.
3. How they come, what changes at half their armor, and how they leave: `acts.rs`. They have to be on the ground at their place, and
   hold their fire, once they have arrived.
4. Three mechs in `designs/aces`, named `NAME-1.toml` to `NAME-3.toml`. The last is what they come in when they have been beaten twice.
5. Their name and what they say (`billing`), where the camera stands (`entrance.rs`), and dust or lightning (`flourish.rs`). `stays` is how long it looks,
   and has to be as long as what there is to see.
6. Their voice on the radio, and a song, or the common theme in `Theme::of`.
7. [Fighting](../fighting.md#rival-aces).

```bash
ONLY=cinder COUNT=60 cargo test --release -p mech-sim --test enemies aces::aces_table -- --ignored --nocapture      # also battle_table, mission_table
cargo run --release -- --ace cinder --acts --autotest 40 --no-window 1280x720 --shots out --every 6 --only-shots
```

A player as good as the bot should beat them in about 50 to 70 % of duels on easy and 40 to 50 % on hard. Watch the
whole entrance as a film, not a picture of it: most of what goes wrong is between two pictures.

## A light mech

1. A `TroopKind`, what it can do in `troops/kinds.rs`, and its numbers in the `[kinds]` part of the tuning. It warns before it fires, and has a moment in which
   it is easy prey.
2. Its look: a `Build` in `light/land.rs` or `light/flyers.rs`, six small meshes with joints, and one in `light/blocks.rs` for the plain look. How it
   falls is in `light/falls.rs`.
3. Who meets it: `Army` for battles, `foes` in the plan of a mission, or `World::enlist`.
4. `kinds_table` in `tests/enemies/kinds.rs`, and [Battles](../battles.md#enemies-that-nobody-pilots).

## An upgrade for a survival run

A new one should change what it is good to do, and never only raise a number. It touches five places:

- `Upgrade` and its list `ALL` in `mech-sim/src/survival/upgrades.rs`. A run is kept with their names, so a name that was
  in a release stays.
- What it does, in the same file, behind `World::has`. That is false outside of a run, which keeps it out of every other fight.
- Its numbers in the group `survival` of the tuning.
- Its name and its one line in `mech-app/src/survival/words.rs`.
- A test in `mech-sim/tests/missions/survival.rs`, with and without it. Then `survival_table` from the same file says what it does to how far bots get.

## A key or a button

1. An `Act` in `bindings.rs` with its id, name and key, and its button in `BUTTONS` in `pads.rs`. No key may do two things, and a gamepad
   has few buttons left.
2. If it is an order to the mech: a bit in `Buttons`, inside `Buttons::ALL`, which online duels go by.
3. Text never says "press V". It asks for the name of the key (`Controls::names`, `Bindings::label`), since players change them, and may
   have a gamepad in hand.
4. If it is a new move, or changes one: `Move` in `lesson.rs`. A test flies the whole lesson with every mech.
5. [Controls](../controls.md#keys-and-buttons).

## An option or a setting

- What changes the kind of fight goes on `Page::Options`. The page before it has what everybody picks, and stays short.
- What is a matter of taste goes with the settings, and is kept in `garage/`. A scripted run never reads that folder.
- A row with more in it than fits is a `Long` in `strip.rs`.
- Give it a switch on the command line too if it changes a fight, or no script can show it.
- A new screen or bar at the root of the interface needs a `GlobalZIndex`, and never sets its own `display`: `interface.rs` does that to put
  everything away. What has to stay then has a `Cover`.

## A word, a radio line, a camera shot

- **A word in a fight** needs a reason: something has to be done now, or a key won't do what it should. `words.rs` says more. A
  test holds a duel to 20 a minute.
- **A radio line** has at most 88 letters, three short sentences and 7 seconds. It never names a key, a weapon or a kind of enemy, and never repeats the order.
  The words go in `radio/script.rs`, the moment in the mission's `Show`.
- **A shot by the camera** is a `Shot`. It begins with a tick of the simulation, so keep what starts it true for 20 ticks or so. Place the
  camera by what it shows, not by a fixed place, because the fight may stand somewhere else. Then see all of it:
  `--mission NAME --autotest 20 --shots out --every 6 --only-shots`.

## A sound or a song

- A `Sound` goes at the end of its `enum`: its place there seeds its noise, so one in the middle changes all that follow. How loud it
  is, how many play at once and what it turns down is `manner`, and which event plays it is in `director.rs`.
- A song is a `Theme` with a `Score`, and a line in `Theme::of`. What a mission asks of the music is a `Wish`.
- `cargo run --release -p mech-sound --example render -- sounds` writes everything to WAV files, `--example music` the music.
  Tests hold them to loudness and length. Whether it sounds good only an ear can say.
