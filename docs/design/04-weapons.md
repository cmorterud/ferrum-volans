# 4. Aiming, weapons and damage

No weapon in the game is a pea shooter. Each one is loud, slow enough to be a decision, and strong enough to matter. That only works because of one rule that holds for all of them: **whatever hurts a lot can be seen coming and can be dodged.** This chapter has the rules that all weapons share, then each weapon, and then what a hit does.

## Aiming

### The lock

The player looks at somebody, and the mech locks on. From then on the guns aim by themselves, ahead of the target.

- A target can be locked up to **900 m** away (`lock_range`), within **16 degrees** (`lock_cone`) of the middle of the view, with nothing solid in between. Once it is held, it may be up to twice as far from the middle.
- A lock takes **0.5 s** (`lock_time`) to close. It fills like a meter, and runs empty in the same way when the target is out of sight. On a light mech it closes three times sooner.
- The nearest to the middle of the view is chosen. A full mech counts as three times nearer than it is, so a crowd doesn't take the lock away from the one that matters.
- Another key goes to the next target to the right of this one, and round again from the left.
- A mech whose aim is thrown off by more than a half (chapter 3) loses its lock as long as that lasts.

Line of sight is checked from 20 m above the mech's feet, a little over its head, because that is where the player's camera is. What a player sees can be locked.

### Aiming ahead

A shot is aimed at where the target will be when it gets there, if it goes on as it does:

```text
lead(from, target, speed):
    place = target.middle
    repeat 2 times:
        time  = min(distance(from, place) / speed, 3 s)
        place = target.middle + target.velocity * time
    return place
```

Two rounds are enough. The answer isn't exact and needn't be. Without a lock a gun shoots at whatever is in the middle of the view, up to 900 m away and no nearer than 50 m, so that the shot goes where the cross is, although gun and camera are in different places.

Then the shot strays, by the shooter's sway times 7 degrees, by what the weapon itself strays, and, for bots, by how badly they aim (chapter 8).

### How far a mech can bend

A mech can point its guns at most **55 degrees** up (`aim_up`). Downward it is **45 degrees** (`aim_down_ground`) on its feet and **80 degrees** (`aim_down`) in the air. In open space it tips over altogether, and 80 degrees hold both ways. Shots that should go steeper go as steeply as they can, and the screen says so. Missiles, mortars, drones and everything else that finds its own way don't care. So whoever flies right over an enemy is safe from most guns, but can't shoot back with most of their own.

## The moment to dodge

Every heavy gun announces its shot in the same three steps:

1. **The glow.** From the pull of the trigger the barrel gathers light. The aim still follows the target. Moving now gains nothing.
2. **The flash.** The aim stands still from here on, at the place where the target will be if it goes on as it does. Everybody can see and hear it. **This is the moment to dodge.**
3. **The shot** goes to that place, whoever is there.

For the laser cannon the glow is 0.4 s long and the last 0.15 s of it are the flash. A dash is under way after 0.05 s and covers 35 m in the next 0.2. So a dash on the flash always works, and one on the glow is wasted. Reloading counts from the pull.

Each weapon below has such a moment. Some have another shape of it: a ring on the ground, a line that stops moving, or needles that hang in the air.

## The weapons

A mech has one weapon in each hand, or one great weapon in both with two triggers, and one on its shoulders. Chapter 6 lists the parts that carry them. All values here are the plain ones. Most parts change them, by up to several times.

*Impact* is how far a hit goes toward a stagger, of 100. *Flash* is included in the *glow*.

### Guns that fire one shot

| | Damage | Impact | Speed | Glow and flash | Reload |
| --- | --- | --- | --- | --- | --- |
| Laser cannon | 270 | 40 | 1,400 m/s | 0.4 s, 0.15 s | 1.5 s |
| Plasma cannon | 360, and a blast of 16 m | 50 | 700 m/s | 0.6 s, 0.1 s | 2.8 s |
| Shell cannon | 520, and a blast of 18 m | 62 | 640 m/s | 0.5 s, 0.15 s | 2.4 s |
| Scatter cannon | 14 slugs of 80 | 8 each | 800 m/s | 0.4 s, 0.2 s | 2.4 s |
| Beam rifle | 400 to everybody on the line | 60 | at once | 0.52 s, 0.4 s | 1.2 s |
| Rail gun | 860 to everybody on the line, through walls | 110 | at once | 1.2 s, 0.18 s | 4.5 s |

- **Laser cannon.** One fast bolt of light. A bolt that breaks a crate or destroys a light mech goes on.
- **Plasma cannon.** A slow ball, 6 m wide. It does **290 %** (`plasma_melts`) to guns and machinery that are built into a place.
- **Shell cannon.** The shell throws what it hits at **60 m/s** (`shell_push`) and its shooter back at **38 m/s** (`shell_recoil`). Some have several barrels that fire one after another.
- **Scatter cannon.** The slugs spread evenly over a disc **6 degrees** wide each way (`scatter_spread`). The place of slug *n* is a golden angle on from the last one and further out by a square root, so there are no holes in the pattern. All fourteen do 1,120 damage close by, and beyond 100 m it is wasted.
- **Beam rifle.** While it glows a thin line shows where it points. It reaches **900 m** (`rifle_reach`), or **2200 m** (`rifle_far`) with **175 %** of the damage (`rifle_sharp`) if its mech is braced (see below).
- **Rail gun.** Held, it charges, and a thin line shows its aim, which swings at **55 degrees** a second (`rail_turn`). For the last 11 ticks the line stands still. Then a slug goes through everything on it up to **2000 m** (`rail_reach`), walls included. Only a shield stops it. Letting go earlier calls it off.

### Guns that pour

- **Rotary cannon.** It spins up for **0.6 s** (`rotary_windup`), then fires **26 rounds** (`rotary_rounds`) of **84 damage** (`rotary_damage`), twelve a second. The stream is a direction of its own that follows the aim at only **22 degrees** a second (`rotary_turn`). Whoever dashes across it leaves it behind. After **4 s** (`rotary_reload`), counted from the first press, the next drum is in.
- **Twin rotary cannons on one trigger.** They fire for as long as they are held and get hotter with each round. With cold barrels a round takes three times as long as with hot ones. Whoever lets go in time lets them cool. Whoever lets them get red hot has to wait.
- **Slug rifle.** One slug for every pull, as fast as somebody can pull, six in a magazine. Left alone for a moment it is full again.

### Beams

A beam is there at once from the gun to the first thing that holds. It **bites** twelve times a second, every fifth tick, and its direction swings after the aim slowly. So it isn't dodged once but outrun.

```text
each tick while it burns:
    direction = turn(direction, toward the aim, at most turn_speed / 60)
    end       = first solid thing, or shield, along it
    push the shooter back
    every 5th tick: hurt everybody whose body it touches, and what it ends on
```

| | Charge | Burns | Damage of a bite | Swings | Width |
| --- | --- | --- | --- | --- | --- |
| Beam cannon | 1.1 s, held | 2 s at most | 40 | 16 degrees/s | 6 m |
| Coil | up to 3 s, then let go | as long as it was wound, up to 2.6 s | 56 | 16 degrees/s | that of a mech |
| Great cannon | up to 2.2 s, then let go | up to 1.8 s | 140 | 17 degrees/s | up to 28 m |
| Twin beams, one | 0.45 s | 0.35 s | 62 | 28 degrees/s | thin |
| Twin beams, joined | 0.8 s | 1.1 s | 84 | 14 degrees/s | 10 m |
| Comb of eight | 0.6 s | 1.1 s | 140 each | see below | thin |

- Charging, a beam swings four to six times faster than it does when it burns. Its mech is slower while it charges and burns (`beam_brace` and the like), and the afterburner puts it out.
- **The coil** waits once it is wound. Let go, it crackles for **0.3 s** (`coil_fuse`) and can't be called back.
- **The great cannon** does the same with a beam that is wider than a mech is tall. It starts narrow and opens over the first 30 m. Everything that it reaches to both sides takes its bites, walls along its edges are torn open, and only what is behind something that still stands is safe. How wide it is and how long it burns goes with the charge: with next to nothing in it, 35 % of both.
- **Twin beams** are a gun in each hand with a tank of its own and a trigger each. Pulled together, they gather and burn as one. Then both are empty for **2.5 s** (`twin_empty`).
- **The comb** sweeps once from one side to the other, **60 degrees** wide (`fan_wide`), at the height of its target's feet. It follows left and right but never up and down. So the way out is to jump over it.

**Bracing.** A few guns for both hands use the other trigger for a stance. After **0.8 s** (`brace_settle`) the mech stands firm and is slow (or stands still), and its gun is better: the rifle reaches further and hits harder, the rail gun and the great cannon charge twice as fast. A dash, the afterburner or a stagger throws it off.

### Missiles

A barrage is **16 missiles** (`missile_count`) of **34 damage** (`missile_damage`) each, 540 in all. Missiles are what makes the sky full, and how they fly is worth some care.

1. **They fan out.** They leave the shoulders in pairs, two ticks apart, at 75 m/s, each pair wider and flatter than the last, and open like a flower for **0.3 s** (`missile_fan`).
2. **They home.** Each turns toward where the target will be, at up to **190 degrees** a second (`missile_turn`), and speeds up by **420 m/s²** (`missile_accel`) to **250 m/s** (`missile_speed`). It holds back as long as it doesn't point the right way yet, so the curves are round.
3. **They arrive together.** Each barrage has one distance that all its missiles compare themselves with. Those that are behind fly up to 30 % faster and those ahead up to 30 % slower, and they are spaced 2.5 m apart. So it is one wall and not a trickle.
4. **They commit.** From **150 m** (`missile_last`) on, once it points at the target, a missile turns by only **50 degrees** a second (`missile_last_turn`). A dash across its way now makes it miss. One that is past its target within 60 m gives up.

Against a crowd a barrage is shared out: half on the full mech that is locked, if there is one, and four on each light mech. Missiles can be shot down by what sweeps the air (see below), and they burst on walls, with a blast of **10 m** (`missile_blast`).

**Flares**, a fitting, answer by themselves. When six or more missiles are after a mech, it throws **12** (`flare_count`) out of its back, in pairs that open like wings. **65 %** of the missiles (`flare_fools`), always the same ones, go for the flares. The next salvo takes **14 s** (`flare_reload`).

### What falls or flies in a group

- **Rockets.** **40** (`volley_count`) in **4** rolls (`volley_rolls`), with a flash before each. They don't home. Each roll goes where the target was headed when it flashed.
- **Mortars.** **8** shells (`mortar_count`) go up out of sight, and where each will land is marked on the ground **1.6 s** before (`mortar_fall`). The first is dead on. The others go round it further and further out, up to **20 m** (`mortar_scatter`). Every other one is meant for where the target is now, and the rest for where it is going. Each does **360 damage** (`mortar_damage`) in the middle of a blast of **26 m** (`mortar_blast`). Another kind drops them in two files with a lane between them.
- **Cluster shell.** It is timed to open **40 m** over the target (`cluster_height`) and rains **22** bomblets (`cluster_count`) in an even disc, behind cover too.
- **Drones.** **6** small jets (`drone_count`) circle the locked target at **50 m** (`drone_circle`) for **12 s** (`drone_life`). Every **2.7 s** (`drone_fire`) they fly into a row in front of it, light their sights, flash for **0.3 s** (`drone_flash`) and fire as one. Anything that hits one brings it down, and the afterburner leaves them behind.
- **Needles.** **14** needles (`quill_count`) fly out of the spines on a mech's back to a half circle round the target, **44 m** wide each way (`quill_ring`), and go along with it. Then they stop, flash for **0.34 s** (`quill_hang`) and close in, all at once, on the place where the target will be. The fan is open toward the shooter and away from them, and that is the way out.

### Close by

- **Hammers.** Held for up to **0.8 s** (`hammer_draw`), the springs draw. Let go, the mech leaps at a target within **170 m** (`hammer_seeks`) at **290 m/s** (`hammer_speed`) for at most **0.42 s** (`hammer_leap`), bending after it at **110 degrees** a second (`hammer_turn`). They do **560 damage** (`hammer_damage`), and the air in front bursts over **42 m** (`hammer_reach`), which throws everybody back and sweeps shots out of it.
- **Lightning.** It crackles for **0.45 s** (`arc_windup`) and leaps to the locked target up to **280 m** away (`arc_reach`), for **250 damage** (`arc_damage`), and on to up to **6** others (`arc_jumps`) who are within **90 m** of the last (`arc_jump`), each time with **85 %** of what was left (`arc_keeps`). It takes **28 energy** from each (`arc_drain`). Nobody can outrun it, but whoever is in the first moment of a dash as it leaps isn't there any more, and that breaks it.
- **A storm of lightning.** Held, it strikes at everybody within **85 m** (`sting_reach`) all round, five times a second, and draws them in. Cables that find nobody strike missiles, shells and plasma out of the air.
- **Flying cuts.** A sword stroke that leaves the sword: an edge of light **34 m** wide (`crescent_width`) that flies at **330 m/s** (`crescent_speed`) for **260 m** (`crescent_reach`). The first lies flat (jump), the second stands upright (step aside), and the third is both. They cut other shots out of the air.
- **Harpoon.** A spear on a line. Held, the reel pulls both mechs together for up to **1 s** (`harpoon_hold`), and then the spear tears out, for up to **400 damage** (`harpoon_tear`). A dash snaps the line after its first **0.33 s** (`harpoon_bites`), and so does a wall in between. Stuck in a wall it pulls its own mech there.
- **Greatsword, lance and long knives.** Two blows each. They are raised for **0.6 s** (`sword_windup`) and flash for the last **0.2 s** (`sword_flash`), then the mech goes along with the blow at **250 m/s** (`sword_speed`). One is always level and has to be jumped, or both are straight and have to be stepped out of. The greatsword's downward blow splits the ground, and the split runs on ahead for **240 m** (`sword_rift_reach`). From when it is raised until it has struck, only **40 %** (`sword_guard`) of a hit from ahead gets past the blade.

### What protects

- **A shield on the arm** stands 6 m in front of its mech for as long as the trigger is held. It takes hits from the front half. Of each, **30 %** still gets through (`guard_through`), and the rest wears the shield. Once it has taken **900** (`guard_most`), it breaks and is gone for **5 s** (`guard_gone`). While it is down it mends, in **6 s** (`guard_mends`) from nothing. **Raised within 0.22 s before a hit** (`guard_moment`), it takes all of it for nothing. This is what to aim for. Tapping it over and over gets one such moment in **0.9 s** (`guard_again`). Whatever a shield takes never throws its mech off balance. Most mechs can't fire while it is up.
- **A ward** swallows everything from the front for up to **3 s** (`ward_time`), and when it is let go throws the sum back as one wave, from **150** (`ward_least`) up to **900 damage** (`ward_most`).
- **The false light** is a lamp that flies **75 m** to the side (`lure_throw`) and hangs there for **4.5 s** (`lure_burn`). Whoever had its mech locked aims at the lamp instead, and so do their missiles. Then it bursts.

A shot or beam that meets a raised shield ends there, in front of the mech and not at its body, also for whoever stands behind. Only the widest beams go on round a shield on both sides, and what is right behind it is in its lee.

### Guns in the chest

One torso has gates in it. A press opens them, a pair of rotary cannons spins up and empties 60 rounds, and they close. Every hit does **150 %** (`gates_weak`) while they are open.

## What is in flight

```text
each tick, for each shot:
    guide it, if it is a missile, a needle or a split in the ground
    path = its velocity / 60
    find the first thing on the path, of:
        the body of an enemy          (the path as that enemy sees it)
        a raised shield of an enemy
        an enemy's drone or lamp
        a wall, the ground, or something that breaks
    if there is one: hit it there, and burst if the weapon has a blast
    otherwise move, and drop it when its time is up or it is 400 m outside the arena
```

Shots never hurt their own side and go through their own. Missiles, shells and plasma can be caught in the air by sweeps of a blade, flying cuts, hammers, storms and the plates of a core. Bolts and bullets can't.

A **blast** does its whole damage in the middle and less and less toward its edge, in a straight line down to nothing. It spares the side it came from. Tanks that explode spare nobody.

## What a hit does

Each hit has damage, impact and a push.

```text
hurt(victim, by, damage, impact, push):
    damage is multiplied by whatever is true now:
        1.5 if the gates in the chest are open,   1.6 with the blade out,
        1.3 after the outer armor was thrown off, ...
    armor -= damage
    half-built-up things fill: the cores of both, and nerve (chapter 7)
    velocity += push * 100 / weight            (never to more than 400 m/s)
    balance += impact
    if balance >= stagger_limit: stagger
    if armor <= 0: destroyed
```

- A mech has **2,400 armor** (`armor_max`). Nothing repairs it in a duel. So three or four good hits are a quarter of somebody's life, and a duel lasts a minute or two.
- **Impact** builds up to **100** (`stagger_limit`) and fades by **24 a second** (`stagger_fade`). At the limit the mech **staggers** for **1.1 s** (`stagger_time`): it can't walk, jump or shoot. **A dash still works.** Nobody is ever held helpless. That is a promise to the player.
- Each hit is also counted for the part of the body that it struck: the head above 14 m, legs below 8 m, arms, engines at the back, or torso. This changes nothing in a duel, but it is where scars show, and light mechs lose arms by it.

**Cores.** All damage that a mech deals or takes fills its core, if it has one. At **2200** (`core_need`) it is ready, and one press spends it all. *Floodtide* gives endless energy, **130 %** speed (`flood_speed`) and quicker loading for **8 s** (`flood_time`). *Broadside* loads everything at once and holds every trigger down. *Molt* throws off the outer armor, which destroys shots and hurts whoever is within **70 m** (`molt_reach`), and leaves the mech **26 tons** lighter (`molt_weight`), faster and weaker for the rest of its life.

## Warnings

A player is told only what they can do something about, and bots get the same information by the same functions:

- **A missile warning** with the number that are after you, and *dodge now* once the first has committed and is less than 0.42 s away.
- **An arrow** at the edge of the view toward whoever has a heavy gun (100 damage or more) glowing for you.
- **On course**: a shot in the air that will pass close to you within 1.5 s if you go on like this.
- A mark for where mortar shells fall, and a line for rifles and rail guns.
