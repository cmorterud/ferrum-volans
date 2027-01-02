# 12. The picture

This chapter is about everything on the screen that isn't moving by itself: the models, their paint, the light, the camera and what is written over the fight. Chapter 13 has the animation and the effects.

None of it changes a fight. The picture reads the state of the simulation and never writes to it, so a rebuild may look entirely different and still be the same game. But two things in this chapter are part of how it plays, and they are worth copying with care: **the camera**, because it is most of what makes a mech feel heavy and fast, and **the words and marks on the screen**, because they are how a player learns what is about to hit them.

## What it is meant to look like

- **Large.** A mech is 17 m tall and the world is made for it. Scale comes from small things next to large ones: lit windows, railings, handholds, hatches, people-sized doors.
- **Worn machinery, not toys.** Paint is chipped at the edges, soot runs down from vents, and what lies under the armor is pipes, ribs and cables. The damage of a fight is added to that and stays.
- **Clear shapes.** Big plain plates with detail gathered in the gaps between them. A mech has to be known by its outline at 300 m, where it is a few dozen pixels tall.
- **Light means something.** Whatever glows is hot, about to fire, or an enemy's. Backgrounds are kept dimmer and cooler than shots.

Every design is this game's own. That is a rule of the project, and anybody who builds on it should keep it.

## What can't be rebuilt from words

The mechs, weapons, buildings and textures are made by scripts: 76 Python programs that build the models in Blender, plate by plate, and paint the textures from noise and shapes. They hold tens of thousands of coordinates, and no description replaces them. With this document you can make models that **fit** the game, with the right size, joints, and behavior, but not the same ones. To have the same ones, run the scripts in `art/`, which are free software like the rest. The only pictures not made by a script are two photographs of Earth by NASA.

### What a model has to be

A model that follows these rules works with everything in this document.

| Rule | Why |
| --- | --- |
| One unit is a metre, up is +y, and a mech faces −z with the point between its feet at zero. | The simulation has the same. |
| A mech is about 60 stiff pieces, each with a joint that it turns about. Nothing bends. | It is a machine, and stiff pieces can be cut, shot off and moved without weights. |
| The frame has a pelvis, a torso, a head, two arms in three pieces, two legs in four, and engines with leaves that open. | The animation in chapter 13 turns exactly these. |
| Each part of a mech (chapter 6) hangs from a joint of the frame, and each weapon has a grip that lies in the hand and a point where shots leave. | Any weapon goes in any hand. |
| Each part also comes as a very plain version of itself. | Only that is drawn into shadows, which halves their cost. |
| A model says which *kind* of surface each face is (armor, trim, accent, machinery, bare metal, engine, marking, light), never its color. | The same model is then every paint job, hot or cold, and burned or new. |
| Each corner carries four numbers: how deep in a corner it lies, how exposed an edge it is on, a tint, and how much damage its plate takes before it comes off. | Shading in corners, worn edges and falling plates then cost nothing. |

## How a surface gets its look

All of a mech is painted by one shader. For every dot it starts from the kind of surface and goes through these layers, in this order.

1. **The paint.** Each mech has three: one for the armor, one for the trim and one accent. A design may have a pattern (shards, warning stripes, two halves, bleached from above, broad bands, blotches), laid through the mech as it stands, so that it runs on from part to part. A finish can make it pearly, which is another color at a slant.
2. **Markings:** a number, a name, an emblem, and a stripe on the right arm for each fight won.
3. **Wear.** Where the edge number is high, noise eats the paint down to primer and then to metal. The weather a mech has been through is laid over that: rust that runs down from bare spots, soot, frost, or dust from below.
4. **Damage.** A part that has been hit is dark with soot in patches that spread. A plate past what it can take shrinks to nothing and bares the machinery, which is lit by its own fires. The edges of plates about to go glow.
5. **Scars,** where each shot struck (below).
6. **Heat.** Metal near the engines goes from dull red through orange to white as they work.
7. **What the place leaves on it:** snow, ash, sand, water (below).

Scenery has the same minus the mech's own layers: plating with panels and seams, windows, decals for dirt and numbers, scars, and weather.

### Scars

A hit changes the surface itself, and doesn't lay a picture on top. So a hole follows each plate and gap under it.

```text
a scar: where, how large, which way is out, what kind, which way the shot came, when, how hot
kinds: bullet, shell, beam, blast, cold plasma, warm plasma

to draw a dot:
    for each scar near it:
        metal:   a hole with a lip pushed up round it, bare steel, then the colors of heated steel
        ceramic: cracks between broken pieces
        ice:     a white crater with cracks running out
        add soot round it, and a glow that fades while it cools
```

The arena has room for 320 great scars and 704 small ones, and when it is full the oldest go. To find those near a dot quickly, space is divided into cubes of 8 m, and each has a list of up to eight. A mech keeps 16 for every part of it, in that part's own space, so they move along with it. Another hit in the same spot heats the old scar again and widens it instead of adding one. The glow is gone within a minute.

### What the weather leaves

In some places something lies on the ground and on the mechs: snow on the glacier and the ice moon, ash at the star forge, spray at the tether, mist at the refinery, and snow, sand or sea water in some missions. Each part of a mech has an amount of it, which settles on whatever faces up. It is shaken off by speed, blown off by jets, melted by heat and blasts, and it gathers again slowly, over two to three minutes. The ground has a map of 2,048 × 2,048 dots round the fight that says how much is gone where. Feet, jets up to 45 m above it and blasts all rub it out, and it fills up again. Where snow has just melted, the ground is wet. At the bottom of the sea the same map holds silt.

## Light and sky

- **One sun.** Each place has one light that throws shadows, and a soft light from its sky. Nothing else throws any. Great blasts light up what is around them for a moment, with at most eight such lights at a time.
- **Shadows** are drawn into two to four pictures of growing size, the nearest for the ground round the player.
- **The sky** of each place is worked out in a shader, in one draw: stars, a planet with its air, rings, moons, a sun. It is also turned into a small picture that metal reflects.
- **Brightness** is kept beyond what a screen can show. What is brighter than white glows over its edges, and that is why blades and beams look like light and not like paint.
- **Far things** are moved by their shader alone: ships on their ways, columns of mechs, flashes of a war. They cost the processor nothing and are all in one mesh.

Each place has one idea that carries its look:

| Place | What one sees |
| --- | --- |
| Colony | The land climbs at both ends of the deck and closes overhead into a wheel, with Earth, blue and huge, out of its open sides. |
| Shipfall | A broken warship across an ice moon, under a giant planet with rings. |
| Drum city | A city inside of a cylinder: streets and lights overhead, a lamp down the axis, and a hole in the ground with stars in it. |
| Refinery | Decks on stilts over a sea of storm clouds, lit from below by lightning. |
| Glacier | Blue ice in layers, crevasses, and an aurora over the dark half of the sky. |
| Star forge | A red star that fills a third of the sky, and molten metal in the deck. |
| Tether | A flooded plain at sunset that mirrors everything, and one cable that goes up out of sight. |
| Starship | Stars drawn out into streaks, and rings of light that the ship flies through. |
| Frozen sea | Waves that froze as they broke, clear black ice with cracks at different depths, and a black hole that pulls a star apart. |
| Drift | Wrecks of a fleet over a green planet, a white sun at its edge, and no ground at all. |

**The sea of Slackwater** turns this round: only a dim glimmer comes from above, and water swallows what is far away. One sees what the player's own lamp falls on, and what shines by itself: the lamps along the road, the mines, the submarine. Lamps have a cone of light in the water, and specks drift through it. A ring of sonar is drawn as a line of light that runs over the floor and everything on it, and what lives down there lights up where something stirs the water. Both are worked out in the paint of each surface from a few numbers, so they cost no lights. Fire and smoke become hollows, steam and bubbles.

**The black hole** is the one sky that needs an algorithm. Light bends round it, so one sees the disk of gas behind it over the top and under the bottom. Following light through bent space for each dot would cost too much. But how it bends depends on only two numbers: how far beside the hole one looks, and how far round it the light has gone. So each pair is followed once when the game starts, and the results are kept in a small picture. The shader looks up where the light met the disk, and draws the gas there, brighter and whiter on the side that comes toward us.

## The camera

The view looks **exactly where the player looks, with no delay at all**. Only its *place* lags behind. So aiming is always sharp, and the weight is all in how the mech pulls away from the camera and how the camera hauls after it.

```text
each frame:
    look    = the player's aim
    home    = mech + 46 m behind + 20 m up                     (along the look)
    gap     = where the camera is - home
    gap     = gap shrinks at 4.5 a second, never over 48 m
              a third of it goes sooner once the speed is steady
              sideways it is at most 60 % of that
    push    = forward acceleration -> further behind; a dash -> swing 5 degrees; a shot -> a kick on a spring
    walls   = try 16 distances from the mech outward, and stop 1.5 m before something solid
    place   = home + gap + push, pulled in by walls
    angle   = 58 degrees, wider and narrower as below
    roll    = up to 2.5 degrees into a turn
    shake   = (how shaken it is, 0 to 1) squared * 0.045 radians of smooth noise
```

The **angle of view** tells speed better than anything else. It is measured from top to bottom and starts at 58 degrees.

| When | Degrees |
| --- | --- |
| boosting | +7 |
| afterburner lit | +24 |
| charging the afterburner | −8, as if drawing breath |
| the moment it lets go | +8 more, gone in a fraction of a second |
| looking through a long rifle's sight | −13 |

And for some moments the camera has rules of its own:

- **Commit** (chapter 7) lifts it 20 m and pulls it back 30 m, so that one sees where the charge goes.
- **Grabbing** or being grabbed brings it close.
- With a gun so wide that it would hide the target, it goes over the head or to the other side.
- **A finishing cut** (chapter 13), the arrival of a rival, and a few moments of missions have shots that are laid out beforehand. Each blends in from the player's view and back to it, plays once, and ends at a press of any key.
- At the press of a key the view turns toward the locked enemy by itself and stays on them. It closes the gap smoothly, at a rate of 7 a second. Another press ends that.

**Shake** is one amount from 0 to 1 that events add to and that runs out at 1.5 a second. As it is squared, small knocks hardly show and a few at once do.

| Adds | For |
| --- | --- |
| 0.35 | a dash |
| up to 0.6 | a landing, by the square of its speed |
| 0.6 to 1 | the afterburner letting go, by its charge |
| 0.2 and more | being hit: plus the damage divided by 500 |
| 0.1 to 0.3 | a near miss, by how near |
| 0.4 to 0.9 | firing a cannon, a great gun, a beam |
| 0.6 to 0.85 | two blades, a cut, a parry |
| 0.9 to 1 | flying into a wall, being slammed into one |

A player who gets sick from it can turn the shake down to nothing in the settings. The other numbers are in the tuning panel (chapter 15).

### What the lens does

The last step turns light into colors, and adds three things at once so that they cost one pass over the picture: a blur toward the edges at high speed (none in the middle, where one looks), rays from the sun where something stands before it, and rings of bent air from great blasts. That last one is off by default.

## Running at 60 frames a second

The goal is 60 frames a second on a laptop **in the worst moment of a fight**, because that is when it counts. Averages hide that, so what is measured is the slowest hundredth of the frames. A few rules come from it:

- **Dots cost, triangles hardly do.** See-through layers are the most expensive, since each is painted on top of the last. Smoke and fire are thinned out once they would cover the screen five times.
- **Few draws.** Everything that stands still is joined into a few large meshes, one for each kind of paint. Light mechs of a kind are one mesh, drawn many times.
- **Nothing is made ready in the middle of a fight.** A graphics card needs a moment when it first meets a new kind of paint or mesh, up to a second. So while a fight loads, one of everything that could turn up in it is drawn, tiny, behind the loading picture.
- **The picture shrinks before it stutters.** The fight is drawn to an image of its own and then stretched under the writing, which stays sharp.

```text
if frames take over 18.5 ms:  draw at 86 %, then 73 %, then 62 % of the width and height
                              leave out effects that are only for show
if over 28 ms:                go down at once
once it has been calm for 1.5 to 12 s: back up by one step, waiting longer each time it failed
```

The player picks one of four presets, or the game does by the name of the graphics card. They change the largest size of the image (1,280 × 720, 1,600 × 900, 1,920 × 1,200 or every dot of the screen), the shadows (two to four layers of 1,024 to 4,096 dots), how edges are smoothed, and effects that are only for show. **No preset shows less of the fight itself**, so nobody can be at a disadvantage or an advantage.

## What is written over the fight

The screen is kept as empty as it can be. Whatever is on it answers one of three questions.

### What will hit me?

- **Arrows** at the edge of a circle round the middle point to enemies out of view. An arrow is amber while that enemy winds up a shot, and red when it will hit.
- **A ring** of up to 24 small marks shows from which way missiles come, and how near they are.
- In a large battle, **shots that are going to hit you are drawn brighter** than all others.
- The edges of the picture go red when you are hurt.

### What can I do?

At the foot of the screen are four bars, each 372 dots wide on a full HD screen: armor, energy, the charge of Commit or the afterburner, and speed.

- **Armor.** What was just lost stays pale for 0.5 s and then drains, so one sees how much that hit took. It is red below 30 %.
- **Weapons** stand beside the bars, left and right like the mouse buttons that fire them, and others in a smaller row above. Each fills up while it loads and flashes once when it is ready. A weapon that has been ready for 8 s and never used says its key.

### Where do I aim?

- **The lock** is four corners round the target that close as it takes hold, with how much armor the target has left under them. With the blade out they are round whoever a lunge would go to.
- **The meeting mark** is a small square where a shot fired now would meet the target. Only a mech with a range finder (chapter 6) has it, for its slowest gun. Everybody else can trust the guns, which lead by themselves (chapter 4).
- **Strokes round the middle** show how far off a dash can throw a shot. They are gone once the aim is steady, and red while the lock slips.
- Two short strokes across the middle say that a shot of yours has hit.

### Words

Words are for the rare moments when something has to be done now, or when a key won't do what one expects. There are only three places for them:

| Place | What goes there |
| --- | --- |
| Top | Who is fighting, and orders of a mission |
| Middle | What has just become of your mech: *staggered*, *out of energy* |
| Under the middle | What to do this moment: *dodge*, *parry*, *jump* |

There is one more at the lock itself, which says why a gun can't hit what is locked: *too steep, jump*.

Each place shows one line at a time. A warning shows at once. Something that only tells or explains waits for half a second or more, so that it never shows if it is over by then, and each stays long enough to be read.

```text
kind       waits    stays at least    then silent for
warning    0        0.35 s            0.15 s
news       0.1 s    0.8 s             0.25 s
advice     0.5 s    0.8 s             0.3 s
```
