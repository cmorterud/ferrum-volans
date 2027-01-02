# 15. Screens, controls and what is kept

What is around a fight: how a player gets into one, changes their mech and settings, and what the game remembers.

## The way in

The first goal of the menu is that **two presses lead into a fight**. Everything that was picked the last time is still picked, and the top line starts it.

```text
Title
 ├── First flight     at the top until it was flown, later under the practice range
 ├── Campaign         missions and hunts in a row, the next one in the middle
 │     └── Mechs      which one to fly
 ├── Survival         launch · mech · level, or back into the run that goes on. Only after the first fight
 │     └── Cards      what there is to pick after each fight, with the next arena behind them
 ├── Free play        Launch · place · kind of fight · mech · more options
 │     ├── Places     a picture of each
 │     └── Options    enemy, level, only blades, the other side's army, relays and siege guns, what the target does
 ├── Online           host · join · name · mech · fight · place
 ├── Replays          the last two fights, and up to eight that were kept
 ├── Settings         └── Keys and buttons
 └── Quit
in a fight:  Pause    resume · restart · watch the replay · another mech · settings · leave
after one:   Won      marks earned, mech opened, next mission
```

- **Every page is one list**, worked the same way with a mouse, keys or a gamepad. Only typing a name or an address needs a keyboard.
- **Behind the menu** is the game itself: the player's mech up close, or the chosen place from high up, with a camera that flies from one to the other. A place is only loaded once it has been chosen for a moment, and a picture stands in for it until then.
- A fight that is paused stands still and can be gone back to. An online fight can't be paused: the menu opens, and the mech just stands there.

## The first flight

A new player finds it at the top of the title page: a lesson on a practice range that hands out the moves one at a time. What it teaches is in [chapter 10](10-missions.md#first-flight). For the screen two things matter. One card says what to do and names the key as the player has it. And weapons, the nerve and everything else on the screen only appear when they are first needed. If four lunges of the target have got through, the parry counts as learned, so nobody gets stuck there.

## The hangar

Where a mech is put together (chapter 6). On the left are its places, on the right what can go there, and the mech stands between them and wears whatever is pointed at.

- **Five bars** sum up the whole mech: armor, speed, dash, energy, firepower. Under a choice are only the few things that one would notice in a fight, green for better and red for worse. One key shows all the numbers instead.
- Further pages have the paint (for the whole mech or for one part), marks (a number, a name, an emblem, a stripe for each win), bolt-ons and a cloak, and poses to take a picture in.
- A design is saved in one of six places, and is a small text file that can be given to others.

**What is earned.** In the campaign the first ready-made mech is there from the start, and each of the other six comes with the first win of one mission (chapter 10). Free play has all of them from the start. Parts of a rival can be worn once that rival was beaten.

## Controls

A pilot has a stick to move, a way to look, and 13 buttons. They are listed in [Controls](../controls.md), and chapter 2 says what an input is for the simulation.

- **Mouse:** 0.0022 radians for each step it reports, times the player's own choice. It isn't smoothed and has no acceleration.
- **Right stick:** up to 3.3 radians a second to the sides and 70 % of that up and down. The push is squared, so small moves are fine ones.
- **Both sticks** ignore the first 14 % of their way. That zone is round and what is left is stretched over the rest, so there is no jump at its edge and no pull toward up, down, left or right.
- **Pressed and held are different.** A press counts for the next tick even if the key was up again by then, so a quick tap is never lost at a low frame rate.
- **On a gamepad everything that is held while aiming is on the four buttons at the back**, so that both thumbs stay on the sticks.
- Every key of a fight can be changed, with two for each. If a key is taken, the two change places. All text names the keys as they are now, or the buttons once a gamepad is touched, with the signs of that gamepad.
- A gamepad rumbles with launches, hits and the player's own guns.

## Settings

The page has sound (volume, music, engines, warnings, radio and the size of its words), controls (speeds, up and down turned round, keys), and the picture (chapter 12). There are also switches for a few rules that not everybody likes: rewards for near misses, slow finishing cuts, the head-on clash, and arms that are shot off.

Behind a key is the **tuning panel**. Each of about 1,000 numbers of the simulation and 50 of the picture has a name, a unit, a line on what it does, a least, a most and a step, and can be changed in the middle of a fight. They can be saved to a file that is read at the next start. Most of the numbers in this document were found with it. A rebuild should have one from the first week.

## What is kept

Everything is plain text in one folder. A file that can't be read is left alone and never overwritten.

| File | What is in it |
| --- | --- |
| Settings | All of the settings, keys that were changed, and what was picked last |
| Campaign | For each mission and hunt: the highest level it was won on, the best time, whether it was won unbeaten. The mech that is flown |
| Survival | The run that goes on: its number, the fight, the armor, the upgrades and the mech. The farthest on each level |
| Record | How many fights were won, and how often each rival was beaten |
| Designs | Six mechs, and the two of the last fight |
| Replays | Up to eight, each a file of its own ([chapter 11](11-online.md)) |
| Pictures | What was photographed in the hangar |
| Tuning | Only the numbers that were changed |

If the game crashes, it leaves a text file with what went wrong, the kind of processor and graphics card, and the last lines of its log. The player's name is taken out of it. **Nothing is ever sent anywhere.** The only thing that the game does over a network is an online fight, straight to the other player's computer.

## Other ways to start it

These aren't for players, but without them the game could not have been made.

- **A run that plays by itself:** a script or a bot in the player's seat, for so many seconds, with a picture every so many ticks. It looks the same each time, so two versions can be compared picture by picture.
- **A fight without a picture:** the simulation alone, many times faster than it is played. Hundreds of duels between bots show whether a weapon is too strong.
- **Frame times:** a fixed heavy scene that reports the slowest frames.
- **In a browser:** the same game, built for the web. It has no files there and keeps its text in the page's own storage.
