# 10. First flight, missions, the campaign and survival

## First flight

The first thing that a new player is offered is a lesson on an open practice range, about three minutes long. It hands out the moves one at a time. Each has one line of text and the keys as the player has them, is learned by doing it, and can be skipped. Nothing in it can be lost.

| Step | What to do | What it says |
| --- | --- | --- |
| Move | Fly to a light | Fly to the light. |
| Dash | Dash once, and hold one | It goes the way you push. To the side gets you out of a shot's way. |
| Climb | Burst up once, and hold to climb | Up works the same way. |
| Afterburner | Look at a far light, hold until the bar is full, let go | Look at the light, and go. |
| Lock and fire | Lock the target that comes down, fire what you have | Your guns follow what is locked. |
| Firebrand | Draw it, strike, and parry a lunge | You are faster with it, and easier to hurt. |
| Commit | Fill the arc, slow down time, decide | Near misses fill the arc on the right. Full, it buys you this. |
| Finish it | Destroy the target, which dodges now | Any way you like. It dodges now. |

What counts as done is read off the fight (an event of an afterburner with a full charge, for example) and not off the keys. Parts of the screen that nobody has been told about yet stay hidden.

The **practice range** itself is a duel against a target that never attacks. What the player spends is given back, nerve and core fill by themselves, and a target that is destroyed is replaced.

## What a mission is made of

A mission isn't a program of its own. It is a **plan**: data that says what differs from a battle.

```text
Plan
    place, where the player starts, where the rival appears and who that is
    goals, one after the other
    light mechs of each side, and of which kinds
    fixtures: guns and other things that stand in fixed places
    counts: percent of damage to the player on Easy, Normal, Hard
    begins, goes_on, too_late, ends: hooks for the one thing that no other mission has

Goal
    what has to be reached: a line, a target destroyed, a rival brought down to so many percent,
                            a time that has to be seen out, or something of this mission's own
    the order on the screen, in a few words
    does reaching it mend armor? do light mechs come? does the rival come? how long does it last?
```

Once per tick, after everything else, the game asks whether the goal is reached. If it is, the player gets **900 armor** (`goal_repair`) back, and **600** (`target_repair`) for each thing that had to be destroyed, and the next goal begins. With the last one the mission is won. It is lost if the player's mech is destroyed or something of the mission's own runs out. The game keeps a copy of the whole World from each time that a goal was reached. So "go on from the last goal" is nothing but putting that copy back.

**Levels.** What hits the player counts for so many percent, and the rival plays on that level. Damage that is meant to end it always does.

### Guns that can be read

Fixed guns appear in most missions, and all follow one rule. Nothing of theirs is ever in flight:

```text
a thin line follows the target for 0.8 s          # gun_warning. It points to where the target will be
the line stands still and turns bright for 0.45 s # gun_holds. This is the time to get off it
it burns, at once, along all of the line
```

A **needle** is one beam. A **scythe** sweeps across at the target's height: go over or under it. A **rake** is seven beams side by side, 46 m apart: go between them. Two of five shots are right on target, and the others close by on purpose. Guns take turns, and the nearer the player is to the goal line, the shorter the gap: from one shot every second or so far out to five per second at the end. So each run has a build-up that nobody had to write.

### Moments for the camera

Now and then the camera shows something by itself for a few seconds: a foot as large as a house that comes down, a tower that tips. During that nothing hurts the player, it is shown once, and a key ends it. The World goes on, or stands still for everybody, and what one sees is where things really are.

### The radio

The story is told by radio, a line or two at a time, with the emblem of whoever speaks. There is nothing to press. A line waits until there is nothing to dodge and no new order to read; if something comes, it goes away at once and returns later; and if it has waited too long it is never said. A line has at most two short sentences, and never explains a key.

## The story

The war is over, and all war machines have been ordered to stand down. **Eight pilots refuse.** The Registrar, who keeps the list of their names, sends out the last mech that is still allowed to fight: yours. Mission by mission, names are crossed out. Some of them fall, some give up, one comes back to help. At the end one more order comes, and it is about the one name that was never on the list: the player's. There are two answers to that, and the game calls neither of them wrong.

## The campaign

Three acts, eleven missions, in the order below, and two that stand beside them. Every mission can be flown at any time. After the first win of some of them a [ready-made mech](06-mechs.md) is opened, always right before a mission that it is good for.

Each has three marks to earn: **won**, **fast** (within a set time) and **unbeaten** (without going on from a goal). What is kept for each: the highest level it was won on, the best time, and whether it was ever done unbeaten.

| | Mission | Rival | Percent of damage on Easy, Normal, Hard | Fast within | Opens |
| --- | --- | --- | --- | --- | --- |
| **Act 1: the ground** | Freefall | Marrow | 35, 50, 64 | 200 s | skipjack |
| | Landfall | Odile Tarn | 37, 62, 95 | 210 s | cloudburst |
| | Aftershock | Old Patience | 37, 54, 82 | 200 s | crosscurrent |
| **Act 2: the way up** | Liftoff | Merrin Gale | 50, 87, 130 | 210 s | marlin |
| | Blowout | Penitent | 54, 86, 122 | 140 s | carapace |
| | Flashover | Marrow | 70, 100, 110 | 150 s | |
| | Breakaway | Anneke Twice | 100, 100, 100 | 120 s | groundswell |
| **Act 3: the last weapon** | Umbra | Odile Tarn | 55, 85, 115 | 200 s | |
| | Perigee | Volans | 56, 88, 118 | 150 s | |
| | Rearguard | Marshal, with Marrow as a friend | 85, 140, 155 | 230 s | |
| | Last Light | Volans | 110, 155, 155 | 150 s | |
| **Bonus** | Whiteout | Cinder | 40, 58, 75 | 135 s | |
| | Slackwater | Vigil | 40, 58, 75 | 195 s | |

The percentages can't be compared one to one, because a place may take off more: a duel of blades, for example, halves some hits. They were set by letting scripted pilots fly each mission over and over, so that the campaign gets harder from one to the next.

### Freefall

*Hundreds of shells fall out of orbit onto a base in winter. You are in one of them.*

1. **Steer through the flak.** From 9,600 m at 240 m/s, with nothing but steering (110 m/s to the side) and a jerk (230 m/s, every 50 ticks). Each burst is a circle at a height, seen **2.1 s** (`flak_warning`) ahead, and costs **200** (`flak_damage`). Waves come by a fixed timetable: single shots aimed at where you are going; a *wall* of bursts 64 m apart with one gap; *rings* with room in the middle; a *sweep* from one side to the other, where the way out is back where it came from; and pieces of somebody else's shell.
2. **Break out of the shell.** Possible from 430 m, by itself at 95 m. The shell flies on and wrecks everything within **96 m** (`shell_reach`), a third more if you waited until 215 m. So the brave one clears more of the base.
3. **Wreck 40 of 50 parked light mechs before they wake.** They stand in rows of five, two of them Drummers whose drums explode. An alarm sounds, and then a row gets up every **6 s** (`wake_gap`), the one farthest from you first. Friends come down behind you.
4. **Keep a carrier on the ground.** Break three of its four engines within **50 s** (`start_time`) while its crew jump off its back. It starts either way, and falls down a little later.
5. **Drive Marrow off**, down to 35 % of their armor.

### Landfall

*A fortress on a stormy cape, eleven kilometers of open sea away.*

1. **Cross the water** on the afterburner. Tanks feed it for **42 s** (`tank_burn`). More than thirty guns and a lighthouse fire as described above, and Skates dive at you in pairs. A gate falls shut behind you.
2. **Three dynamos.** Each feeds a quarter of the fortress. A shell lets only **12 %** (`dynamo_shell`) through. If somebody comes within **430 m** (`dynamo_hears`) it gathers for **1.7 s** (`dynamo_gathers`), strikes everybody within **130 m** (`dynamo_reach`), and has to stand open for **3.6 s** (`dynamo_opens`). A blade, or the mast beside it if that is brought down, goes through the shell at any time. With each, all guns of that quarter go dark.
3. **Two braces hold the lighthouse.** Stand beside one and let the lamp's own beam burn it through. Or use a blade.
4. **Drive Odile Tarn off** the cliff, down to half of their armor.
5. **Cut the hinge.** The lighthouse falls across its own fortress.

### Aftershock

*The Ostinato, a fortress that walks toward a city on six legs, each 700 m long.*

The hull is **one frame** that hangs 330 m up and never leans much. Everything on it is worked out in that frame, so that a deck on it is a deck like any other. Whoever stands on it is moved with it before they move themselves.

```text
each leg, once per 840 ticks:
    lift it out of the ground, carry it ahead, drive it down again, all in 170 ticks
    where it comes down: 1,100 to whoever is under it, and everything there breaks
    a ring runs out over the ground at 105 m/s, 150 m far: 300 to whoever is not in the air
the hull is a mass on a spring: it sinks when a leg is lifted, and leans toward the legs that are gone
```

1. **Break three of six ankles** (**900 armor**, `ankle_armor`, or one stroke of a blade). A leg without its ankle falls over like a tree, onto whatever is beside it. After each, the fortress stops and opens its **main gun**: a beam that comes down 190 m beside you and then runs after you at **92 m/s** (`maw_speed`), for **5.5 s** (`maw_burns`). It can't turn sharply, so a dash across its way leaves it behind. A tower holds it up for 170 ticks. It can't point under its own hull.
2. **Climb it and break three locks.** The hull drags itself on at **5 m/s** (`giant_drags`). Every 500 ticks it **heaves**: its lamps blink for 84 ticks, and whoever isn't in the air then is thrown off.
3. **Throw Old Patience off the hatch.** They won't jump when it heaves, and so reel for **2 s** (`heave_reels`) each time, without a shield.
4. **Drop in.**
5. **Put out the furnace** (**2,100 armor**, `furnace_armor`). It burns for 270 ticks behind turning plates, with three sheets of fire, by turns low enough to jump and high enough to stay under, and rests for 360, when the plates sink. It never loses more than a third before it shuts.
6. **Get 900 m away in 17 s** (`giant_fuse`).

It is lost if the fortress reaches the city.

### Liftoff

*A rocket more than a kilometer tall has to get to orbit, and an army comes for it.*

The rocket has **10,000 armor** (`rocket_armor`), and if that runs out the mission is lost. Goals have fixed times, and the rocket waits for nobody.

1. **Siege guns** crawl up to the pad for **18 s** (`siege_time`). While one is about to fire it stands open, and hits count **300 %** (`charge_weak`). This holds for everything that attacks the rocket.
2. **Raiders**, a flight of them, for **13 s** (`raid_time`).
3. **A beam from space** burns its way over the desert to the rocket at 92 m/s, for as long as a spotter shows it where.
4. **Catch the rocket.** It rises, faster and faster, up to **330 m/s** (`chase_speed`). If you fall behind it throttles back once. *In the simulation the rocket never moves: the ground is taken away, and whoever isn't on it sinks.* So its decks can be fought on without any special rules.
5. **Defend it** on three decks for **18 s** (`climb_time`), against light mechs and gunships. Its thrust holds everybody down as weight does. Whoever falls off is thrown back up by the exhaust, for **150 armor** (`backwash_damage`).
6. **Get above the boosters** in **11 s** (`spent_time`), before they fall away with their decks.
7. **Shoot down the gunships**, four of them. Each comes in close to fire, which is when a short gun reaches it.
8. **The engines stop, and everybody floats.** A ship is in the way: break its three generators. Merrin Gale comes.

### Blowout

*A quiet evening in a colony, until a machine as large as a tower block comes through the end wall.*

All the air wants out through the hole, and that is the whole mission. The wind is a field over the place. At each point it blows toward the hole at **44 m/s** (`air_speed`), and at twice that beside it.

```text
what somebody feels = the wind there
    x 1 if they fly, 0.3 if their feet are on the ground       # air_feet
    x 0.2 if a building stands within 60 m up the wind
    x more for a light mech, less for a heavy one
it carries them on top of their own speed, and stops at walls
every 17 s a gust: 45 % more for 3.5 s, after a warning of 2 s
```

It also carries crates, trucks, slabs, trams and the tops of buildings. Something new comes about every **0.55 s** (`wreck_gap`) or a little later. Some of it is aimed at the player, but only if they look that way. If they have their back to it, it goes by close and misses.

1. A tram ride's worth of peace. After 12 s the wall breaks.
2. **Get away from the breach**, up the wind.
3. and 4. **Cut four cables** that hold the machine in the hole. Each loose end whips across the street. Lancers and Drummers fly in through the hole, ten at a time.
5. **Penitent** comes walking up the wind.
6. **Ride the falling tower.** A tower tips and sails down the avenue into the rams that hold the emergency doors open. Its roof is a moving deck for the duel.
7. **Get back inside** within **7 s** (`air_out`) if you are dragged out.

### Flashover

*A duel with Marrow in the halls of a burning ship. Blades only, and they never go out.*

Four halls in a row, each 360 m wide and about 400 m long. [Chapter 5](05-blade.md) has the rules of the blade. Each fight ends when Marrow has lost another quarter of their armor, or the hall has held for **50 s** (`hall_time`). Then the hall **goes**: whatever hangs in the roof comes down, and after **1.2 s** (`front_waits`) a wall of fire comes from behind at **72 m/s** (`front_speed`). Get through the door, and the next hall begins, with mended armor.

Girders groan for 45 ticks before they fall (**380**, `girder_damage`); they come more often the longer a hall lasts, and rather near somebody, or nobody would ever see one. In the third hall, plates of the deck shake for 75 ticks and then drop into a burning well that throws you back out. In the last, a ring of fire closes from 215 to 84 m, and there are **85 s** (`last_hall_time`) in all.

Marrow fences like this: circle at 82 m, just out of reach; come straight in on a dash; a few strikes (two at most in the first hall, up to four in the last); then stand there for a moment without turning. Whoever steps round them then finds no guard. That moment gets shorter with each hall.

### Breakaway

*The Halyard, a space station with an arm four kilometers long, and a blade that cuts it off.*

1. **Drag your blade along the line.** A blade that is out within 180 m of the lit line is pulled into the metal by itself. Then the mech rides the line: engines on, nothing runs out, up to **320 m/s** (`rend_most`), down the back of the arm, over the edge, along the side and under the belly, in about twelve seconds. Before the three bends one has to look or push toward where it goes, or go round at less than half the speed; nobody is ever thrown off. Anneke Twice flies ahead and strikes every **2.1 s** (`chase_every`): parry. What is cut (64 parts per line) stays cut.
2. **Cut the neck on all four sides**, the same way.
3. **The arm is adrift with both of you on it.** In the simulation the arm stands still and the rest of the station is taken away. It breaks into pieces from its crown on: the first after **7.5 s** (`wreck_first`), the last after **120 s** (`wreck_time`), and then the mission is lost. Anneke keeps some armor until two pieces have gone, so that the picture that all of this was for is always seen.

### Umbra

*A dead fleet drifts in front of the cannon that killed it, and that still fires.*

The Gnomon rests for **5.4 s** (`gnomon_rests`), gathers for **3.2 s** (`gnomon_gathers`) while it follows the player, stands still for the last **0.8 s** (`gnomon_holds`) of that, and burns for **1.2 s** (`gnomon_burns`). Its light is a cone 110 m wide at the mouth and wider further out. Whoever is in it loses **30 %** (`gnomon_hurts`) of their armor, **unless a wreck stands between them and the mouth**. That is one ray test. A large wreck that shaded somebody comes apart after **2** (`gnomon_wreck`) shots. So the mission is a walk from one shadow to the next, and nobody can stay.

1. and 2. **Cross the fleet.** Light mechs hunt you in the second half, and burn like you.
3. **Odile Tarn** in the heaviest of their mechs. A whole shot of the cannon is more than that can stand.
4. and 5. **Fly down the barrel** between two shots, up through a hatch, and take the seat.
6. **Fire it once.** Five ships come. Hold for **2.6 s** (`seat_charge`), let go, and drag the light across them for **4.6 s** (`seat_burns`). Nine ticks on a ship cut it. The flagship has to go; the others are for pride.

### Perigee

*The Gravamen, a fortress fourteen kilometers long that is being driven down onto a planet.*

The height at the top of the screen is the time that is left. The ship stands still in the simulation, and the planet comes nearer.

1. **Fly in between its engines.**
2. **Break both.** They burn by turns, **3.5 s** (`drive_burns`) behind shut armor, and stand open for **3.2 s** (`drive_opens`). Each takes **1,200** (`drive_armor`). Garfish and Groupers defend them, and the fire of the engines burns those as well.
3. **Get out at the bow.** The ship breaks up section by section round whoever flies through it, and fire rolls behind at a speed that always stays just behind somebody who doesn't stop.
4. **Drive Volans off** the yoke, down to half of their armor.
5. **Take the cannon ahead**: overtake the falling head, among its burning pieces.
6. **Shoot it down head on.** The head comes at you and is faster than a mech. Only burning **backward**, by holding the afterburner or a dash, stays ahead of it, and it costs nothing here. Meanwhile steer in front of the shaft in its middle and hold the trigger for **5.5 s** (`shot_charge`). The cannon follows the view late and pulls to all sides, the more it holds. Let go with the sight on the reactor, within about 4 degrees. A miss leaves half of the charge. There are **100 s** (`last_fall`).

### Rearguard

*The last lifts go up the cable to orbit, and an army comes over the water to cut it.*

The place is Tether, and **its surge is now a weapon**: the army's light mechs don't know it and stay in the water.

1. **Two armies run at each other**, 35 on each side, with you in the front row. It lasts **24 s** (`stand_charge`) or until you have broken seven.
2. **Keep them in the water** until the surge comes, 11 s in.
3. **Three crawlers** as large as a block of houses wade in. A mast on each leads the surge away. Shoot it off (**620 armor**, `stand_mast`), and the next surge, which then comes within 5 s, blows up the crawler.
4. **Two siege guns** roll up under a tower and a bridge. Shoot what holds those up (**700**, `stand_stay`), and they come down on the guns.
5. **Marshal breaks the line**, with a second heavy mech. Hold out.
6. **Marrow comes back**, on your side. Beat the two together.
7. **Get on the last lift.** The cable, which is a bar on the screen, frays from now on. If it goes, you have lost.

### Last Light

*The last duel, against Volans. Both of you fall out of orbit through burning air.*

How far down you are follows **the fight and not a clock**: mostly what Volans has lost, and only slowly the time. The further down, the more of the air burns. It leaves a room round the middle that shrinks from 490 to 250 m, and presses whoever gets out of that back in.

1. **With everything you have.** While Volans' needles are in their fan, hits count for only **18 %** (`plunge_shut`). Once they are out, Volans stands open, and hits count for **75 %** (`plunge_open`). After **70 s** (`plunge_softens`) it counts as open all the time, so that nobody is stuck.
2. **At half of its armor the heat burns the guns off both of you.** Blades only. Nobody has to steer up and down here: while the two are close, each drifts to the height of the other.
3. **One last pass.** Both are thrown apart and rush at each other. Strike within the last **0.7 s** (`pass_window`) before you meet. Too early costs armor and sends you round again; it never ends you.
4. **The last order.** You are told to stand down as well. Hold one key to power down, or another to fly on. Neither is called wrong.

### Whiteout

*A snowed-in city, and a bunker that nobody switched off. It stands beside the campaign.*

1. **Up the street.** You begin under the snow, with engines too cold for the afterburner. Light mechs lie under the drifts and get up as you come within 235 m. Whoever still lies can be shot first.
2. **The square.** They get up all round. Snow hangs from the fronts: one shot (**40 armor**, `white_shelf`) breaks it off, 38 ticks later it is down, and it buries light mechs and hurts full ones.
3. **Get past Cinder**, who lets you by at 60 % of their armor, or after **70 s** (`white_bored`).
4. **Run for the bunker**, with snow coming down behind you.
5. to 7. **Three shots.** The bunker has a shield and no armor at all. Nothing wears it down; each crack takes one shot of any weapon. Nothing locks here: what counts is where a shot ends.
   - The *right place*: a bare patch of **13 m** (`white_mark`) that runs round the shield once in 512 ticks.
   - The *right time*: an eye that opens for **1 s** (`white_eye`) after each breath of 150 ticks. Whatever hits it shut only feeds it, and it lets that go as a ring over the ground.
   - *Both*: a light looks for you, holds still for **0.95 s** (`white_holds`), and burns. Hit it where it comes from while it stands still.

The eye stays open and the light stands still a little longer each time that nobody made it.

### Slackwater

*The bottom of the sea, and a submarine that still keeps its watch with nobody aboard. It stands beside the campaign.*

All of it is [under water](03-movement.md#under-water). You see what your lamp shows and what has lamps of its own.

1. **Sink to the bottom**, while the submarine, 340 m long, crosses over you. This sets the scale.
2. **Follow the lamps** along a road between pens. Mines hang over it on chains. **40 armor** (`deep_mine_armor`) sets one off, and it does **900** (`deep_mine`) within **46 m** (`deep_mine_reach`) to everybody, and sets off every other mine in that reach 7 ticks later. So one shot can clear a stretch, or end you. Light mechs wake along the road, and the submarine crosses it right overhead, dropping charges in a line that you can see coming.
3. **Get past Vigil**, who lets you by early, or after **75 s** (`deep_bored`).
4. to 6. **Three mines.** Guns do nothing to the submarine. On the floor of the basin stand eight cradles with a mine in each. A shot opens one; the mine rises at 48 m/s and is drawn sideways to the steel at up to 18 m/s. It counts if it meets the keel. Seven seconds later the cradle is loaded again.
   - *While it circles with its lamps lit* at **42 m/s** (`deep_speed`). Every **10 s** (`deep_listens`) it draws breath for 75 ticks and sends out a ring of sound that runs over the floor at 250 m/s. If there is a straight line from it to you as the ring goes by, it launches two to four torpedoes, which are slower than a dash and can be shot down. Rock in between hides you.
   - *In the dark.* Its lamps are out, and it slips away for seven seconds before it turns back. It no longer sends rings that find you, but it hears the afterburner. What lives in the water lights up where the hull pushes through, and that is how you see it.
   - *As it comes at you* at **118 m/s** (`deep_run_speed`), low over the floor, where you were as it began. It shoots whatever rises ahead of its bow, so the mine has to be let go when the bow has passed: you need a cradle between the two of you, and have to be out of its way yourself (**700**, `deep_ram`).
7. **It goes home.** With the third it staggers on over the edge of a trench, and its lamps go out one length after another. Then everything that lives on the floor lights up, from the middle outward. Nobody has to do anything here. It is the reward.

What a player has to know is *when*. So the game works out for every cradle whether a mine let go now would meet the keel, by the same rule that moves both, and shows that on the cradle, in the music, and once with a word on the screen.

## Hunts

Seven rivals can be looked up at their own places once a certain mission is won. What happens in one is in [chapter 8](08-enemies.md#rivals).

| Hunt | Place | Opens after |
| --- | --- | --- |
| Hush | Glacier | Landfall |
| Old Patience | Frozen sea | Aftershock |
| Merrin Gale | Refinery | Liftoff |
| Penitent | Forge | Blowout |
| Verdict | Shipfall | Flashover |
| Vigil | Headlong | Breakaway |
| Cinder | Tether | Perigee |

## Survival runs

*Fight after fight in one mech that keeps its damage. It is a reason to keep playing after the campaign, and built so that no two runs ask for the same way to fight.*

A run is **nine fights in nine arenas**, in three legs of three. Each leg ends with a rival. What is lost stays lost: the next fight begins with the armor that was left, and going down ends the run.

**One number makes the whole run.** Order, arenas, enemies and what there is to pick are all drawn from it with a small dice of its own, so a run is the same on every machine, can be stopped and gone on with, and only the number of the fight has to be kept with it.

1. The first two fights are a duel and a swarm, in either order. The third is a rival.
2. Escort, holdout, blades only and two at once fill the next two legs, shuffled. Two at once never comes first among them.
3. Each fight gets the next arena in a shuffled list that suits it. Blades and rivals need ground to stand on, and light mechs need an arena that has room for a battle.
4. The rival of each leg comes from a list of its own, the hardest last, and nobody is met twice in the nine. From the second on they fight on once after their armor is gone.

| Fight | Rule |
| --- | --- |
| Duel | One full mech |
| Swarm | 14 light mechs and 3 more for each fight before it, at most 60. 8 to 20 of them at a time |
| Escort | One full mech with 4 to 12 light ones around it. It is won once the full one is down |
| Holdout | Light mechs without end, and a full one after 20 s. Won after **60 s** (`run_hold`), a little more in later legs |
| Blades | One full mech, no guns for either |
| Two at once | Two full mechs, a level lower than picked (never below easy) and with 70 % of the armor that they would have |
| Rival | As in [chapter 8](08-enemies.md#rivals). Hits count for **65 %** (`run_rival`), or it would take longer than anything else in the run |

**Who waits.** One of these, drawn from the number of the run:

| After fight | Rivals |
| --- | --- |
| 3 | Marrow, Odile Tarn, Anneke Twice, Merrin Gale, Old Patience, Hush |
| 6 | Marrow, Hush, Merrin Gale, Old Patience, Marshal, Cinder, Vigil |
| 9 | Volans, Penitent, Verdict, Vigil, Cinder, Marshal |

**Light mechs** of a fight come in one of five mixes, so that two swarms are not alike: mostly Lancers, mostly Skates, Stokers with Lancers, Rocketeers with Lancers, or Drummers with Skates. In open space they are Garfish and Groupers.

**How it gets harder.** A hit on the player counts for **28 %** (`run_easy`), **34 %** (`run_normal`) or **36 %** (`run_hard`) of what it would in a duel, and for **3** (`run_grows`) points more with each fight. That sounds like little, but one tank of armor has to last for nine fights. Full mechs begin with **90 %** (`run_worn`) of their armor and have **2** (`run_wears`) points more each time. There are more light ones each time too. Enemies who only take longer to destroy are the smallest part of it, on purpose.

**Between two fights** **8 %** (`run_mends`) of all armor comes back, and then the player picks one of four:

- **A repair**: **45 %** (`run_repair`) of all armor.
- **One of three upgrades** that they don't have yet. They last until the run is over.
- After a rival there are only two upgrades. The fourth card is **another mech**, with all of its armor. The upgrades stay.

```text
when a fight is won:
    armor = armor + 8 %
    offer a repair, and upgrades drawn by (number of the run, number of the fight)
    keep the run
when one is picked:
    begin the next fight with what is carried now
```

**The upgrades** each make another way to fight worth it. None of them only makes a number larger.

| Upgrade | Rule |
| --- | --- |
| Remora | Each strike of the blade gives back **4 %** (`remora_heavy`) of all armor from a full mech, **1.5 %** (`remora_light`) from a light one |
| Moray | Shots from within **120 m** (`moray_near`) hit **40 %** (`moray_more`) harder, from beyond **250 m** (`moray_far`) **25 %** (`moray_less`) weaker |
| Archerfish | The same the other way round. Nobody can have both |
| Pistol Shrimp | A launch bursts the air within **75 m** (`shrimp_reach`), for up to **320 armor** (`shrimp_damage`), more with a fuller charge |
| Firetail | The flame behind the engines reaches **180 %** (`firetail_reach`) as far and burns at **400 %** (`firetail_burn`) |
| Hammerhead | Running into somebody costs nothing and does **220 %** (`hammer_more`) |
| Depth Charge | Whoever is destroyed or staggered by you goes up a moment later: **60 m** (`charge_reach`), up to **260 armor** (`charge_damage`). That can set off the next |
| Cold Blood | A near miss loads every gun by **0.35 s** (`cold_loads`) and gives **14 energy** (`cold_fills`) |
| Breaker | Coming down at **42 m/s** (`quake_speed`) or more hurts and staggers everybody on the ground within **80 m** (`quake_reach`) |
| Second Wind | Once in a run: get up again with **40 %** (`wind_armor`) |
| Cornered | Below **35 %** (`corner_armor`) of the armor, every gun loads twice as fast |
| Slipstream | For **1.2 s** (`slip_time`) after a dash, shots hit **50 %** (`slip_more`) harder |
| Mirror Scales | A shot that is parried goes back to whoever fired it, with **150 %** (`mirror_more`) |
| Frenzy | Destroying or staggering somebody loads every gun and fills the tank |
| Husk | After **9 s** (`husk_time`) without a hit, the next one of at least **40 armor** (`husk_least`) does nothing |
| Three cores | The cores of [chapter 6](06-mechs.md), one at most |

Three rules keep it honest. **Nothing that is picked up works in any other fight.** The run is kept **in the moment that a fight ends**, so nobody can leave to get out of a loss. And whoever leaves in the middle of a fight **begins that fight again** with what they had at its start.

After the ninth fight the run is complete, and the player may go on. From then on every enemy plays one level better, any rival can come, and the fights go on getting harder until it ends.

## Why the missions are as they are

Each was built round **one picture that somebody would tell a friend about** (a fortress that kneels, a station cut in two by your own hand), and then the rules were made so that the picture happens every time, and the player does it. That is why rivals keep a little armor until the hall has fallen, why the rocket throttles back once, and why the last goal of most of them is short. Hardly any goal asks for the same thing for much longer than a minute. And what has to be destroyed isn't a thing with a long bar that one shoots at: it has a moment in which it is open, or something in the place that breaks it faster.
