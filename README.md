# ferrum volans

A third-person mech action game in Rust. Working name. GPL-3.0.

Right now it is a graybox: your plain mech, a bot in another, and a 2 km arena on the outside of a
space colony. You move, lock on, fire a laser cannon, missile barrages and plasma, and dodge the same.

## Play it

You need [Rust](https://rustup.rs). It fetches the right version by itself. On Linux also
`sudo apt install libudev-dev libwayland-dev libxkbcommon-dev pkg-config`.

```bash
cargo run --release
```

The first build takes several minutes, because it builds the engine too.

| | Keyboard and mouse | Gamepad |
| --- | --- | --- |
| Move | WASD | Left stick |
| Look and aim | Mouse | Right stick |
| Jump, hold to climb | Space | LB or A |
| Quick boost | Shift | LT |
| Laser cannon | Left click | RT |
| Missile barrage | Right click | X |
| Plasma volley | Q | Y |
| View follows the target, on and off | F or middle click | R3 |
| Afterburner: hold to charge, let go to launch | E | RB |
| Hover on and off, in the air | C | B |
| Boost on and off | X | L3 |
| Restart | R | |
| Pause | Esc | Start |
| Tuning panel | F2 | Select |
| Detailed look or plain blocks | F4 | |
| Full screen, vsync, hide the keys | F11, V, F1 | |

The afterburner goes where you look, up included, and steers slowly. A quick boost breaks out of
it, and pulling back brakes hard.

## Fight

Keep the enemy near the middle of the view until the corners close on it: that is a lock. Shots then
lead it by themselves, and missiles home on it. With no lock, shots go to the middle of the view.

- A **missile barrage** opens out, turns over and arrives all at once. The marks round the middle show
  where each missile comes from. Red ones have committed and can hardly turn: quick boost on `DODGE`.
  Too early, and they still follow.
- The **laser cannon** glows for a moment before it fires. Quick boost on the flash.
- **Plasma** comes in waves with gaps between the orbs.
- Enough hits in a short time **stagger** a mech: it slides, and can't shoot, but it can quick boost.

## Tune it

F2 opens every number that shapes movement, weapons, the bot, camera and body motion, live while you
play. PgUp and PgDn go from one section to the next. `bot_fights` at 0 makes the bot hold its fire. The ones
marked `WEIGHT` decide how heavy the mech feels, and the ones marked `AFTERBURNER` decide the launch.
F5 saves what you changed to `tuning.toml`, which is read at the next start. Delete the file to go
back to the defaults.

## Frame times

The top left shows the average, p50, p99 and slowest frame. Every 10 seconds of play, and the whole
run on the way out, are added to `logs/frame-times.csv`. A freeze over 50 ms is printed with the tick
it happened at. To compare two builds, use the scripted run:

```bash
cargo run --release -- --autotest 30 --no-vsync
```

`--shots FOLDER` saves pictures along the way, stepping one tick a frame so that they repeat.
`--only-shots` with it draws nothing but those pictures, which is far quicker without a graphics card.
`--no-window 1920x1080` draws to an image instead, for a machine with a graphics card and no screen.

## How it is put together

| Path | What it holds |
| --- | --- |
| `crates/mech-sim` | The simulation. 60 ticks a second, fixed-point, no floats, no clocks, no drawing. |
| `crates/mech-art` | The look: models, materials, sky and effects. It draws what it is told and decides nothing. |
| `crates/mech-app` | The game around it, on [Bevy](https://bevy.org): window, input, drawing, sound later. |

The same inputs always give the same `World::checksum`, on every machine. `World` can be cloned and
stepped again from the copy. That keeps rollback netcode possible without deciding on it now.

- A number that changes how a mech moves or fights goes in `mech-sim/src/tuning.rs`. The panel, the saved file
  and the tests over extreme values pick it up from there.
- `World::checksum` won't compile until a new `Mech` field is added to it.
- When a change to the simulation is meant, `tests/determinism.rs` has the known checksums to update.
  The one for `moving_is_still_what_it_was_when_it_was_approved` only moves if movement itself does.
- The bot (`mech-sim/src/bot.rs`) fills in the same `Input` as a player, so it can't cheat.
- Shots, smoke and explosions are not entities. `mech-app/src/combat.rs` writes them all into two
  meshes each frame.

```bash
cargo test                                          # the simulation, headless, and the app's own logic
cargo clippy --all-targets -- -D warnings
cargo run -p mech-sim --example movement_report     # what the tuning adds up to, in seconds and metres
cargo test --release -p mech-sim --test combat -- --ignored --nocapture   # when a dodge works, how bots fare, what 5,000 shots cost
```

Fixed-point math is adapted from `calculus-belli` and the gamepad sticks from `bellum-magnum`, both by
the same author and under the same license.

## Checks on a pull request

`.github/workflows/ci.yml` tests the simulation and the app on Linux, macOS and Windows, lints both
the game and the art viewer, and checks formatting. Its last job, **Merge gate**, passes only when all
the others did, so it is the one check to require on `main`. Built libraries are cached: a pull request
starts from what `main` last built, and only a change to `Cargo.lock` compiles any of Bevy again.
