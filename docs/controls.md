# Controls

Every key and button, and how a mech moves. Back to the [README](../README.md).

## The menu

It opens with a menu, worked with the mouse, the keys or a gamepad:

- **First flight** [teaches the moves](fighting.md#first-flight) one at a time, in about three minutes. It is at the top until you have flown
  all of it or been in a fight. After that it is under **Free play**, with the options of the practice range.
- **Campaign** has the [missions](missions.md), one mech against a place and all that defends it, and the [hunts](missions.md#hunts). It opens
  on the next one, and Enter launches it. A row that has more in it than fits moves along with the arrows, the wheel, a sideways swipe on a trackpad, or the mouse at
  the left or right side of the screen, faster the nearer it is to the edge.
- **Survival** is [fight after fight](survival.md) in one mech that keeps its damage, with something to pick after each. It is there once you have
  been in a fight.
- **Free play** opens on **Launch**, with everything as you had it the last time, so two presses lead into a fight. Below that is
  one line each for the place, the kind of fight and your [mech](mechs.md#build-a-mech). Left and right change a line, and Enter on the
  place shows pictures of all of them. The fight is a duel, a [battle](battles.md), a target to [practice](fighting.md#practice-range) on, or **free
  roam**: your mech has the place to itself, takes no damage, and no fight begins or ends.
- **More options**, the last line there, has what is left for that kind of fight. For a duel that is who the enemy is, the bot or an
  [ace](fighting.md#rival-aces), [how well they play](fighting.md#easy-normal-and-hard), and whether it is a duel of [nothing but blades](fighting.md#nothing-but-blades).
- **Online** is a duel with [a friend at another computer](online.md), or a [battle](online.md#a-battle-together) with them on your side. One of you hosts and the other joins.
- **Replays** has the last two fights and the ones that you kept, to [watch again](replays.md). It is there once you have flown the first flight or
  been in a fight.
- **Settings** has the volume, the controls and the picture, and a page to [pick your own keys](#your-own-keys).

Esc in the middle of a fight stops it, with a way to start over, to another mech and back to the menu. The settings, the
place, the mech, the rival, the level and the address you joined last are kept in `garage/settings.toml`.

## Keys and buttons

| | Keyboard and mouse | PlayStation | Other gamepads |
| --- | --- | --- | --- |
| Move | WASD | Left stick | Left stick |
| Look and aim | Mouse | Right stick | Right stick |
| Weapon in the right hand. With the firebrand: lunge | Left click | R2 | RT |
| Weapon in the left hand. With the firebrand: parry, and held a block | Right click | L1 | LB |
| Weapon on the shoulders | Q, or the near button on the side of the mouse | □ | X |
| Draw the [firebrand](fighting.md#the-firebrand), and put it away | Tab | △ | Y |
| Dash, hold to keep burning | Shift | L2 | LT |
| Afterburner: hold to charge, let go to launch. Again in flight: cut the engines and glide | E | R1 | RB |
| Burst up, hold to climb fast | Space | ✕ | A |
| Hover on and off, in the air | C | ○ | B |
| Boost on and off | X | L3 | L3 |
| View follows the target, on and off | F or middle click | R3 | R3 |
| Reprisal, once near misses have filled your nerve. Hold it for a [Commit](fighting.md#commit) | V | L3 and R3 at once | L3 and R3 at once |
| Next target, from left to right | T or the wheel | D-pad right | D-pad right |
| Spend the core, once it is full | Z, or the far side button | D-pad up | D-pad up |
| Open or close the chest, with a `portcullis` torso | G, or the core's keys without a core | D-pad left, or up without a core | D-pad left, or up without a core |
| Restart | R | In the pause | In the pause |
| Go on once a mission or a battle is over | Space or Enter, and R after a battle | ✕ | A |
| Skip a scene | Enter | CREATE | View |
| Next arena | N | | |
| Pause, and the way back to the menu | Esc | OPTIONS | Menu |
| All the keys or buttons, on and off | F1, with the frame times | CREATE | View |
| Free camera, in free roam | P | D-pad up | D-pad up |
| Hide everything but the picture | H | D-pad down, with the free camera | D-pad down, with the free camera |
| Tuning panel | F2 | | |
| Detailed look or plain blocks | F4 | | |
| Sharpness of the 3D picture: balanced, every pixel, fastest, coarse | F6 | | |
| Near misses and speed, on and off | F3 | | |
| Sound on and off, volume | M, - and = | | |
| Full screen, vsync | F11, F7 | | |

The afterburner goes where you look, up included, and steers slowly. A dash breaks out of
it, and pulling back brakes hard.

How long you hold it decides how fast you go, and the end of the hold is worth the most. A tap gets you to about 290 m/s and
500 m far, and two thirds of the hold to 410 m/s and 750 m. A full one, after 0.9 s, kicks off at 640 m/s, tears a cone of
vapor out of the air and carries you nearly 1,200 m, and it burns hardly longer than a tap does.

The free camera leaves the mech where it is. It flies with the keys or sticks that move and look, up with Space or E and
down with C (or the triggers), four times as fast with Shift (or R1, RB). The wheel, or the D-pad to the sides, sets its speed. A [replay](replays.md#what-the-keys-do-in-there) has that camera too.

## With a controller

Everything from the title to the end of a mission can be done with one, except typing a name for your mech. What is held while you aim
is on the four buttons at the back, so both thumbs stay on the sticks. The screen names whatever you touched last: the
keys, or the buttons with the signs of a PlayStation or an Xbox controller. `Keys and buttons` in the settings shows them all.

- `Stick speed` in the settings is how fast the view turns, and `Up and down` turns that round. The first 14 % of a stick's way do nothing, for sticks that
  don't come back to the middle (`pad_dead_zone` in [F2](development.md#tune-it)).
- If the controller goes in the middle of a fight, because its battery is empty or the cable came out, the fight stops. Connect it again
  and resume.
- On a Mac, PlayStation controllers are read through Apple's own framework (`crates/mech-app/src/sony_pads.rs`), with a cable
  and by Bluetooth. To connect one by Bluetooth, hold CREATE and the PS button until its light blinks, and pick it in the Mac's Bluetooth settings.
  The Mac's screen stays on while you play with it. It can't shake there.
- `--pad` names the buttons of a PlayStation controller without one, to have pictures of it.

## Your own keys

`Keys and buttons` in the settings has a line for everything that a key does in a fight, with room for two keys or mouse buttons
each. Pick one with Enter or a click, and then press what it should be. If that already did something else, the two change places,
and the line at the bottom says so. Delete takes a key away, and `Reset all` puts them all back. Everything on the screen that names a
key names yours: the weapons, the reminders, the list at the edge.

`SIDE 1` and `SIDE 2` are the near and the far button on the side of a mouse. Keys have the names that they have on an American keyboard,
wherever yours has them. Esc, the F keys, - and =, the wheel, the menus and the gamepad always stay as they are. What you changed
is kept under `[keys]` in `garage/settings.toml`.

## Dash

A tap is a short burst that clears a shot. Hold the button and the mech goes on burning the way you push for as long as
there is energy, at twice the speed of a cruise. It bends round curves without losing speed, and pushed the other way it throws
itself round. Let go, and the speed carries on for a moment.

**It goes where you look.** Look up and dash forward, and the mech leaves the ground that way, like a small launch. Look down
in the air, and it dives. Backward in the air is straight away from where you look: up and away from somebody below you. A
view that is nearly level counts as level, dashes to the sides always are, and so is a dash backward on the ground. The more a
dash climbs, the more energy it takes.

**Up** works the same way. A tap on Space is a burst straight up, about twice as high as the mech, and it clears a shot as well
as one to the side. Hold it, and the mech goes on climbing fast, which drains the tank in about four seconds. A burst throws
your aim off too.

The engines on the back swing round to push where it goes, each as far as it can without burning the mech, and what drives the
dash is the jet out of each nozzle. For a dash back the mech throws itself on its back, so that they blow ahead under it. Small
thrusters on the shoulders push where the engines don't reach. So the fire of a mech shows where it is going.

It costs you your aim. Shots go wide, the lock slips if you keep it up, and a hard reversal is the worst. The strokes that open
round the middle of the view show how far off a shot can go, and red means that the lock is slipping. All of it settles within a
second of letting go, so dash to get out of the way or into a better place, and then shoot.

**Chain** it into the afterburner: hold the afterburner's button too, in the middle of a dash, and the charge winds up without
bracing. Let go, and the dash flows into the launch.

Let go of any charge just as it is full and the launch is a **burst**: faster for a moment, at half the cost. The bar over the
energy lights up and a tone sounds while it is time.

**Glide** by cutting the engines: tap the afterburner's button again in the middle of a launch. The mech keeps its speed and
its way, sinks slowly, turns twice as fast to face where you look, and its aim settles twice as fast. So fly past somebody
and shoot behind you. The engines rest and the energy comes back. A dash out of a glide swings all of that speed round to
where you push, and holding the afterburner's button winds up the next launch in the glide. A jump lights the engines again.
The line you glide along is easy to lead a shot on.

**Heat** builds up in the engines with every dash and launch, and goes while they rest: slowly in a cruise, fast in a glide.
From 60 % on they **run hot**: the flame turns pale, and dashes and launches are 15 % faster. A dash into a launch gets them
there. It never harms them.

**Mind your exhaust**, and everybody else's. A launch throws back whoever of the other side is up to 55 m behind it and hurts about
as much as a bolt from the laser cannon. The start of a dash shoves whoever is within half of that, and the flames after them burn.
Hot engines blow 40 % harder. So launch with your back to somebody who has come too close, and don't chase right behind one.

**Energy** comes back wherever you are, 0.4 seconds after you last spent any. Standing or walking fills the tank fastest, twice as fast
as in the air, and skating along the ground is a little better than flying. Climbing, hovering, dashes and launches spend it. So you
can stay up there for good on taps of Space, but you have more dashes on the ground.

Cruising costs nothing and leaves the aim steady. The afterburner is the fastest and the cheapest way to get far, but
it takes time to charge and hardly turns.
