# Battles

Large battles, and the light mechs in them. Back to the [README](../README.md).

## A battle

`cargo run --release -- --battle` skips the menu and starts one. There are three full mechs and fifteen light ones on
each side, and bots drive all but yours. Blue marks are friends and red ones enemies, the large ones full mechs. Your own shots
are bright blue, your friends' a paler teal, and the enemy's red.

- Each side has a **strength**, 200 as a rule, in the bars at the top. A light mech lost costs 1 and a full one 4. The side that
  gets to 0 loses. Until then whoever is destroyed comes back, the light ones from above, in waves.
- **Light mechs** walk, never dash, and have one weapon and thin armor. Most have a lance: it glows for a good half
  second, and then fires a bolt that hurts. Every third squad has a rack of four rockets instead. They come on in squads of five,
  spread out in an arc, and take turns to fire, so a crowd of them is a rhythm to dodge and not a wall.
- **How they go down** depends on how hard they were hit: they topple and burn until they blow up, come apart at once, or
  their thrusters carry them off in a corkscrew. A hit that doesn't destroy one makes it reel. All of this is only for show.
- A laser bolt goes on through the light mechs it destroys, a missile barrage shares itself out over a crowd, and an
  afterburner launch goes straight through them.
- Shots pass through friends, and blasts spare them.
- **How deep you are in** decides how many of them aim at you: how many more enemies than friends there are within 200 m.
  Far out one full mech at a time does, and few of the light ones. Next to your friends two may. Alone in the middle all of them
  do, and light mechs fire at you far more often. Whoever isn't aiming at you shoots at your friends, or wide past you, so there is
  as much in the air as ever. An enemy you have locked is always allowed to fight back.
- **Speed is cover** from light mechs. Their bolts fall behind a mech that boosts, and their rockets can't follow a fast one
  through its turn. They hit whoever stands still.
- **Shots on their way into you are bright**, and those that will go by are dim. That changes while you move, so a dodge
  that works shows at once. Your own shots and your friends' look the same as always.
- **An arrow round the middle** points to a heavy shot from somebody you can't see: amber and beating while they wind up, red once
  it is on its way.
- **Easy, normal and hard** are under **More options** in **Free play** and in the pause, or `--level easy`. They set how well the bots of both sides
  play, and how many of the enemies turn to you. Every other friend plays one level better.

A friend at another computer can be [on your side](online.md#a-battle-together).

`--battle-of 4x30` sets how many full and how many light mechs each side has.

## Enemies that nobody pilots

Six kinds of light mechs only fight on the enemy's side: two legs, two arms, a small head and one weapon, 12 to 15 m tall. Any of them can
come in tens, so each has a warning to heed and a way to be beaten that is quicker than shooting through its armor.

| | What it does | How it is beaten |
| --- | --- | --- |
| **Lancer**, on the ground | Glows, then fires one bolt | Dash on the glow |
| **Drummer**, on the ground | Plants its feet, spins up and hoses you with a machine gun, then has to let it cool | Cross the stream, strike in the pause. Its drum goes up and takes its neighbors along |
| **Stoker**, on the ground | Two beam guns on the shoulders load for long and fire together | Any good hit while they glow blows it up |
| **Skate**, in the air only | Comes down in a straight line with its machine gun running | Shoot it as it dives: the wreck keeps going, and bursts on whoever is below |
| **Garfish**, in space | Darts about, and stands still only to aim one quick bolt | Wait for it to stand still |
| **Grouper**, in space | Slow, and slow to turn. One strong bolt after a long warning | Get behind it. Its tanks burst |

In a battle the other side is a **mixed army** of them: seven Lancers, two Drummers, three Stokers and three Skates for every fifteen, and in
the Drift four Garfish for every Grouper. None of them has rockets, so on the ground their side can lose 230 and not 200, and in
the Drift, where they are the better shots, 180. With that a battle takes about as long and ends as close as one against
**lances and rockets**, which are what your own side has, and which **More options** still offers. `--enemies mixed` and
`--enemies rockets` pick one from the command line, and scripted runs have rockets unless they are told otherwise.

`--enemies` also takes the kinds one by one, and puts them on the other side in turn:
`--battle-of 1x10 --enemies stoker`, or `--battle-of 3x15 --enemies lancer,drummer,skate`. `rocketeer` works too.
