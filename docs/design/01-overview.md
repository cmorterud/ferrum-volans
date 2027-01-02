# 1. The game in ten minutes

Read this chapter first. The others can then be read in any order.

## What it is

Ferrum volans is an action game about **giant armed machines that fight at high speed**. You fly a mech that is 17 meters tall, seen from behind. You skate over the ground on jets, dash out of the way of shots, charge an engine that throws you a kilometer across the sky, and come down on somebody with a blade of light.

A fight can be a duel against a bot, a named rival or a friend, a battle with thirty or more machines, or one of thirteen missions with goals, which take two to four minutes each. Or it can be one of nine in a row, in a mech that keeps its damage.

## What it should feel like

Whoever rebuilds the game will have to decide a hundred things that this document doesn't mention. These are the ideas to decide by.

1. **Powerful and fast at once.** The mech is heavy, and it is the fastest thing around. Weight comes from how it starts, stops, leans and lands, never from making the player wait. A press does something in the very next tick.
2. **Almost too many shots, but every one can be read.** The air is full of missiles and light. Yet each weapon that does real damage announces itself (it glows, then flashes) and leaves enough time to dash. If you are hit, you can say what you should have done.
3. **Dash when they shoot, shoot when they have dashed.** This is the basic rhythm of every fight. A dash makes you hard to hit and ruins your own aim for a moment.
4. **Bold play pays.** Shots that only just miss you, and sheer speed, fill a meter, and that meter pays for the strongest moves. Hiding pays nothing.
5. **Simple to begin with.** Aiming is helped a lot: weapons lead a locked target by themselves. What a player has to learn is *when* and *where to*, not how to keep a cross on something.
6. **The world gives way.** Crates burst, walls get holes, towers fall on people, ice breaks, ships are cut in half.
7. **The same start and the same inputs give the same fight.** Bit for bit, on every machine. Online play, replays, the slow finishing cut and most tests are built on that.

## The fight as a loop

```text
        find them ──> close in, or keep away ──> bait or read a shot ──> dash
           ▲                                                               │
           │                                                               ▼
     energy comes back <── break off <── blade, grab or Commit <── shoot while they recover
```

What limits you is **energy** (chapter 3). Dashing, climbing and launching spend it, and it comes back within seconds once you stop. What ends you is **armor**: one number, which doesn't come back.

A mech can do these things. Each is a part of a later chapter.

| | In one sentence | Chapter |
| --- | --- | --- |
| Skate | Cruise over the ground at over 200 km/h and as long as you like | 3 |
| Dash | A burst to any side, or held, for as long as there is energy | 3 |
| Burst up, hover, glide | Get off the ground, stay there, or let go of the engines and keep the speed | 3 |
| Afterburner | Hold to charge, let go to be thrown a kilometer | 3 |
| Lock | Keep an enemy near the middle of the view, and the guns follow | 4 |
| Two hands, one shoulder | Three weapons at most, out of some thirty kinds | 4 |
| Firebrand | Put the guns away, draw a blade, and be fast and easy to hurt | 5 |
| Parry and block | Turn a blade aside in the right moment | 5 |
| Grab | Fly into somebody and drag them through a wall | 7 |
| Reprisal and Commit | What the meter for bold play buys: a volley, or time that stands still while you plan a charge | 7 |

## The ways to play

| | |
| --- | --- |
| **First flight** | Three minutes that teach the moves |
| **Duel** | One against one, in any of ten arenas, against a bot on three levels or one of twelve rivals. Also with blades only |
| **Battle** | Three full mechs and fifteen light ones on each side, over relays to take and siege guns to break |
| **Campaign** | Eleven missions in three acts, two more beside them, and hunts for the rivals |
| **Survival** | Nine fights in a row with the same armor, and something to pick after each |
| **Online** | A duel with a friend, or a battle at their side |
| **Practice and free roam** | A target that does what you ask for, or a place to yourself |

## The story

It is told only over the radio, a line or two at a time.

The war is over, and every war machine has been ordered to stand down. **Eight pilots refuse.** The Registrar, who is exact, dry and tired, keeps the list of their names, and you fly the last mech that is still allowed to fight. Mission by mission, names are crossed out. Some of them fall, some give up, and one comes back to help. One name isn't on the list until the end, and it is yours.

Four more pilots were never told that the war is over.

## How the whole thing is built

```text
   keys, gamepad ──┐
   bots ───────────┼──> one input for each mech ──> SIMULATION ──> state ──> picture, animation (12, 13)
   the network ────┘      60 times a second        (chapters 2-10)   └──> events ──> effects, sound, music (13, 14)
```

- **The simulation** is the game. It is a plain program without graphics, with whole numbers only. It takes one small input for each mech, 60 times a second, and works out the next state.
- **Everything else** looks at that state and shows it. It never changes it. Bots, players and the network all give the same kind of input, so a bot can't do anything that you can't.

This split is the one decision in this document that shouldn't be changed. Almost everything good about the code follows from it: fights can be tested without a screen, played thousands of times over night, sent over a network as a few bytes, and watched again.

## Words used in this document

| Word | What it means |
| --- | --- |
| Tick | One step of the simulation, 1/60 of a second |
| Full mech | A mech with parts, weapons and all the moves, flown by a player or a bot |
| Light mech | A small, simple machine with one weapon. Battles and missions have many |
| Rival, ace | A named pilot with a mech, a way to fight and a song of their own |
| Armor | The health of a mech. One number |
| Impact, stagger | What hits add up to besides damage, and the moment of helplessness when it is full |
| Nerve | The meter for bold play |
| Lock | The target that the weapons follow |
| Wind-up | The time from the press of a trigger to the shot, in which the gun glows |
| Firebrand | The blade that every mech has |
| Prop | A thing in an arena that can break |
| Tuning | The list of all numbers that shape the play |
