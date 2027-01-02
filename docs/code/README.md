# Guide to the code

For whoever wants to change the game. Back to the [README](../../README.md).

This page is the map. The others say what a change has to keep and how to go about it:

| Page | What it answers |
| --- | --- |
| [Rules of the simulation](simulation.md) | What keeps every machine at the same fight, and what a change to the rules of a fight must not break |
| [Adding things](adding.md) | Every place to touch for a new arena, mission, weapon, mech, rival, enemy, key, setting, line, song or sound |
| [Drawing](drawing.md) | What a frame may cost, how freezes come about, and what goes wrong with materials and shaders |
| [Looking and testing](testing.md) | Pictures without a graphics card, balance tables, what the checks do, and what they can't see |
| [The design](../design/README.md) | What every mechanic does, why, and by which rules and numbers, for people who have never seen the code |
| [Development](../development.md) | Commands for tuning, timing, the trailer and builds, and [every part of the code](../development.md#how-it-is-put-together) in detail |
| [Models and art](../../art/README.md) | How models and pictures are made, and how to change them |

Pages name functions and types rather than files wherever they can, because files move. `git grep -n "fn tell_of"` finds one.
Only this page and [Development](../development.md) say where things are.

## The crates

```text
mech-sim     the fight: 60 ticks a second, whole numbers, no drawing, no clock
   ↑
   ├── mech-net     two copies of a fight over a network
   ├── mech-sound   listens to a fight and makes every sound and the music
   └── mech-app     the game: window, input, menu, camera, and all that turns a fight into a picture
          ↑ uses
       mech-art     places, effects, poses, and what is painted with what. Knows nothing of the simulation
          ↑ uses
          ├── mech-paints  the materials with shaders of their own, and the shaders
          └── mech-assets  models and pictures, 700 MB of them, built into the program
```

`mech-art` doesn't depend on `mech-sim`. It has its own `Place` and takes plain numbers, so the art viewer (`art/viewer`) can draw
without a fight. `mech-app` translates between the two.

## One tick

`World` in `mech-sim/src/world.rs` is the whole fight: mechs, shots, what is broken, the battle and the mission, if there is one. It can be
cloned, and a clone plays on just the same.

1. Somebody makes one `Input` for each full mech: the player's from keys or a gamepad (`Controls`), a bot's from `Bot::think`. An
   `Input` is a few whole numbers and a set of `Buttons`. Bots only have what a player has.
2. `World::step` takes all of them. It works out what each mech's parts make of the tuning (`World::rigs`), moves every mech, then goes
   through grabs, exhaust, ice, buildings and the mission's own rules, fires guns, moves shots and light mechs, and decides who goes down.
   The order is part of the rules.
3. What happened is in `World::events` until the next step. Whatever is seen or heard at a moment, such as a hit, a launch or a wall that
   breaks, comes from those.

## One frame

`step` in `mech-app/src/sim.rs` runs in Bevy's fixed schedule and sends every event on as a `Happened` message. A frame that comes between
two ticks shows what is between them, so nothing may be drawn straight from a mech's position: take it from `Shown`, or
mix the last two ticks the same way.

After the ticks, a frame goes through the sets of `Draw`, in this order: `Mech` (poses), `Art`, `Camera`, `Effects`, `Hud`. A system that uses
the camera's place has to be in a set after `Camera`, or it lags one frame behind.

Slow time, as in a finishing cut, is only a clock that hands out ticks more slowly. The simulation doesn't know about it.

## Where to look

| To change | Go to |
| --- | --- |
| How a mech moves | `mech.rs` and `body.rs` in `mech-sim/src`, with the numbers in `tuning.rs` |
| Weapons and shots | `combat.rs`, and a file for each weapon with rules of its own |
| Parts, their weight and what they change | `parts.rs` (the list), `loadout.rs` (how they add up) |
| The blade | `blade.rs` and what it names |
| Bots, levels, rivals | `bot.rs`, `level.rs`, `style.rs`, `aces.rs`, `acts.rs` |
| Battles and light mechs | `troops.rs` and `troops/` |
| Relays and siege guns in a battle | `contest.rs` and `contest/` in `mech-sim`, `stakes.rs` and `goals.rs` in `mech-app` |
| Missions | `mission.rs` and `mission/` in `mech-sim` for the rules, and the same names in `mech-app` for what is shown |
| Arenas | `arena.rs` and `places/` in `mech-sim`, `places/` in `mech-art` |
| The menu and the hangar | `menu/` and `editor/` in `mech-app` |
| What stands on the screen in a fight | `hud.rs`, `arms.rs`, `words.rs`, `targeting.rs` in `mech-app` |
| The camera | `camera.rs`, and `cinema.rs` for shots that a mission shows by itself |
| How a mech is put together, posed and painted | `kit.rs`, `models.rs`, `mech.rs`, `surfaces.rs` in `mech-art` |
| Smoke, fire, sparks | `fx.rs` and `impacts.rs` in `mech-art` |
| Snow, ash, sand and water on mechs and ground | `mantle.rs` in `mech-art` and in `mech-app`, `mantle.wesl` in `mech-paints` |
| Sounds and music | `bank.rs`, `director.rs` and `music/` in `mech-sound` |
| Replays | `replay.rs` and `replay/` in `mech-app`, and [what they depend on](../development.md#replays) |
| What is kept for the next time | `kept.rs` in `mech-app`, which every file of that kind goes through |
| The game in a browser | `web/`, `mech-speakers` and `scripts/browser`, and [what to mind](../development.md#in-a-browser) |
| Designs that come with the game | `designs/` |
| Scripts that build the models | `art/blender` |

Files start with a comment that says what they are for and, if there is one, the rule that a change has to keep. Read that first.
Modules in `mech-app` often have the name of what they show in `mech-sim`: `grab.rs` there has the rules, and here the sparks.
