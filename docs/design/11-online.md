# 11. Online play and replays

Both rest on one fact from [chapter 2](02-simulation.md): **the same start and the same inputs give the same fight, bit for bit.** So nothing about a fight ever has to be sent or stored but how it began and what was pressed.

## Two players

Two people can fight a **duel**, first to three wins, or stand **side by side in a battle**, each in the place of a full mech. One *hosts* and the other *joins*, straight from one computer to the other over UDP (port 41150). There is no server.

### How it hides the distance

Each copy of the game runs the whole fight. It never waits for the other one, but guesses, and puts its guess right later. This is called *rollback*.

```text
once per tick, at each copy:
    read what is pressed here. It will count 2 ticks from now, at both copies          # the delay
    send it, with everything else that the other side hasn't confirmed yet
    for the other side, take what has arrived
        and for ticks that haven't arrived: they go on doing what they did last
    step the World, and keep a copy of it from before each tick

when an input arrives for a tick that has been played already:
    if it is what was guessed: fine
    otherwise: go back to the copy from before that tick,
               play all ticks up to now again with what is known now, within this frame

if the other side is more than 15 ticks behind: wait
```

Why each of the numbers is what it is:

- **2 ticks of delay** can't be felt (33 ms), and hide a way of 30 ms there and back completely.
- **15 ticks**, a quarter of a second, is the most that is played again in one frame. In a battle that is the most expensive thing that the simulation ever does, and the reason why the World has to be small and quick to copy.
- Inputs are repeated in every message until they are confirmed (at most 100 in one). So a lost message costs nothing, and nothing ever has to be asked for again. Each message fits into 1,100 bytes.

"They go on doing what they did last" is right nearly always, because a pilot holds keys much longer than a tick. At 100 ms there and back, the other mech is corrected by more than a meter about 15 times a minute.

### What is shown

Only what can't be taken back anymore may be shown as final. So that a mech goes down, an arm comes off or a building falls is **told a moment late**, once both inputs for that tick are known. Everything else is shown at once. If a correction moves the other mech, it is drawn sliding to its right place within a tenth of a second and doesn't jump. A sound that has been played isn't played again because its tick was.

### Staying together

- **Whoever is ahead runs a little slower,** by a few percent, until both are level. Each message says at which tick its sender is, so both can work that out. Otherwise one of them would do all the guessing.
- **Every 32 ticks both compare a checksum** of a moment that is certain. If they differ, the fight is over with a message that says so. That is a bug, and never the players' fault.
- **Before they meet, they compare a fingerprint**: each copy plays a short scripted fight and sends its checksum. Two builds that don't play the same way can't start at all. This is safer than a version number that somebody forgets to change.
- After 8 s of silence, or 15 s in which somebody talks but doesn't play on, it is over.

### Whom to trust

Anybody on the net can send anything to an open port. So a message that isn't exactly what this build would have written is nothing. Nothing in it says how much room to make. A host answers the first knock only with a number that the guest has to send back, and never with more bytes than it got, so that nobody can use it to flood somebody else. Names are cut down to a few plain letters. What is sent isn't encrypted.

Since each copy knows all of the World, somebody who changes their own copy could see through walls or have it aim for them. They can't change what happens.

### What is different from playing alone

Nobody can stop time. So a pause is only a menu, [Commit](07-daring.md) gives 1.6 s to decide while the fight goes on, and a finishing cut isn't slowed down. All rules that a player can switch off are on for both.

There is one more trap. In a fight alone each shot has a number, counted up, and its look follows from that. If a shot of theirs turns out to have come before one of yours, all later numbers change, and yours would look like another shot. So online the numbers say **in which tick** something was fired.

## Replays

Every duel, hunt, battle and practice is written down as it goes on:

```text
how it began: place, both sides' mechs, the numbers of the rules, level, dice
for each tick: the input of each full mech, as what changed since the last tick
each second: a short sum of how things stand
```

That is about 60 KB per minute for a duel. To watch it, the game simply fights it again and everything draws it as it would draw any fight.

Before it shows anything it runs through the whole fight once without drawing, compares the sums, notes where somebody went down, and leaves a **copy of the World every few seconds**. To jump to a place, take the last copy before it and step from there.

If the sums differ, this build of the game would make another fight of it. Then it says so, or shows it only up to there. The tuning is stored with each replay, so a change of balance alone spoils nothing.

The viewer has three cameras (round a mech, as the player saw it, and one that flies freely), goes from one eighth to four times the speed, and jumps by five seconds or to the next mech that goes down. The last two fights are always there, and eight more can be kept.

Missions and online fights can't be watched again: a mission has moments for the camera that aren't written down, and an online fight keeps going back to correct itself. Fights of a survival run could be, but nobody has built that.
