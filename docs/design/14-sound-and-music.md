# 14. Sound and music

There isn't one sound file in the game. Every shot, step and song is worked out by code from sine waves and noise, before the fight or while it goes on. That keeps the download small, lets sounds follow the fight exactly, and leaves no question about who owns what. A rebuild can use recordings instead. What matters is the behavior in this chapter: what is heard, from where, what gives way to what, and how the music follows the fight.

```text
simulation --events--> director: which sound, from where, how loud, how high
           --state---> director: how hard each engine works, how full a beam is, ...
           --both----> conductor: how heated is this fight?
                          |
                       mixer: 48,000 times a second, left and right
```

Nothing goes the other way: the simulation never knows that it is heard.

## How a sound is built

Everything heavy has the same four layers, and their proportions tell a cannon from a footstep.

1. **A hard edge** at the very start, a few milliseconds of noise.
2. **A body** of noise that gets darker as it dies away.
3. **A low note that drops**, for example from 120 to 35 Hz. This is the punch.
4. **A tail** that rolls on, and comes back from buildings.

All of it goes through a soft limit (a curve that flattens what is too loud), which makes it dense. Then what lies above the punch is brought out, because small speakers don't play the lowest notes, and that is where weight is heard on them.

On top come a few more tools: struck metal (several notes that don't fit each other, the high ones gone first), crackling (many small knocks, fewer and fewer), and an electric tone (one sine that bends another).

Each sound is made in a few versions, each a little higher or lower, before the game starts. When one is played it is shifted once more by up to 4 %. So no two shots in a row are the same.

Some examples of what goes into which:

| Sound | Made of |
| --- | --- |
| Afterburner lets go | Everything it held back at once: a blow, torn air, then a roar that goes away. A full charge adds a great gun's blow on top |
| Cannon | A tone that rises until the shot cuts it off, and then a hard electric tone that falls through the floor |
| Rail gun | A crack like a whip as wide as a street, metal ringing, the floor dropping away, and air falling back in |
| Blade strike | Everything is drawn in toward the edge, a blow, and metal boiling away |
| Two blades meet | A bright chord that beats against itself over a blow |
| Near miss | It is past before one hears it: a snap, and air that closes behind it |
| Nerve is full | Two beats of a heart, and over them a fifth that opens to an octave |
| Radio | A knock, the noise of an open channel, and syllables without words |

### Sounds that don't end

Engines, beams, a ship's hull and wind aren't played but made as they go, from a few levels between 0 and 1.

- **An engine** has six: turning over, boosting, holding itself up, charging, the afterburner, and air going past. They drive a low rumble, a roar whose brightness grows with the power, a growl, a turbine's note that climbs with the charge from 120 to 680 Hz and shakes harder as it fills, and the crackle of a jet. Engines bite at once (0.03 to 0.05 s) and wind down slowly (0.2 to 0.4 s), as heavy things do.
- **A beam** is two notes that don't quite agree and climb together while it charges, and then torn air over a floor that shakes. A lit blade hums like a beam that is held back, higher as it heats up.
- **Missiles nearby** are one rush of air. Sixteen are louder than one, but not sixteen times: `loudness = sum / (sum + 1)`.

## The mixer

**Where it is.** A sound is placed by where it is from the camera.

```text
loudness   = (60 m / distance) to the power 0.72, and never more than at 60 m
side       = how far right or left, and never more than 75 % to one side
brightness = duller with distance, and a little duller from behind
late       = distance / 1500 m/s, and never over 0.4 s      (the real delay would feel like lag)
echo       = more with distance
```

The player's own mech is always *right here*, wherever the camera is. The echo is four long delays that feed each other, darker each time.

**How many.** At most 32 sounds at once, and a dense fight asks for many times that. Each kind has a loudness, a weight, a least time between two and a most at once. When there is no room, the one with the least `loudness × weight × what is left of it` goes. The player's own always get in.

**What gives way.** Great sounds (a launch, a beam, a rail gun, two blades) turn everything else down for a moment, to between 20 and 60 %, and it comes back within a second. This is called ducking, and it is why they seem huge without being any louder. While the player's own afterburner charges, the world gets quieter by up to a third, as if it held its breath.

**Cues** are sounds that tell the player something: locked, locked by somebody, a missile is near, *dodge now*, out of energy. They have no place and no echo, nothing turns them down, and they always have the same note. The sharpest of them, *dodge now*, comes at the same moment as the word on the screen. Each has its own volume in the settings.

In slow time everything but the blade is dull and far off. Where the air runs out, so do the sounds.

## Who sounds like what

Every event of the simulation has an entry that says what is played. For a weapon it is a pair: what it sounds like when it fires and when the shot goes off. A heavier version of the same weapon is louder and lower, by the square root of how much more damage it does. Steps are played each 6.5 m that a mech walks.

News that is good for the listener is a higher note than bad news. A relay that is taken, for example, rings the same bell for both sides, higher for whoever took it. A siege gun on its way down is heard wherever one is, because there is something to do about it. Under water everything is duller, and the sea has three sounds of its own: the clean note of the sonar, which comes back again and again, the groan of a hull, and bubbles.

## Music

The music is played by the fight. There are no tracks that start and stop but **one piece whose parts come and go**, and they always fit because they all run in step the whole time.

### How heated it is

The **conductor** works out one number from 0 to 3.

| Heat | What it means |
| --- | --- |
| 0 | Nobody is near |
| 1 | Somebody is, and nobody has fired |
| 2 | A fight |
| 3 | As hard as a fight gets: near misses, great speed, hardly any armor left |

```text
stir   += for each hit, shot nearby, near miss, clash, grab ...   (fades with 7 s)
thrill += for what is bold: near misses, launches, clashes         (fades with 7 s)
near    = 0 if nobody is there, 0.5 to 1 by how close the nearest enemy is (1 within 1,100 m)
speed   = 0 at 130 m/s, 1 at 420 m/s
last    = how near somebody is to the end: 0 at 45 % armor, 1 at 15 %

bold  = 0.35 speed + 0.45 last + 0.15 nerve + 0.55 thrill
heat  = max(near, 0.9 speed) + min(stir / 0.7, 1) * (1 + min(bold, 1))
it follows that within 0.25 s going up, and 2.5 s going down
```

### What is played

A piece has six layers: a low bed of air, a pulse of short strings, guitars and bass, drums, the theme on brass, and a peak with choir and cymbals. A seventh is for slow time. Each comes in over a range of heat:

| Layer | Comes in |
| --- | --- |
| Air | always, softer in a fight |
| Pulse | 0.45 to 1 |
| Guitars and bass | 1.3 to 1.8 |
| Drums | 1.35 to 1.9 |
| Theme | 1.6 to 2 |
| Peak | 2.55 to 2.85 |

And some rules make this sound composed rather than mixed:

- **What comes in does so on the first beat of a bar. What goes waits for the end of four bars.** Otherwise it would flicker.
- **A fight after 14 s of peace starts the theme from its first bar**, with one struck chord.
- A goal that is reached in a mission jumps to one of the two halves of the theme on the next beat.
- **Something huge that comes down** (a tower, a ship) is known beforehand. For 8.5 s the music leads up to it, right before it there is nothing, and the blow falls with the first beat.
- Winning and losing have endings of their own.
- In slow time the tape itself slows down by up to an octave and gets dull. Behind the pause menu it is quiet and dull.
- The music makes way for loud sounds, but never goes.

### The player's theme

*Stand Down* is in D minor at 144 beats a minute, in sixteen bars that go round. Its chords are

```text
Dm Dm  B♭ B♭ | Gm Gm  E♭ A | Dm Dm  F C | B♭ Gm  E♭ A
```

The E♭, a half tone over the home note, never lets it rest. The great drums go at half the pace of everything else, which is the idea of the whole piece: *slow giants on fast feet*. The melody climbs a fifth, falls back, and does it again from higher up.

### The rivals' songs

Each of the twelve rivals has a song, and so does the last duel of the campaign. A song doesn't come and go in layers. It **winds itself up** for as long as the first half of the fight takes, and it **opens** at the moment when half of the rival's armor is gone. From then on it is a full song, as long as both stand. So the best part of the music is always the best part of the duel.

| Song of | Beats a minute | The idea |
| --- | --- | --- |
| Marrow | 172 | It charges, everybody shouts, and then there is nothing for two seconds. That is how Marrow fights |
| Odile Tarn | 108, in six | Sings to a light that goes round, like something that is rowed |
| Hush | 138, in five | A clock, ice, somebody who says *sh*, and then all of it at once. Nobody can count to it |
| Anneke Twice | 120 | All that is sung comes back from the other side a beat later, by somebody else, and it fits |
| Merrin Gale | 186, in six | A jig whose first beat is hardly ever there: who has no weight doesn't land |
| Old Patience | 76 | A work song. It never goes any faster. There is only more of it each time |
| Volans | 116 | Trumpets, a harpsichord, and a voice higher than anybody should sing |
| Penitent | 144 | A hymn with an organ. When the seal breaks, the same hymn with the sword drawn |
| Verdict | 96 | Somebody whistles far away. Every eight bars all of it stops, for one shot |
| Vigil | 96, in three | A lullaby on a music box as long as the shield is shut, and still the same lullaby when it opens |
| Cinder | 168, in seven | A forge, two knives, and women who sing from mountain to mountain |
| Marshal | 84, in triplets | Pipes and as many drums as it takes |
| The last duel | 148 | It winds itself up over one low note, and then a chorus opens, sung without words |

A song is written down as text: for each note how many half tones over the key's note, how many sixteenths long, and for a singer which vowel. Instruments are made like the sounds: plucked strings, bows, brass as many detuned saw waves, drums as a dropping note with a skin's noise. The singer is a model of a throat that opens and shuts and a mouth whose resonances move. They sing vowels and never a word.

All layers of a piece are worked out once, on a thread of its own, while something else loads. That takes a few seconds and about 45 MB. In a fight they are only turned up and down.

The melodies, as said, can't be had from a description. They stand as plain numbers in `crates/mech-sound/src/music`, for whoever wants to play the same.
