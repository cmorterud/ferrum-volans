# 5. The blade

Every mech carries a **firebrand**, a blade of light, and it isn't a weapon so much as another way to be. One press puts the guns away, opens the armor so that the engines can breathe, and lights the blade. The mech is then far faster and far easier to hurt, and it can't shoot. So it is a promise: *I am going to get you now.*

Used against somebody with guns, the blade is a short, violent rush. Used against another blade, it is a duel with its own small game of strike, parry and wait. Both use the same rules.

## Drawing it

```text
away --press--> drawing 0.55 s --> lit --press--> stowing 0.6 s --> away
                                    \--too hot--> venting 1.8 s --> away
```

- It is lit **0.55 s** (`blade_draw`) after the press. It fills half of the energy tank as it lights (`blade_fill` is **50 %**), so nobody arrives with an empty one.
- While the armor is open, from the press until the guns are back, the mech boosts, climbs and turns at **145 %** (`blade_speed`), dashes at **130 %** (`blade_quick`), and dashes again after **60 %** (`blade_quick_wait`) of the usual time for **60 %** (`blade_quick_cost`) of the energy. Every hit does **160 %** (`blade_weak`) to it.
- The blade **heats up** as it burns and is too hot after **10 s** (`blade_time`). Cutting a full mech takes **20 %** of the heat off (`blade_relief`). So whoever keeps connecting stays in, and whoever only runs about with it has it go out, with the armor open for **1.8 s** more (`blade_vent`). Away, it cools from hot to cold in **14 s** (`blade_cool`) and can be drawn again with **35 %** heat left (`blade_ready`).

Where a fight is only about blades (a mission, or a duel with that option) it never goes out.

## The lunge

The left button flies at an enemy and cuts them down the middle. It needs no aim. It goes for the locked enemy if they are within **130 m** (`lunge_reach`), or else for the nearest, whatever way the mech looks. A full mech is preferred up to twice as far away as a light one.

```text
on the press:
    target = locked enemy in reach, or the nearest one
    rush   = how fast the mech is already, from 0 (cruising) to 1 (a dash)
    wait for the wind-up               0.2 s, and longer against another blade
    fly at 430 m/s for at most 0.35 s, turning after the target by at most 100 degrees a second
    when the blade touches: damage 390 * (1 + 0.5 * rush), then both hang still for 5 ticks
```

- It flies at **430 m/s** (`lunge_speed`) for up to **0.35 s** (`lunge_time`), 150 m in all, and turns by no more than **100 degrees** a second (`lunge_turn`). **A dash to the side in the last moment gets out of its way.**
- It does **390 damage** (`lunge_damage`), and up to **50 %** more (`blade_rush`) out of a dash, and **70 impact** (`lunge_impact`).
- It costs what a dash costs. Without the energy for that the mech strikes where it stands, with a reach of **12 m** (`lunge_stands`).
- As it goes in, both mechs hang still for **0.0834 s** (`blade_stop`). This short stop is what makes it feel like steel. Then the mech slides out slowly. If that was the end of the other one, it goes on through them instead, and the picture makes a show of it (chapter 13).
- If it touches nobody, the mech slides and can do nothing for **0.45 s** (`lunge_miss`). Once the target is behind it, it loses nearly all of its speed there.
- The next strike can come **0.95 s** (`lunge_wait`) after the last, or **0.3 s** (`lunge_next`) after one that went in.

**Against light mechs** a lunge is a quick cut that costs no energy, winds up in **0.1 s** (`cut_windup`) and is ready again **0.2 s** (`cut_next`) after the last. So a pilot can go from one to the next through a whole squad.

Building walls, crates, towers and everything else that breaks is cut as well (chapter 9).

## Parry and block

The right button holds the blade up across the front.

- **The press is a parry.** For a moment it turns aside a strike that arrives from the front (**150 degrees** wide, `guard_arc`), and any shot too, except for beams, rails and lightning. Whoever struck **reels for 1.1 s** (`parry_opens`), and a strike at them does **190 %** (`parry_pays`) in that time.
- How long that moment is depends on the level, because it is the one thing that asks for quick hands: **0.7 s** on Easy (`easy_parry_time`), **0.4 s** on Normal (`normal_parry_time`) and **0.3 s** on Hard (`parry_time`).
- **A parry that meets nothing** leaves the mech without a blade for **0.55 s** (`parry_misses`) if there is another blade near. In that time strikes only graze it, for **30 %** of their damage (`parry_grazes`). For the next **1.5 s** (`parry_calm`) another parry is a *hurried* one: it lasts **35 %** as long (`parry_hurried`), opens nobody, and if it meets nothing either, the mech takes the full damage. So waiting for it beats clicking.
- **Held on, it goes over into a block.** A block stops strikes and opens nobody. It stops no shots, and the mech moves at **45 %** of its speed behind it (`block_pace`). Each lunge wears it by **34 %** (`block_lunge`), and holding it up by itself wears it down in **8 s** (`block_holds`). A strike that finds nothing left breaks it, and its mech reels for **1 s** (`guard_broken`). Down, it is whole again in **4 s** (`block_mends`).

Two who lunge at each other at once **clash**: the blades catch, both hang there for **0.25 s** (`clash_lock`), and both are thrown back at **150 m/s** (`clash_push`), unhurt.

### The game in it

> A lunge beats waiting. A parry beats a lunge. Waiting for the parry beats the parry.

For that to be a game and not a matter of luck, a lunge at somebody who has a blade out too is seen coming for longer. Instead of 0.2 s the wind-up takes **0.35 s** (`parry_warns`), or **0.5 s** (`normal_warns`) and **0.65 s** (`easy_warns`) when a bot of a lower level strikes, with a sign on the screen. And so that it lasts for more than two strikes, a strike at somebody whose blade is out does **50 %** of its damage (`parry_duel`). Only an opening pays in full.

A click up to **0.2 s** too early (`parry_early`) is remembered, because it is no fun when a click gets lost.

### How a bot fences

A bot with a blade circles at about 80 m, comes in on a dash, strikes once to a few times, and then has to get its breath, and stands there. For every lunge that it sees coming, it rolls once whether it parries: **15 %** (`easy_parry`), **20 %** (`normal_parry`) or **55 %** (`parry_bot`) by level, and then does so at the right moment. It rolls in the same way whether it uses an opening. It counts how fast its enemy clicks. Against somebody who strikes without a break, it parries nearly all. So mashing the button works for a while and then doesn't.

## The older way

The simulation also holds an earlier set of rules, in which the right button is a wide **sweep** and every blade that is out catches strikes by itself and gets hot from that. It is what the switch `parry_on` turns off. Scripted tests use it. Whoever plays has the parry, and if you build the game again, you don't need the older one. A sweep still exists for some enemies: it cuts **24 m** all round the front (`sweep_reach`) for **270 damage** (`sweep_damage`).
