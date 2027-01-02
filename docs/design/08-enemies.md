# 8. Bots, rivals and large battles

There are four kinds of opponents: another player, a bot in a full mech, a **rival** (a bot with a name and a manner of its own), and **light mechs**, which come in crowds. All but the last obey one law:

> A bot fills in the same `Input` as a player. It sees what a player could see, turns its aim no faster than hands do, and can't do anything that a player can't.

So every fight is fair in a way that one can feel. It also means that bots test every rule of the game for you.

## How a bot thinks

A bot has a small memory: its dice, where it looks, which way it circles, and a dozen timers. This is part of the fight's state. In each tick it writes one input, in this order, and each step may overrule the last:

```text
think(world, me):
    pick an enemy
    turn the view toward them, by at most the level's speed
    move about                      # keep my distance, circle, climb, launch
    add a rival's own manner
    maybe launch at them to grab them
    dodge, if something is about to hit me
    carry on a dash that I have begun
    keep off molten metal, jump over waves
    if I see them and they are in range:
        shoot, open the chest, spend the core, let a reprisal go
    if I don't see them: shoot at a tower that would fall on them
    use the blade, or get away from theirs
    answer a launch with a launch
    in open space: find a way round wrecks
```

**Moving.** It likes to fight from **190 m** (`bot_range`), or nearer if its weapons ask for it (75 m with a scatter cannon, 45 m with hammers). It pushes in beyond 125 % of that, backs off within 67 %, and circles all the time. Every few seconds it thinks again: turn round? climb for a moment? change sides in a dash? If it pushes for 25 ticks without getting anywhere, it turns round and climbs. If it hasn't seen its enemy for a second and a half, it climbs as well. From more than 330 m too far off it comes in on the afterburner, now and then out of a dash, and lets go in time for a burst half of the time. Once it is close, it breaks out to one side, or cuts the engines, glides past and turns round to shoot.

**Dodging.** It looks at what will reach it in the next third of a second: any shot that will pass within 11 m, a gun that has flashed, a lunge, a marked spot, a falling tower. Then it rolls **once** for everything that arrives together, and if it means to dodge, does so 1 to 7 ticks later. A person's reaction isn't perfect, and this is where that is built in. It knows the right way out of each: a dash to the side from a shot, a jump over a sweep, straight ahead out of a ring of needles, and the nearer side from under a tower.

**Shooting.** It waits for a lock. Once a weapon is ready it still waits for a random time, on average **0.7 s** (`bot_wait`), and two or three times as long with slow or large weapons. Otherwise a bot would fire everything at once, in the first tick that it could, and that feels like a machine. It charges, holds, winds and braces as each weapon asks for, doesn't fire into a ward, and raises a shield when it is threatened.

### Levels

A level changes the hands and never the rules, the armor or the damage of a shot. A lower one fires nearly as much and hits less, so that the sky stays full.

| | Easy | Normal | Hard |
| --- | --- | --- | --- |
| How far shots stray, at a target that cruises | 6 degrees | 3.5 degrees | 0 |
| Turns its view by | 80 degrees/s | 120 | 150 |
| Tries to dodge | 15 % | 35 % | 55 % |
| Waits with a loaded weapon, on average | 1.3 s | 0.9 s | 0.7 s |
| Attacks, then rests | 7 s, 3.5 s | 9 s, 2.5 s | never rests |
| Least time between two weapons | 0.8 s | 0.4 s | none |
| Thinks of its reprisal after | 9 s | 4 s | at once |
| Its reprisal does | 10 % | 30 % | 100 % |
| Speed adds to its shots | no | no | yes |
| Grabs on a launch | 5 % | 25 % | 45 % |
| Gets out of a ring | 10 % | 25 % | 45 % |
| Parries a lunge that it sees | 15 % | 20 % | 55 % |

How far a shot strays goes with how fast the target is. **Whoever stands still is always hit, and whoever keeps moving hears it go by.** So even the easiest level teaches the right thing. The numbers are in the groups [`levels`](numbers.md#levels) and [`bot`](numbers.md#bot).

## Rivals

Twelve rivals have a name, a voice, a theme, three mechs of their own and a way to fight. A rival is a bot with **other manners** (how far off it stays, whether it climbs, slides or dodges, how long it waits) and **one idea of its own** on top. Every idea has a *tell* and an *opening*. That is what makes it something to learn and not just something harder.

| Rival | The idea | The tell | The opening |
| --- | --- | --- | --- |
| Marrow | Launches straight at you and past you | It braces before the afterburner | 105 ticks after each charge in which it does nothing |
| Odile Tarn | Circles far off, always the same way round | The circle itself | Lead it, or cut it short |
| Hush | Hides until everything is loaded, comes out, spends all of it, and is gone | Where the lamp isn't | While they load, at least 4 s |
| Anneke Twice | Does what you did half a second ago | You know what is coming, since you did it | Do something that you can answer |
| Merrin Gale | Hardly ever lands. Their tank doesn't fill up there | | They have to come down, and stand there until it is 80 % full |
| Old Patience | Walks up behind a ward and never shoots first. All that you fire comes back | The ward going up | Behind it, and while the ward loads |
| Volans | Walks to a place between you and the middle, and sends needles round you | The spines open | It stands like a statue while they fly |
| Penitent | Walks at you with folded arms and only its fists. At half its armor it draws the greatsword and strikes three times in a row | The blade flashes | 135 ticks after the third blow |
| Verdict | Stands far off in the open, then braces and fires once, through walls | A line that stops moving | 40 ticks after a shot, 85 after the last round |
| Vigil | Walks at you behind a shield and never steps back | The seam opens when the gun glows | The seam, or its back: it turns slowly |
| Cinder | Runs at you and strikes three times. The more it is hurt, the faster it is | The knives flash | It has to stand and cool |
| Marshal | Marks out a lane of falling shells with you in it, and comes down that with a lance | Two standards go up | After three blows it has to stand |

**They come, change and leave.** Each arrives in a way of their own (one skids to a halt out of a charge, one walks, one was there before you). At half of its armor each stands still for 54 ticks, which are yours, and then fights in a second way: charges come in twos, whoever kept away comes close, whoever never shot first does. Beaten, they aren't destroyed. They get away, each in their own manner, and come back in their next mech. How often each was beaten is kept between sessions, so they remember.

**Hunts.** After the campaign one can look a rival up at their own place. There each gets up once more after they are beaten, with 45 % of their armor. Hush first has to be found: a lamp burns on the ice, with a line that leads to whoever lit it. Walk up to the lamp, and Hush strikes. Follow the line and hit first, and they stand there helpless.

What the rivals say, look like and sound like is theirs in every detail, and [their mechs](parts.md#what-rivals-fly) are in the appendix. If you build the game again, make up your own.

## Large battles

Two sides, each with a few full mechs and many light ones, usually **3 and 15**. Each side has a **strength** of **200** (`battle_strength`). A full mech that is lost costs 4 and a light one 1. Who gets to 0 loses. Until then everybody comes back, the light ones in waves, every 8 s, falling from the sky or in space flying in from behind.

### Light mechs

Nobody pilots a light mech. What it does follows from the World alone, so it costs nothing in an online game. It walks, never dashes, has one weapon, and dies to one good hit.

They move in **squads of five**. Twice a second a squad picks somebody to fight:

```text
plan(squad):
    target = the enemy with the least of:
                 distance
               + 260 m for each other squad of ours that is after them
               -  90 m if we are after them already
    spread out in an arc round them, 17 degrees apart, at our range
    now and then the whole arc shifts a step to one side
```

Six times a second each one looks for a clear way to its post: straight, or 30, 60, 95 or 140 degrees to either side, whatever is free for the next 28 m.

**They take turns.** Once one opens fire on a full mech, no other may for **0.55 s** (`troop_gap`). This one rule is what turns fifteen guns from a wall of fire into a rhythm.

| Kind | Armor | Weapon | How it is beaten |
| --- | --- | --- | --- |
| Lancer | 130 | Glows for 0.6 s, then one bolt of 120 | Dash on the glow |
| Rocketeer | 130 | Four rockets that home, 44 each | They can't follow somebody fast |
| Drummer | 170 | 40 rounds of 12 in a stream that swings slowly, then a long rest | Cross the stream. Its drum explodes among its friends |
| Stoker | 480 | Glows for 1.5 s, then two bolts of 240 | Any hit of 25 or more **while it glows** blows it up |
| Skate (flies) | 90 | Circles 70 m up, then dives in a straight line with its gun running | Shoot it as it dives. The wreck flies on and bursts |
| Garfish (space) | 90 | Darts about, stands still to aim one bolt of 120 | When it stands still |
| Grouper (space) | 460 | Slow. One bolt of 440 after 1.4 s | From behind, where its tanks are, hits count three times |

Each of them is a small lesson with a good ending. And when four of the seven blow up, they take their neighbors along, so a crowd is worth looking at before one shoots.

### How much of it is meant for you

In a battle of 36 there can't be 18 enemies that all aim at the one person who plays. So a player is **covered**:

```text
four times a second:
    deep = (enemies within 200 m - friends within 200 m) / 7        # a full mech counts as 3. Held within 0 to 1
    ease it by level: 30 % less on Easy, 35 % more on Hard
    full mechs that may go for the player:  1, from 0.45 on 2, from 0.8 on 3, and at 1 all of them
    light mechs: one in so many seconds may really aim:   1.6 s at the edge ... 0.4 s in the thick of it
```

All the others shoot at somebody else, or **on purpose wide of the player**, 15 to 34 m behind. So there is as much in the air as ever, near misses fill the nerve, and how hard it is depends on where the player decides to be. Whoever the player has locked may always fight back.

On top of that, **speed is cover**: light mechs aim at where a fast mech *was*, by up to **80 %** of the way that it goes (`troop_lag`) at cruising speed and more above that.

### In the crowd

- A bolt goes on through light mechs that it destroys, a barrage shares itself out, a lunge goes from one to the next, and an afterburner at **95 m/s** or more (`troop_trample`) goes straight through them.
- Friends fight one level better every other one, so the player's side isn't a burden.
- The bots that are full mechs spread out too: an enemy counts as 140 m farther away for each friend that is after them.
- In about every other battle a rival turns up, after the first half minute, and stays until they are beaten once.
- Two players can be on the same side, over the network (chapter 11). Each is covered for themselves, and their side can lose **12 %** more (`cover_two`).
