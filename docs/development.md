# Development

How the code is put together, and how to tune, measure, test and package the game. Back to the [README](../README.md).

## Tune it

F2 opens every number that shapes movement, weapons, what breaks, the bot, camera and body motion, live while you
play. PgUp and PgDn go from one section to the next. `bot_fights` at 0 makes the bot hold its fire. The section `dash` has the held dash, how it follows the view (`VIEW`), going up (`UP`), what it does to the aim (`AIM`), the chain into the afterburner (`CHAIN`), the well-timed launch (`BURST`), gliding (`GLIDE`), hot engines (`HEAT`) and what the exhaust does (`EXHAUST`). `dash_level` at 90 keeps dashes level. `dash_swing` is how far the view tips with it. The section `aim` has how steeply a mech can shoot. `gun_kick` is how hard your own guns throw the camera back, and `dodge_ring` how bold the ring is that closes when missiles come. Four effects change the whole picture, and 0 leaves one out: `blast_light` (blasts, shots and beams light up what is around them), `light_rays` (rays from the sun and from big blasts), `speed_blur` (the edges of the picture streak at high speed) and `bent_air` (rings of bent air around blasts, wobbling air behind engines), which is off by default. They fade while frames run late. `background` at 0 leaves out what goes on far from the fight. The section `levels` has what sets the easy and the normal bot apart, and `cover` how much of a battle's fire is meant for you. The section `ice` has how long thin ice holds, and `space` how a mech flies [without gravity](arenas.md#without-gravity): `space_drain` makes flying cost energy, and `space_brake` at 0 lets it drift for ever. The ones
marked `WEIGHT` decide how heavy the mech feels, and the ones marked `AFTERBURNER` decide the launch.
F5 saves what you changed to `tuning.toml`, which is read at the next start. Delete the file to go
back to the defaults.

## Frame times

The top left shows the average, p50, p99 and slowest frame. Every 10 seconds of play, and the whole
run on the way out, are added to `logs/frame-times.csv`. A freeze over 50 ms is printed with the tick
it happened at. Each line also says what was played, the tick near which the slowest frame was, and which share of frames
was late at 60 a second or drawn smaller to keep up. To compare two builds, use the scripted run:

```bash
cargo run --release -- --autotest 30 --no-vsync
```

`--shots FOLDER` saves pictures along the way, stepping one tick a frame so that they repeat.
`--only-shots` with it draws nothing but those pictures, which is far quicker without a graphics card.
`--every 2` with it saves one at every second tick, which makes a film of 30 frames a second, and
`--from 3000` leaves out what comes before that tick.
`--finishes` slows finishing cuts down in a scripted run too, which it doesn't otherwise, so that two runs stay the same tick
by tick. With it `--every` counts frames, and `sound.pcm` in the folder is what is heard with them (48000 a second, stereo, 16 bits).
`--sound` puts that down in any other run too, one tick to a picture.
`--breaks` has your mech shoot down one building of the colony after another, while its rival stands still. Buildings
hold in any other scripted run. With `--topples` it goes from one great tower or bridge to the next instead, in any arena
that has them, and its rival is put where the next one will fall.
`--hews` has it cut down masts, containers and whatever else its blade goes through, one after another.
With `--topples` as well it is put before one great tower or bridge after another, and cuts those.
`--bursts` launches it at one kind of building of the arena after another with its blade out, four seconds for each.
`--set light_rays=0` changes a number of the [F2 panel](#tune-it) from the start, for comparing pictures and frame times.
`--no-window 1920x1080` draws to an image instead, for a machine with a graphics card and no screen.
With `--battle` a bot drives your mech from the first moment.
`--keep FILE` writes down what was fought in a scripted run, and `--watch FILE` shows such a file or a [kept replay](replays.md), with a camera that
changes places every five seconds.

To see what a frame's time goes on:

```bash
cargo run --release -- --profile
```

It opens no window and takes about two minutes. It stops at five moments, from standing still to a mech
blowing up, and times each again with one thing at a time left out: shadows, explosions, half the pixels.
With `--mission whiteout --later 2900` the moments are that many ticks later, for what a mission has toward its end.
It draws at the size the game was last played at. The table is printed at the end and saved in `logs/`.

Two runs on GitHub do this without a machine of your own. The `gpu-profile` label on a pull request does it on a rented
NVIDIA T4 (`tools/gpu-runner/README.md`). `gh workflow run mac-profile.yml` does it on the Apple chip of GitHub's free
Mac, for main, or for a branch with `--ref`. Leave that until after the merge if you can: GitHub runs five Macs at a time
for us, and every pull request needs one to be merged.

A Linux computer without a graphics card can still tell what a frame costs the processor. `scripts/processor_time.sh` runs
one build or several by turns with a driver that draws nothing, in any fight or mission:

```bash
scripts/processor_time.sh ../main/target/release/mech-app target/release/mech-app -- 30 --mission landfall
```

## Make the trailer

```bash
scripts/film/trailer.sh
```

It films 36 scenes in the real game, renders the music and cuts both to a video of 90 seconds, `target/trailer/ferrum-volans-trailer.mp4`.
It needs a graphics card, ffmpeg, Python 3 and about 15 GB of disk. Stop it whenever you like: the next run goes on with the scene it was at.

The scenes are ticks of scripted runs, and a change to the simulation can move them. So it builds the game as it was when the
trailer was cut. `GAME=here scripts/film/trailer.sh` films with the game you have instead, and then every scene has to be looked at again.
`scripts/film/plans` says who flies and where the cameras are in each, `trailer.py` which ticks are shown and in what order.

Without a graphics card of your own, run "Film the trailer" by hand in the Actions tab. It films on the rented NVIDIA T4
(`tools/gpu-runner/README.md`), and the video is the run's `trailer` download, which anyone signed in to GitHub can fetch for two weeks.

## How it is put together

| Path | What it holds |
| --- | --- |
| `crates/mech-sim` | The simulation. 60 ticks a second, fixed-point, no floats, no clocks, no drawing. |
| `crates/mech-net` | A [duel or a battle for two over a network](online.md): what two copies send each other, and how both keep the same fight. No clocks and no drawing, so that tests play it over a bad line in no time. |
| `crates/mech-assets` | The models and pictures, built into the program. They are 700 MB, so they are packed once and not with every change to the look. |
| `crates/mech-paints` | Every material with shaders of its own, and the shaders. Bevy makes a lot of code for each, so they are built once and not with every change to the look. |
| `crates/mech-art` | The look: places, sky and effects, and how the models are put together. It draws what it is told and decides nothing. |
| `crates/mech-sound` | Every sound, made in code, and the mixing. It listens to the simulation and has no audio files. |
| `crates/mech-speakers` | The same mixing as a small program of its own, for the [browser](#in-a-browser). |
| `crates/mech-app` | The game around it, on [Bevy](https://bevy.org): window, input, drawing, and the way to the speakers. |

The same inputs always give the same `World::checksum`, on every machine. `World` can be cloned and
stepped again from the copy, which is what `mech-net` does whenever the other pilot did something else than it took them to do.

The [guide to the code](code/README.md) is the shorter way in: a map, the rules that a change has to keep, and what to do for a new arena,
mission, weapon, mech or rival. Here is each part in detail, with the names of its files.

### The same fight on every machine

- In a fight over a network the player is still the first mech of the world that the game draws, on both sides:
  `World::mirrored` in `mech-sim/src/mirror.rs` swaps the two seats, which in a battle are both on the same side. **Whatever is new in a `World` and says whose it is, by the number of a
  mech, has to be swapped there too.** `mech-sim/tests/rules/mirror.rs` plays fights that way round and compares.
- What can't be taken back once it was seen, such as somebody going down, is only told once it is certain: `is_final` in
  `mech-net/src/session.rs`. A new event of that kind goes in there.
- Two copies only play each other if `mech_net::fingerprint` is the same for both. It comes from a short duel and a short battle, so whatever changes how
  a fight goes changes it by itself.
- In a battle for two the bots aren't sent either. `Bout` in `mech-net/src/bout.rs` has their minds next to the `World`, goes back with both,
  and seeds them by the number of the battle. `cargo run --release -p mech-net --example battle_cost` times what going back costs.
- A number that changes how a mech moves or fights goes in `mech-sim/src/tuning.rs`. The panel, the saved file
  and the tests over extreme values pick it up from there.
- `World::checksum` won't compile until a new `Mech` field is added to it.
- When a change to the simulation is meant, `tests/rules/determinism.rs` has the known checksums to update.
  The two that end in `is_still_what_it_was_when_it_was_approved` play in an arena with no props, and only
  move if movement, the weapons or the bot do.

### The menu, the hangar and the way into a fight

- The menu is in `mech-app/src/menu/`: what it does in `mod.rs`, what is on the screen in `screen.rs`, what is behind that
  in `view.rs`, the rows that are longer than the screen in `strip.rs`, and the settings in `settings.rs`. The game's name is one line, `NAME` in `main.rs`.
- Each place has an entry in `showing` in `menu/view.rs`: its name, a line about it, where all of it is seen from, and two
  pictures in `mech-app/assets/places`. The pictures come from the game, which saves them as `place-NAME.png` while it walks
  through its own menu: `cargo run --release -- --tour FOLDER`. The large one stands in while the place is put up, so it has to
  be taken anew when the place or its view changes. They are JPEGs, 1600x900 and 480x270.
- `--tour FOLDER` also saves every page of the menu, and with `--film` every frame, at 30 a second. With `--no-window 1600x900`
  it needs no screen, and with `--hangar` it only shows the pages of the hangar. With `--campaign` it shows every mission and
  hunt on the campaign's page, and with `--won blowout` or `--won hunt-hush` it wins that one and shows what comes after.
- `--tour FOLDER --online` saves only the pages to [meet somebody online](online.md). `mech-app/src/online.rs` looks for whoever
  `Menu::calls` names, and says in `Told` what the pages show of that. Builds say when their commit was written (`FERRUM_WRITTEN`), so that
  two people with different ones read whose is older. That stands at the same place in every version of a knock (`mech-net/src/wire.rs`).
- `--tour FOLDER --fights` goes from every fight to every other and breaks all that breaks before it leaves. No test draws
  anything, so run this after adding a place or a mission, or anything that outlives a fight: it finds what the next place
  can't cope with. Without a graphics card it takes some hours, best with `--no-window 480x270`; `--flight NAME` beside it
  leaves only the ways from that fight to all others and back.
- Life far from the fight is data: `mech-app/src/background/` has it for each arena, and a mission has its own as `background`
  in its `Show`. A `Scene` says from which goal until which it goes on, and has `Traffic` (ships, trucks, trains, columns of
  mechs along a way), `War` (two far-off sides that trade fire) and `Lights` (which go out one after the other when it ends).
  The models to pick from are in `mech-art/src/background/models.rs`. All of it is two meshes that the graphics card moves
  by itself, the simulation knows nothing of it, and tests see to it that none of it comes to where people fight. `--set
  background=0` leaves it out.
- While a fight is put up, the flight to it is shown: `mech-art/src/voyage/` has what is flown to and the camera, and
  `mech-app/src/voyage.rs` when it is shown and when it is over. A new place needs a line in `Goal::of`. To see one from the
  menu to the landing: `--tour FOLDER --flight NAME --film`, with an arena, `ARENA-battle` or a mission as its name. Pictures of
  the flight alone are quicker: `cargo run --release -p art-viewer -- flight FOLDER NAME 1.0 3.3`, with the seconds to look at.
- Nothing may hold the game up while it flies. So whatever takes long to work out for a place goes through `Workshop::later`,
  and the log says after each flight how many of its frames were slow.
- The editor is in `mech-app/src/editor/`. `figures.rs` has every number it can show, and how much each has to change before anybody
  would notice. `sums.rs` makes the five bars, the types and the line about each part out of those. A new part needs nothing there. If
  its numbers don't tell what is special about it, or it is a weapon, give it a line in `SAID`. To read all that is said:
  `cargo test -p mech-app all_that_is_said -- --ignored --nocapture`. `mech-art/src/kit.rs` decides which model each part gets.

### Parts, weapons and aim

- How steeply a weapon can point is in `mech-sim/src/stature.rs`, and a new weapon has to say there whether it points at all. How a
  mech bends and turns its arms to do so is only drawn: `mech-art/src/aim.rs` works it out from the place that `World::points_at` gives.
- A burning beam always leaves the end of the drawn barrel and runs along it, through recoil and turns: the arms lay the gun along
  what the simulation burns (`Combat::burns`), and the light is drawn from the muzzle down the barrel (`line_of`). A test plays every
  beam weapon with its real models and measures both: `cargo test -p mech-app every_beam -- --nocapture`. A new one goes into `GUNS`
  in `mech-app/src/art/barrels.rs`. While a beam burns, its mech can look anywhere but not turn its body more than 40 degrees
  from it, unless it goes steeply up or down (`Mech::held_by_a_beam`).
- Parts and weapons are in `mech-sim/src/parts.rs`, each with its weight and what it changes in the tuning. Read a
  mech's own numbers from `World::rig`: `World::tuning` has only the default's.
- Who loses an arm is up to `mech-sim/src/limbs.rs`. `World::take_arm` tears one off whatever holds otherwise, for a mission that needs
  it, also from an ace who is on the way out. A mech that only appears with one arm has that in `Mech::lost`. `mech-art/src/limbs.rs` cuts the
  upper arm, throws off what was below, and leaves a stump on the mech. `mech-app/src/limbs.rs` goes between the two.

### Arenas

- An arena is a list of blocks, props, and what is dangerous: vents or molten metal. It can have lanes, which carry a mech along. With a floor below 0 (`Arena::with_floor`) its ground is made of
  blocks too, and has holes between them. Thin ice is a prop, and its rules are in `mech-sim/src/crust.rs`. The colony's is in `mech-sim/src/arena.rs` and each other place
  has a file in `mech-sim/src/places`. Its look is in `mech-art/src/places`. A new one goes in both, and in
  `Place::ALL`, and the tests then make bots fight in it. `Place::own` in `mech-art/src/places/mod.rs` lists the models
  and pictures that only it needs, which are loaded when a fight goes there, and `paint` there has its materials.
- An arena without gravity has a `Space` (`mech-sim/src/space.rs`): its edge, and how bots and light mechs find
  their way round the wrecks. A block that lies at an angle belongs to a `Hulk` (`mech-sim/src/hulks.rs`). `mech-app/src/wrecks.rs`
  has the same for the camera and for what hits leave behind.
- What breaks is listed in `mech-sim/src/props.rs`. The simulation only knows that a prop is whole or
  gone. The pieces are drawn by `mech-app/src/props.rs`, and nothing in the fight depends on them. What a blade cuts
  is drawn by `mech-app/src/hewn.rs`: it cuts the model itself where the blade went, on other threads, at most ten at once.

### Bots, rivals and battles

- The bot (`mech-sim/src/bot.rs`) fills in the same `Input` as a player, so it can't cheat. `World::set_level` says how well it
  plays (`mech-sim/src/level.rs`): the numbers of the lower levels are the `[levels]` part of the tuning, and hard has none, so
  the known checksums are those of a hard bot.
- An ace (`mech-sim/src/aces.rs`) is the same bot with a `Manner` (`mech-sim/src/style.rs`): how far off it stays, how it launches,
  when it shoots. Nobody's manner is the plain bot, to the last bit. For another ace add one to `Ace`, a manner, mechs in
  `designs/aces` and a `Billing` in `mech-app/src/aces.rs`. The tests in `mech-sim/tests/enemies/aces.rs` then hold it to what all of
  them have to be: different from the bot, and possible to beat in every mech. `World::cast` puts one in any fight.
  How they come, change and leave is in `mech-sim/src/acts.rs`, the looks at that in `mech-app/src/entrance.rs`, and the dust and
  lightning in `mech-app/src/flourish.rs`. A mission that shows its rival arrive by itself calls that shot `rival`.
  Hush's lamps, and who gets up again in a hunt, are in `mech-sim/src/hunt.rs` (`World::hunt`), and `mech-app/src/lines.rs` draws the
  lamps and their lines. Where they stand and where Hush waits is made for the glacier.
- A battle is a `World` made with `World::for_battle`. Only full mechs take an `Input`. The simulation moves the light ones by itself, in
  `mech-sim/src/troops.rs`, and their numbers are the `[battle]` part of the tuning. `World::unit` tells about either kind by one
  number, with the full mechs first: that is what a lock, a shot's owner and an `Event` hold, so check `World::is_mech` before
  looking in `World::mechs`. They are drawn by `mech-app/src/light.rs`, six small meshes each. Skate, Garfish and
  Grouper never stand on the ground, so `light/flyers.rs` holds them in the air and brings them down.
- What a kind of light mech can do, its size, armor and gun, is in `mech-sim/src/troops/kinds.rs`, with the numbers in the `[kinds]`
  part of the tuning. `World::enlist(index, kind)` makes a light mech one of another kind, before the fight begins or later, and it stays
  that when it comes back. A mission lists its own in `foes` of its plan. To balance
  them: `cargo test --release -p mech-sim --test enemies -- --ignored --nocapture kinds::kinds_table`, which has one, three and ten of each
  shoot at somebody who stands, moves or dodges. How each looks is in `mech-app/src/light/land.rs` and `flyers.rs`, with the joints
  of `art/blender/land.py` and `flyers.py`, and in `light/blocks.rs` for the plain look.
- Who may aim at the player of a battle is up to `mech-sim/src/cover.rs`. It does nothing until the app calls `World::cover`, so duels,
  missions and battles between bots know none of it. `World::on_course` and `World::heavy_at` in `threat.rs` say what is about to
  hit a mech. `mech-app/src/heed.rs` makes shots bright or dim by the first, and `targeting.rs` draws the arrows by the second.

- What a battle is fought over is a `Contest` in `mech-sim/src/contest.rs`, which `World::stake_out` sets up once both sides have all they bring. Without that call
  there is none, so the plain battles and their checksums know nothing of it. Its numbers are the `[goals]` part of the tuning. It looks for open ground in the arena by itself,
  so a new place needs no list. `contest/errands.rs` sends bots and squads out, once every half second for a whole side, and `bot/errand.rs` and `troops/sent.rs` have
  them go there. The cells of a gun are fixtures, like the guns of a base. In the app `stakes.rs` draws all of it, from the models of
  `art/blender/stakes.py`, and `goals.rs` has the row at the top, the line and the marks.
  `FIGHTS=8 PLACE=forge cargo test --release -p mech-sim --test enemies goals::goals_table -- --ignored --nocapture` plays battles between bots and lists how often each thing happens.

### Missions

- A mission is a `World` made with `World::for_mission`. Each has two files of its own. `mech-sim/src/mission/<name>.rs` has its
  `Plan`: a place, a start, what stands there, the goals to reach one after another, and what only this mission sets up, does at a
  goal or can be lost by. It also says who the rival is, who `leads` the other side where the rival comes as a friend, and how much of a hit counts on easy and normal. `mech-app/src/mission/<name>.rs` has its `Show`: what the screen says under the order, the marks, the bar
  at the top, and how long its end is looked at. What either leaves out is as in `USUAL` and `SHOWN` in the `mission.rs` beside that
  folder, which run all of them and never ask which one it is. Another mission is a new `MissionKind`, these two files, and its
  place among the others in `ACTS` in `mech-app/src/campaign.rs`. That file also has the hunts (`HUNTS`) and which win crosses
  out whom (`LIST`, and `UNTOLD` for those who aren't of the eight), keeps what the player has done, and sends one `MissionWon` each time a mission or a hunt is won: how it went,
  whether it was the first time, and which marks are new. Whatever comes of a win goes by that. Which win
  opens which mech is the table `PRIZES` in there, and with `LOCKED` off all of them are there from the start. `par` in a mission's `Show` is the time to be fast in. Guns and
  what else a base has are in `mech-sim/src/fixtures.rs`, and count as units after the light mechs, from `World::first_fixture`. Its
  place is not in `Place::ALL`. `Pilot` flies one by itself, for the tests and for `--mission landfall --autotest 120`. The app draws
  the guns in `fortress.rs` and their beams in `barrage.rs`.
- What the fortress of landfall stands on is in `mech-sim/src/beacon.rs`: the dynamos, whose quarter each one feeds, the braces,
  the gate. Who holds the sea and the base besides its guns, and when each of them comes, is in `beacon/watch.rs`. `mech-app/src/beacon.rs` draws how that comes apart, and the lighthouse going over. Nothing the lighthouse does as it falls
  is known to the simulation but when it breaks, lands and splashes, which the sounds need too.
- Moments that the camera shows by itself in a mission are in `mech-app/src/cinema.rs`. A mission's file gives a `Shot`: its name, how
  long it lasts, whether the player flies on, and where the camera is at every second of it. The mission's `Show`
  names it as its `moment`. It begins with a tick of the simulation, so it is the same in every run. While one is on nothing hurts the
  player, and Enter ends it, or Space if they have their hands off. Look at one with `--mission aftershock --autotest 7 --shots
  FOLDER --every 12 --only-shots`.
- What is said over the radio in a mission is in `mech-app/src/radio/script.rs`, all of it, with who speaks how at its top. When it
  is said is up to the mission: its `Show` has a list, `radio`, of `call(when, lines)`, where `when` looks at a `Scene`: which goal it
  is and for how long, how many targets are left, how much armor the rival has. Each is said once, as soon as there
  is room for it within `waits` seconds, and lines of a rival who isn't in the fight are left out. `radio.rs` finds that room.
  `MISSION=landfall cargo test -p mech-app what_is_said -- --ignored --nocapture` flies one without drawing it and writes down what
  was said and when. A new speaker is a `Voice`. Nobody has a voice yet: what is heard is made of syllables without words, `Sound::Murmur`.
- The ship of perigee stands still and the planet comes closer. `mech-sim/src/fall.rs` knows how high it still is and which of its
  sections have broken off, and `great_shot.rs` has the last shot. `mech-app/src/great_cannon.rs` puts its cannon into the mech's
  hands (`Drive::finisher` in `mech-art/src/mech.rs`). `mech-app/src/descent.rs` hands the rest to
  `mech-art/src/places/gravamen.rs`, which moves the sections, the fire of the engines and the sky. `firestorm.rs` beside it is the fire that rolls through the hall. `reentry.rs` beside it has what the air does: metal
  that glows where the wind meets it, flames torn off it, and the fire that streams past the player.
- The duel of flashover is a mission as well. `mech-sim/src/blaze.rs` has how the halls burn and what comes down when, and
  `fencer.rs` how a bot fights where there is nothing but blades; their numbers are the `[blaze]` part of the tuning.
  `mech-app/src/candlemas.rs` tells `mech-art/src/places/candlemas.rs` where everything is, and has the three moments that the
  camera shows by itself. What goes on around the two, and how the last hall opens, is in `candlemas/aboard.rs`: the crew, the lifts,
  the boats and the ship that was with them. Each hall has its own paint (`TONES`) and its own light (`MOODS`). All of the fire, smoke and embers is one
  material, `shaders/blaze.wesl`. To balance it: `cargo test --release -p mech-sim --test missions -- --ignored --nocapture flashover::how_it_goes`,
  with `LEVEL=Easy` or `SET="hall_time=60 duel_rival=70"` in front.
- The wind of blowout is in `mech-sim/src/gale.rs`: how hard it pulls where (`flow`), what it does to whoever is in it (`carry`),
  gusts, wreckage, the cables that whip back and the doors. `tower.rs` has the tower that falls and can be ridden. Its numbers are the `[gale]` part of the tuning, and nothing of it runs in any other fight. The
  place is `mech-sim/src/places/bulkhead.rs`. `mech-app/src/outrush.rs` tells `mech-art/src/places/bulkhead.rs` what is open, cut
  and flying, and has the camera's moments. Scraps and streaks are one mesh that `shaders/gust.wesl` moves. The street life is in
  `mech-art/src/places/evening.rs`: cars, a tram, windows that go dark and lifeboats, which nobody can touch. To balance it: `cargo test --release -p mech-sim
  --test missions -- --ignored --nocapture blowout::how_it_goes`, with `RUNS=24` or `SET="air_speed=60 wreck_gap=1"` in front.
- The rocket of liftoff stands still and the ground, the clouds and the stars go by. `mech-sim/src/launch.rs` has its stages, its hull,
  the chase and all that comes for it, with the numbers in the `[launch]` part of the tuning. `mech-app/src/abroad.rs` draws the war
  behind it. `mech-app/src/liftoff.rs` has the shots that the camera takes by itself, and tells
  `mech-art/src/places/spaceport.rs` how high it is and what burns, and `shaders/ascent.wesl` paints the sky for every height. To balance it:
  `cargo test --release -p mech-sim --test missions -- --ignored --nocapture liftoff::how_it_goes`.
- The fortress of aftershock moves, with everything on it. `mech-sim/src/giant.rs` has its frame, its legs, and what each step and
  each heave does; `maw.rs` beside it has its main gun, and `places/outskirts.rs` its blocks as seen from the middle of its main deck, and the town. A mech near its
  hull moves in the hull's frame, so its decks are like any others. `mech-app/src/ostinato.rs` tells
  `mech-art/src/places/outskirts.rs` where all of it is between two ticks, raises its dust and smoke, and has the moments that the camera shows by itself; `maw.rs` there draws
  the gun's beam and what that does to the town. The blast it ends in is
  `mech-art/src/places/fireball.rs`: solid skins with holes and not see-through clouds, so the largest of them covers the screen
  about once. To balance the mission: `cargo test --release -p mech-sim --test missions -- --ignored --nocapture aftershock::how_it_goes`, with
  `SET="ankle_armor=1200 maw_damage=200"` in front.
- The station of breakaway is `mech-sim/src/places/halyard.rs`, and what a blade does to it is `rend.rs` there: the lines it can go
  along, what is cut of them, and how the arm goes to pieces. The first `LEGS` of the lines are one after
  another, and the four round the neck a ring. `draw_near` pulls a blade to the nearest line, `drag_on` takes it along and round the
  bends, and `chase_the_blade` keeps the rival ahead of it. Once the arm is free it is the arm that stands still, also
  as it rolls over, and `mech-art/src/places/halyard.rs` moves the rest of the station and the sky. The trench is open from the start, under a lid of hull that
  `shaders/rend.wesl` takes away where it is cut, so cutting makes no new shapes. `mech-app/src/halyard.rs` tells it what is cut, and
  has the sparks, the blasts, the moments that are only watched and the view at the end. What goes on around it all is
  `halyard/life.rs` beside that. To balance it:
  `cargo test --release -p mech-sim --test missions -- --ignored --nocapture breakaway::how_it_goes`, with `LEVEL=Easy` or
  `SET="wreck_time=90"` in front.
- The dead fleet of umbra is `mech-sim/src/places/umbra.rs`, and what the cannon does is `gnomon.rs` there: when it fires, which wreck
  shades whom, what burns away, and the one shot from the seat. The scripted pilot's way through it is `prowl.rs`.
  `mech-art/src/places/umbra.rs` has its light: the cone is one shape, and `shaders/flood.wesl` adds up what lies along each line
  of sight. The one light that casts shadows is turned to come from the cannon while it fires, so the shadows on the wrecks are the
  true ones. `mech-app/src/umbra.rs` tells it all that, and has the sparks, the four shots of the camera and the view from the seat.
  To balance it: `cargo test --release -p mech-sim --test missions -- --ignored --nocapture umbra::how_it_goes`, with `LEVEL=Easy` or
  `SET="gnomon_rival=30"` in front.
- The way down in freefall is `mech-sim/src/drop.rs`: how fast a shell falls at which height, the waves of flak, when it can be
  left and what it strikes, the alarm, and the carrier. The player's mech really is that high up, so nothing is drawn far from
  where it is. The light mechs of the base sleep (`Troop::sleeps`), and after the alarm they get up row by row. The place is
  `mech-sim/src/places/cantonment.rs`. `mech-app/src/freefall.rs` tells `mech-art/src/places/cantonment.rs` how high up it is, and
  has the three scripted shots. The other shells share one mesh and one material, and `shaders/plunge.wesl` paints Earth, the clouds
  and the sky for every height. To balance it: `cargo test --release -p mech-sim --test missions freefall:: -- --ignored --nocapture`, with
  `ONLY=default` in front for one mech only.
- The last duel is `mech-sim/src/plunge.rs`: how far down the two are, what each half of it allows, and the moments in which
  nobody has the stick, where it moves both of them itself. All of the fire is painted on the sky (`shaders/karman.wesl`), so it
  is always behind the two and costs no more the more of it there is. `mech-art/src/places/karman.rs` has the light, the wreckage
  and the thin fire round each mech, and `mech-app/src/plunge.rs` the cameras, the slow time, the words and the end. To balance
  it: `cargo test --release -p mech-sim --test missions -- --ignored --nocapture last_light::how_it_goes`, with `LEVEL=easy` or
  `SET="plunge_open=70"` in front.

- The bunker of whiteout has no armor, and its mission is no part of an act: it is one of the `BONUS` in `mech-app/src/campaign.rs`. `mech-sim/src/whiteout.rs`
  has who waits under the snow, what hangs from the fronts, and the three shots. `bunker_target` says what there is to hit at any moment, and only
  where a shot ends counts. The city is `mech-sim/src/places/hearthside.rs`. `mech-app/src/blizzard.rs` tells `mech-art/src/places/hearthside.rs` how the
  storm goes, and has its powder and steam, the four shots of the camera and the words that flash up. The snow on the ground is one mesh that is higher the deeper it lies. `shaders/snow.wesl` lowers it by what
  was swept away there, which `mech-art/src/mantle.rs` keeps for every place. Everything in the air is one mesh of dice, in `shaders/flurry.wesl`, and the shield with its patch, its eye and its cracks is
  one ball, in `shaders/shield.wesl`. To balance it: `cargo test --release -p mech-sim --test missions -- --ignored --nocapture whiteout::flights`.
- The sea of slackwater is two things. What water does to whoever moves in it is `mech-sim/src/water.rs`, and holds in every arena that is made with `under_water`.
  The mission is `mech-sim/src/deep.rs`: the submarine and its course, its rings of sound, the torpedoes, the mines and the charges. `would_meet` says whether a
  mine that is let go now meets the submarine. The marks, the music and the scripted pilot all go by it, and a test lets hundreds of mines go to see that it is true.
  The harbour is `mech-sim/src/places/keelrest.rs`. `mech-app/src/undersea.rs` tells `mech-art/src/places/keelrest.rs` how things stand, and has the bubbles, the shakes, the words that
  flash up and the shots of the camera. What changes on all surfaces at once (the rings, where the submarine is, which lamps burn, what lives down there and lights up) goes to
  `shaders/seabed.wesl` in a few spare rows of the picture that `mech-art/src/mantle.rs` keeps of the ground, so it costs no lights. `fx.drowned` turns smoke and fire into hollows,
  steam and bubbles. To balance it: `cargo test --release -p mech-sim --test missions -- --ignored --nocapture slackwater::flights`, with `MECH=`, `LEVEL=` or `SEEDS=` in front.

### What is seen in a fight

- In the detailed look every hit leaves a scar. `mech-art/src/scars.rs` keeps them, by part on a mech
  and by place on the colony, and the surface shaders draw them, so they cost nothing where there are
  none. `mech-app/src/strikes.rs` reads what the simulation says was hit, and `mech-art/src/impacts.rs`
  says what flies when each weapon strikes each kind of surface.
- Snow, ash, sand and water lie on mechs and on the ground. `Mantle::of` in `mech-art/src/mantle.rs` says what each place has, and the
  file keeps how much of it there is on each part of each mech and, where the place has a map, on each meter of the ground. All of
  that is one picture. `mantle.wesl` reads it for the surface shaders, so it adds no meshes and no layers. `mech-app/src/mantle.rs`
  says what shots, jets, blades and feet do to it and lets loose what comes off. A ground with a shader of its own reads the map
  with `swept_in`. None of it is known to the simulation.
- The readouts of a fight have the letters of the menu. `small` and `loud` in `mech-app/src/hud.rs` give them their size and shadow, and
  text that names no face gets the narrow one of `letters.rs` by itself. Numbers in columns want `letters::typed`. Orders and what else a
  mission says stand in one column at the top (`mission.rs`), so that nothing lies over anything else, and what to do at once is
  picked in `words.rs`, a mission's own `cries` first.
- The weapons beside and over the bars are `mech-app/src/arms.rs`. `entry` there says what is to be seen at each place: a name, a key,
  how full its bar is, and whether it is ready and would tell.
- Every word over a fight is picked in `mech-app/src/words.rs`, which also says what deserves one. It keeps words from flickering, and
  a test holds a duel to 20 a minute. `cargo test -p mech-app words_a_minute -- --ignored --nocapture` lists them. The orders of a
  mission are in its plan, and a reminder of a forgotten weapon in `arms.rs`.
- Shots, smoke and explosions are not entities. `mech-app/src/combat.rs` writes them all into two
  meshes each frame.
  What a shot looks like in flight, and what it leaves in the air, is `mech-app/src/shots.rs`. A missile that commits to where
  it is going flashes, and `closing_in` draws the ring that shuts when a dash works best. What leaves the muzzle is
  `Impacts::fire` in `mech-art/src/impacts.rs`, how the arm and the body take the kick is `Mech::recoil`, and how the camera
  does is `kick_of` in `mech-app/src/camera.rs`.
- Which way everything on a mech should blow is `exhaust` in `mech-app/src/animate.rs`, and `reclines` there says how far the
  body lies back for it. `aim_engine` in `mech-art/src/mech.rs` swings each engine as far toward it as its mount lets it,
  `mech-art/src/puffers.rs` finds a place for the thrusters on any shoulder, and `Spray::engines` in `mech-art/src/moves.rs`
  draws the jets, brighter the better a nozzle points.
- What can be brought down whole is a `Landmark` (`mech-sim/src/topple.rs`, all of it): some of an arena's blocks, and whether they
  topple or drop. `Arena::with_landmarks` picks them, by where they stand. `mech-app/src/topple.rs` moves their models along
  with `World::wear` and `Ruins::toppling`, whole, so any arena whose blocks have a model each can have them, and draws the marks
  on the ground. A test holds each of them to have room to fall most ways.
- Who holds whom is `mech-sim/src/grab.rs`, all of it: the hit, the drag, the throw and the ways out. `World::drive_through` in
  `holes.rs` opens a hole as wide as a mech in front of the one who is dragged. What is seen of it is `mech-app/src/grab.rs`, and the
  stances are `REACH`, `GRIP`, `HURL` and `LIMP` in `mech-art/src/mech.rs`.

### Survival runs

- Everything about a run is in `mech-sim/src/survival.rs`. A `RunStage` is one fight of a run: which run (`seed`), how many were won before it, the level, and
  what is carried. It is all that it takes to begin that fight, here and after the game was closed. Where a fight is, what it asks for and what there is to
  pick after it all follow from the seed, with no other chance in it.
- What can be picked up is in `survival/upgrades.rs`. The rest of the simulation calls its functions where something happens (`fells`, `chills`, `feed_on`),
  and each begins with `World::has`, which is false for everybody but the player of a run. So **no upgrade can reach another fight**. A new one is a line
  in `Upgrade::ALL`, what it does in there, its numbers in the tuning (group `survival`), its words in `mech-app/src/survival/words.rs`, and a test in
  `mech-sim/tests/missions/survival.rs`.
- `mech-app/src/survival/mod.rs` keeps the run in `garage/survival.toml` in the tick a fight ends, and `menu/screen/run.rs` draws its pages. Behind the
  cards the next arena is already put up, and the flight there covers what is left to load, as on the way to any fight.
- `COUNT=40 LEVEL=normal cargo test --profile ci -p mech-sim --test missions survival_table -- --ignored --nocapture` has bots fly whole runs and prints how
  far they get. `--survival 7:4:remora,husk` goes right into the fourth fight of run 7 with these two, and with `--tour` through all pages of a run.

### Replays

- A replay (`mech-app/src/replay/tape.rs`) is how a fight began and what every mech did in each tick, bots included, so it doesn't matter to it
  how a bot thinks. `Recorder` writes that down from `sim::step`, about twenty bytes a tick for a duel. **Whatever else the app does to `World` in a fight
  has to go on the tape as well**, as a `Change` or a mark, or the fight comes out differently. The tests in there fight every kind of fight
  and every ace again and compare each tick.
- Before one is shown, a second copy of the fight goes through all of it (`Plays` in `replay.rs`). It compares a sum each second with the one that
  was written down, which is how a replay from another build is noticed, and leaves a copy of the world every two seconds, from which jumps start.
- After a jump the message `Leapt` says what broke and burst before that moment. **Whatever keeps something about a fight that isn't in `World`
  has to listen to it**: scars, broken props, the scenery that is gone.
- `booth.rs` has the cameras and the keys, `bar.rs` the bar at the foot of the screen, `shelf.rs` the files that are kept.
- What only makes sense for somebody who fights asks `sim.is_replay()` and stays away: records, wins, the level and the rules of the next fight.

### Sound and music

- **Music** is in `mech-sound/src/music`, and it is made in code as well. `score.rs` has what is played: chords, melodies and
  drums as patterns, one `Score` for each `Theme`. `band.rs` has the instruments, and `tape.rs` plays a score through once, on a
  thread of its own while something else loads, into seven layers that fit on top of each other. In a fight `player.rs` only turns
  those up and down, which costs about 0.4 % of a processor core. What comes in does so on the first beat of a bar, what goes waits for the end of
  a phrase, and a fight starts the theme from its first bar. `conductor.rs` listens to the simulation and says how heated it is: 0 for
  nobody near, 1 for somebody who hasn't fired yet, 2 for a fight, 3 for near misses, great speed and armor that is nearly gone.
  A new song is a `Theme`, a `Score` with its `Song`, and a line in `Theme::of`.
  A mission asks for more than that with `music` in its `Show`: how heated it is at least and at most, and how many seconds are
  left until something comes down. All of it leads up to that and stops right before. `sound/wish.rs` has the words for it, and
  `cargo test -p mech-app what_the_music_does -- --ignored --nocapture` writes down what it does in a flight of each mission.
  The twelve rivals and the final duel have songs in place of a theme, each in a file of its own in `songs`, with its own number of
  bars, beats, instruments and last words. Below a heat of 2.4 a song winds itself up for as long as that takes, and it opens on
  whatever moment takes it past that. With a rival that is when half of their armor is gone, and it stays open for as long as both
  stand. A line is written as notes and sixteenths with the vowel to sing (`7:4A 5:2 _:2 |`), and `songs/mod.rs` has the words for
  who takes it: one voice, a crowd, or the fiddle, whistle, trumpet, machine, whistling lips and bagpipe of `solo.rs`. `singer.rs` is the voice, which has no
  words: a throat that opens and shuts, and rings whose pitch moves as a mouth does. A mission asks for a song that isn't its
  rival's with `Wish::plays`, and with `Wish::soon` a while before, since it takes a few seconds to work out.
- A sound is a few layers in `mech-sound/src/bank.rs`, and `manner` there says how loud it is, how many may
  play at once and what it turns down. `director.rs` says which event plays it: a new weapon gets its two
  sounds in `sounds_of`. Engines are in `engine.rs`, since they never stop.

### Commands

```bash
cargo test                                          # the simulation, headless, and the app's own logic
cargo clippy --all-targets -- -D warnings
cargo run -p mech-sim --example movement_report     # what the tuning adds up to, in seconds and metres
cargo run --release -p mech-sound --example render -- sounds   # every sound, the engines and a minute of a fight, as WAV files
cargo run --release -p mech-sound --example music -- music     # the music, from calm to its height; --layers for each part, --only Volans for one theme, --fight for a fight to it
cargo test --release -p mech-sim --test weapons loadout:: -- --ignored --nocapture  # how each part and weapon fares against the default
cargo test --release -p mech-sim --test enemies level:: -- --ignored --nocapture    # how a player who forgets a weapon fares against each level
cargo test --release -p mech-sim --test enemies aces:: -- --ignored --nocapture     # how often each ace loses, in each mech and on each level
cargo test --release -p mech-sim --test enemies aces::level_table -- --ignored --nocapture   # how often a simple pilot wins each mission on each level
cargo test --release -p mech-sim --test missions campaign:: -- --ignored --nocapture   # how hard, how long and how quiet each mission is, in the mechs that are there by then
cargo test --release -p mech-sim --test enemies battle:: -- --ignored --nocapture   # how battles between bots go, and what a step of one costs
cargo test --release -p mech-sim --test enemies crowd:: -- --ignored --nocapture    # how a player fares in a battle: far out, beside friends, alone in the middle
cargo test --release -p mech-sim --test moves grab:: -- --ignored --nocapture     # how often bots grab each other, and what that does to who wins
cargo test --release -p mech-sim --test places topple:: -- --ignored --nocapture   # how often towers come down on somebody, and what that does to who wins
cargo test --release -p mech-sim --test weapons combat:: -- --ignored --nocapture   # when a dodge works, how bots fare, what 5,000 shots cost
```

Fixed-point math and the basics of the sound are adapted from `calculus-belli` and the gamepad sticks from `bellum-magnum`, both by
the same author and under the same license. The menu's letters are
[Saira Stencil One and Saira Condensed](https://github.com/Omnibus-Type/Saira) by Omnibus-Type, under the Open Font License, which is
next to them in `crates/mech-app/assets/fonts`. The signs on a PlayStation controller, which those lack, are in `PadSigns.ttf` beside them. It is our own, and
`tools/fonts/pad_signs.py` makes it.

## Checks on a pull request

`.github/workflows/ci.yml` tests the simulation and the app on Linux, macOS and Windows, lints both
the game and the art viewer, and checks formatting. Its last job, **Merge gate**, passes only when all
the others did, so it is the one check to require on `main`. Built libraries are cached: a pull request
starts from what `main` last built, and only a change to `Cargo.lock` or `vendor` compiles any of Bevy again.

The jobs run side by side. The simulation's longest fights, listed in `.github/long-fights.txt`, are played apart from its
other tests: before a merge on Linux only, on `main` after it on all three. `.github/test-simulation.sh short` or `long`
runs the same here, with [cargo-nextest](https://nexte.st) installed. `cargo test` runs everything without it.

The badges in the README read most of their numbers out of the code on `main`. The lines of code are counted by `scripts/lines_of_code.sh`:
`.github/workflows/badges.yml` runs it after every merge and keeps the number in a branch of its own, `badges`.

## The nightly check

Every night `.github/workflows/nightly.yml` plays every mission, arena, battle, hunt, rival and mech by script on GitHub's free machines,
walks through all pages of the menu, and starts the game in a window on a Mac and on Windows. What came of it is on
[the branch `nightly`](https://github.com/cmorterud/ferrum-volans/tree/nightly). It is no check of a pull request, and nights without a change to the game are left out.

- **Broke** is what nobody can have meant: a crash, a number that runs over, an error in the log, a mission that never ends or that the
  script loses three ways, a picture with nothing on it, a frame that costs the processor clearly more. The run is red until it is mended.
- **Looks different** shows a picture next to the one before. That isn't red. If you meant it there is nothing to do, as the next night is compared with
  the new one. If you didn't, the list of what was merged since is on the same page.

Two pictures are only compared if they show the same moment: the camera and all mechs are where they were. Once a change makes a fight go another way,
what comes after that is only checked for being empty. The machines have no graphics card, so what costs only a card more goes unseen here.

The game says itself what there is to play, so a new mission, arena, hunt, rival or design needs no line anywhere. A new option of the
game that brings something new on the screen goes in `everything` in `scripts/nightly/play.py`. To play some of it yourself, and to compare two builds:

```bash
python3 scripts/nightly/play.py ../main/target/release/mech-app before --only mission-landfall,arena-drum
python3 scripts/nightly/play.py target/release/mech-app now --only mission-landfall,arena-drum
python3 scripts/nightly/report.py --last before --tonight now --out report --commit "$(git rev-parse HEAD)"
```

It needs Python 3 with Pillow and NumPy. `gh workflow run nightly.yml --ref BRANCH` does all of it for a branch, against last night's main, in the run's own summary. It takes about ten machines
for an hour or so, so leave that for when few pull requests wait.

GitHub starts only some of the runs that a schedule asks for, and those up to five hours late. So it asks every quarter of an hour from midnight to nine in Detroit,
and a merge in those hours starts it as well. The first that comes plays the night, and the others end within seconds. GitHub turns a schedule off when nothing was committed to a repository for 60 days. The button to turn it on again is in the Actions tab.

## Play main without building it

```bash
scripts/play.sh                    # what follows goes to the game: scripts/play.sh --arena drift
```

It downloads the newest build of `main` for your system, unless you have it already, and starts it. Without internet it starts the last one that you
downloaded. It says which commit you play, and whether a newer merge is still being built. The campaign, your mechs and the settings are the
ones of this checkout, the same as with `cargo run`. On Windows, run it in Git Bash.

It needs [gh](https://cli.github.com), signed in once with `gh auth login`, and an account that may write to this repository, because the builds are on a
draft release. Nobody else sees one. Leave it a draft: once it is published, everybody can download what is on it.

`.github/workflows/builds.yml` puts the builds there after each merge that changes the game, and keeps the newest three for each system. The systems don't wait for each
other. If several merges come while one is being built, only the last of them gets a build. No pull request waits for any of this.

## Builds for somebody else

`.github/workflows/builds.yml` makes one archive each for Windows, Mac (Apple chips only) and Linux, with the program, a text on
how to start it, and the licenses. It does so [after every merge](#play-main-without-building-it), and by hand for any branch:
`gh workflow run builds.yml --ref BRANCH`. Then it also tries all three and throws the archives away, unless `share` is set. With `share` they go on a
draft release of that branch, "Builds of BRANCH", which only people who may write to this repository can see. An archive never stays with
the run: as long as the repository is public, anybody with a GitHub account can download what a run keeps.

Such a build has the feature `packaged`: it keeps `garage/`, `logs/` and `crashes/` where the system wants programs to keep things, shows the
folder of a crash report when it writes one, and opens no second window for the log on Windows. No certificate stands behind it, so
Windows and macOS warn before the first start. The text that goes along says what to click.

`tools/builds/package.py` packs them, and fails if a file in there says who made the game. `tools/builds/try.sh` then unpacks each on its own system,
plays a fight without a window and with one, and makes it crash to read the report. After a merge only the Mac's is tried.

## In a browser

```bash
scripts/browser/build.sh out
cd out && python3 -m http.server 8200
```

Then open <http://localhost:8200/> in Chrome. What stands on the command line of the desktop game stands behind a question mark
there, with a plus between the words: `http://localhost:8200/?--arena+colony+--battle`. It needs a browser with WebGPU. Only Chrome
was tried. It is slower than the desktop game, takes about 1 GB of memory, and is not offered anywhere.

The game is the same code. What a browser lacks is made up for in a few places:

- **Threads.** There is only one, so loading stands still for a moment now and then. Our own threads are behind
  `cfg(not(target_arch = "wasm32"))`.
- **Files.** Models and pictures come over HTTP (`ROOT` in `mech-art/src/lib.rs`). Settings, designs, records and the campaign go
  through `mech-app/src/kept.rs`, which keeps them in the page's `localStorage`. **A new file that has to be there next time goes
  through it too.** Logs and crash reports are not kept.
- **Clocks.** `std::time::Instant` stops the program there. Use `web_time::Instant`, which is the same thing on a desktop.
- **Sound.** It takes seconds to work out and must never wait for a frame, so `crates/mech-speakers` does it beside the page: once in
  a worker, which makes the sounds and the music (`web/making.js`), and once in the browser's audio thread, which mixes them
  (`web/mixing.js`). `mech-sound/src/parcel.rs` carries what is made from one to the other. A browser plays nothing before the first click.
- **Frames.** A page can't wait for the graphics card, so `web/pace.js` begins no frame while three are still being drawn.
  Without it Chrome lets up to 60 pile up, and then the page stands still. While it waits it keeps nudging Chrome, or Chrome is
  late to notice that a frame is drawn.

Three things in `vendor/bevy_render` are only for this ([why](../vendor/README.md)).

`scripts/browser/start.mjs` starts every arena and mission once and says where Chrome refuses something. It needs no graphics card, so
run it after a change to shaders, tasks or files.

`.github/workflows/browser.yml`, by hand only, plays it on GitHub's Mac: `compare` plays the same fights with the desktop build and in
Chrome, with pictures of both, `stutter` says what long frames spend their time on, and `hear` whether anything is heard. The
scripts are in `scripts/browser` too.
