# 2. The simulation

Every fight runs in a program inside the program. It takes the buttons of each pilot, moves the world on by one sixtieth of a second, and says what happened. It knows nothing about pictures, sounds, menus or the time of day. Everything in chapters 3 to 10 happens in there. The chapters after those are about what stands around it.

This split is the most important decision in the whole design. Because of it a fight can be played over a network by sending nothing but buttons, watched again from any side, tested thousands of times without a screen, and looked into ahead of time for a finishing cut or a planned move. If you build the game again, build this part first and keep it clean.

## The contract

The simulation is one value, the **World**, and one operation on it:

```text
World.step(inputs)        # one Input for each full mech, in order
```

It must keep four promises:

1. **The same start and the same inputs give the same World, to the last bit, on every machine.**
2. **A copy of a World plays on exactly as the original does.** Nothing that matters is kept anywhere else.
3. **The World never asks for anything from outside**: no clock, no files, no settings, no random numbers.
4. **The World never knows how it looks.** It reports events, and whoever draws it may do as they like with those.

A `checksum` of the World sums up everything that a later step depends on, in one 64-bit number (FNV-1a, a byte at a time). Two machines whose checksums agree have the same fight. Tests keep a list of known checksums, and a change that moves one without meaning to is a mistake.

## Numbers

Floating point arithmetic is not the same on all machines, so there is none. Every quantity is a **fixed-point number** of 32 bits, 16 of them after the point. It reaches from about -32,768 to 32,768 in steps of 1/65,536.

- Distances are in meters, speeds in meters per second, times in seconds. A speed is divided by 60 to make a step, and a time is multiplied by 60 and rounded to make a number of ticks.
- Products of two distances don't fit for long, so squared lengths and dot products use 64 bits with 32 after the point. The integer square root of such a number is the length.
- Multiplication **rounds toward zero**. Rounding down would make a mech that flies west a hair faster than one that flies east.
- An **angle** is a whole number from 0 to 65,535 for a full turn. It wraps round by itself, and the difference of two, read as a signed number, is the short way between them. Yaw 0 looks along -z, and more turns left. Up is +y.
- Sine and cosine come from a short Taylor series in 64-bit fixed point. The angle of a direction comes from eighteen steps of the CORDIC method (turn by half as much each time, toward the axis).

"Random" numbers are worked out from numbers that are in the World already. A shot strays by a hash of its own running number, a bot rolls dice that are stored with the bot, and a mission has dice of its own. Since the dice are state, a repeated fight rolls them the same way.

```text
stray(way, spread, dice):                 # a direction up to `spread` degrees off `way`
    for each of x, y, z:
        dice = dice * 1664525 + 1013904223        (32 bits, wrapping)
        off  = (dice >> 15) as a number from -1 to 1
        way[axis] += off * spread * 0.01745       (degrees to radians)
    return normalized(way)
```

## What a pilot can say

An `Input` is all that a player, a bot, a network message or a recording can tell a mech in one tick. Bots have nothing that a player lacks.

| Field | Meaning |
| --- | --- |
| `move_right`, `move_forward` | The stick, each from -127 to 127, as seen along the view |
| `yaw`, `pitch` | Where the view looks |
| `buttons` | A set of 13 buttons, each either down or not |

The buttons are jump, dash, boost on/off, hover, afterburner, right hand, shoulders, left hand, next target, chest gates, core, blade, and reprisal. The simulation works out presses by itself, by comparing with the tick before. A press of jump or dash that comes up to 8 ticks too early still counts.

## What is in the World

- The **arena** (chapter 9): blocks, things that break, and what is dangerous there. It is shared and never changes, except when something great falls down and the arena is made anew.
- The **tuning**: about a thousand numbers, each with a name, a default, a least and a greatest value, a unit and a line of help. [The full list](numbers.md) is an appendix. Everything that shapes play is in there and not in the code, so the game can change any of them while it runs.
- The **full mechs**, each with all that it remembers.
- The **light mechs**, if this is a battle or a mission, and what is built into a mission's place, such as guns.
- **Everything in flight**: shots, missiles, drones, flares, and the marks where shells will fall.
- The **state of what breaks**: how much each thing has taken, and every hole in every building.
- What kind of fight it is: levels, rivals, a hunt, a mission, a practice range.
- The **events** of the last tick, and the beams that burnt in it.

Everybody who can be shot at is a **unit** and has one number: full mechs first, then light ones, then what is built into the place. A lock, the owner of a shot and an event all hold that number. To everything that shoots, a unit is an upright cylinder:

| Unit | Radius | Height | Aimed at |
| --- | --- | --- | --- |
| Full mech | 4 m | 17 m | 10 m over its feet |
| Light mech | 3 m | 11 m | 6 m over its feet |
| Other kinds of light mech and guns | by kind | | |

## The order of a step

The order is part of the rules. Whoever moves first sees the others where they were. This is the order, with what belongs to a single mission left out:

1. Clear the events. Work out each mech's own numbers from its parts, its weight and its state (chapter 6).
2. Decide which buttons were **pressed** in this tick. Somebody who is on a planned move, in a scene or frozen has their input replaced.
3. **Move each full mech** in turn. It is one of: held or thrown by somebody, still on the way in, frozen for an instant because a blade just struck, dragged along by its blade in a tower, or free. A free one is lifted by steam, carried by lanes and moving decks, pulled by a hole in the hull, and then moves by itself (chapter 3).
4. Break what was run through. Settle head-on clashes, lunges that stop at their target, and grabs.
5. Let engines' exhaust burn whoever is behind, let weight wear thin ice, burn fuses, land falling buildings, topple towers, and burn molten metal.
6. **Move the light mechs** and let them shoot (chapter 8). Run what the mission does.
7. **Fight.** Push apart mechs that overlap. Fill nerves. For each full mech in turn: recover, lock on, run its core, run its blade, and fire its weapons. Then drop the shells that are due, fly the drones, and move everything in flight and see what it hits.
8. See whether a battle or a mission is decided. Count the tick.

## Hitting something

Two tests do nearly all the work. Both ask how far along a straight path something is first touched, as a share of the path from 0 to 1, so nothing can pass through anything between two ticks, however fast it is.

- **A line against a box** (walls, props): the usual test of the three pairs of faces.
- **A moving ball against an upright cylinder** (shots against bodies): the time in which it is between the soles and the crown, and the time in which it is within the circle seen from above. If the two overlap, the beginning of that is the hit. The path is taken **as the target sees it**, so the target's own movement in this tick is subtracted first.

The ground is divided into squares of 64 m, each with a list of what stands on it. A shot only looks at the squares that its step goes over.

## Mechs against the world

A mech moves as an upright cylinder. Along the ground it goes in pieces of at most 2 m. After each, it is pushed out of whatever it is in, along the shortest way, and loses the speed that went into that. Ledges up to 2.5 m (`step_height`) are walked over as if they weren't there. Then it moves up or down, and lands on the highest top under it that its feet can reach.

```text
advance(mech):
    pieces = floor(speed along the ground this tick / 2 m) + 1
    repeat pieces times:
        move by one piece
        settle: repeat 2 to 8 times, until it is out of everything:
            for each wall taller than step_height over the feet, and lower than the head:
                push out to `radius` from its nearest point
                remove the speed that goes into it
            for each thing that breaks: if the speed straight into it is enough, break it, otherwise treat it as a wall
    next = height + vertical speed
    support = highest top under the cylinder, no higher than feet + step_height
    if rising: stop at ceilings, step onto a lip it has risen past
    else if next <= support, or it was on the ground and support is at most step_height lower:
        stand on support; if it was in the air, report a landing and its speed
```

There is always an edge to the world. Seen from above, an arena is a square, and mechs are stopped at its sides and at its ceiling.

## Events

Whatever is seen or heard at a moment comes from an event: a launch, a hit, a wall that breaks, a lock that closes. There are about 180 kinds. Each names the unit it is about and carries what an effect needs, such as the place, the direction and the damage. The simulation never reads them for anything that happens later than the same tick.

## Who wins

In a duel each mech is a side of its own. Whoever is destroyed comes back after **3.5 s** (`respawn_time`) at their starting place, and the count of kills goes on. In a battle two sides lose strength, and in a mission there are goals (chapters 8 and 10).
