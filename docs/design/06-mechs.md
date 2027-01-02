# 6. Mechs and their parts

A mech is a list of parts, and a part is a list of changes to the table of numbers. That is all there is to it in the simulation. A heavy leg is a leg that changes the armor, the jump and the weight. This makes it cheap to add a part, and every part works with every other.

## Slots

| Slot | Takes | Notes |
| --- | --- | --- |
| Head | a head | mostly how it locks |
| Torso | a torso | armor, tank |
| Arms | a pair of arms | turning, recoil, or help for one kind of weapon |
| Legs | a pair of legs, or four | walking, jumping, landing |
| Engines | a pair of engines | boost, dash, afterburner |
| Right hand, left hand | any hand weapon | or one great weapon for both, with a trigger each |
| Shoulders | a shoulder weapon | missiles, rockets, mortars, drones, a lamp, or armor |
| Fitting 1 and 2 | a fitting, or nothing | flares, gyros, a spare tank, a range finder |
| Core | a core, or nothing | see chapter 4 |

[The list of parts](parts.md) has every one of them, with its weight and what it changes.

## From parts to numbers

Each tick, each mech has a **rig**: one table of numbers for its body, and one more for each weapon. They start as copies of the game's table.

```text
rig(mech):
    body = the game's numbers
    for each part worn:             body[name] = body[name] * times, or + plus
    for each weapon:                weapon = copy of the game's numbers, with only that weapon's own changes
    lightness = 100 / weight
    body = body with weight applied
    then whatever is true now changes it: blade out, charging a beam, core running, shield up, ...
```

A part changes the whole mech. A weapon's changes stay with that weapon, so two laser cannons in two hands can be different.

**Weight** is the sum of all tons, and the default mech has exactly 100. What weight does depends on the kind of number:

| Kind of number | Changed by |
| --- | --- |
| Accelerations, brakes, recoil, how hard hits throw the mech | all of the lightness |
| Top speeds, turning | half of the difference |
| Spooling up, landing | the other way round: weight / 100 |

So a mech of 125 tons accelerates at 80 % and boosts at 90 %. Heavier is never just worse, since heavy parts bring armor, and hits move a heavy mech less. Losing armor in flight, or an arm, or the outer shell makes a mech lighter at once.

## Parts that move

A few parts change what they do while you play, and show it. Each is a small rule of its own:

- **A visor** drops over the eyes after holding the aim on somebody for **0.5 s** (`visor_time`). Then the mech locks from twice as far and its shots stray less. A dash throws it up again.
- **Shield halves** at the forearms shut in front when the stick is let go and the mech is slower than **14 m/s** (`shield_from`), in **0.25 s** (`shield_time`). Hits from ahead do half as much then. Above **30 m/s** (`shield_until`) they are torn open.
- **Air brakes** in the calves open when the stick is let go at speed. The mech stops in half the distance, and a jump within **0.6 s** (`stop_spring`) of a hard stop goes higher.
- **Scales** over a furnace lift the hotter the engines run: faster, a fuller tank, and hits hurt more.
- **Tiles over embers** lift the more armor is gone: faster, and strikes come sooner. The mech is at its best when it is nearly dead.
- **Spines on the engines** burst open with the afterburner, which then steers more than twice as well.
- **Gates in the chest** open on two guns (chapter 4).

A moving part is worth more to a player than a number, because they can see what it does and when.

## Three kinds of mech

**Mechs you build.** Any part goes with any other. The hangar shows five bars (armor, speed, dash, energy, firepower), which come from the rig and aren't kept anywhere, and the few differences that one would notice.

**Ready-made mechs.** Seven mechs whose parts only go together. Each has one weapon that no one else has, with one use for each mouse button, and nothing on its shoulders. They are for whoever wants to play and not to build, and they are the clearest examples of what the rules can do:

| | Left | Right | Speed |
| --- | --- | --- | --- |
| Seawall | A wide beam after a short charge | A shield on the arm | average |
| Groundswell | Charge and let go: a beam 28 m wide | Digs in, and charges twice as fast | 85 % |
| Carapace | Fourteen bolts of light at once | Six plates leave its back and stand before it as a wall. It can shoot from behind it | 85 % |
| Skipjack | One slug for each click, six to a magazine | A small shield | 125 % |
| Cloudburst | A rotary cannon on each arm | 48 missiles in three waves | average |
| Crosscurrent | The beam in the right hand | The one in the left. Both together: one great beam | average |
| Marlin | A rifle whose beam goes through everybody | Holds it steady: farther and harder | average |

**Signature mechs.** Each is one idea that was followed to its end, such as a hermit crab that moved into a battleship's turret. Their parts can be taken apart and worn with others. Most belong to a rival (chapter 8), and a player gets the parts by beating that rival.

## Looks

A design also holds paint (a color for the armor, accents, bare metal, sensors, flames and shots; a pattern, a finish, wear and weather), marks (a number, a name, an emblem, a notch for every win), and things that are bolted on for looks (crests, antennas, plates, cables, fins, skirts, a cloak). None of it changes how a mech plays. The simulation doesn't know about any of it. Chapter 12 says how it is drawn.

A design is a small text file with these four parts: `[parts]`, `[paint]`, `[marks]` and `[extras]`. What it leaves out is the default.

## If you design more parts

- Say in one line what somebody would *notice*. A part that only shifts three numbers by 5 % isn't worth having. Several such were put away.
- Give something and take something. The best trades are of different kinds, such as armor for turning.
- Then let bots fight a few hundred duels with it. In the game's own tables no finished mech is meant to win much more than two in three against the field.
