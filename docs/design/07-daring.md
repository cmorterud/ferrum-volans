# 7. Nerve, speed and hands

Chapters 3 to 5 would make a good duel between two careful people who keep their distance. This chapter is what makes it this game. Everything in it rewards **flying straight into the fire, fast**.

These rules each have a switch in the table of numbers that is off by default, because the oldest tests were made without them. In the game they are always on. A new version can leave the switches out.

## Near misses fill the nerve

A shot that *nearly* hits is worth something. If it goes by within **15 m** of the armor (`near_reach`) while the mech is moving at **35 m/s** or more (`near_speed`), it fills the mech's **nerve**:

```text
close = 1 - (distance it missed by) / 15 m
worth = min(damage of the shot, 200) * (0.3 + 0.7 * close)
nerve = nerve + worth / 600                       # full at 1
```

Each shot counts once for each mech. Beams, blasts, falling towers and somebody's hands that one slips away from count too. A near miss also takes some heat off a burning blade. On the screen it is a streak of light past the head and a crack of air. Dodging isn't only a way not to lose, then. It is how you load the biggest weapon that you have.

## The reprisal

One tap with a full nerve spends all of it. After **0.3 s** (`reprisal_windup`) **24 spears** (`reprisal_spears`) of light leave the back like a pair of wings, turn, and come in from all round on whoever is ahead, at **430 m/s** (`reprisal_speed`) with **38 damage** each (`reprisal_damage`), 912 in all. They turn at **240 degrees** a second (`reprisal_turn`), so they can be dodged with a good dash, and most won't be.

## Speed is damage

A mech has **momentum** from 0 to 1, which follows its speed half a second behind:

- 0 at a walk, a third at the cruise, and 1 near the speed of an afterburner.
- Every shot does up to **60 %** more damage (`momentum_most`) by it.
- Speed that came from a dash counts for no more than cruising. So a dash dodges, and it costs the momentum.

This is the rhythm of a fight: *dodge to fill up, straighten out, strike.*

**Ramming.** Two mechs of different sides that meet at **130 m/s** (`ram_speed`) or more are both staggered. The faster one does up to **420 damage** (`ram_damage`) and takes **35 %** of that itself (`ram_costs`). A dash alone doesn't ram.

## Commit

Holding the reprisal's button instead of tapping it, for **0.17 s** (`commit_hold`) or longer, spends the nerve on something else. The mech is **poised**: it takes no orders, and in the picture time nearly stops. Now the player plans one move:

- **the stick** is the side on which the mech leaves,
- **the view** is where it will be heading,
- **a trigger** sets it off, with that weapon's shot or strike at the end. The dash button sets it off without one.

From then on nothing that is pressed counts until it is over. The mech leaves at **270 m/s** (`commit_speed`), its way bends from the stick toward the view by **170 degrees** a second (`commit_turn`), and after **0.65 s** (`commit_time`) it digs in at **900 m/s²** (`commit_brake`) and the weapon goes off, loaded, whatever it was doing before. It has its full momentum. The button again calls it off, which costs **50 %** of the nerve (`commit_waste`).

**The preview.** While the player decides, the screen shows what *will* happen: a ghost of the mech along its way, where the shot goes, and where the enemy will be. This isn't a guess. The game takes a copy of the World, gives it the order, and steps it on for a second or two, every time the stick or the view changes. It is right to the last bit as far as the player's own move goes. Only the enemy may change their mind, and the copy lets them go on as they do. This is where a simulation that can be copied pays off.

In an online duel nobody can slow down time for the other one, so there poised means standing still in real time, and both see it.

## Grab and drag

Hit somebody squarely at the full speed of an afterburner, and you have hold of them. There is no button for it.

**The hit.** The one who launches must be at **185 m/s** (`grab_least`) or more and come from no more than 50 degrees off the middle. In the last moments the launch bends toward the target by **130 degrees** a second (`grab_bend`), unless that one dashes. Both hang still for a moment, and the hit does **160 damage** (`grab_damage`).

**The ride.** Both fly as one for up to **1.8 s** (`grab_time`) at **270 m/s** (`grab_speed`), where the holder looks, turning at most **105 degrees** a second (`grab_turn`). What is in the way breaks on the back of the one in front:

| | Damage |
| --- | --- |
| Dragged along the ground or a wall | 90 a second |
| A container | 45 |
| A building, straight through | 150 |
| Something that holds, which ends it | 340, and a stagger |

**The throw.** Any trigger throws them where the view goes, at **330 m/s** (`grab_throw`), and into whatever is there. Whoever they are thrown at goes down with them. Whoever is thrown can right themselves with a dash after **0.4 s** (`grab_tumble`).

**Getting out.** A dash gets out of it, twice:

1. *Before it closes.* In the first moment of a dash the hands slip, which fills the nerve of whoever slipped them.
2. *Once it has closed.* A ring shuts on the one who is held, **0.55 s** after the grab (`grab_ring`) and every **0.6 s** after that (`grab_beat`). A dash within **0.2 s** around that (`grab_window`) breaks free and leaves the holder reeling for **0.7 s** (`grab_reels`). One at any other time wastes the next ring. So hammering on the button never gets anybody out, and good timing always does.

Afterwards nobody gets hold of the same one for **4 s** (`grab_rest`).

## Head on

Two who launch at each other, both at high speed (**330 m/s** between them, `joust_least`) and neither gives way, **lock**. Both engines roar, both push, and one ring shuts on the two of them in **0.95 s** (`joust_ring`). Each has **one press**, the dash. Whoever is nearer to the moment when it shuts smashes through: **460 damage** (`joust_damage`), and the loser flies off at **400 m/s** (`joust_throw`). A fuller charge at the launch forgives up to **0.05 s** (`joust_wind`). If both are as good, both are blown apart, for **230 damage** each (`joust_draw`), which never destroys anybody.

Before that it is a game of chicken: a dash in the last moment lets the other one fly by.

## Losing an arm

An enemy mech that is down to **40 %** of its armor (`limb_at`) loses the arm that has been hit the most, and the gun in it. It reels for **0.5 s** (`limb_reels`) and fights on with what it has left. A weapon for both hands takes **50 %** longer in one (`limb_slow`). This never happens to the player. Losing your own gun in the middle of a fight is a punishment that nobody can answer, and seeing it happen to an enemy is a reward.

## How bots take part

Bots use all of it, by level (chapter 8). On Easy and Normal what they have in momentum and nerve doesn't pay for them in full, so the one who is rewarded for daring is the player.
