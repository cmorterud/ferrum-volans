# Working on Ferrum volans

A mech action game in Rust on [Bevy](https://bevy.org). The fight runs in a simulation of its own, and everything else draws it.
The [guide to the code](docs/code/README.md) says where things are. Read the page that fits the change before you begin:

| Change | Read first |
| --- | --- |
| Anything in `crates/mech-sim` or `crates/mech-net` | [Rules of the simulation](docs/code/simulation.md) |
| A new arena, mission, weapon, part, mech, rival, light mech, key, setting, song or sound | [Adding things](docs/code/adding.md) |
| Models, materials, shaders, effects, or anything that costs time in a frame | [Drawing](docs/code/drawing.md) |
| How to see it, time it, balance it, and what the checks do | [Looking and testing](docs/code/testing.md) |
| One mission, one arena, one screen | [How it is put together](docs/development.md#how-it-is-put-together), part by part |

## What always holds

- The same start and the same inputs give the same fight, bit for bit, on every machine. So `mech-sim` has no floats, clocks,
  outside chance or files. Online duels depend on it.
- State that a later tick depends on belongs in `World` and in `World::checksum`. If it names a mech by its number, it belongs in
  `World::mirrored` too.
- Numbers that shape play go in the tuning (`tuning.rs`), not into the code around them.
- The simulation never knows how something looks, and the drawing never decides anything.
- New rules in a fight stay out of the known checksums unless the change is meant to move them.
- Nothing new may first be prepared for the graphics card in the middle of a fight. That is a freeze.
- Shapes, names and words are original. Nothing is named after, or drawn like, something in another game or show.

## Checks

```bash
cargo fmt --all --check
cargo clippy --profile ci --workspace --all-targets -- -D warnings
.github/test-simulation.sh short                                 # or: cargo test --profile ci -p mech-sim
cargo test --profile ci --workspace --exclude mech-sim
```

Use `--profile ci` or `dev` for tests: they stop when a number overflows, and `release` doesn't.
No test draws anything. After a change that shows, [make pictures](docs/code/testing.md#look-at-it) and look at them.

## Writing

- Comments and docs are plain full sentences that say why. Names say what a thing does.
- A new or changed rule goes into its chapter of [the design](docs/design/README.md) too, which explains the game without the code.
  `python3 scripts/design_numbers.py` writes its lists of numbers and parts anew, and `--check` finds numbers in the text that are out of date.
- What a player should know goes on the fitting page in `docs/`. The README stays a short page: no lists of rules or numbers there.
- A comment at the top of each file says what it is for. Keep it true. When a file or a function that the docs name is moved
  or renamed, `python3 scripts/check_docs.py` says which pages to change.
