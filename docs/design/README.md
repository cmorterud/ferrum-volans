# The design of Ferrum volans

How the whole game works, in plain English, for people who have never seen its code. With these pages you should be able to build the game again in any language and with any engine. They say what each thing does, why it is there, by what rule it works, and which numbers matter.

It describes the game as it was on **January 2, 2027** (commit `c538aa5`, with the mission Slackwater and what water does added later the same day). Back to the [main page](../../README.md).

| If you want to | Read |
| --- | --- |
| Know what the game is | [Chapter 1](01-overview.md), ten minutes |
| Understand how fights work | Chapters 2 to 7 |
| Build it again | All of it, in the [order below](#in-what-order-to-build-it) |
| Look up a number | [Every number](numbers.md) and [every part](parts.md) |
| Play it | [Controls](../controls.md) and [Fighting](../fighting.md) instead |
| Change the code | The [guide to the code](../code/README.md) instead |

## Chapters

**The fight**

1. [The game in ten minutes](01-overview.md): what it is, how it should feel, and the words used here
2. [The simulation](02-simulation.md): one step sixty times a second, the same on every machine
3. [Movement and energy](03-movement.md): cruising, dashing, the afterburner, gliding, heat, open space
4. [Aiming, weapons and damage](04-weapons.md): the lock, every kind of weapon, and when to dodge
5. [The blade](05-blade.md): drawing it, the lunge, parry and block
6. [Mechs and their parts](06-mechs.md): slots, weight, how parts change numbers, the ready-made mechs
7. [Daring moves](07-daring.md): near misses, Commit, speed as damage, grabbing, lost arms

**Who and where**

8. [Bots, rivals and large battles](08-enemies.md): how they think, the levels, twelve pilots, light mechs
9. [Arenas and breaking things](09-arenas.md): ten maps, holes in walls, falling towers
10. [First flight, missions, the campaign and survival](10-missions.md): each mission's goals, rules and timing, and runs of fight after fight
11. [Online fights and replays](11-online.md): two computers that stay in step, and watching a fight again

**How it is shown**

12. [The picture](12-picture.md): models, paint, light, the camera, and what is on the screen
13. [Animation and effects](13-animation-and-effects.md): weight, feet, fire, and cutting things in two
14. [Sound and music](14-sound-and-music.md): all made by code, and how the music follows the fight
15. [Screens, controls and what is kept](15-screens.md): menus, the hangar, settings, files

**To look things up**

- [Every number that shapes play](numbers.md), about 1,000, each with what it does and how far it may go
- [Every part, weapon and mech](parts.md), with what each changes and what bots and rivals wear
- [Maps of the arenas](maps), drawn from the same data that the game uses

## How to read it

- **A bold number with a name behind it**, such as **0.9 s** (`burn_charge_time`), is one that you can look up under that name. All of them together are in [the list](numbers.md). They can be changed while the game runs, so take them as a good start and not as law.
- **Units** are meters, seconds and degrees unless it says something else. Up is +y, and +z is toward the player at the start. A **tick** is 1/60 of a second.
- "You" is the player, and sometimes whoever builds the game. The text makes clear which.
- **Blocks like the one below** are rules written as half a program. They leave out what goes without saying.

```text
if the player presses dash and there is energy:
    throw the mech the way the stick points
```

## In what order to build it

Each step can be played before the next one begins. That matters more than the order itself.

1. **The step.** A World, an input, 60 ticks a second, whole numbers, a checksum (chapter 2). Write the test that plays the same fight twice and compares them now, not later.
2. **One mech on an empty plane,** drawn as a box, with the camera of chapter 12. Cruise, dash, climb, afterburner, energy (chapter 3). Don't go on before this alone is fun. Build the panel that changes numbers while you play.
3. **A target, the lock, and two weapons:** the laser cannon and the missiles (chapter 4). They teach everything about warnings and dodging.
4. **A bot** (chapter 8). From here on it can test every rule at night.
5. **Armor, stagger, a winner, the words on the screen.** It is a game now.
6. **The blade** (chapter 5), then **near misses and Commit** (chapter 7).
7. **One arena with walls and things that break** (chapter 9).
8. **Parts and the other weapons** (chapter 6), and the other arenas.
9. **Online duels** (chapter 11). If step 1 was done well, this is a small step. If not, it can hardly be done at all.
10. **Light mechs and battles,** then **missions** and the campaign (chapters 8 and 10).
11. **Models, animation, effects, sound and music** (chapters 12 to 14). Start on them whenever you like, since nothing in the fight waits for them.

## What you can't get from these pages

- **The looks and the songs themselves.** Words can say that a mech is 17 m tall, where its joints are and how its paint wears off, but not where each of its plates is. The same goes for the melodies. Both are made by scripts and code in this repository, which are free to use under its [license](../../LICENSE). [Chapter 12](12-picture.md#what-cant-be-rebuilt-from-words) and [chapter 14](14-sound-and-music.md) say what a replacement has to do to fit.
- **The same fight to the last bit.** A game built from this text plays by the same rules and numbers. But two programs only give exactly the same fight if they also round every sum the same way, and that is only in the code.
- **Every small exception.** Missions above all have many rules that only matter for a second. The ones that shape play are here.

## What could not be confirmed

Every rule and number in here was taken from the code and not from memory, and a [script](#keeping-it-true) compares the named numbers with it. That leaves these:

- **How it feels** can't be read in code. Where a page says that something feels heavy or fair, that is what it was made for.
- **Reasons** are sometimes only in a comment, or follow from how a thing works. They are the best explanation there is, not a record of each decision.
- **Online fights** were tested between two copies of the game with a made-up bad connection between them. Nothing in the code says how they do over the open internet.
- **Numbers without a name behind them** in chapters 9 to 15 were read by hand from the code, and no script watches over them.

## Keeping it true

The game will change, and these pages have to follow.

| When you | Do this |
| --- | --- |
| Change a number, or add one | `python3 scripts/design_numbers.py` writes [numbers.md](numbers.md) and [parts.md](parts.md) anew |
| Want to know which pages are wrong now | `python3 scripts/design_numbers.py --check` names each number in the text that isn't the code's |
| Move something in an arena | `cargo run --profile ci -p mech-sim --example arena_maps -- docs/design/maps` draws the maps again |
| Add or change a rule | Change the one chapter that it belongs to. Say what it does, why, and the numbers, and leave out which file it is in |
| Are done | Change the date and the commit at the top of this page |
