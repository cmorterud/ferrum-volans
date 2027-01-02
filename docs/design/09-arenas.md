# 9. Arenas and what breaks

## What an arena is

An arena is a square with a floor, a ceiling and boxes in it. Most are **2 km across and 450 m high**, because an afterburner covers half of that in one go. What the simulation knows of one is only this:

```text
Arena
    half                      # from the middle to each edge
    floor, ceiling            # nobody gets below or above
    solids: [box]             # all boxes stand square to the axes: min and max corner
    props:  [kind, box]       # what breaks
    landmarks: [[box]]        # great things that can be brought down as a whole
    spawns: two places and the way each faces
    ground: metal, ice or water       # only for the marks that hits leave
    vents, lanes, breach, storm, melts, surge, space       # what the place does to a mech, all optional
```

There are no slopes and no round walls. A tilted hull or a curved gasworks is drawn as what it is, and stands in the simulation as the boxes that fit it best. That keeps a collision exact, cheap and the same on every machine, and one can climb anything in steps.

Four rules hold for all of them:

- **Nobody starts on the better side.** Only one half of an arena is written down. The other is the same, turned half way round the middle: `(x, y, z)` becomes `(-x, y, -z)`.
- **There is a way for a launch.** Between big things there are at least 40 to 60 m, and through the big things there is often a gap as well. A fight at 250 m/s needs streets and not corridors.
- **There is something at every height:** low walls of 10 to 20 m to stand behind, roofs in steps to climb by jumps, a bridge to go under or stand on, and towers to break a lock with.
- **Each has one danger of its own,** on a beat that can be learned, with a warning long enough to get away from.

To find fast what a shot could hit, the arena has a grid of squares of 64 m, each with a list of the boxes on it. A shot that moves less than one square per tick looks only at the squares it crosses.

If you build the game again you may place the boxes as you like by these rules, and it will play the same. The maps below are drawn from the real ones: the darker, the higher; a dashed edge means that one can pass below; brown breaks, red explodes.

## The ten places

### Colony

![Map of the colony from above](maps/colony.svg)

A stretch of a space colony's rim, with Earth beside it. This is the plain one, without a danger of its own: two low steps and two masts in the middle, a bridge on each side, four towers with streets between them, a stair of four roofs, and long ribs with a lane between. Further out the blocks stand wide apart.

### Shipfall

![Map of Shipfall from above](maps/shipfall.svg)

A warship of 1.4 km broke its back on an ice moon. The hull lies across the middle: one can go round it, over it, through the break, or through it from end to end. The red circles are **steam vents**. Each goes off every 780 ticks (13 s): it rumbles for 100 ticks, and then blows for 270. Whoever stands in it is carried up at 120 m/s, high enough for the decks. The one in the middle is 330 m high. Nobody sees or locks through steam, but shots pass.

### Headlong

![Map of Headlong from above](maps/headlong.svg)

The back of a starship at full speed. Four **cargo tracks** run along it. Whoever is less than 30 m over one is carried at **100 m/s**: blue to the bow, amber to the engines. A mech's own moves work on it as they do beside it, and the track's speed comes on top. Whoever leaves one keeps that speed and coasts. So an afterburner on a track is the fastest that there is.

### Drum

![Map of the Drum from above](maps/drum.svg)

A city inside a turning colony. Under the square in the middle is a **hole in the hull**. Every 1,320 ticks (22 s) its shutters give way, after a warning of 150 ticks, and for 420 ticks the air rushes out. Within 360 m it drags in whatever flies, at up to 48 m/s, and pulls it down. Whoever walks is only pulled at 13 m/s. Missiles bend off their way. The bare frame over the hole still carries a mech.

### Refinery

![Map of the Refinery from above](maps/refinery.svg)

Decks on stilts, 150 m above the clouds of a storm. There is no ground. Bridges join the middle decks; the others take a leap. Below 62 m one is in the clouds, where nobody sees or locks. Whoever sinks below 22 m is struck by **lightning**: 240 armor, a full energy tank, and a throw upward at 150 m/s, which reaches the edge of the decks again. So nobody dies of a fall, and the clouds are a way out that costs something.

### Glacier

![Map of the Glacier from above](maps/glacier.svg)

Ice, split by crevasses 56 m deep (darker), which all join up below. Over many of them lies **thin ice** (green), in plates. Each remembers all that was done to it. It bears a standing mech for **1.7 s** (`crust_holds`) all in all, twice as long a light one, and has **300 armor** (`crust_armor`) against shots. A landing at **75 m/s** (`crust_smash`) goes straight through. A plate that breaks does **30 %** (`crust_spreads`) of their armor to those beside it, and what that breaks goes 11 ticks later. So one shot can take a lake along. A mech that rises from below goes up through it.

### Forge

![Map of the Forge from above](maps/forge.svg)

A foundry beside a star. **Molten channels** cost whoever stands in them 26 armor every 6 ticks, which is 260 a second. Every 1,560 ticks (26 s), after 180 ticks of warning, the ladle over the middle **pours** for 300 ticks. The stream itself costs 110 per beat. A wave of fire 120 m long runs down every channel at 150 m/s and costs 44 per beat to whoever is less than 26 m above it.

### Tether

![Map of the Tether from above](maps/tether.svg)

A flooded plain round the foot of a cable to orbit, with a railway on stilts and barges. Every 1,560 ticks (26 s), after 180 ticks of warning, a **surge** comes down the cable: a ring of current that runs out over the water at 300 m/s. Whoever touches the water as it goes by takes 240 armor and is staggered. It is enough to be 5 m above it or to stand on anything. Light mechs hop over it, since it would be a victory that nobody earned.

### Frozen sea

![Map of the frozen sea from above](maps/frozen-sea.svg)

1,600 m of open ice with six great waves that froze as they broke, and nothing in the middle. It is made for duels. There is hardly anything to hide behind, so speed is all there is. Large battles aren't held here.

### Drift

![Map of the Drift from above](maps/drift.svg)

A dead fleet in orbit, with no ground and no gravity. How one flies there is in [chapter 3](03-movement.md). The wrecks lie at every angle: each is a few boxes that are fixed to each other in a frame of its own, and that frame is turned as a whole. To test a line or a mech against one, turn that into the wreck's frame and use the plain box test there. Those that float level can be stood on. Near the edge a push that grows turns everybody back.

## Small things that break

| What | Armor | What is special |
| --- | --- | --- |
| Container | 60 | May be stacked. If the lower one goes, those above fall |
| Mast | 40 | Tall and thin |
| Fuel tank | 60 | Explodes: 420 within 42 m, impact 70, and a push. It hurts everybody, and sets off the next tank after 7 ticks |
| Low wall | 360 | Cover for a while |
| House | 700 | Only in missions |
| Gate leaf | 900 | Only in missions |

A mech that moves at **40 m/s** (`smash_speed`) or faster goes straight through containers, masts and tanks, and at **150 m/s** (`smash_wall_speed`) through a low wall. That costs **5 %** (`smash_slows`) of its speed and nothing else. This is why nobody is ever stopped dead by a crate, which at this speed would be the worst thing that a small object can do.

## Holes in buildings

Any building in an arena can be shot through. It is a box, a hole is a smaller box, and a box minus a box is at most six boxes. So nothing but boxes is ever needed:

```text
when a shot of a full mech hits a building:
    find the worn place within 9 m of it, or begin one           # 24 are remembered
    add the damage to it
    if that is 550 (wall_armor) or more:
        make a hole there, as large as what hit it makes
        split every box that it cuts into what is left, and drop slivers under 3 m
        see what now stands on nothing                            # below
```

| What hits | Counts | Half as wide, half as deep |
| --- | --- | --- |
| Shells of the great gun and mortars | 4 times | 7 to 8 m, 8 to 9 m |
| Beams and the coil's slugs | 4 times | 11 m, 11 m |
| The great cannon | 2 times | 16 m, 14 m |
| Anything else | once | 6 m, 7 m |

A hole near the foot of a wall goes down to the ground and is high enough to walk through. There are at most 60 in a fight, and light mechs don't make any, or a battle would wear the whole city away.

**What is left falls if it has to.** After each hole, every piece above it is asked how much of its underside still rests on something. If that is less than a third, it comes down: a tall narrow piece topples the way the shot went, a long one swings down from the end that still holds, and anything else drops. Whoever is under it takes 700. What lies there afterwards is new cover.

## Bringing down a landmark

Each arena has a few towers and bridges that go down **as a whole**. They have **2,200 armor** (`topple_armor`), and great weapons do two or three times as much to them. At half of that they crack and lean, which everybody can see.

```text
when its armor is gone:
    way = the way of the last shot
    bend that by up to 28 degrees toward an enemy of whoever shot it        # as if one had aimed
    unless something would hold it up in that direction
    it falls for 0.16 s x the square root of its height in meters: 2.3 s for 200 m
    whoever it comes down on takes 950, whoever is within 28 m of that 240
    it stays there as cover
```

Hammers, the greatsword and the blade fell one in a single strike. The blade cuts it in two: the top slides off along the cut and falls, and the stump stays. A bot shoots at a tower too, if its enemy hides behind it.

A mech can go through buildings with its blade as well. **On the afterburner at 240 m/s or more with the blade out**, it swings 12 ticks before the wall and comes out on the other side, and the building comes apart in two behind it. What stays is a passage of 20 by 22 m. And with a lunge at a landmark within 48 m when no enemy is near, the mech flies along the wall with its blade in it until the thing comes loose.

## The order within a tick

Scenery has to change in the same order on every machine:

```text
1. mechs move, and go through what they are fast enough for
2. thin ice under them wears
3. tanks whose fuse has run out explode
4. pieces of buildings that hang in the air fall, and then landmarks that are on their way down
5. the danger of the place does its work: lightning, metal, the surge
6. weapons fire, shots move and hit, holes are made, fuses are lit
7. if this is a mission, its goal is looked at
```

What a hit sets off in step 6 goes on in the next tick. So a chain of explosions runs in steps that one can see.
