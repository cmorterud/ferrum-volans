# Ferrum Volans

**Fly a mech the size of a building at the speed of a jet, and dodge a sky full of missiles.**

[![Checks](https://github.com/cmorterud/ferrum-volans/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/cmorterud/ferrum-volans/actions/workflows/ci.yml?query=branch%3Amain)
[![Same fight on Linux, macOS and Windows](https://img.shields.io/github/actions/workflow/status/cmorterud/ferrum-volans/ci.yml?branch=main&label=same+fight+on+Linux%2C+macOS+and+Windows)](docs/development.md#checks-on-a-pull-request)
[![License](https://img.shields.io/github/license/cmorterud/ferrum-volans?color=495057)](LICENSE)

[![Missions](https://img.shields.io/badge/dynamic/regex?url=https%3A%2F%2Fraw.githubusercontent.com%2Fcmorterud%2Fferrum-volans%2Fmain%2Fcrates%2Fmech-sim%2Fsrc%2Fmission.rs&search=ALL%3A+%5C%5BSelf%3B+%28%5Cd%2B%29%5C%5D&replace=%241&label=missions&color=e8590c)](docs/missions.md)
[![Arenas](https://img.shields.io/badge/dynamic/regex?url=https%3A%2F%2Fraw.githubusercontent.com%2Fcmorterud%2Fferrum-volans%2Fmain%2Fcrates%2Fmech-sim%2Fsrc%2Farena.rs&search=ALL%3A+%5C%5BSelf%3B+%28%5Cd%2B%29%5C%5D&replace=%241&label=arenas&color=e8590c)](docs/arenas.md)
[![Rival aces](https://img.shields.io/badge/dynamic/regex?url=https%3A%2F%2Fraw.githubusercontent.com%2Fcmorterud%2Fferrum-volans%2Fmain%2Fcrates%2Fmech-sim%2Fsrc%2Faces.rs&search=ALL%3A+%5C%5BSelf%3B+%28%5Cd%2B%29%5C%5D&replace=%241&label=rival+aces&color=e8590c)](docs/fighting.md#rival-aces)
[![Black holes](https://img.shields.io/badge/black_holes-1-e8590c)](docs/arenas.md)

[![Lines of code](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fcmorterud%2Fferrum-volans%2Fbadges%2Flines.json)](scripts/lines_of_code.sh)
[![Rust](https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fcmorterud%2Fferrum-volans%2Fmain%2Frust-toolchain.toml&query=%24.toolchain.channel&label=Rust&color=495057&logo=rust)](rust-toolchain.toml)
[![Bevy](https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fcmorterud%2Fferrum-volans%2Fmain%2Fcrates%2Fmech-app%2FCargo.toml&query=%24.dependencies.bevy.version&label=Bevy&color=495057&logo=bevy)](https://bevy.org)
[![Simulation steps](https://img.shields.io/badge/dynamic/regex?url=https%3A%2F%2Fraw.githubusercontent.com%2Fcmorterud%2Fferrum-volans%2Fmain%2Fcrates%2Fmech-sim%2Fsrc%2Flib.rs&search=TICKS_PER_SECOND%3A+i32+%3D+%28%5Cd%2B%29%3B&replace=%241+steps+a+second&label=simulation&color=1c7ed6)](docs/development.md#how-it-is-put-together)
[![Floating point in the simulation](https://img.shields.io/badge/dynamic/regex?url=https%3A%2F%2Fraw.githubusercontent.com%2Fcmorterud%2Fferrum-volans%2Fmain%2Fcrates%2Fmech-sim%2FCargo.toml&search=float_arithmetic+%3D+%22deny%22&replace=none&label=floating+point+in+the+simulation&color=1c7ed6)](crates/mech-sim/Cargo.toml)
[![Sound files](https://img.shields.io/badge/sound_files-0%2C_all_made_in_code-1c7ed6)](docs/development.md#how-it-is-put-together)

![A duel on a frozen sea. The player's mech holds up a wall of light against a green beam, under a black hole.](docs/pictures/duel-under-a-black-hole.jpg)

Ferrum Volans is a fast third-person mech action game for Windows, Mac and Linux. You dash out of the way of beams, launch yourself
across the map on an afterburner, bring towers down on people, and settle things with a burning blade.

It is free, open source and still being made. There is nothing to download yet, so for now you [build it yourself](#play-it), which takes a few commands.

## What is in it

- **A campaign** of eleven set pieces. Drop out of orbit onto a sleeping base, climb a fortress that walks, fight on the side of a
  rocket on its way up, and cut a space station apart at full speed.
- **Duels** against a bot on three levels, or against twelve rivals with a name, a temper and a way to be beaten.
- **Battles** with three full mechs and fifteen light ones on each side, over relays to take and siege guns to break.
- **Seven ready-made mechs**, each with two things that no other can do, and a hangar to build your own from parts.
- **Free roam**, when you only want to fly around and look.

![A beam as wide as a house breaks on a raised shield, on the outside of a space colony with Earth behind it.](docs/pictures/beam-against-a-shield.jpg)

You can fight in ten places. These are six of them:

| | | |
| :---: | :---: | :---: |
| ![](crates/mech-app/assets/places/colony-card.jpg) | ![](crates/mech-app/assets/places/forge-card.jpg) | ![](crates/mech-app/assets/places/glacier-card.jpg) |
| **Colony**, beside Earth | **Star Forge**, where the floor melts | **Glacier**, on thin ice |
| ![](crates/mech-app/assets/places/refinery-card.jpg) | ![](crates/mech-app/assets/places/headlong-card.jpg) | ![](crates/mech-app/assets/places/drift-card.jpg) |
| **Refinery**, over a storm | **Headlong**, on a ship at full speed | **The Drift**, without gravity |

## Play it

1. Install [Rust](https://rustup.rs). On Linux, also run
   `sudo apt install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev pkg-config`.
2. Get the game and start it:

   ```bash
   git clone --depth 1 https://github.com/cmorterud/ferrum-volans
   cd ferrum-volans
   cargo run --release
   ```

The download is about a gigabyte once unpacked, and the first build takes several minutes. After that it starts quickly.

**New here? Pick First flight.** It is at the top of the menu and teaches every move in about three minutes. Then try the
**Campaign**, or **Free play** for a fight of your own.

If it runs slowly, turn **Graphics** down in the settings. [More about that](docs/settings.md).

## Controls

A PlayStation or Xbox controller [works too](docs/controls.md#with-a-controller), and you can change any key of a fight in the settings.

| | Keyboard and mouse | PlayStation / Xbox |
| --- | --- | --- |
| Move, look | WASD, mouse | Sticks |
| Dash, hold to keep going | Shift | L2 / LT |
| Go up, hold to climb | Space | ✕ / A |
| Afterburner: hold to charge, let go to launch | E | R1 / RB |
| Your two main weapons | Left and right click | R2 and L1 / RT and LB |
| Shoulder weapon, if your mech has one | Q | □ / X |
| Draw the blade, or put it away | Tab | △ / Y |
| Lock the view on your target | F | R3 |
| Pause | Esc | OPTIONS / Menu |

[All the keys, and how to fly well](docs/controls.md)

## Five things that keep you alive

1. **Dash on the flash.** Heavy guns glow first and follow you while they do. When they flash, their aim stands still, and one dash gets you clear.
2. **Shoot after you dash, not while you do.** Dashing spoils your aim for about a second.
3. **Keep your enemy near the middle of the view.** That locks on, and your shots lead the target by themselves.
4. **Hold the afterburner for its full charge.** The last moment of it is worth the most.
5. **Let things only just miss you.** Near misses fill a meter, and a full one pays for a great volley, or for slowing down time to plan your next move (`V`).

## Read more

| For players | |
| --- | --- |
| [Controls](docs/controls.md) | The menu, every key, and how dashing, gliding and energy work |
| [Fighting](docs/fighting.md) | Weapons to dodge, the blade, near misses, grabbing, rivals, and what breaks |
| [Mechs](docs/mechs.md) | The ready-made mechs, and every part, weapon and color |
| [Missions](docs/missions.md) | The campaign, one mission at a time. Spoilers! |
| [Survival](docs/survival.md) | Fight after fight with what is left of your mech, and what you can pick up on the way |
| [Arenas](docs/arenas.md) | The ten places, and what is dangerous in each |
| [Battles](docs/battles.md) | How large battles work, and the light mechs in them |
| [Replays](docs/replays.md) | Watch a fight again from anywhere, and keep the best ones |
| [Online](docs/online.md) | How to fight a friend at another computer, or a battle at their side |
| [Settings](docs/settings.md) | Graphics, and what to do after a crash |

| For people who want to change it | |
| --- | --- |
| [The design](docs/design/README.md) | How all of it works, in plain English and without the code: enough to build the game again |
| [Guide to the code](docs/code/README.md) | Where to begin: a map, the rules a change has to keep, and how to add an arena, a mission, a weapon or a mech |
| [Development](docs/development.md) | Every part of the code in detail, tuning the game while it runs, frame times, tests and builds |
| [Models and art](art/README.md) | How the models are made |

## How it is made

It is written in Rust with the [Bevy](https://bevy.org) engine. The fight itself runs in a simulation of its own that knows nothing about
pictures or sound. It uses whole numbers only, so the same moves lead to exactly the same fight on every computer, and
the automatic checks compare that on Linux, macOS and Windows. All sounds and all the music are made in code.

## License

The game is free software under the [GPL-3.0](LICENSE). The letters in the menus are
[Saira](https://github.com/Omnibus-Type/Saira) by Omnibus-Type, under the [Open Font License](crates/mech-app/assets/fonts). The pictures of Earth are
made from [images by NASA](art/README.md#pictures-of-earth).
