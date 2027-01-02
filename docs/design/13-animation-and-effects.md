# 13. Animation and effects

Nothing here is recorded. A mech has about 60 joints, and every one of them is worked out again in every frame from what the simulation says the mech is doing. That way any mix of moves looks right (a dash during a shot in a fall), any part can be swapped, and there is never a jump from one clip to the next.

The goal is **weight**. Everything a mech does costs it something that can be seen: it leans against its own speed, bends under a landing, gives when it shoots, and its heavy parts arrive later than its light ones. None of this changes the fight. The body that is hit is the plain capsule of chapter 2, whatever the limbs do.

## From state to pose

```text
each frame, for each mech, in steps of 1/60 s:
    1. read the state: speed, acceleration, on the ground?, dashing where?, charging how far?, armed with what?, hurt?
    2. turn it into weights from 0 to 1, each of which moves smoothly:
         stand, skate, boost, hover, charge, launch, brake, land, glide, limp, blade out, grip, ...
    3. each weight has a stance: a table with an angle for each joint. Add them up by weight
    4. each joint is a spring that is pulled toward that angle
         light parts are quick, heavy parts are slow and swing past the goal before they settle
    5. lean the whole body by acceleration, turn the hips to the slide, bend the spine to the target
    6. put the feet on the ground
    7. point the guns
```

The simulation runs 60 times a second and the picture as often as the screen wants. So what is drawn is always between the last two ticks: every place and angle is blended by how far the time between them has gone.

### The body

- **Lean.** The body tips against its acceleration on a spring that swings 1.5 times a second and is damped to 0.55, so it goes a little past and comes back. Lower numbers look heavier.
- **Hips and chest.** On the ground the chest stays on the aim while the hips turn to where the mech slides, by up to 0.85 radians. So a mech that slides sideways looks like a skater and not like a chess piece.
- **Landing.** The knees bend by how hard it was, and the body sinks and comes up again.
- **Hits** push the part that was struck and the body around it, and a stagger throws all of it back.
- **Loose things,** such as aerials, cables and hanging plates, swing on springs of their own.

### The feet

Feet that slide on the ground ruin everything else, so they have rules of their own.

```text
each foot stays where it was put down, until
    it is more than 1.3 m or 0.42 radians from where it should be,
    or more than 0.3 m or 0.12 radians for over 0.35 s
then it takes a step: 0.27 s long, lifted by 0.75 m, and only one foot at a time
over 9 m/s the mech doesn't walk any more: both feet skate on their jets
the knee follows from the hip and the foot (two bones, one angle)
if a leg can't reach, the body comes down until it does
```

Mechs with four legs have the same with a pattern for which feet may be up together.

### The guns

- The body does most of the aiming. It bends at the waist, kneels to shoot down, leans back to shoot up, and in the air the whole mech tips.
- The arm does the rest, and turns with a small delay.
- A shot kicks the gun, then the arm, then the body. The aim of the simulation isn't touched by that, so shots go where the cross is, even while the gun is still coming down.
- When the blade is drawn, what the hands hold burns away to the grip from both ends, and the blade grows out of it. When it is put away they come back the same way.

### The engines

The two engines on the back turn toward where thrust has to go, up to 0.8 radians. They swing out further in a climb, and for a dash backward the mech throws itself on its back so that they blow ahead under its feet. Small nozzles on the shoulders and legs fire for whatever the engines can't push. A flame shows at each nozzle only as far as that one really points the right way. So an enemy's fire tells where they are about to go, and a good player reads it.

## Effects

All see-through things, that is every flame, spark, trail, flash, ring and cloud, are flat squares that face the camera, in **one mesh that is sorted from far to near and drawn once**. There are at most 2,600. Each square says what it is (glow, smoke, streak, shock ring, beam, star, lightning, jet, trail) and how old, and a single shader paints it. Large fireballs are solid balls with a skin of cloud that is torn open by holes, because a hundred layers of see-through smoke over the whole screen would be the most expensive thing in the game.

What belongs to what:

| Event | What is seen |
| --- | --- |
| Boost | Two steady flames with a bright root, a glow on the ground, and dust or spray if it is low |
| Dash | A hard burst from the nozzles that push, a short ring, and a streak behind |
| Charging the afterburner | Light is drawn in from around, the vanes on the engines open and glow, and everything shakes |
| Launch | One white flash, two or three shock rings, a wall of dust along the ground, then a cone of vapor round the mech and a long flame |
| Gun | A star at the muzzle, different each time, the gun's kick, a case that is thrown out and falls |
| Missiles | A door opens, each leaves with a puff, and draws a ribbon of smoke that fades |
| Beam | A thin line first, which is the warning, then a white core in colored light with ripples running along it |
| A hit | Depends on the weapon **and** on what was struck: mech, building, deck, water, ice, or nothing at all. A flash, sparks that bounce, molten drops, pieces, smoke, and a scar |
| A mech is destroyed | It comes apart at the joints or along a cut, each piece falls by itself, fuel goes up, and smoke stands over the place for a while |

Two rules about effects matter for play:

- **Warnings are never left out.** When frames come late, show effects go first. Anything that says that a shot is coming stays.
- **What is yours and what is theirs has different colors,** and what will hit you is brighter than the rest.

### Missiles that come near

When missiles are about to hit the player, a ring of light closes on the mech and arrives when they do. It is the clearest sign of *when* to dash. In a replay it is left out.

## Cutting things in two

The blade cuts mechs, buildings, bridges and ships along the line that it went.

```text
cut(mesh, plane):
    for each triangle:
        all on one side -> that half gets it
        across          -> split it in up to three, and remember the edge that lies in the plane
    join those edges into loops
    fill the loops: a loop inside another is a hole, one inside that is solid again
        (this is what makes a wall look like a wall and not like a block)
    paint the fill: cables and frames for a mech, floors and rooms for a building
    the rim glows for a few meters' worth of heat and cools over seconds
```

It is done away from the main work, on another thread, because a large mesh takes some milliseconds. For a mech each of its pieces is cut by the same plane, and then whatever still hangs together by joints falls as one.

Which half falls, and where to, is decided by the simulation if it matters (chapter 9). If not, as for a destroyed mech, it is only for show.

## The finishing cut

The one moment that the game stops for. When the blade ends a full mech, and the player is either of the two, time slows down **before** the blade lands, the camera swings round to both, the blade goes through, and the mech comes apart along that line.

The trick is to know it beforehand. As the same inputs always lead to the same fight, the game can look ahead:

```text
each tick, if a strike is under way that could be the last one:
    copy the world, the bots and the player's held keys
    play the copy on by 10 ticks, or by 3 if the player is the one struck, who could not dodge any more
    if somebody is cut down in the copy:
        slow time down now
        for those ticks, feed the real fight exactly the inputs that the copy had
```

So nothing is faked. But two mechs that pass each other at hundreds of meters a second don't look like anything, so during it both are *drawn* on one smooth curve that brings the blade where it does go through. The simulation only runs slower: it goes down to 6 % of its speed while the blade passes, which begins 0.6 s before it lands, and to 30 % while the halves slide apart for about a second. A setting turns it off. Online there is none, since time can't slow down for only one of two players.

## Scenes

Missions have moments when the camera leaves the player: a fortress's foot comes down between the roofs, a rocket leaves its pad. All follow the same rules. Nothing can hurt the player meanwhile, each lasts 8 s at the most and is seen once in a fight, a key ends it, and all of it follows from the tick it began in, so it is the same each time.

**The way to a fight** is such a scene as well. While the place loads, one's own mech flies on its afterburner toward it, with its friends beside it in a battle. When everything is ready they dive into a bright light, and out of that the same mechs come down into the fight. Any key ends it from then on.

**Rivals** arrive in one of several ways that fit them, such as stepping out of smoke or falling out of the sky, with their name in large letters. They leave in one as well.
