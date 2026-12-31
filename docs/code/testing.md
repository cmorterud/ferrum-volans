# Looking and testing

How to see a change, how to tell what it does to the balance, and what the checks do and don't notice. Back to the [guide](README.md).

- [What to run](#what-to-run)
- [Look at it](#look-at-it)
- [Balance](#balance)
- [When a scripted run goes wrong](#when-a-scripted-run-goes-wrong)
- [What the checks don't see](#what-the-checks-dont-see)
- [Merging](#merging)
- [Room on the disk](#room-on-the-disk)

## What to run

```bash
cargo test --profile ci -p mech-sim --test weapons tell::   # one file of the simulation's tests
cargo test --profile ci -p mech-app words                        # the app's tests with "words" in their name
cargo clippy --profile ci --workspace --all-targets -- -D warnings
```

- **Tests go with `--profile ci`**, as on GitHub. The simulation is optimized there and still stops when a number overflows. A `release` build
  counts on with the wrong number, so it is for tables and frame times only.
- The simulation's tests are in seven folders under `crates/mech-sim/tests`: `moves`, `blades`, `weapons`, `places`, `enemies`, `missions` and
  `rules`. Each is one program, because linking a program for every file took longer than building the simulation. A new file goes
  in the folder that fits and gets a `mod` line in the `main.rs` there. A test fails if that is forgotten.
- Lint the whole workspace, with the art viewer in it, also after merging `main` in. Two changes that each work alone may not together.
- Tests that need several kinds of `Plugin` build an `App` by hand. A resource that a system newly asks for is missing there: put it in, as in
  `art/barrels.rs`.
- What a system of the app reads and what another writes at the same moment is a matter of luck unless one is ordered `after` the other.

## Look at it

**No test draws anything.** A change that shows has to be looked at. That works without a window and without a graphics card. On Linux, the
libraries for it are `.github/install-bevy-libraries.sh mesa-vulkan-drivers`.

```bash
# A fight or a mission by a script: a picture at every 30th tick from tick 600 on.
cargo run --release -- --arena forge --no-window 1280x720 --autotest 21 --from 600 --every 30 --only-shots --shots out

# A mech, a part or an effect by itself.
cargo run --release -p art-viewer -- shot groundswell-blade out.png

# Every page of the menu, only the hangar's, or the flight to one fight, frame by frame.
cargo run --release -- --tour out --no-window 1280x720
cargo run --release -- --tour out --no-window 1280x720 --hangar
cargo run --release -- --tour out --no-window 1280x720 --flight landfall --film
```

- `--autotest` takes whole seconds. A picture of the very last tick is lost, so let it run a second longer than what you want to see.
- A run is the same every time, so a tick that shows something is worth writing down. [All the options](../development.md#frame-times).
- Rules that scripted runs leave out have an option each: `--nerve`, `--commit`, `--grab`, `--joust`, `--topples`, `--acts`, `--limbs`, `--parry`,
  `--finishes`. In most missions a scripted run meets no named rival unless you add `--ace NAME`. `cargo run -- --help` lists the rest.
- `--blades`, `--breaks`, `--hews`, `--bursts` and `--ace NAME` get to a thing sooner than waiting for it to happen.
- `--keep FILE` keeps the fight of a scripted run and `--watch FILE` shows it again, for looking at [replays](../development.md#replays).
- For another camera, `REEL=plan.toml` films a scripted run from wherever a plan says. `scripts/film/plans` has examples.
- A movement can't be judged from one picture. Take every second tick and watch it as a film:
  `ffmpeg -framerate 30 -pattern_type glob -i 'out/*.png' out.mp4`.

Without a graphics card a picture takes about a second, and the first one up to a minute more. The first may still have a black sky. A run takes 4 to 6 GB of
memory, so no more than two or three at once, and none beside a build. Times measured that way mean nothing, but
`scripts/processor_time.sh` can still tell what a frame costs the processor.

To see whether a change left everything else as it was, take the same pictures with both builds and compare them pixel by pixel.

## Balance

The tests called `..._table` and `how_it_goes` print instead of judging, and only run when asked: `-- --ignored --nocapture`, with `--release`. What
they take in front is in the comment above each:

| In front | What it does |
| --- | --- |
| `ONLY=marlin,vigil` | only these |
| `LEVEL=hard`, `MECH=marlin` | on this level, in this mech |
| `COUNT=120`, `RUNS=120`, `FIGHTS=120` | so many fights |
| `SET="wake_gap=5 gun_holds=0.6"` | with other numbers of the tuning. Some want commas between them |

- Fewer than 60 fights is luck. Compare before and after with the same command.
- The players in there are scripts. They don't aim like a person, never get tired of a trick, and don't learn. What they tell is whether something
  became harder or easier, not how hard it is.
- `tests/missions/campaign.rs` also says how much harder all hits could be before half of the flights were lost. That still tells something where
  nearly every flight is won.
- [Development](../development.md#commands) lists the tables.

## Play wildly

Bots and the scripted pilot fly the way they are meant to. `crates/mech-sim/tests/rules/wild.rs` has somebody who presses anything at any moment, in every
kind of fight, and sees whether that crashes, traps or breaks anything:

```sh
MINUTES=30 cargo test --profile ci -p mech-sim --test rules wild:: -- --ignored --nocapture
FIRST=463 COUNT=1 TRACE=1 cargo test --profile ci -p mech-sim --test rules wild:: -- --ignored --nocapture   # one fight again, told as it goes
```

It takes the `ci` profile because that one stops at a number that has become too large, where a release build goes on with nonsense.

## When a scripted run goes wrong

- **It never gets there or always loses.** Most often the scripted pilot is stuck, not the mission too hard. Print where it is, every second, for one
  seed.
- **It used to win.** Any change to the simulation shifts everything after it. Try ten other seeds. If those win, choose another for
  the scripted run (`controls.rs` has one for each mission).
- **A film has the wrong moment.** Its ticks were noted before the last change to the simulation. The trailer is
  [filmed with an older build](../development.md#make-the-trailer) for that reason.
- **In a test, somebody goes down and nobody notices.** `World::step` begins by clearing the events. What a test does by hand has to come
  after the step, and be read before the next.

## What the checks don't see

[What they do](../development.md#checks-on-a-pull-request) is in Development. They run on machines without a graphics card or a screen, so these are up to
whoever makes the change:

- whether it looks right, or is drawn at all: a broken shader is only a line in the log,
- whether it stutters, and how long a frame takes,
- whether the game opens its window, on a Mac above all,
- how it sounds, and how it feels to play.

The [nightly check](../development.md#the-nightly-check) sees the first three of these the night after a merge, but not what a frame costs a real graphics card.

Say in the pull request which of these you looked at, and which you didn't.

A test that plays for longer than about 20 seconds and is there for balance goes in `.github/long-fights.txt`. One with a known checksum never
does: those have to pass on all three systems before a merge.

## Merging

- One check is required, **Merge gate**. A new job goes under its `needs`. Never give that workflow path filters: GitHub waits forever for a check
  that a filter left out.
- No `[skip ci]` in the title of a commit. It ends up on `main`, and then nothing is checked there.
- Before a merge the longest fights are only played on Linux, and on macOS and Windows on `main` afterwards. So look at the run on
  `main` about 40 minutes later. Nobody else is told when it is red.
- GitHub gives us few Macs. Don't start the "Mac profile" for a pull request that can wait until it is merged.
- Model files are large and stay in the history for good, so commit one only when its shape has really changed. GitHub takes none over 100 MB.
- When several changes touch the same files, merge them one at a time, and test each again on top of the last.

## Room on the disk

- `target` grows to 20 GB and more. `cargo clean -p mech-art -p mech-app -p art-viewer --profile dev` frees most of it and keeps Bevy.
- Two checkouts can't share one `target`: each would run the other's program.
- A build that was stopped halfway can leave `undefined hidden symbol` behind. Delete the crate's folder in `target/debug/incremental`.
- `CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16` in front takes about half off a release build. Good for looking, not for timing.
