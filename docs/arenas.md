# Arenas

The places to fight in, and what is dangerous in each. Back to the [README](../README.md).

## The ten places

The menu has a picture of each, and N goes on to the next in the middle of a game. `cargo run --release -- --arena shipfall`
skips the menu and starts a fight there, and `--roam` with it starts without an enemy.

- **colony**: a stretch of a space colony's rim, with Earth beside it. Streets, rooftops and a bridge.
- **shipfall**: a warship 1.4 km long that broke its back on an ice moon, under a ringed giant. Go round it,
  over it along its decks, or straight through its hull on the afterburner. **Steam vents** go off
  on a beat. They rumble and leak for a moment first, and then throw up any mech that stands in them,
  far enough to reach the high decks. Nothing sees or locks through the steam, but shots pass.
- **headlong**: the back of a starship at full speed, with the stars racing by. **Cargo tracks** run the length of its
  hull and carry whoever is on them, or low over them, at 100 m/s: the blue ones to the bow, the amber ones to the
  engines. Boosting along one adds up, and an afterburner on one is the fastest there is. Your speed stays with you for
  a moment when you leave it. The one on your right at the start goes your way.
- **drum**: a city inside a turning colony. The land closes 6 km overhead, with a lamp down the middle of it.
  Fight in the streets, on the roofs, or over them. A **hole in the hull** in the square opens every 22 seconds. Lamps
  flash round it for a moment first, and then the air rushes out: it drags in whatever flies, and bends missiles off
  their way. Walking mechs are only pulled along a little, so land, or put a building in between.
- **refinery**: decks on stilts over the storms of a giant planet, held up in part by gasbags. There is no ground.
  Bridges join the middle decks, and the others take a leap or an afterburner. Nothing sees or locks into the clouds below,
  so you can cross under a deck unseen, but sink deep and **lightning** strikes: it costs armor, fills your energy
  and throws you back up over the edge.
- **glacier**: towers, arches and bridges of ice at dusk, over crevasses 56 m deep. They all join up below, so they
  are a way round as much as a hole to fall in, and the thrusters lift you out anywhere. **Thin ice**
  lies over many of them, darker and greener than the rest and without snow. It holds a standing mech for under two
  seconds and cracks louder as it goes: keep moving. A hard landing or an explosion breaks it at once,
  what breaks takes the ice beside it along, and so you can drop the enemy through it. From below you break
  straight up through it. In a battle the light mechs weigh half as much on it, and climb out on their thrusters.
  What stands in the cliffs behind the enemy's side has been dead for a long time.
- **forge**: a foundry on a platform beside a red star. **Molten channels** cut through the deck and burn any mech that
  stands in them, about a tenth of its armor every second: jump over, dash across, or take a bridge. Every 26 seconds
  the ladle over the middle glows for three seconds and then **pours**. A wave of fire runs from there down every channel
  at 150 m/s, and burns whoever is lower than 26 m over one. The falling metal itself is worse.
- **tether**: a flooded plain at sunset, round the foot of a cable to orbit. Launch between its legs, or stand on its
  deck. The harbour round it has barges, cranes and a railway on stilts. Every 26 seconds a **surge** comes down
  the cable. The water under the foot lights up for three seconds, and then a ring of current runs out over the whole
  plain. It hurts and staggers whoever touches the water as it goes by. Jump over it, or stand on something. A
  mech that boosts over the water throws up spray, which gives it away.
- **frozen-sea**: made for duels. Open ice with six great waves on it that froze as they broke, and nothing in the
  middle. There is hardly anything to hide behind, so keep moving. Overhead a black hole pulls a star apart, and the
  ice mirrors it. No battles are fought here.
- **drift**: a fleet that died in orbit over a green planet, and the harbour it was defending. There is no ground and
  **no gravity**: see [below](#without-gravity). Made for a battle.

## What lies there

The place leaves its marks on the mechs, and they leave theirs on the place. None of it changes how anything moves or what it takes.

- On the **glacier** everybody begins snowed in. Hits and launches throw the snow off, engines and a lit blade melt it, and the wet
  armor freezes over again. Speed blows most of it away. On **shipfall** it is mostly frost.
- In the city of **whiteout**, the bonus mission, snow lies in drifts up to the knee and sinks wherever a blast, a jet, a foot or a dash has been, down to
  the wet street. The storm covers that again in about a minute.
- At the bottom of the sea in **slackwater**, the other bonus mission, it is silt. Feet, jets and blasts blow it off the rock and leave it hanging in the water, and it
  settles again in about a minute. Every blast leaves a hole in the water that falls shut, and everything hot leaves bubbles.
- In the **forge** it is ash, and sparks that glow for a moment where they come down. At the **spaceport** it is sand.
- On the **tether** legs get wet from below, and a hard landing soaks all of you. In the clouds of the **refinery** everything is damp.
- Snow, ash and sand on the ground show where somebody walked, slid, landed or flew low, and what went off there. Two or three
  minutes later it is covered again.

## Without gravity

In the drift, and in the missions out in space, every mech floats, and flying costs no energy. Up on the screen is always the
same way, so you can't lose it.

- You fly where you look: forward goes up when you look up.
- Space is the same [burst up and fast climb](controls.md#dash) as anywhere, and costs the same. Nothing brings you back down,
  so a tap is a step of about 35 m, and you hang there after it. Hold C to sink gently, which is free and good for small
  corrections. With an empty tank Space still floats you up, slowly.
- Let go, and you **drift on** and slow down gently. A heavy mech takes clearly longer to turn and to stop than a light one.
- A **dash** goes the way you push, up and down too, and costs energy as anywhere. So does the **afterburner**.
- Light mechs fly there, round the wrecks, as slowly as they walk elsewhere. They still never dash.
- The wrecks are cover, whichever way they lie, and what floats between them breaks as it does on the ground. You can stand on
  a deck that lies level.
- What needs ground to land on elsewhere works in mid-air: mortar shells go off at the places they were marked for, and a cluster
  shell throws its bomblets down.
- Red buoys mark the edge of the field. Past them something pushes you back in, harder the further you go.
