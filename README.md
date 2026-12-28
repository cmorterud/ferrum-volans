# ferrum volans

A third-person mech action game in Rust. Working name. GPL-3.0.

Your mech against a bot in another, in a 2 km arena: on the outside of a space colony, in the wreck
of a warship on an ice moon, in a city inside a turning colony, on a refinery over a storm, on a glacier that breaks
underfoot, in a foundry beside a star, on the back of a starship at full speed, or on a frozen sea under a black hole.
You move, lock on, fire a laser cannon, missile barrages and plasma, and dodge the same.
Or take part in a battle: three mechs like yours and a crowd of light ones on each side.

## Play it

You need [Rust](https://rustup.rs). It fetches the right version by itself. On Linux also
`sudo apt install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev pkg-config`.

```bash
cargo run --release
```

The first build takes several minutes, because it builds the engine too.

It opens with a menu, worked with the mouse, the keys or a gamepad:

- **First flight** [teaches the moves](#first-flight) one at a time, in about three minutes. It is at the top until you have been
  in a fight. After that it is under **Free play**, with the options of the practice range.
- **Campaign** has the [missions](#missions), one mech against a place and all that defends it, and the [hunts](#hunts). It opens
  on the next one, and Enter launches it. A row that has more in it than fits moves along with the arrows, the wheel, a sideways swipe on a trackpad, or the mouse at
  the left or right side of the screen, faster the nearer it is to the edge.
- **Free play** opens on **Launch**, with everything as you had it the last time, so two presses lead into a fight. Below that is
  one line each for the place, the kind of fight and your [mech](#build-a-mech). Left and right change a line, and Enter on the
  place shows pictures of all of them. The fight is a duel, a [battle](#battles), a target to [practice](#practice-range) on, or **free
  roam**: your mech has the place to itself, takes no damage, and no fight begins or ends.
- **More options**, the last line there, has what is left for that kind of fight. For a duel that is who the enemy is, the bot or an
  [ace](#rival-aces), [how well they play](#easy-normal-and-hard), and whether it is a duel of [nothing but blades](#nothing-but-blades).
- **Settings** has the volume, the controls and the picture, and a page to [pick your own keys](#your-own-keys).

Esc in the middle of a fight stops it, with a way to start over, to another mech and back to the menu. The settings, the
place, the mech, the rival and the level picked last are kept in `garage/settings.toml`.

| | Keyboard and mouse | Gamepad |
| --- | --- | --- |
| Move | WASD | Left stick |
| Look and aim | Mouse | Right stick |
| Burst up, hold to climb fast | Space | LB or A |
| Dash, hold to keep burning | Shift | LT |
| Weapon in the right hand | Left click | RT |
| Weapon in the left hand | Right click | Y |
| Weapon on the shoulders | Q, or the near button on the side of the mouse | X |
| View follows the target, on and off | F or middle click | R3 |
| Next target, from left to right | T or the wheel | D-pad right |
| Open or close the chest, with a `portcullis` torso | G, or the core's keys without a core | D-pad left |
| Spend the core, once it is full | Z, or the far side button | D-pad up |
| Reprisal, once near misses have filled your nerve. Hold it for a [Commit](#commit) | V | L3 and R3 at once |
| Draw the [firebrand](#the-firebrand), and put it away | Tab | D-pad down |
| Afterburner: hold to charge, let go to launch. Again in flight: cut the engines and glide | E | RB |
| Hover on and off, in the air | C | B |
| Boost on and off | X | L3 |
| Restart | R | |
| Go on from the last goal, once a mission is lost | Space or Enter | A |
| Next arena | N | |
| Pause, and the way back to the menu | Esc | Start |
| Free camera, in free roam | P | D-pad up |
| Hide everything but the picture | H | D-pad down, with the free camera |
| Tuning panel | F2 | Select |
| Detailed look or plain blocks | F4 | |
| Sharpness of the 3D picture: balanced, every pixel, fastest, coarse | F6 | |
| Near misses and speed, on and off | F3 | |
| Sound on and off, volume | M, - and = | |
| Full screen, vsync | F11, F7 | |
| All the keys and the frame times, on and off | F1 | |

The afterburner goes where you look, up included, and steers slowly. A dash breaks out of
it, and pulling back brakes hard.

How long you hold it decides how fast you go, and the end of the hold is worth the most. A tap gets you to about 240 m/s and
400 m far. Half a charge is hardly more. A full one, after 0.9 s, kicks off at 560 m/s, tears a cone of vapor out of the air and
carries you over a kilometre, and it burns hardly longer than a tap does.

The free camera leaves the mech where it is. It flies with the keys or sticks that move and look, up with Space or E and
down with C (or the triggers), four times as fast with Shift (or RB). The wheel, or the D-pad to the sides, sets its speed.

### Graphics

**Graphics** in the settings is one choice for how much the picture costs, and sets the four lines under it:

| | Sharpness | Shadows | Edges | Extra light |
| --- | --- | --- | --- | --- |
| **Low** | coarse, up to 1280x720 | simple | quick | off |
| **Medium** | fastest, up to 1600x900 | good | smooth | on |
| **High** | balanced, up to 1920x1200 | full | smooth | on |
| **Best** | every pixel of the screen | finest | smooth | on |

The first time, it goes by your graphics card: Low for one that is a part of the processor, but High for a Mac or a card of its own.
Change any of the four and it says `Your own mix`. Extra light is the light of blasts and shots on what is around them, rays of
light, and the smear of speed. No choice shows less of the fight. On all but every pixel, the picture also gets smaller for a moment while
the card can't keep up.

`cargo run --release -- --graphics low` starts with one of them, whatever is saved.

### If it crashes

The game leaves a report in `crashes/`, a text file named after its day: what went wrong, the version, the processor's kind and the
graphics card, what was being played, and the last 250 lines of the log. Nothing is ever sent. The names of the user and the
computer are taken out, in the paths of files too. If the program is gone from one moment to the next, as when a driver
crashes, the next start writes the report from `logs/last-run.log`. Neither folder is in the repository.

`cargo run --release -- --crash 10` crashes after ten seconds, to see one. The code is in `crates/mech-app/src/report.rs`.

### Your own keys

`Keys and buttons` in the settings has a line for everything that a key does in a fight, with room for two keys or mouse buttons
each. Pick one with Enter or a click, and then press what it should be. If that already did something else, the two change places,
and the line at the bottom says so. Delete takes a key away, and `Reset all` puts them all back. Everything on the screen that names a
key names yours: the weapons, the reminders, the list at the edge.

`SIDE 1` and `SIDE 2` are the near and the far button on the side of a mouse. Keys have the names that they have on an American keyboard,
wherever yours has them. Esc, the F keys, - and =, the wheel, the menus and the gamepad always stay as they are. What you changed
is kept under `[keys]` in `garage/settings.toml`.

### Dash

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

## Fight

The screen says little on purpose. A word means that you have to do something now, such as `DODGE`, or that a key won't do what it should,
such as `OUT OF ENERGY`. At the top stands who fights or what the orders are, over the middle what has become of your mech, and under
the middle, in large red letters, what to do this very moment. What your mech does you see and hear on the mech itself. A mark at the side of the view points at an
enemy who is out of sight: amber means that a heavy gun there glows for you, and red that its shot is about to hit.

Keep the enemy near the middle of the view until the corners close on it: that is a lock. Shots then
lead it by themselves, and missiles home on it. With no lock, shots go to the middle of the view.

A mech points its guns at what it fights with all of itself: it hunches over for somebody below, leans back for somebody above,
and turns its shoulders. That only goes so far. No gun shoots steeper than 55 degrees up. From the air it shoots down as far as
80 degrees, nearly straight below, and on its feet 45. Without gravity it tips over altogether, and 80 goes both ways. When what
you have locked is too steeply over or under you, the word `TOO STEEP` stands over the lock and says what helps: back off, climb or
jump. Missiles, mortars and drones find their own way, so they don't care, and neither do blades. Bots have the same limits, and
back out from under you.

At the foot of the screen are your armor and, under it, your energy. Armor that you just lost stays orange for a moment. The weapons in
your two hands stand to the left and right of that, each beside a mouse with the button that fires it. If you gave one of them another key,
that is there instead. Whatever else your mech has, its blade first of all, is in a smaller row over the bars. A weapon for both hands
does one thing on the right hand's button and another on the left hand's. The button lights up when the weapon is loaded, something is
locked, and that is near enough for it to tell. The one of a shield lights up when something is about to hit you, and its bar is what
the shield can still take. A weapon that could have been fired for eight seconds gets a word over the row: `weapon_hints` in the F2
panel says how long, and 0 is never.

- A **missile barrage** opens out, turns over and arrives all at once. The marks round the middle show
  where each missile comes from. Red ones have committed and can hardly turn: dash on `DODGE`. Each missile
  flashes like a star as it commits, and a red ring closes on your mech: dash as it shuts.
  Too early, or straight on and on, and they still follow.
- The **laser cannon** glows for a moment before it fires. Dash on the flash.
- **Plasma** gathers in the muzzle for half a second. It takes aim as it leaves, so dash on the release and not on the glow. It
  bursts where it lands.
- Enough hits in a short time **stagger** a mech: it slides, and can't shoot, but it can dash.

### The firebrand

Every mech has a blade in it, whatever it carries. Tab locks the guns on the hips, the armor swings open to let the engines
breathe, and half a second later the blade catches fire.

- With it out a mech is **half again as fast**, and its dash is stronger, cheaper and ready sooner. The energy fills up by half
  as the blade lights. Everything that hits it does **60% more damage**, and it can't shoot.
- **Left click lunges**: a short wind-up, and the mech flies at the locked enemy, or else at the nearest one within 130 m.
  It asks for no aim. It turns after its target only so fast, though, so a dash to the side once it is on its way gets clear of
  it, and whoever hits nothing is left sliding for a moment. With the blade out the **amber corners snap onto an enemy only while a
  lunge would get there**, which reckons with how fast you both move and what is in between. Until then there is just how far off
  they are.
- **Right click sweeps**: a wide cut all round the front, for several light mechs at once. It takes missiles, rockets, shells and drones
  out of the air. If an enemy in front is just out of reach, up to 18 m, the mech steps in and cuts them.
- **Scenery in its reach is cut in two**, in every arena: masts, containers, low walls and needles of ice, along the
  way the blade went and with the edge still glowing. The top slides off or goes over like a tree, and in the Drift the halves
  float apart. It also goes through parts of the place that hold against everything else: the bare ribs of the wreck, which
  bring the beam on top of them down as well, the barrels of great turrets and the refinery's burning chimneys. The stump stands for ten seconds, or until a mech walks into it. A fuel tank explodes, so don't.
- **Launch into a building with it out, and you burst through.** On the afterburner the blade swings by itself at whatever is in
  the way, a fifth of a second before you get there: it goes across the wall, the building opens along the cut, and you come out
  on the other side as fast as you went in. A slim one topples away to the side, a wide one slips a few metres and stands there
  with a hole through it, and what holds up something else stays where it is. Masts, containers and light mechs on the way are cut
  as well. You are lifted over the edge of a deck. This works on every building of every arena, on the
  glacier's ice and on the wrecks of the Drift, however they are tilted.
  Only the waves of the frozen sea hold, which are all of one piece. In missions the city of Aftershock, the yards behind
  Landfall's wall and the buildings around Liftoff's pad give way; fortress walls, gates and the ships that you are inside of
  hold. A full mech in front of the building comes first.
- **Speed makes it cut deeper**: a strike out of a dash or an afterburner launch does up to 50% more.
- **Blade against blade**, there is no button to block with. A blade that is out and not in the middle of a strike catches
  whatever strikes at your front by itself, and both mechs slide apart. The front is where you look.
- **Two strikes at once** lock in a burst of light, and throw both back.
- **Every blow you catch heats your blade.** At its hottest your guard breaks, and for a second nothing stops the next strike.
  So get past a guard by dashing round to the side, or wear it down. Guns go through it as ever.
- It **heats up** for as long as it burns, and is too hot to hold after ten seconds. Every full mech it cuts cools it by a fifth. Tab puts it
  away in time. One that overheats goes out by itself, and the armor stays open for almost two seconds.

**A blade that ends a mech cuts it in two.** The game plays every strike that could be the last a sixth of a second ahead on a
copy of the fight. If one of yours is sure to finish somebody, or one of theirs is sure to finish you, time slows down before it
lands: the camera swings round to the two of you, the blade goes through, and the halves slide apart along exactly that cut. Whoever
strikes swings as they close in and carries on past what they cut, all in one motion. Nothing you
press in that sixth of a second counts, or it might not come true. Settings, "Finishing cuts", has them at full speed instead.
Light mechs are always cut at full speed.

**Quick and heavy strikes** are a trial, for duels that are about which strike it is and not about how many clicks. Settings, "Blade
strikes", has them as "Quick and heavy", in the middle of a fight too, and `--heavy` does in a scripted run. They change four things:

- **Click for a quick strike**, a lunge or a sweep. A guard that catches one takes nothing from it, and whoever struck stands open
  for 0.9 seconds: their blade goes dim, and they can't strike or guard. A dash still gets them out.
- **Hold left click for a heavy strike.** The blade goes up over the head, grows and burns brighter, and its hum climbs. Let go once it
  flares up, or sooner, and it goes as soon as it can: just under a second after the press. It breaks a guard, half of its damage goes through, and
  there is time for a quick strike after it. Once it is in the air a quick strike doesn't stop it. Only getting out of its way does.
- **A quick strike ends a heavy one** that is still being gathered, because whoever gathers has no guard. A dash of your own calls it off.
- A guard has nothing to wear down any more, so there is no heat from strikes that it catches. A strike does half its damage to somebody
  whose own blade is out, so that one mistake isn't the end of a duel.

So quick beats heavy, heavy beats guard, and guard beats quick. A click that comes a little too early still counts, so once is enough.
Easy bots hardly ever make you pay for clicking, hard ones nearly always. The numbers are in the `heavy` group, and
`cargo test --release -p mech-sim --test heavy -- --ignored --nocapture` prints who beats whom.

**Lunge and parry** is the other trial in the same setting (`--parry` in a scripted run). Left click lunges, right click parries, and a
blade that is only out stops nothing any more:

- **Somebody who lunges at you gathers first**, for about half a second on Normal: the tip of their blade flares, it can be heard, and
  the screen says `PARRY`. Whoever clicks as soon as they see that is in time.
- **Right click holds your blade up across the front**, white and still, for exactly as long as it counts: 0.4 seconds on Normal. A lunge
  that lands meanwhile is turned aside, if you look roughly that way. There is nothing to aim. The blades meet in a flash, both hang there for a moment, and then the other one reels for a second with a sputtering
  blade while your lock's brackets beat in white and the screen says so. A lunge into that does three times what one does to somebody whose blade is up. It
  gives your blade more time, and so does the parry.
- **Too early is only a graze** against easy and normal enemies, too late is a full hit. Whoever parries nothing with a blade near them
  has none for half a second, and the next few parries are short ones. So neither button gets anybody far by being hammered or held.
- **They parry too**, the more surely the more you only click.
- **They draw their own blade** if you only keep lunging at their guns. The aces don't, and keep to what they are known for.
- **Whatever flies can be parried**: bolts, shells, slugs, rockets and missiles from the front, all that come while it lasts. They are
  gone, and don't fly back. What is simply there from one end to the other can't be: beams, the great cannon's too, rails, lightning.
- **A parry is only that.** It cuts nobody, breaks nothing and takes no step, and takes hold of no tower either. A lunge does all of that.
- **A button you held for a gun** as the blade came out does nothing until you let go of it, so no parry is wasted on it. A parry
  that has begun is seen through before the blade goes away.

The numbers are in the `parry` group. On Normal somebody with slow reactions who waits and parries wins about 90 duels of 100, and
somebody who only clicks left about 40: `cargo test --release -p mech-sim --test parry tables -- --ignored --nocapture`.

The bots draw theirs, too, and back away from yours. On the lower levels they do it less often. The numbers are in the `blade` group
of the F2 panel.

### Nothing but blades

`Weapons`, under **More options** of a duel in **Free play**, or `--blades-only`: both of you have the firebrand out from the
start. It never burns out and is never put away, and nothing else does anything, neither guns and missiles nor shields and cores. It
works in every arena and against every ace, and whoever comes back comes back with it. The view follows your rival until you turn that
off. What the two buttons do is what `Blade strikes` in the settings says, and this is a good place to try `Lunge and parry`.

With that on, somebody with slow reactions who waits and parries wins about 90 of 100 against the normal bot, and somebody who only
clicks left about 40: `SABERS=1 cargo test --release -p mech-sim --test parry tables -- --ignored --nocapture`.

### Easy, normal and hard

The bot in a duel plays on one of three levels. It is picked before the fight, or changed in the middle of one: press Esc, and it is in
the list. `--level easy` names one at the start. It fires nearly as much on all of them. On the lower ones

- its shots go wide of you while you move, and wider the faster you are. Whoever stands still is hit on every level,
- it doesn't open fire with everything at once, and after some seconds it holds its fire for a moment: strike back then,
- it dodges less, and later,
- it takes some seconds to think of the reprisal it has ready. That one does far less than yours, and speed adds nothing to
  its shots.

**normal** is what the game starts with. **hard** is the bot as good as it gets. A [battle](#battles) and a [mission](#missions)
have the three levels too. In both, speed and reprisals do for the bots what they do on normal.

### Near misses and speed

This part is on trial. F3 turns it on and off in the middle of a fight, and `Nerve and speed` in the settings keeps
it that way. With it off, a fight plays exactly as it did before there was any of it.

- **Near misses** fill your nerve, the bracket to the right of the middle. A shot, a beam or a missile counts once, if
  it goes by within 15 m of your armor while you move. A graze counts for most, and so does what would have hurt most.
- When it is full, the bracket beats for a moment, `V` lights up beside it, and embers rise off your mech. V spends all of it on a
  **reprisal**: after a third of a second 24 spears open like wings and go for what you are locked on, or share
  themselves out over a crowd. The bot can do the same. Embers on it mean that it is ready, and `REPRISAL: DODGE` that it is coming.
- **Speed** makes shots harder. The faster you fly when you fire, the harder it hits: 20% more at boost speed, up to
  60% on an afterburner, where a bracket to the left of the middle shows how much. Such shots trail fire. A dash dodges, and so it can fill your nerve, but it
  breaks the momentum. So dash to fill up, straighten out, and strike.
- **Ramming** a full mech on an afterburner staggers both, and costs it far more than you. A square hit [grabs](#grab-and-drag) it
  instead. A light one is wrecked.
- With the [firebrand](#the-firebrand) out, near misses also cool the blade, and a reprisal waits until the guns are back.

`cargo run --release -- --autotest 60 --nerve` shows it in a scripted run, which leaves it off otherwise. Its numbers are
in the section `nerve` of the tuning panel.

### Commit

With a full nerve, **hold** the reprisal's key until time slows, about a sixth of a second, and let go. A quick tap is still the
reprisal. Then:

- The fight nearly stops for up to six seconds and the world goes dark. A line runs from your mech to a ghost of it, and there is
  a ghost of whom you are after too. Thin lines show where every shot near you is heading, and lights run along all of them at once, to
  show who is where when.
- You bend the line as you would fly: the keys or the stick say which side you leave to, and the view says where you end up
  heading. It turns **red** wherever something hits you, and so does your ghost if that is where it ends up.
- **Fire a weapon to go.** Your mech flies the line in about a second and ends it with that weapon, or with the blade if that is out.
  The words at the top say for each of them whether it hits. The dash key goes without an attack. The weapon comes loaded, its aim is
  steady, and nothing you press changes the move until it is over. It costs the whole nerve.
- The reprisal's key again calls it off, and so does running out of time. That costs half your nerve. Nothing goes off by itself.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Slow time | hold V | hold L3 and R3 |
| Go, ending with the right hand, left hand, shoulders | left click, right click, Q | RT, Y, X |
| Go without an attack | Shift | LT |
| Call it off | V | L3 and R3 |

It works in every kind of fight, for whoever has "Nerve and speed" on in the settings. On the [practice range](#practice-range)
there is no hurry: time stays slow until you pick something.

What it shows is worked out by playing the fight on with everything in it, the bots' own decisions too, once for each weapon. So it
is exactly what happens, but only up to the end of the move: from then on you do something else again, and what is still in the air
may miss. A shot that only strikes after that isn't red.

The numbers are in the section `commit` of the tuning panel, and `commit_slow` and `commit_decides` are among those for the view.
Scripted runs leave it out unless they are told `--commit`: `--autotest 60 --commit --shots DIR --every 1` shows it.

### Grab and drag

Hit a full mech squarely on the **afterburner** and you don't ram it, you get hold of it. There is no key for it: the launch and a
clean hit are all it takes. At the very end your mech stretches out its arms and bends a little toward whom it is about to hit.

- **You drive.** For up to 1.8 seconds the two of you fly as one, faster than you could turn alone, and where you look. What is in
  the way breaks on their back: containers, masts, low walls, fuel tanks, and on the colony whole buildings. The harder the thing,
  the more it hurts them. A tank goes off in their face, and they shield you from most of it.
- **The ground grinds armor off them**, 90 a second, and they leave a glowing furrow that cools behind you, with whatever breaks out of
  it: plates, ice, or sheets of water. Steer down hard and it is a crash.
- What doesn't break ends it with a **crash**, which hurts most. They stagger, and you bounce off.
- **Any weapon key throws them** where you look. They go on through whatever breaks, knock over whoever they hit, and crash into
  the rest, or skid along the ground on their back until they are slow. The gun on that key fires after them. If you do nothing, they
  fly straight on when your burn is over.
- Your guns are silent for as long as you hold somebody, and so are theirs. A dash lets go of them at once, and takes you out of
  the way of whatever else comes.

It works the other way round just as well. You get out of it in one of two ways:

- **Before:** quick beeps, a ring that closes and a mark on the side they come from tell of them, as with a missile. A dash to the side gets
  you out of the way from then on, and on `DODGE` any dash does. A dash slips their hands, and is worth as much nerve as
  the closest near miss. Their launch is spent on nothing.
- **After:** a ring shuts on your mech, about every half a second. **Dash just as it shuts** and you tear loose, and it is they who
  stagger. Too early, and that ring is lost and turns grey. So hammering on the key never gets you out, and one good press does.
- Once you are thrown, a dash after a moment rights you.

Nobody can be grabbed again for four seconds. Two mechs that launch at each other head on [lock](#head-on-clash), somebody in the middle
of a stroke with a blade can't be held, and light mechs are trampled as before. The bots do all of this too, on Easy seldom and on Hard often.

It is in every fight but the blades-only duel, the rocket launch and the station that is cut apart. The numbers are in the section
`grab` of the [tuning panel](#tune-it): `grab_on` at 0 takes all of it out, and a hit on the afterburner is a ram again. Scripted
runs leave it out unless they are told `--grab`: `--autotest 60 --grab --arena colony --shots DIR --every 1` shows it.

### Head-on clash

Launch at somebody on the **afterburner** while they launch at you, and neither gives way. The two of you meet, lock in a burst of
light, and one ring shuts on both. It is one press that decides it:

- **Dash as the ring shuts.** Whoever is nearer to that moment smashes through. The other one takes heavy damage and is sent flying,
  through whatever stands behind them. The winner pays nothing and flies on.
- **Only the first press counts**, so hammering on the key is as good as not pressing at all.
- **A launch that was wound up further** forgives its pilot a little, up to a twentieth of a second. So it also decides it if neither
  of you presses.
- **As good as each other**, and it goes off between you: both are blown apart and lose half as much. That never destroys anybody.

Nobody can hurt either of you while you are locked, and the camera goes to your side to show both. Between walls it stays behind
you. What stands close by takes the shock when it ends, light mechs above all.

It is a game of chicken before that. A dash at the last moment lets them fly past, as with a grab. The bots dare you as well: when you
wind up a launch at them, they may wind up theirs, on Easy seldom and with poor timing, on Hard often and with a good one. It works with a
blade in your hand, too, whichever strikes are on.

It is in every fight where mechs can grab each other. Settings, "Head-on clash", turns it off, and they only ram each other then. The
numbers are in the section `joust` of the [tuning panel](#tune-it). Scripted runs leave it out unless they are told `--joust`:
`--autotest 60 --joust --arena colony --shots DIR --every 1` shows it.

### Practice range

**Practice** as the fight in **Free play**, in any arena, or `cargo run --release -- --practice moves --arena colony`. The other mech never attacks:
it flies about and dodges, or stands still, which **More options** and the pause both change (`--practice stands`). Destroy
it and it comes back.

- Your nerve is full again a second after you spent it, and your core two seconds after it is done. The armor that `molt` throws off
  comes back with it.
- Reprisals, speed and [Commit](#commit) always work here, whatever the settings and the command line say.
- Nothing hurts you for longer than a moment, and nothing here counts as a win.
- A card in the corner says which key does what, and each line lights up once it could be done.

The two times are in the section `practice` of the tuning panel.

### First flight

**First flight** at the top of the menu, or later under **More options** of the practice range, or `cargo run --release -- --first-flight`. You come down over the colony in the mech that you picked,
and learn the moves by doing them, one at a time: move, dash, climb, afterburner, lock and fire, the firebrand,
[Commit](#commit), and then a target that dodges, to destroy any way you like. It is a [practice range](#practice-range), so
nothing there attacks you.

- A card at the left says what to do and with which key, as you have [picked them](#your-own-keys), or which button once you touch
  a gamepad. Each line fills in when you have done it. A ring of light, or a mark at the edge of the screen, says where to go.
- **N** skips a move, and so does "Skip this move" in the pause, which is where a gamepad finds it. R does nothing here.
- The target only comes once there is something to do with it, and your nerve stays empty until Commit.
- At the end there is a way straight into a first duel, against the bot at its easiest.

`--autotest 170 --first-flight` flies all of it by itself, and with `--shots DIR --every 2` makes pictures of that.

### Rival aces

There are eight rivals with a name. For a duel, pick one in the row under the fights, or with `--ace marrow`:

| | How they fight | Colors |
|---|---|---|
| **Marrow** | Launches straight at you and past you, and shoots only from close by. After a charge there are nearly two seconds of nothing: that is the moment | Oxide red and bone, antlers |
| **Odile Tarn** | Circles far off, always the same way round, and gives ground as soon as you come closer | Navy and yellow, a compass |
| **Hush** | Stays behind something until everything is loaded, comes out, spends it all at once, and dashes back out of sight. Find them while they load | Soot and dull teal, an owl |
| **Anneke Twice** | Does what you did about half a second ago, shots included. Do something that you can answer. If you do nothing for five seconds, they start by themselves | Black and white, an eclipse |
| **Merrin Gale** | Hardly ever lands. When the tank is empty they have to, and stand there without a shot until it is nearly full | Violet and silver, a moth |
| **Old Patience** | Walks up to you behind a shield and never shoots first. Every shot of yours has an answer, so make it one that counts | Deep green and brass, an hourglass |
| **Volans** | Never hurries. It walks to a place between you and the middle, so that you end up with your back to the edge, and stands still while the spines on its back open. Their needles ring you from both sides and above, flash, and close: dash at it or straight away from it, never sideways. While it stands there it gets out of nothing's way | Bone and black iron, a lionfish |
| **Penitent** | Walks straight at you with folded hands and strikes with its fists: go sideways from one, jump when it brings both down. The great sword on its back is sealed. At half its armor the seals burst and it draws, and from then on it comes running, for three blows in a row. The blade flashes before each. Jump over the sweep, step aside from the cleave and the split it tears in the ground. Then it stands with its sword down for two seconds: that is the moment | Black and rust, a coat of iron plates |

The level counts for them too: on easy their aim is off and they are slower to act, but the way they fight stays the same. A duel against an ace begins with a
look at them, which any button cuts short, and there is one in a mission when its rival turns up. A beaten ace isn't destroyed. They
get away, and come back in the next of their three mechs, in your next session too: `garage/record.toml` keeps how often each was
beaten. The first of Anneke's is a copy of yours. `--beaten 2` with `--ace` shows the third.

**Each comes, changes and leaves in a way of their own.** When half of their armor is gone they stand still for a second, which is
yours, and then fight in another way:

| | Comes | From half armor on | Leaves |
| --- | --- | --- | --- |
| **Marrow** | Low and fast, and skids to a halt before you | Charges in twos, and rests longer after them | Charges once more, over your head |
| **Odile Tarn** | Far off, through a long lens | Comes close and stays there | Backs away and looks at you all the while |
| **Hush** | Was there before you were | Hides for half as long | Is gone when the smoke is |
| **Anneke Twice** | Where you stood a moment ago | Gives every shot back twice | Takes each step twice |
| **Merrin Gale** | Hangs over you in lightning, and never lands | Stoops within reach for half of the time | Straight up |
| **Old Patience** | On foot | Shoots first, and walks faster | Turns round and walks away |
| **Volans** | Slowly, on their feet | Comes to you | Rises without bending a knee |
| **Penitent** | Falls like a stone | Draws the sword | Seals it again |

`acts_on` at 0 in [F2](#tune-it) leaves all of that out. Scripted runs do unless they are told `--acts`, which also has the rival lose
half of their armor soon and then the rest: `--ace merrin --acts --autotest 9 --shots DIR --every 6` shows all three. Battles, where
an ace is one of many, have the ways but not the looks, and Flashover and Breakaway have a story of their own.

The third is a signature mech in their own colors, mostly with other weapons on its shoulders: Marrow comes in the Thumbsplitter,
Odile in the Hermit, Hush in the Wrecklight, Anneke in the Fiddler, Merrin in the Man-o'-War and Old Patience in the Ammonite.
Volans and Penitent are ones from the start, and their three mechs differ in what is in them.
Three of them play it their own way. Hush sends the lamp out and strikes from the other side. Anneke answers one shot of yours with all
three cuts, and comes near enough for them. Old Patience has no shield then: the coil is wound from the start, you can see it glow, and
it waits for your first shot.

**What an ace alone wears can be won.** The parts of Volans and Penitent and their finished mechs are in the hangar from the start,
where you can look at them, but they stay locked until you have beaten that one once. The others wear what is in every hangar.
`--mech volans` and `--mech penitent` fly them without that. In your hands Penitent's sword is out from the start: the seals, the
fists and what happens at half its armor are its own.

One of them also turns up in most missions, always the same one there, and in about every other battle, some time after the first half
minute. In a battle it is a different one as you win and as they are beaten. Their name is over their mark, and once they are beaten they stay away until the next one.

Each of them has a theme of their own, which takes over from yours when they turn up.

### What breaks

What is coloured breaks, and stays broken until a restart:

- **Containers** (tan) and **masts** (pale and thin): boost straight through them, land on them hard, or
  shoot them. Take out the bottom of a stack and the rest comes down. A laser bolt goes on through.
- **Fuel tanks** (red) explode and set each other off. The blast hurts everybody near it, you included.
- **Low walls** (yellow) are cover. Two bolts or a barrage bring one down, and so does a mech on its afterburner.

One stroke of the [firebrand](#the-firebrand) goes through any of them.

On the colony the **buildings** break as well. The ground never does.

- What a full mech fires into one spot of a wall adds up, until it blows a **hole**. Shells, mortars, beam cannons and
  coil guns need a hit or two, rifles and missiles a few volleys. Shots go through a hole, and so do you if it is large enough.
- A building that has lost what held it up **comes down**. A mast or a tower topples away from the shot that did it, a
  gate or a bridge swings down from its last leg. Whoever is under it takes a heavy hit, and so does whatever stood there.
- There are at most 60 holes in a fight, and light mechs make none. The section `walls` in [F2](#tune-it) has how much a wall takes
  and how hard a building lands: `wall_armor` and `crush_damage` are the two to begin with.

### Enemies that lose an arm

An enemy mech that is down to 40% of its armor **loses an arm**, and the gun in it. It is the arm that has been hit the most.
The mech staggers for half a second and fights on with what it has left, a little lighter.

- A weapon that takes both hands stays in the right one, and takes half as long again to load. The left arm goes then,
  and so it does from a mech that has its [firebrand](#the-firebrand) out. Whoever has lost the right one can't draw it any more.
- Only one arm goes, and only from a full mech. It never happens to you, nor to whoever fights beside you.
- Whoever comes back has both arms again.

Settings, "Enemy arms", leaves everybody whole, from that moment on. The numbers are in the section `limb` in [F2](#tune-it), and
`limb_on` at 0 takes it out. Scripted runs leave it out unless they are told `--limbs`, which has it happen early:
`--autotest 30 --limbs --shots DIR --every 1` shows it.

### Bring it down

A few great towers and bridges can be brought down whole, on whoever is under them. They are on the colony, the cloud
refinery, the star forge, the drum city, the tether and the starship: four on the starship and up to twenty elsewhere, the
same on either side of the middle. The glacier, the frozen sea, the wreck field, the space drift and the missions have none.
**Amber corners** of light round the foot and amber lamps on top say which. Aim at one and the lane that it would fall on
lights up, red if somebody is in it.

- What a full mech fires into any part of one adds up, and great weapons count for the most: two shells, a rail gun's one shot or
  two seconds of a beam cannon bring a tower down, a laser cannon needs five bolts, and rifles and missiles a while.
  Light mechs do nothing to it. Half way there it **cracks**: it leans, and its lamps flicker red.
- A **tower falls away from whoever hit it last**, so onto somebody who hides behind it. It bends a little toward an enemy who is
  nearly in its way, and to the side if something tall would hold it up. A **bridge drops** straight down, with whoever is on it.
- The **[firebrand](#the-firebrand) goes right through them**. Strike within 50 m of one with no enemy in front of you: your mech
  goes to the end of the wall and flies along it with the blade buried in there, and leaves a line of melting metal. As the blade
  comes out, what is over the line slides off a tower and falls, and the stump stands there with its edge glowing, as cover. Fly
  up to cut it higher: less comes down, from further up. A bridge is cut across and breaks there. It takes less than a second and a
  half and you can look round meanwhile. A dash breaks it off, and so does whoever makes you stagger.
- A **great sword** cuts either in two with one stroke. A pair of hammers fells either whole, and so does an enemy whom you
  [drag or throw](#grab-and-drag) into it.
- It takes about two seconds to come down, slowly at first. Whoever is under it loses a good third of their armor and is thrown aside
  staggering, whoever flies in its way is swatted out of the air, and the ground beside it kicks. That goes for you too: **dash out
  of the lane** to the side. Getting out in the last moment pays nerve.
- It knocks over the next one, if that stands in its way. What is left lies there for the rest of the fight, as cover.

The section `topple` in [F2](#tune-it) has all of it, and `topple_on` at 0 takes it out. Scripted runs leave it out unless they are
told `--topples`: `--autotest 60 --topples --arena colony --shots DIR --every 1` shows it.

## Battles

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

`--battle-of 4x30` sets how many full and how many light mechs each side has.

### Enemies that nobody pilots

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

## Missions

`cargo run --release -- --mission landfall` skips the menu and starts one, and so do `--mission perigee`,
`--mission flashover`, `--mission blowout`, `--mission liftoff`, `--mission aftershock`, `--mission breakaway`,
`--mission umbra`, `--mission freefall` and `--mission last-light`. What to do is at the top of the screen, and orange marks show where. Every goal reached mends some of your armor. Once you are destroyed you can go on from
the last goal, or start over.

What a mission is about is told over the radio while you fly: a line or two at a time under the middle of the screen, with the
emblem of whoever says it. There is nothing to press. A line waits until there is nothing to dodge, and one that is there makes
way at once if something comes. If you lose and go on, you don't hear it all again. The settings have how large the words are and how loud the radio is.

How hard it is stands beside Launch, and in the pause. On **easy** what hits you does much less than on **normal**, on **hard** it
does more, and the rival plays on that level. In breakaway the level is only how well the rival plays. How much of a hit counts on each
level is `counts` in a mission's `Plan`. It goes up from the first mission to the last, so that the campaign gets harder as it goes on;
`tests/campaign.rs` measures that.

The missions stand in the order of the campaign, in three acts, and the page opens on the first that you haven't won yet. Any of
them can be flown at any time. Each has three marks to earn: for having **won** it, for having been **fast**, and for having won
it **unbeaten**, so without going on from a goal. The time counts what you flew before you went on. The list beside them has the
eight pilots who don't stand down, and each is crossed out once the mission is won that is about them.

After a win a page says what it brought, and leads on to the next mission. Once every mission is won you fly on, on hard, until
all of them are won on that. All of it is kept in `garage/campaign.toml`.

- **landfall**: a fortress on a stormy coast, eleven kilometres of open water away. Tanks feed the afterburner all the way
  over, so launch and stay on it. The guns can see you coming, and every beam can be read: a thin line follows you, then
  stands still and turns bright for a moment, and then it burns. A ring shows where a line will cross your way. A **needle** is one beam:
  steer off it, or dash if it is late. A **scythe** sweeps across at your height: go over it or under it. A **rake** is seven beams
  side by side: go between them. The **lighthouse** is the largest gun of all. **Skates** come at you from ahead, two at a time,
  with their guns running: fly under them, or shoot them as they dive. Fly through the gate, which falls shut behind you.
  Inside, three **dynamos** sit in shells that let hardly anything through. Come close and one gathers a charge: get out of the
  ring on the ground before it strikes, because it has to open up to cool after that. A blade goes through the shell at any time,
  and so does the mast beside it if you bring that down on it. With each dynamo a part of the base goes dark, guns and all. Then
  two braces hold the lighthouse: stand beside one while the lamp fires at you and its own beam burns through it, or use a blade.
  A **Stoker** sleeps beside each of them until you come near, and one that is still there when its brace comes down goes with it.
  Nobody sends for more light mechs after that, and those that are left only look on. Drive off the one who guards it, cut the hinge on the cliff behind it, and it
  falls across its own fortress. All the while warships trade fire with the coast, and trucks flee over the cliff roads.
- **perigee**: a ship fourteen kilometres long is falling to Earth. Fly in between the two great engines at its stern. They burn
  by turns: stay out of the fire, and hit each one in the few seconds that it stands open, which takes one or two good shots. The
  other side's light mechs set out for the engines while you are still on the way: five quick **garfish**, which stand still to
  aim, and three slow **groupers** with great guns and their tanks on their backs. The fire of the engines burns them like anybody
  else. Then the ship comes apart, and the only way out is through it: the hull tears open on both sides, burning pieces cross your way, and
  fire rolls up behind you. At the bow somebody waits who leaves once half of their armor is gone. The ship's head falls on
  alone, nearly eight kilometres of armor with the reactor inside. Overtake it on the
  afterburner: a great cannon waits far ahead of it and off to a side, the same one whatever your mech carries. The light mechs come for it once more, out of the dark ahead,
  and the first of its light is the end of them. The only way to the reactor is a shaft
  in the middle of the head's face, and the head comes after you. Hold the afterburner, or a dash backwards: with the cannon in
  hand your engines swing round and burn astern, which stays ahead of it and costs nothing. Meanwhile you steer to all
  sides, first in front of the shaft, and with nothing held you drift back there. The lower it gets, the more of the air burns. Hold the trigger to charge, keep the sight on the reactor against the pull of the cannon,
  and let go once it is full and in the ring. A shot that misses leaves half of the charge.
  The planet below only ever gets closer, and the height at the top of the screen is the time that is left.
- **flashover**: a duel with Marrow in the halls of a great ship that is on fire, and neither of you has anything but the
  firebrand, which never goes out in here. The view follows your rival, so that your blade is between you and theirs. Look at them
  and you catch what they strike with, until **GUARD** runs out. The same goes for them: keep at them until their guard breaks,
  or step round them after they have struck, when they don't turn for a moment. Each time they are down by a quarter, or once the
  time is up, the hall goes: get through the door before the fire does. Girders come down where the sparks fall, the deck drops
  out from under you over the well, and in the last hall the ring of fire closes in. Your armor is mended in every new hall.
  Marrow cuts their own way in through the first gate, and in the middle of the last duel the side of the ship tears off: from
  then on there is a planet where the wall was, but no way out.
- **blowout**: a quiet evening in a colony, with the traffic waiting for a tram, until a machine as large as a tower block bursts
  through the end wall and all the air wants out through the hole. It takes everything along: scraps, cars, trucks, trams, the
  tops of buildings, their mechs and yours. In the air the wind has all of you, on your feet about a third, and behind a building
  hardly any, and it blows a light mech further than a heavy one, so fly with it to get there fast and use the buildings to get
  back. **GUST COMING** means that for a few seconds it gets much worse. Look up the wind: what comes down it hits hard, but it
  can be shot, and it hits them as well. Four cables hold the machine in the hole. One cut of the blade or one heavy hit is enough
  for each, and then its loose end whips across the street, which nobody should stand in, least of all the Lancers and Drummers
  that come flying in through the hole, ten at a time. Then Penitent, who broke the wall, comes walking up the wind. Halfway
  through that a tower falls across the avenue: get on its roof and ride it into the rams that keep the emergency doors open, with
  Penitent up there as well. If you are dragged outside, you have a few seconds to get back in before the doors shut.
- **liftoff**: a rocket more than a kilometre tall has to get to orbit, and an army comes over the desert for it: first siege guns
  that crawl up to the pad, then a flight of raiders, then a beam from space that burns its way to the rocket for as long as a
  spotter shows it where. Hit any of them while they are about to fire, which does three times the damage. The rocket doesn't wait
  for you: wind up the afterburner and fly at the mark to catch it. If you miss it, it throttles back once. The thrust holds
  everybody on its decks, so walk and fight on them as on the ground, while light mechs and gunships come at you and the
  desert falls away. A gunship comes in close to fire: that is when a short gun reaches it. Lancers, Drummers and Skates come over
  the desert and up beside the rocket, Garfish and Groupers out of the ship in space. A slow mech has a slower rocket to catch. Go over the edge and the exhaust throws you back up, which costs some armor. Climb to the upper deck
  before the boosters go, since the lower ones go with them. When the engines stop, everybody floats, and a ship is in the
  way: break its three generators. The bar at the top is the rocket's hull, and if that runs out you have lost. It takes less on easier
  levels, as you do.
- **aftershock**: the Ostinato is a fortress that walks. Its hull hangs three hundred metres up between six straight legs, each
  seven hundred metres long, and it is on its way to a city. Break the glowing joints at the feet of three of them: one full volley
  does it, or one stroke of the firebrand. Every step sends a ring over the ground: be in the air when it gets to you, and never be
  under a foot. A leg that breaks goes over like a tree, on whatever is beside it. Then the fortress stops, shuts its joints, and
  opens its main gun on you. The beam comes down beside you and burns a trench through the town to where you are. A tower holds it up
  until it falls, a dash across its way leaves it behind, and it can't point under its own hull. At the third leg the hull
  comes down on its keel, still crawling. Climb it and break the three locks on its decks. When its lamps blink it is about to
  heave, and whoever isn't in the air then is thrown off. Old Patience comes down on the deck to guard the hatch, behind a
  shield that throws back what it stops. They won't jump when the hull heaves, so they reel for two seconds after each, and have
  no shield then: that is when to strike. Bring them to half their armor and they go down with the hatch. Drop in through the top. The furnace inside turns behind three plates while it burns, and its fire
  comes in sheets, by turns low enough to jump and high enough to stay under. Then the plates sink, and it can be struck: three good
  volleys put it out. After that there are seventeen seconds to be nine hundred metres away. If the fortress gets to the
  city, the mission is lost. The town empties along the roads beside you meanwhile, and the army shells the fortress, to no avail.
- **breakaway**: the Halyard is a space station with an arm almost four kilometres long, and Anneke Twice is waiting on it. You
  come in at full speed with the firebrand out, and the blade goes into the hull by itself and stays there while you dash or
  burn: it cuts a trench that glows behind you, and puts out the guns beside it. The lit line on the hull shows where it goes:
  down the arm's back, along its side, up again under its belly, and down the back to the neck. Over an edge the blade takes you
  along. Before the four bends there are arrows: look where they point, or you fly straight on and have to come back. What is cut
  stays cut. Then cut the neck that holds the arm, on all four sides. It breaks off and drifts away from the station with both of
  you on it, and that is where the duel ends. The arm goes to pieces from its crown on, a piece every seventeen seconds, and
  whoever is still on one that goes is hurt. With the first of them it rolls over, and the planet is above you. The firebrand never
  goes out in here. Once the last piece goes, the mission is lost.
- **umbra**: a dead fleet drifts in front of the Gnomon, a cannon more than a kilometre long that fires every few seconds. What
  is behind a wreck when it does is in shadow, and everything else burns, you as much as those who hunt you there. So stay behind
  something, and fly on once the light is gone. It says at the top how long you have, and whether you are covered. The wreck that
  shades you doesn't last: the thin ones are gone after one shot, the thick ones after two. Odile Tarn is waiting near the cannon
  in the Hermit, and a whole shot is more than the Hermit can stand. After that fly down the barrel between two shots, go up through the hatch and
  take the seat. Five living warships are on their way. Hold the trigger until the cannon is full, let go, and draw its light
  across them. It fires once. The one in the middle has to go, the others count for the pride of it.
- **freefall**: hundreds of shells fall out of orbit onto a planet in winter, and you are in one of them. Steer it, and dash to
  jerk it aside: a ring that closes shows where a burst of flak is about to go off, and walls and circles of them always leave a
  way through. Under the clouds the shell can be left: jump, dash or shoot. The later you do, the harder it comes down, and it takes
  what it lands on with it. The base is asleep. Fifty Lancers and Drummers are parked in rows of five with their eyes dark, and once the
  alarm sounds they get up, a row at a time (two on hard, and much faster): first those in the hangars, then the one farthest from you. Two of each row are Drummers: shoot one, and the
  drum on its back takes those beside it along. Friends come down behind you. Then a carrier starts its engines to get away.
  Break three of the four, or watch it go: it doesn't get far. Marrow comes for a look at you through the fire, gets serious at
  half of their armor, and leaves once two thirds of it are gone.
- **last-light**: the last duel, against Volans. The two of you fall out of orbit among the wreckage of a fortress, and the
  further down you are, the more of the air burns round you. How far down that is follows the fight, not a clock. In the first
  half you have all that you carry, and so does Volans, who hardly feels a shot while its needles are in their fan. Once they are
  out, for a ring round you or a volley, Volans stands **OPEN**: that is the time to hit it. The fire closes in from all sides, and
  pushes whoever gets into it back to the middle. At half of its armor the heat burns the guns off both of you, and there is
  nothing left to fight with but the firebrand, which never goes out in here. Then it throws you apart and you come at each other
  one last time: strike as the ring closes. After that there is one more order, and what you do about it is up to you.

### Mechs in the campaign

The campaign has its own mechs: the [ready-made ones](#the-ready-made-mechs) that have a model. You begin with `seawall`, and the first
win of a mission can open another. The page of the mission says which one, and the page after the win says so again. Pick one with
**Mech** beside Launch, or with Tab. What you built in the hangar is on that list too, and always there. Free play has the same list
with all of them open from the start, and remembers its own pick, and so does a mission started with `--mission`.

### Hunts

Four of the eight can be hunted after the missions: Hush on the glacier, Old Patience on the frozen sea, Merrin Gale over the
refinery and Penitent in the star forge. Nobody has to. Each is a duel against the last and strongest of their mechs, opens
once its mission is won, and has the same three marks. Whoever goes down in one comes back, but not unbeaten. `--hunt hush` (or
`patience`, `merrin`, `penitent`) starts one right away.

**Hush has to be found.** Three lamps stand on the ice, and one of them burns, with a shaft of light over it that can be seen from
anywhere. Walk up to it and it goes out: that is when Hush, who waits behind something close by, steps out and spends everything at
once. A dark line runs over the ice from each lamp to where they are, with a light running along it. Follow that instead, come up to
them before the lamp goes out, and they stand there for a moment without a shot. Then they fight as they always do, until there is
smoke and the next lamp burns somewhere else. No mark and no arrow shows where they are while they wait. After the third lamp, or
with half of their armor gone, there is nowhere left to hide.

**The other three don't take the first no for an answer.** Beat them, and they get up once more with nearly half of their armor.
Nothing hurts them while they do.

## Where you fight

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

### Without gravity

In the drift every mech floats, and flying costs no energy. Up on the screen is always the same way, so you can't lose it.

- You fly where you look: forward goes up when you look up. Space goes straight up, and C straight down.
- Let go, and you **drift on** and slow down gently. A heavy mech takes clearly longer to turn and to stop than a light one.
- A **dash** goes the way you push, up and down too, and costs energy as anywhere. So does the **afterburner**.
- Light mechs fly there, round the wrecks, as slowly as they walk elsewhere. They still never dash.
- The wrecks are cover, whichever way they lie, and what floats between them breaks as it does on the ground. You can stand on
  a deck that lies level.
- What needs ground to land on elsewhere works in mid-air: mortar shells go off at the places they were marked for, and a cluster
  shell throws its bomblets down.
- Red buoys mark the edge of the field. Past them something pushes you back in, harder the further you go.

## Build a mech

A mech is a part or weapon in each of eight slots, and room for two small fittings and a core. Heavier ones speed up, turn and stop slower, and hits shove them less.

Pick **Hangar** at the end of the list of mechs, which Tab opens from the menu, or Y on a gamepad: a second Tab goes on to the
hangar. Whatever you change there is what you fly from then on, and a pause leads straight back to it. It opens on the finished mechs, each with a word on
what it is like. Take one as it is, or as a start. What the mech has is on the left, and what could go there is on the right, each
with its kind and one line about it. Point at a choice to try it. Five bars show what it makes of the whole mech: armor, speed, dash,
energy and firepower. Under the list are the few things you would notice in a fight, better (green) and worse (red). F, or Y on a
gamepad, shows every number instead. T, or X, narrows the list to one type, such as light parts or guns, and so does a click on it.
Click, Enter or A fits a choice. Q and E, or the bumpers, go to the bot's mech.
Left turns to the next page. One has the paint, which goes on the whole mech or on one part of it by itself. One has the
marks: a number, a name, an emblem, and a mark on the right arm for every fight you won. The name can be picked or typed,
and it is shown when the mech arrives. One has what can be bolted onto it, and a cloak. The last one has poses, and saves pictures without the lists to `garage/pictures/`.
`Save` keeps a design in one of six places, and `Mech` puts it, or one that comes with the game, on either mech.
The two mechs of the last fight are there again at the next start. All of it is in `garage/`, in the folder the game was
started from: delete that to go back to the standard mechs.

A design can also be picked at the start:

```bash
cargo run --release -- --mech kestrel --rival juggernaut
```

There are `standard` (the default), `juggernaut`, `kestrel`, `gunsmith`, `lamplighter`, `dray`, `gatekeeper`, `avalanche`, `bellwether`, `surveyor`, `weathervane`, `falconer`, `undertow`, `highwayman`, `portcrane`, `ammonite`, `hermit`, `thumbsplitter`, `man_o_war`, `fiddler`, `wrecklight`, `volans` and `penitent`, in `designs/`. Copy one, change it, and give
the path of your file instead of a name.

`ammonite`, `hermit`, `thumbsplitter`, `man_o_war`, `fiddler`, `wrecklight`, `volans` and `penitent` are signature mechs: the pieces of each are its own, built around one idea. They can be flown as they are,
and their pieces go on any other mech too.

### The ready-made mechs

`seawall`, `groundswell`, `carapace`, `skipjack`, `cloudburst`, `crosscurrent` and `marlin` come as they are: nothing on them comes
off, and their parts go on no other mech. In return each does two things that no other can, one on each mouse button, and there is
nothing on Q. All of them have the firebrand. Until a mech has its own model it wears the default parts and is only there by name,
as in `--mech seawall`. After that the hangar has it too, under "Ready-made".

| | Left click | Right click | Speed |
| --- | --- | --- | --- |
| `seawall` | A beam 11 metres wide after a short charge, for as long as you hold it, up to 1.8 seconds | A shield | average |
| `groundswell` | A great cannon: hold to charge, let go for a beam 28 metres wide that burns for 1.8 seconds | Digs in: it stands still and charges in half the time | 85% |
| `carapace` | A burst of fourteen bolts of light, for short to medium range | Six plates fly off its back and hold up a wall that stops everything until it breaks. It shoots from behind it | 85% |
| `skipjack` | A rifle that fires once a click, six rounds to a magazine | A small shield | 125% |
| `cloudburst` | A gatling gun on each arm, both at once | A barrage of missiles | average |
| `crosscurrent` | The beam cannon in the right hand | The one in the left. Both together join into one great blast, and then both are empty for 2.5 seconds | average |
| `marlin` | A long rifle: a thin beam through everybody on its line | Holds it steady: the next shot goes farther and hits far harder | average |

A bigger tank is built into the torso of each, as nothing can be fitted to them: a third more energy than the default mech, as in a
`spare_tank`, and half as much again for `cloudburst` and `skipjack`, whose dashes cost less too.

**A shield** is up for as long as you hold it, and only covers your front. It takes most of each hit on itself, and 30% gets through.
Once it has taken 900 it breaks and is gone for five seconds. While it is down it mends. Your gun waits while it is up. **Raise it in the
last fifth of a second before something hits, and it stops all of that for nothing.** Tapping it all the time doesn't work: it has to
be down for a moment before that counts again. The numbers are in the group `guard`, and the bar over the weapon shows what is left.
With the firebrand out the shield is away, and the same button is the blade's; it mends meanwhile, but no faster.

**What a shield stops ends right there**, and splashes over the face of it. It stands six metres in front of its mech, Carapace's wall
half as far again and wider, so that also catches what would have gone just past (`guard_stands`, `guard_wide`). A beam burns on it for as
long as it holds, and goes on through from the moment it breaks. Only Groundswell's beam is wider than any shield: it parts and goes round,
and whoever and whatever is right behind the shield is in its lee. Where things meet a shield is in `shelter.rs`, how that looks in
`stemmed.rs`.

**Two guns take both hands.** Marlin's rifle winds up for a third of a second and flashes, and then the beam is there at once. Held
steady it slows the mech to less than half, the view narrows, and whoever it points at sees the line it is about to shoot along.
Groundswell's cannon charges for a little over two seconds, or half of that dug in. Let go, and after a flash its beam burns for 1.8
seconds. It turns after its target, but slowly. Let go sooner and the beam is thinner, shorter and weaker, and with less than a
quarter in it nothing comes. An afterburner puts it out, and so does a stagger. The flash tells you to dash: a step to the side is not
enough. The numbers are `rifle_*`, `swell_*` and `brace_*` in the tuning panel.

**Two beams are as wide as a house**, Seawall's and Groundswell's, and they burn whatever is in that width and not only what is in the
middle. They bite twelve times a second, so it pays to get out of one, and whoever is behind something solid is safe. Crates, tanks
and other props go, thin ice breaks, walls that the edge touches melt, and where buildings can break it cuts holes into them. Great
towers fall sooner. A raised shield holds a beam back until it breaks, and one raised in the last moment stops all of it for as long as
it burns. Carapace's wall, whole and turned to it, holds through all of Groundswell's beam and has a sixth of itself left (`guard_bite`):
a second beam right after breaks it. The deck melts into a trench that glows for a while: that is only light and marks (`plough.rs`), as the ground never
gives way under anybody. What burns is in `swath.rs`, the light in `river.rs`, and the width in `beam_size` and `swell_size`.

**Skipjack's rifle** remembers a click that comes while the bolt is still back, and fires it as soon as it can. Holding the button does
nothing more. The magazine changes by itself when it is empty. Its bullets are the fastest thing that flies: from about 600 m there is
time to dash once you see the flash, and from closer in only for those who never fly straight. Its shield takes a third of what Seawall's does.

`cargo test --release -p mech-sim --test guard lineup_table -- --ignored --nocapture` has bots fight with all of them.

| Slot | Choices, the default first |
| --- | --- |
| `head` | `watchman`; `lookout` has a visor that drops once you hold your aim on somebody: then it locks from twice as far and shots spread less, but a dash throws it up again; `anchorite` is hard to daze and sees far, but is slow to lock; `masthead` locks from the farthest, in its own time; `ocelli` sees to all sides and locks soon, but not far; `gimlet` sees to all sides and locks at once, but not far; `lorgnette` has whoever is straight ahead at once, and nobody else; `souwester` sees far and wide, in its own time; `diadem` locks soon and from farther, in a narrower cone; `cowl` is hard to stagger, and sees only what is right ahead |
| `torso` | `cuirass`; `rampart` has more armor and less energy; `crucible` wears scales over a furnace, which lift as its engines run hot: then it is faster and refills sooner, but hits hurt more; `portcullis` has a pair of rotary cannons behind doors in its chest; `whorl` has more armor and a deeper tank that fills slowly; `barbette` is a battleship's turret, armored, with little room for a tank, and loads shells faster; `hogback` is a coat of sliding shells that takes a beating without a stagger; `canopy` is a dome that catches the air: it sinks slowly and fills the tank up there, but it is thin; `doublet` is slim and never short of breath, but thin; `keelson` is a spine and ribs that bend and don't break, and turn quickly, with little armor; `corselet` has a bow like a ship, and is soon over a stagger; `sackcloth` is a coat of plates, hard to stagger, that fills the tank a little slower |
| `arms` | `journeyman`; `stonemason` carries a shield in two halves, which shuts when you stand still and halves the damage from ahead, but it is slow to turn; `stevedore` swings great beams round sooner and keeps the mech moving under them; `bosun` loads the shoulders sooner; `pugilist` draws hammers sooner and fires scatter guns without a kick; `palps` gather lightning sooner; `braggart` is one sword arm and an engine: its firebrand is out sooner, burns longer and reaches farther; `longshore` hauls harder on a harpoon's line and takes the kick out of guns; `openhand` holds nothing: needles and missiles are ready sooner; `penance` raises a greatsword sooner, but turns slower |
| `legs` | `strider`; `buttress` opens its calves to stop in half the distance, and a jump right out of that goes higher; `heron` jumps and climbs; `trestle` has four legs, stands firm under the heaviest guns and steps over ledges, but jumps low and turns slowly; `pedestal` has the most armor and the slowest walk; `outrigger` has four long ones that no gun pushes back and that step over low walls, but turns and jumps like a ship; `hobnail` has cleats and a tail, is quick off the mark and hard to push over, but hardly climbs; `pendant` never touches the ground, glides on where others stop and stays in the air for next to nothing; `fleche` leaps off the mark and stops as short, but is easier to stagger; `wader` jumps highest of all and is off at once, on thin legs; `procession` strides twice as fast as others walk, but jumps low; `pilgrim` walks fast, is hard to push over, and climbs badly |
| `engines` | `tradewind`; `thunderhead` has the spines of a lionfish, which burst open with the afterburner: it steers in that as others do in a dash, but is slower off the mark; `dragonfly` for dashes; `bellows` lifts and climbs; `stokehold` burns long and fills the tank quickly, but is slow to dash again; `catapult` dashes hard and soon again, and burns dirty in the air; `siphon` is strong upward and in the air, and slow to get going on the ground; `coattails` dashes again and again, and climbs badly; `snuffer` has hoods over its flames and hardly drinks, but burns slower; `regalia` fills the tank quickly on the move, and takes its time with dashes and the afterburner; `censer` dashes harder and for longer, but hardly turns in it |
| `right_hand`, `left_hand` | Lasers `sunspear` and `daybreaker`, plasma `breakwater` and `landslide`, the rotary cannon `millstone`, the shell cannon `bellringer`, the scatter cannon `thresher`, `chandelier`, whose shell opens high up and rains bomblets, `stormglass`, which is lightning, `loom`, a fan of beams, and `floodgate`, a shield. By default `sunspear` and `breakwater`. The beam cannon `solstice` and the rail gun `plumbline` take both hands, and so do `volute`, the coil, `epitaph`, three great guns, `haymaker`, a pair of hammers, `medusa`, a storm on cables, `estoc`, a sword whose cuts fly on, `gaffer`, a harpoon on a line, `entourage`, fourteen spines that shoot needles, and `vow`, a greatsword |
| `shoulders` | `hailstorm` with 16 missiles; `monsoon` with 32; `hammerfall` with 6 great ones; `stampede` with 40 rockets that don't home; `carillon` with 8 siege mortars; `wolfpack` with 6 drones; `brood` with 6 slower ones that stay closer, and for longer; `quiver` with 6 fast, heavy javelins; `falselight`, a decoy lamp; `vestment` with 10 heavy missiles in pairs; `litany` with 6 siege mortars that toll one after another |
| `fitting_1`, `fitting_2` | `empty`; `flares`; `gyros` halve recoil and shorten hard landings; `spare_tank` holds a third more energy, and more of it comes back in the air; `range_finder` marks where your shots and the target meet, and locks in a wider cone |
| `core` | `empty`; `floodtide`; `broadside`; `molt`. What each does is below |

`solstice` takes the place of both hand weapons. Hold the right hand's trigger and it charges for a second, while the mech
braces and slows down, and then burns everything along a line for two. It is slow to follow the aim, cuts through containers,
masts and low walls, and cools for as long as it has burnt. Letting go, a stagger or the afterburner ends it early. The left
hand's trigger fires single heavy bolts from the same gun.

`plumbline` takes both hands too. Hold the trigger for 1.2 seconds, while a thin line shows where it points, and one slug goes
through everything on that line: walls, and everybody behind them. The line follows the aim slowly and stands still at the end,
which is the moment to get off it. The left hand's trigger is a small rotary cannon beside the barrel.

`volute` is a coil on the back and a cannon over the shoulder, and takes both hands. Hold the trigger to wind it up, three
seconds for all of it: its chambers light up one after another, from the middle out. It stays wound for as long as you hold on. Let
go, and after a third of a second a beam as wide as a mech burns for as long as you have wound it, up to two and a half
seconds, and nothing calls it back. The afterburner or a stagger costs you all that is in it. The left hand's trigger fires heavy bolts.

`epitaph` is three guns of a battleship, fixed to the chest, and takes both hands. One pull of the trigger fires them one after
another, half a second apart. Each glows and flashes for itself and is aimed anew, so each takes a dash of its own. Then all three are loaded, which takes a while. The left hand's
trigger empties grapeshot from the middle one.

`haymaker` is a hammer on a spring over each fist. Hold the trigger to draw the springs, which takes less than a second, and
they stay drawn for as long as you hold on. Let go, and the mech leaps at its locked target from up to 170 m, bending after it a
little, and strikes as soon as it is near enough, or at the end of the leap. Close by nothing hits harder, and the air in front of
the hammers bursts for another 40 m: whoever stands in it is thrown back, and missiles and shells are swept out of it. Then
the springs need two seconds. The left hand's trigger fires the stub guns over the knuckles. Without a
lock it leaps where you look, which also gets you out of trouble.

`medusa` is a hoop with ten cables that hang down all round. Hold the trigger, and after half a second lightning strikes from
them five times a second for almost three seconds, at everybody within 85 m and on every side. Nobody has to aim it. It drains
their tanks and draws them in, and it hurts more from high above, where all of it goes to ground through them. The cables that
have nobody to strike go for missiles, shells and plasma on their way to you. What you didn't use you don't have to gather
again. The left hand's trigger throws a single bolt of lightning a long way.

`estoc` is a sword as long as its mech, and its cuts fly on. Hold the trigger and it makes three, each an edge of light thirty-four
metres wide that fades after 260: the first lies flat, the second stands upright, and the last is both at once. Over the flat one,
round the upright one. They cut missiles, shells and plasma out of the air. Whoever lets go early is ready again sooner. The left hand's
trigger fires a quick bolt of plasma from the other sleeve.

`gaffer` is a harpoon on a line. Hold the trigger once it has struck, and the reel hauls whoever is on the hook in to you for a second,
off their feet and out of their cover, and then the spear tears out again and hurts a second time. Let go and it tears out early. A dash
snaps the line, but not in the first third of a second, and so does a wall that comes between you. Stuck in a wall or the ground, it
pulls you there instead. The left hand's trigger is a boat gun for whoever arrives.

`entourage` is fourteen spines on the back, and nothing in the hands. One pull of the trigger and they open, light up one after
another, and send a needle each. The needles don't fly at anybody. They stand round your target like an open fan, on both sides and
above, and go along with it for most of a second. Then they stop dead, flash, and close in all at once on the place where it will be
if it goes on as it does. Whoever dashes sideways in that flash goes with the fan. The way out is through its open side, toward you or
away. The left hand's trigger sends four, two from each side, and they are quicker about it. A stagger stops needles that haven't left yet.

`vow` is a slab of a sword, as long as its mech, and takes both hands. A trigger raises it for half a second, the blade flashes, and
then you go along with the blow. The right hand's sweeps it level through everybody before you and beside you, and they have to jump.
The left hand's brings it down, and the ground splits and runs on ahead for another 240 m: they have to step aside. While it is
raised, less than half of a hit from ahead gets past the blade.

`falselight` is a lamp that leaves its boom and hangs in the air to one side of you for four and a half seconds. Whoever has you locked
aims at the lamp instead, and the missiles on their way to you turn to it. Then it bursts, and their lock is gone. They can shoot it
down sooner. When it is an enemy's lamp, the bracket on your screen jumps to it: look for the mech, not the light.

`stormglass` crackles for a moment and then lightning leaps to the target, and on from there to six more enemies near it. A quick
boost as it leaps breaks it, and a wall stops it. `loom` glows, and then a comb of eight thin beams
sweeps once across its target from one side to the other, as low as their feet. Jump over it as it comes.

Every gun that fires heavy shots glows before it does, and then a white star flashes at its muzzle. Until the flash it follows
its target, so an early dash is wasted. From the flash on its aim stands still, and one dash gets clear. That goes for the lasers, plasma,
`bellringer`, the scatter cannons, each of the three shells of `epitaph` and each of the four rolls of ten rockets that `stampede` fires.
The rotary cannons, `millstone` and the pair in `portcullis`, have no flash. Their stream swings slowly instead, so a dash across it leaves
it behind.

Hold `floodgate`'s trigger and a shield swallows all fire from the front, beams and blasts too. Let go, or wait for three
seconds, and it throws that back as one great wave: up to 900 damage more than the 150 it has by itself. Whoever sees it go up should hold their fire, or get
behind it. A stagger lets all of it go for nothing.

`wolfpack` sends up six small jets that circle whoever you lock for twelve seconds together. Every few seconds they fly into a row in front of
your target and light their sights, then flash, and a moment later all six fire at once. In the flash their aim stands still: one
dash then gets clear of the whole volley. Anything that hits one brings it down, and an afterburner leaves them behind. With nothing locked they stay around you.

`portcullis` is a torso that opens. Press G, or left on the D-pad, and the doors swing apart, two rotary cannons come out
and spin up, and three quarters of a second later they empty 60 rounds in two seconds at whatever you lock. Then the doors
close by themselves, and the drums take 16 seconds to change. While they are open every hit does half as much damage again,
so press once more to close them early. A stagger slams them shut. What was left in the drums is lost either way.

The shells of `carillon` and the bomblets of `chandelier` come from above, so a wall is no help against them. A
ring on the ground marks where each one lands, and closes until it does. `thresher` is the strongest thing there is
at arm's length and does next to nothing past a hundred metres.

`flares` need no button. When a mech fires missiles at you, twelve white-hot flares shoot out of your back, and about 65 in 100 of
the missiles that are on their way go after them. The rest still have to be dodged, and the next salvo takes 14 seconds.

A core is one great thing that a mech can do once or twice in a fight. All damage it deals or takes fills it, and Z, or up on the
D-pad, spends it. `floodtide` keeps the energy full for eight seconds, in which the engines burn white, everything about them is a third faster, quick
boosts are ready twice as soon, and weapons load half as fast again. `broadside` loads every
weapon at once and fires them all together. `molt` throws off the outer armor in all directions, which sets off missiles and
strikes whoever is near. From then on the mech is lighter, faster and easier to destroy, until it is.

`[paint]` takes any of these, and what it leaves out is as the mech comes. It shows in the detailed look only.

| In `[paint]` | What it takes |
| --- | --- |
| `armor`, `accent`, `bone`, `sensor`, `second` | A color, such as `"#1F5FA8"`. `second` is the pattern's |
| `flame`, `shots` | A color for what the engines burn, and for beams and plasma. Bullets and shells burn powder in any mech |
| `pattern` | `plain`, `splinter`, `mottled`, `bands`, `halves`, `hazard` or `faded` |
| `finish` | `satin`, `matte`, `gloss`, `metal` or `pearl` |
| `wear` | From 0 to 1 |
| `weather` | What the wear leaves: `dry`, `rust`, `soot`, `frost` or `dust` |

`[paint.head]`, `[paint.right_hand]` and so on take the same for one part, over what `[paint]` says.

| In `[marks]` | What it takes |
| --- | --- |
| `number` | From 0 to 99 |
| `name` | Up to 16 letters, digits and any of `- . ' & / +`. `""` paints it over |
| `emblem` | `lionfish`, `anvil`, `comet`, `eclipse`, `hare`, `spade`, `bolt`, `wrenches`, `lighthouse`, `breaker`, `beetle`, `hourglass`, `owl`, `compass`, `serpent`, `summit`, `lantern`, `fluke`, `antlers`, `moth` or `none` |
| `emblem_on` | `shoulders`, `chest` or `both` |
| `color` | What all of them are painted in |
| `victories` | `false` leaves the marks for wins off. The wins themselves are in `garage/record.toml` |

`[extras]` is for looks alone. None of it weighs anything, stops a shot or changes how a mech plays. The mechs of a
large battle, but for yours, do without.

| In `[extras]` | What it takes |
| --- | --- |
| `crest` | `keel`, a tall blade on the head, `quills` or `hood` |
| `antennas` | `whips`, long rods that bend as the mech goes, `mast` or `both` |
| `plates` | On the shoulders: `slabs`, `door`, a shield over the left arm, or `barbs` |
| `cables` | `loops` from chest to back, or `torn`, hoses that swing loose |
| `fins` | `blades` or `strakes` on the engines, or `heels` on the legs |
| `skirts` | `tassets` in front and at the hips, `tails` behind, or `both` |
| `cloak` | `half`, over the left arm, `full`, over both, or `tails` from the backs of the shoulders. It is torn cloth that whips in the wind and in the wash of the engines, and burns away as the mech is hurt |
| `cloth` | The color of the cloak. Left out, it goes with the paint |

## Tune it

F2 opens every number that shapes movement, weapons, what breaks, the bot, camera and body motion, live while you
play. PgUp and PgDn go from one section to the next. `bot_fights` at 0 makes the bot hold its fire. The section `dash` has the held dash, how it follows the view (`VIEW`), going up (`UP`), what it does to the aim (`AIM`), the chain into the afterburner (`CHAIN`), the well-timed launch (`BURST`), gliding (`GLIDE`), hot engines (`HEAT`), what the exhaust does (`EXHAUST`), and `dash_holds`: at 0 a dash is a short burst for each press, as it used to be, and there is no chain, no burst, no glide, no heat and a harmless exhaust, every dash is level, and Space is a jump and a slow climb. `dash_level` at 90 only keeps dashes level. `dash_swing` is how far the view tips with it. The section `aim` has how steeply a mech can shoot, and `aim_limits` at 0 lets it shoot straight up again. `gun_kick` is how hard your own guns throw the camera back, and `dodge_ring` how bold the ring is that closes when missiles come. Four effects change the whole picture, and 0 leaves one out: `blast_light` (blasts, shots and beams light up what is around them), `light_rays` (rays from the sun and from big blasts), `speed_blur` (the edges of the picture streak at high speed) and `bent_air` (rings of bent air around blasts, wobbling air behind engines), which is off by default. They fade while frames run late. `background` at 0 leaves out what goes on far from the fight. The section `levels` has what sets the easy and the normal bot apart, and `cover` how much of a battle's fire is meant for you. The section `ice` has how long thin ice holds, and `space` how a mech flies [without gravity](#without-gravity): `space_drain` makes flying cost energy, and `space_brake` at 0 lets it drift for ever. The ones
marked `WEIGHT` decide how heavy the mech feels, and the ones marked `AFTERBURNER` decide the launch.
F5 saves what you changed to `tuning.toml`, which is read at the next start. Delete the file to go
back to the defaults.

## Frame times

The top left shows the average, p50, p99 and slowest frame. Every 10 seconds of play, and the whole
run on the way out, are added to `logs/frame-times.csv`. A freeze over 50 ms is printed with the tick
it happened at. Each line also says what was played, the tick near which the slowest frame was, and which share of frames
was late at 60 a second or drawn smaller to keep up. To compare two builds, use the scripted run:

```bash
cargo run --release -- --autotest 30 --no-vsync
```

`--shots FOLDER` saves pictures along the way, stepping one tick a frame so that they repeat.
`--only-shots` with it draws nothing but those pictures, which is far quicker without a graphics card.
`--every 2` with it saves one at every second tick, which makes a film of 30 frames a second, and
`--from 3000` leaves out what comes before that tick.
`--finishes` slows finishing cuts down in a scripted run too, which it doesn't otherwise, so that two runs stay the same tick
by tick. With it `--every` counts frames, and `sound.pcm` in the folder is what is heard with them (48000 a second, stereo, 16 bits).
`--sound` puts that down in any other run too, one tick to a picture.
`--breaks` has your mech shoot down one building of the colony after another, while its rival stands still. Buildings
hold in any other scripted run. With `--topples` it goes from one great tower or bridge to the next instead, in any arena
that has them, and its rival is put where the next one will fall.
`--hews` has it cut down masts, containers and whatever else its blade goes through, one after another.
With `--topples` as well it is put before one great tower or bridge after another, and cuts those.
`--bursts` launches it at one kind of building of the arena after another with its blade out, four seconds for each.
`--set light_rays=0` changes a number of the [F2 panel](#tune-it) from the start, for comparing pictures and frame times.
`--no-window 1920x1080` draws to an image instead, for a machine with a graphics card and no screen.
With `--battle` a bot drives your mech from the first moment.

To see what a frame's time goes on:

```bash
cargo run --release -- --profile
```

It opens no window and takes about two minutes. It stops at five moments, from standing still to a mech
blowing up, and times each again with one thing at a time left out: shadows, explosions, half the pixels.
It draws at the size the game was last played at. The table is printed at the end and saved in `logs/`.

Two runs on GitHub do this without a machine of your own. The `gpu-profile` label on a pull request does it on a rented
NVIDIA T4 (`tools/gpu-runner/README.md`). `gh workflow run mac-profile.yml` does it on the Apple chip of GitHub's free
Mac, for main, or for a branch with `--ref`. Leave that until after the merge if you can: GitHub runs five Macs at a time
for us, and every pull request needs one to be merged.

A Linux computer without a graphics card can still tell what a frame costs the processor. `scripts/processor_time.sh` runs
one build or several by turns with a driver that draws nothing, in any fight or mission:

```bash
scripts/processor_time.sh ../main/target/release/mech-app target/release/mech-app -- 30 --mission landfall
```

## Make the trailer

```bash
scripts/film/trailer.sh
```

It films 36 scenes in the real game, renders the music and cuts both to a video of 90 seconds, `target/trailer/ferrum-volans-trailer.mp4`.
It needs a graphics card, ffmpeg, Python 3 and about 15 GB of disk. Stop it whenever you like: the next run goes on with the scene it was at.

The scenes are ticks of scripted runs, and a change to the simulation can move them. So it builds the game as it was when the
trailer was cut. `GAME=here scripts/film/trailer.sh` films with the game you have instead, and then every scene has to be looked at again.
`scripts/film/plans` says who flies and where the cameras are in each, `trailer.py` which ticks are shown and in what order.

Without a graphics card of your own, run "Film the trailer" by hand in the Actions tab. It films on the rented NVIDIA T4
(`tools/gpu-runner/README.md`), and the video is the run's `trailer` download, which anyone signed in to GitHub can fetch for two weeks.

## How it is put together

| Path | What it holds |
| --- | --- |
| `crates/mech-sim` | The simulation. 60 ticks a second, fixed-point, no floats, no clocks, no drawing. |
| `crates/mech-art` | The look: models, materials, sky and effects. It draws what it is told and decides nothing. |
| `crates/mech-sound` | Every sound, made in code, and the mixing. It listens to the simulation and has no audio files. |
| `crates/mech-app` | The game around it, on [Bevy](https://bevy.org): window, input, drawing, and the way to the speakers. |

The same inputs always give the same `World::checksum`, on every machine. `World` can be cloned and
stepped again from the copy. That keeps rollback netcode possible without deciding on it now.

- A number that changes how a mech moves or fights goes in `mech-sim/src/tuning.rs`. The panel, the saved file
  and the tests over extreme values pick it up from there.
- The menu is in `mech-app/src/menu/`: what it does in `mod.rs`, what is on the screen in `screen.rs`, what is behind that
  in `view.rs`, the rows that are longer than the screen in `strip.rs`, and the settings in `settings.rs`. The game's name is one line, `NAME` in `main.rs`.
- Each place has an entry in `showing` in `menu/view.rs`: its name, a line about it, where all of it is seen from, and two
  pictures in `mech-app/assets/places`. The pictures come from the game, which saves them as `place-NAME.png` while it walks
  through its own menu: `cargo run --release -- --tour FOLDER`. The large one stands in while the place is put up, so it has to
  be taken anew when the place or its view changes. They are JPEGs, 1600x900 and 480x270.
- `--tour FOLDER` also saves every page of the menu, and with `--film` every frame, at 30 a second. With `--no-window 1600x900`
  it needs no screen, and with `--hangar` it only shows the pages of the hangar. With `--campaign` it shows every mission and
  hunt on the campaign's page, and with `--won blowout` or `--won hunt-hush` it wins that one and shows what comes after.
- `--tour FOLDER --fights` goes from every fight to every other and breaks all that breaks before it leaves. No test draws
  anything, so run this after adding a place or a mission, or anything that outlives a fight: it finds what the next place
  can't cope with. Without a graphics card it takes some hours, best with `--no-window 480x270`; `--flight NAME` beside it
  leaves only the ways from that fight to all others and back.
- Life far from the fight is data: `mech-app/src/background/` has it for each arena, and a mission has its own as `background`
  in its `Show`. A `Scene` says from which goal until which it goes on, and has `Traffic` (ships, trucks, trains, columns of
  mechs along a way), `War` (two far-off sides that trade fire) and `Lights` (which go out one after the other when it ends).
  The models to pick from are in `mech-art/src/background/models.rs`. All of it is two meshes that the graphics card moves
  by itself, the simulation knows nothing of it, and tests see to it that none of it comes to where people fight. `--set
  background=0` leaves it out.
- While a fight is put up, the flight to it is shown: `mech-art/src/voyage/` has what is flown to and the camera, and
  `mech-app/src/voyage.rs` when it is shown and when it is over. A new place needs a line in `Goal::of`. To see one from the
  menu to the landing: `--tour FOLDER --flight NAME --film`, with an arena, `ARENA-battle` or a mission as its name. Pictures of
  the flight alone are quicker: `cargo run --release -p art-viewer -- flight FOLDER NAME 1.0 3.3`, with the seconds to look at.
- Nothing may hold the game up while it flies. So whatever takes long to work out for a place goes through `Workshop::later`,
  and the log says after each flight how many of its frames were slow.
- The editor is in `mech-app/src/editor/`. `figures.rs` has every number it can show, and how much each has to change before anybody
  would notice. `sums.rs` makes the five bars, the types and the line about each part out of those. A new part needs nothing there. If
  its numbers don't tell what is special about it, or it is a weapon, give it a line in `SAID`. To read all that is said:
  `cargo test -p mech-app all_that_is_said -- --ignored --nocapture`. `mech-art/src/kit.rs` decides which model each part gets.
- How steeply a weapon can point is in `mech-sim/src/stature.rs`, and a new weapon has to say there whether it points at all. How a
  mech bends and turns its arms to do so is only drawn: `mech-art/src/aim.rs` works it out from the place that `World::points_at` gives.
- A burning beam always leaves the end of the drawn barrel and runs along it, through recoil and turns: the arms lay the gun along
  what the simulation burns (`Combat::burns`), and the light is drawn from the muzzle down the barrel (`line_of`). A test plays every
  beam weapon with its real models and measures both: `cargo test -p mech-app every_beam -- --nocapture`. A new one goes into `GUNS`
  in `mech-app/src/art/barrels.rs`. While a beam burns, its mech can look anywhere but not turn its body more than 40 degrees
  from it, unless it goes steeply up or down (`Mech::held_by_a_beam`).
- Parts and weapons are in `mech-sim/src/parts.rs`, each with its weight and what it changes in the tuning. Read a
  mech's own numbers from `World::rig`: `World::tuning` has only the default's.
- Every word over a fight is picked in `mech-app/src/words.rs`, which also says what deserves one. It keeps words from flickering, and
  a test holds a duel to 20 a minute. `cargo test -p mech-app words_a_minute -- --ignored --nocapture` lists them. The orders of a
  mission are in its plan, and a reminder of a forgotten weapon in `arms.rs`.
- Who loses an arm is up to `mech-sim/src/limbs.rs`. `World::take_arm` tears one off whatever holds otherwise, for a mission that needs
  it, also from an ace who is on the way out. A mech that only appears with one arm has that in `Mech::lost`. `mech-art/src/limbs.rs` cuts the
  upper arm, throws off what was below, and leaves a stump on the mech. `mech-app/src/limbs.rs` goes between the two.
- `World::checksum` won't compile until a new `Mech` field is added to it.
- When a change to the simulation is meant, `tests/determinism.rs` has the known checksums to update.
  The two that end in `is_still_what_it_was_when_it_was_approved` play in an arena with no props, and only
  move if movement, the weapons or the bot do.
- An arena is a list of blocks, props, and what is dangerous: vents or molten metal. It can have lanes, which carry a mech along. With a floor below 0 (`Arena::with_floor`) its ground is made of
  blocks too, and has holes between them. Thin ice is a prop, and its rules are in `mech-sim/src/crust.rs`. The colony's is in `mech-sim/src/arena.rs` and each other place
  has a file in `mech-sim/src/places`. Its look is in `mech-art/src/places`. A new one goes in both, and in
  `Place::ALL`, and the tests then make bots fight in it. `Place::own` in `mech-art/src/places/mod.rs` lists the models
  and pictures that only it needs, which are loaded when a fight goes there, and `paint` there has its materials.
- An arena without gravity has a `Space` (`mech-sim/src/space.rs`): its edge, and how bots and light mechs find
  their way round the wrecks. A block that lies at an angle belongs to a `Hulk` (`mech-sim/src/hulks.rs`). `mech-app/src/wrecks.rs`
  has the same for the camera and for what hits leave behind.
- What breaks is listed in `mech-sim/src/props.rs`. The simulation only knows that a prop is whole or
  gone. The pieces are drawn by `mech-app/src/props.rs`, and nothing in the fight depends on them. What a blade cuts
  is drawn by `mech-app/src/hewn.rs`: it cuts the model itself where the blade went, on other threads, at most ten at once.
- The bot (`mech-sim/src/bot.rs`) fills in the same `Input` as a player, so it can't cheat. `World::set_level` says how well it
  plays (`mech-sim/src/level.rs`): the numbers of the lower levels are the `[levels]` part of the tuning, and hard has none, so
  the known checksums are those of a hard bot.
- An ace (`mech-sim/src/aces.rs`) is the same bot with a `Manner` (`mech-sim/src/style.rs`): how far off it stays, how it launches,
  when it shoots. Nobody's manner is the plain bot, to the last bit. For another ace add one to `Ace`, a manner, mechs in
  `designs/aces` and a `Billing` in `mech-app/src/aces.rs`. The tests in `mech-sim/tests/aces.rs` then hold it to what all of
  them have to be: different from the bot, and possible to beat in every mech. `World::cast` puts one in any fight.
  How they come, change and leave is in `mech-sim/src/acts.rs`, the looks at that in `mech-app/src/entrance.rs`, and the dust and
  lightning in `mech-app/src/flourish.rs`. A mission that shows its rival arrive by itself calls that shot `rival`.
  Hush's lamps, and who gets up again in a hunt, are in `mech-sim/src/hunt.rs` (`World::hunt`), and `mech-app/src/lines.rs` draws the
  lamps and their lines. Where they stand and where Hush waits is made for the glacier.
- A battle is a `World` made with `World::for_battle`. Only full mechs take an `Input`. The simulation moves the light ones by itself, in
  `mech-sim/src/troops.rs`, and their numbers are the `[battle]` part of the tuning. `World::unit` tells about either kind by one
  number, with the full mechs first: that is what a lock, a shot's owner and an `Event` hold, so check `World::is_mech` before
  looking in `World::mechs`. They are drawn by `mech-app/src/light.rs`, six small meshes each. Skate, Garfish and
  Grouper never stand on the ground, so `light/flyers.rs` holds them in the air and brings them down.
- What a kind of light mech can do, its size, armor and gun, is in `mech-sim/src/troops/kinds.rs`, with the numbers in the `[kinds]`
  part of the tuning. `World::enlist(index, kind)` makes a light mech one of another kind, before the fight begins or later, and it stays
  that when it comes back. A mission lists its own in `foes` of its plan. To balance
  them: `cargo test --release -p mech-sim --test kinds -- --ignored --nocapture kinds_table`, which has one, three and ten of each
  shoot at somebody who stands, moves or dodges. How each looks is in `mech-app/src/light/land.rs` and `flyers.rs`, with the joints
  of `art/blender/land.py` and `flyers.py`, and in `light/blocks.rs` for the plain look.
- Who may aim at the player of a battle is up to `mech-sim/src/cover.rs`. It does nothing until the app calls `World::cover`, so duels,
  missions and battles between bots know none of it. `World::on_course` and `World::heavy_at` in `threat.rs` say what is about to
  hit a mech. `mech-app/src/heed.rs` makes shots bright or dim by the first, and `targeting.rs` draws the arrows by the second.
- A mission is a `World` made with `World::for_mission`. Each has two files of its own. `mech-sim/src/mission/<name>.rs` has its
  `Plan`: a place, a start, what stands there, the goals to reach one after another, and what only this mission sets up, does at a
  goal or can be lost by. It also says who the rival is, and how much of a hit counts on easy and normal. `mech-app/src/mission/<name>.rs` has its `Show`: what the screen says under the order, the marks, the bar
  at the top, and how long its end is looked at. What either leaves out is as in `USUAL` and `SHOWN` in the `mission.rs` beside that
  folder, which run all of them and never ask which one it is. Another mission is a new `MissionKind`, these two files, and its
  place among the others in `ACTS` in `mech-app/src/campaign.rs`. That file also has the hunts (`HUNTS`) and which win crosses
  out whom (`LIST`), keeps what the player has done, and sends one `MissionWon` each time a mission or a hunt is won: how it went,
  whether it was the first time, and which marks are new. Whatever comes of a win goes by that. Which win
  opens which mech is the table `PRIZES` in there, and with `LOCKED` off all of them are there from the start. `par` in a mission's `Show` is the time to be fast in. Guns and
  what else a base has are in `mech-sim/src/fixtures.rs`, and count as units after the light mechs, from `World::first_fixture`. Its
  place is not in `Place::ALL`. `Pilot` flies one by itself, for the tests and for `--mission landfall --autotest 120`. The app draws
  the guns in `fortress.rs` and their beams in `barrage.rs`.
- What the fortress of landfall stands on is in `mech-sim/src/beacon.rs`: the dynamos, whose quarter each one feeds, the braces,
  the gate. Who holds the sea and the base besides its guns, and when each of them comes, is in `beacon/watch.rs`. `mech-app/src/beacon.rs` draws how that comes apart, and the lighthouse going over. Nothing the lighthouse does as it falls
  is known to the simulation but when it breaks, lands and splashes, which the sounds need too.
- Moments that the camera shows by itself in a mission are in `mech-app/src/cinema.rs`. A mission's file gives a `Shot`: its name, how
  long it lasts, whether the player flies on, and where the camera is at every second of it. The mission's `Show`
  names it as its `moment`. It begins with a tick of the simulation, so it is the same in every run. While one is on nothing hurts the
  player, and Enter ends it, or Space if they have their hands off. Look at one with `--mission aftershock --autotest 7 --shots
  FOLDER --every 12 --only-shots`.
- What is said over the radio in a mission is in `mech-app/src/radio/script.rs`, all of it, with who speaks how at its top. When it
  is said is up to the mission: its `Show` has a list, `radio`, of `call(when, lines)`, where `when` looks at a `Scene`: which goal it
  is and for how long, how many targets are left, how much armor the rival has. Each is said once, as soon as there
  is room for it within `waits` seconds, and lines of a rival who isn't in the fight are left out. `radio.rs` finds that room.
  `MISSION=landfall cargo test -p mech-app what_is_said -- --ignored --nocapture` flies one without drawing it and writes down what
  was said and when. A new speaker is a `Voice`. Nobody has a voice yet: what is heard is made of syllables without words, `Sound::Murmur`.
- The ship of perigee stands still and the planet comes closer. `mech-sim/src/fall.rs` knows how high it still is and which of its
  sections have broken off, and `great_shot.rs` has the last shot. `mech-app/src/great_cannon.rs` puts its cannon into the mech's
  hands (`Drive::finisher` in `mech-art/src/mech.rs`). `mech-app/src/descent.rs` hands the rest to
  `mech-art/src/places/gravamen.rs`, which moves the sections, the fire of the engines and the sky. `firestorm.rs` beside it is the fire that rolls through the hall. `reentry.rs` beside it has what the air does: metal
  that glows where the wind meets it, flames torn off it, and the fire that streams past the player.
- The duel of flashover is a mission as well. `mech-sim/src/blaze.rs` has how the halls burn and what comes down when, and
  `fencer.rs` how a bot fights where there is nothing but blades; their numbers are the `[blaze]` part of the tuning.
  `mech-app/src/candlemas.rs` tells `mech-art/src/places/candlemas.rs` where everything is, and has the three moments that the
  camera shows by itself. What goes on around the two, and how the last hall opens, is in `candlemas/aboard.rs`: the crew, the lifts,
  the boats and the ship that was with them. Each hall has its own paint (`TONES`) and its own light (`MOODS`). All of the fire, smoke and embers is one
  material, `shaders/blaze.wesl`. To balance it: `cargo test --release -p mech-sim --test flashover -- --ignored --nocapture how_it_goes`,
  with `LEVEL=Easy` or `SET="hall_time=60 duel_rival=70"` in front.
- The wind of blowout is in `mech-sim/src/gale.rs`: how hard it pulls where (`flow`), what it does to whoever is in it (`carry`),
  gusts, wreckage, the cables that whip back and the doors. `tower.rs` has the tower that falls and can be ridden. Its numbers are the `[gale]` part of the tuning, and nothing of it runs in any other fight. The
  place is `mech-sim/src/places/bulkhead.rs`. `mech-app/src/outrush.rs` tells `mech-art/src/places/bulkhead.rs` what is open, cut
  and flying, and has the camera's moments. Scraps and streaks are one mesh that `shaders/gust.wesl` moves. The street life is in
  `mech-art/src/places/evening.rs`: cars, a tram, windows that go dark and lifeboats, which nobody can touch. To balance it: `cargo test --release -p mech-sim
  --test blowout -- --ignored --nocapture how_it_goes`, with `RUNS=24` or `SET="air_speed=60 wreck_gap=1"` in front.
- The rocket of liftoff stands still and the ground, the clouds and the stars go by. `mech-sim/src/launch.rs` has its stages, its hull,
  the chase and all that comes for it, with the numbers in the `[launch]` part of the tuning. `mech-app/src/abroad.rs` draws the war
  behind it. `mech-app/src/liftoff.rs` has the shots that the camera takes by itself, and tells
  `mech-art/src/places/spaceport.rs` how high it is and what burns, and `shaders/ascent.wesl` paints the sky for every height. To balance it:
  `cargo test --release -p mech-sim --test liftoff -- --ignored --nocapture how_it_goes`.
- The fortress of aftershock moves, with everything on it. `mech-sim/src/giant.rs` has its frame, its legs, and what each step and
  each heave does; `maw.rs` beside it has its main gun, and `places/outskirts.rs` its blocks as seen from the middle of its main deck, and the town. A mech near its
  hull moves in the hull's frame, so its decks are like any others. `mech-app/src/ostinato.rs` tells
  `mech-art/src/places/outskirts.rs` where all of it is between two ticks, raises its dust and smoke, and has the moments that the camera shows by itself; `maw.rs` there draws
  the gun's beam and what that does to the town. The blast it ends in is
  `mech-art/src/places/fireball.rs`: solid skins with holes and not see-through clouds, so the largest of them covers the screen
  about once. To balance the mission: `cargo test --release -p mech-sim --test aftershock -- --ignored --nocapture how_it_goes`, with
  `SET="ankle_armor=1200 maw_damage=200"` in front.
- The station of breakaway is `mech-sim/src/places/halyard.rs`, and what a blade does to it is `rend.rs` there: the lines it can go
  along, what is cut of them, and how the arm goes to pieces. The first `LEGS` of the lines are one after
  another, and `round_the_bend` hands a blade on from one to the next. Once the arm is free it is the arm that stands still, also
  as it rolls over, and `mech-art/src/places/halyard.rs` moves the rest of the station and the sky. The trench is open from the start, under a lid of hull that
  `shaders/rend.wesl` takes away where it is cut, so cutting makes no new shapes. `mech-app/src/halyard.rs` tells it what is cut, and
  has the sparks, the blasts, the moments that are only watched and the view at the end. What goes on around it all is
  `halyard/life.rs` beside that. To balance it:
  `cargo test --release -p mech-sim --test breakaway -- --ignored --nocapture how_it_goes`, with `LEVEL=Easy` or
  `SET="wreck_time=90"` in front.
- The dead fleet of umbra is `mech-sim/src/places/umbra.rs`, and what the cannon does is `gnomon.rs` there: when it fires, which wreck
  shades whom, what burns away, and the one shot from the seat. The scripted pilot's way through it is `prowl.rs`.
  `mech-art/src/places/umbra.rs` has its light: the cone is one shape, and `shaders/flood.wesl` adds up what lies along each line
  of sight. The one light that casts shadows is turned to come from the cannon while it fires, so the shadows on the wrecks are the
  true ones. `mech-app/src/umbra.rs` tells it all that, and has the sparks, the four shots of the camera and the view from the seat.
  To balance it: `cargo test --release -p mech-sim --test umbra -- --ignored --nocapture how_it_goes`, with `LEVEL=Easy` or
  `SET="gnomon_rival=30"` in front.
- The way down in freefall is `mech-sim/src/drop.rs`: how fast a shell falls at which height, the waves of flak, when it can be
  left and what it strikes, the alarm, and the carrier. The player's mech really is that high up, so nothing is drawn far from
  where it is. The light mechs of the base sleep (`Troop::sleeps`), and after the alarm they get up row by row. The place is
  `mech-sim/src/places/cantonment.rs`. `mech-app/src/freefall.rs` tells `mech-art/src/places/cantonment.rs` how high up it is, and
  has the three scripted shots. The other shells share one mesh and one material, and `shaders/plunge.wesl` paints Earth, the clouds
  and the sky for every height. To balance it: `cargo test --release -p mech-sim --test freefall -- --ignored --nocapture`, with
  `ONLY=default` in front for one mech only.
- The last duel is `mech-sim/src/plunge.rs`: how far down the two are, what each half of it allows, and the moments in which
  nobody has the stick, where it moves both of them itself. All of the fire is painted on the sky (`shaders/karman.wesl`), so it
  is always behind the two and costs no more the more of it there is. `mech-art/src/places/karman.rs` has the light, the wreckage
  and the thin fire round each mech, and `mech-app/src/plunge.rs` the cameras, the slow time, the words and the end. To balance
  it: `cargo test --release -p mech-sim --test last_light -- --ignored --nocapture how_it_goes`, with `LEVEL=easy` or
  `SET="plunge_open=70"` in front.
- In the detailed look every hit leaves a scar. `mech-art/src/scars.rs` keeps them, by part on a mech
  and by place on the colony, and the surface shaders draw them, so they cost nothing where there are
  none. `mech-app/src/strikes.rs` reads what the simulation says was hit, and `mech-art/src/impacts.rs`
  says what flies when each weapon strikes each kind of surface.
- The readouts of a fight have the letters of the menu. `small` and `loud` in `mech-app/src/hud.rs` give them their size and shadow, and
  text that names no face gets the narrow one of `letters.rs` by itself. Numbers in columns want `letters::typed`. Orders and what else a
  mission says stand in one column at the top (`mission.rs`), so that nothing lies over anything else, and what to do at once is
  picked in `words.rs`, a mission's own `cries` first.
- The weapons beside and over the bars are `mech-app/src/arms.rs`. `entry` there says what is to be seen at each place: a name, a key,
  how full its bar is, and whether it is ready and would tell.
- Shots, smoke and explosions are not entities. `mech-app/src/combat.rs` writes them all into two
  meshes each frame.
  What a shot looks like in flight, and what it leaves in the air, is `mech-app/src/shots.rs`. A missile that commits to where
  it is going flashes, and `closing_in` draws the ring that shuts when a dash works best. What leaves the muzzle is
  `Impacts::fire` in `mech-art/src/impacts.rs`, how the arm and the body take the kick is `Mech::recoil`, and how the camera
  does is `kick_of` in `mech-app/src/camera.rs`.
- Which way everything on a mech should blow is `exhaust` in `mech-app/src/animate.rs`, and `reclines` there says how far the
  body lies back for it. `aim_engine` in `mech-art/src/mech.rs` swings each engine as far toward it as its mount lets it,
  `mech-art/src/puffers.rs` finds a place for the thrusters on any shoulder, and `Spray::engines` in `mech-art/src/moves.rs`
  draws the jets, brighter the better a nozzle points.
- What can be brought down whole is a `Landmark` (`mech-sim/src/topple.rs`, all of it): some of an arena's blocks, and whether they
  topple or drop. `Arena::with_landmarks` picks them, by where they stand. `mech-app/src/topple.rs` moves their models along
  with `World::wear` and `Ruins::toppling`, whole, so any arena whose blocks have a model each can have them, and draws the marks
  on the ground. A test holds each of them to have room to fall most ways.
- Who holds whom is `mech-sim/src/grab.rs`, all of it: the hit, the drag, the throw and the ways out. `World::drive_through` in
  `holes.rs` opens a hole as wide as a mech in front of the one who is dragged. What is seen of it is `mech-app/src/grab.rs`, and the
  stances are `REACH`, `GRIP`, `HURL` and `LIMP` in `mech-art/src/mech.rs`.
- **Music** is in `mech-sound/src/music`, and it is made in code as well. `score.rs` has what is played: chords, melodies and
  drums as patterns, one `Score` for each `Theme`. `band.rs` has the instruments, and `tape.rs` plays a score through once, on a
  thread of its own while something else loads, into seven layers that fit on top of each other. In a fight `player.rs` only turns
  those up and down, which costs about 0.4 % of a processor core. What comes in does so on the first beat of a bar, what goes waits for the end of
  a phrase, and a fight starts the theme from its first bar. `conductor.rs` listens to the simulation and says how heated it is: 0 for
  nobody near, 1 for somebody who hasn't fired yet, 2 for a fight, 3 for near misses, great speed and armor that is nearly gone.
  A new theme is a `Theme`, a `Score` and a line in `Theme::of`.
  A mission asks for more than that with `music` in its `Show`: how heated it is at least and at most, and how many seconds are
  left until something comes down. All of it leads up to that and stops right before. `sound/wish.rs` has the words for it, and
  `cargo test -p mech-app what_the_music_does -- --ignored --nocapture` writes down what it does in a flight of each mission.
- A sound is a few layers in `mech-sound/src/bank.rs`, and `manner` there says how loud it is, how many may
  play at once and what it turns down. `director.rs` says which event plays it: a new weapon gets its two
  sounds in `sounds_of`. Engines are in `engine.rs`, since they never stop.

```bash
cargo test                                          # the simulation, headless, and the app's own logic
cargo clippy --all-targets -- -D warnings
cargo run -p mech-sim --example movement_report     # what the tuning adds up to, in seconds and metres
cargo run --release -p mech-sound --example render -- sounds   # every sound, the engines and a minute of a fight, as WAV files
cargo run --release -p mech-sound --example music -- music     # the music, from calm to its height; --layers for each part, --fight for a fight to it
cargo test --release -p mech-sim --test loadout -- --ignored --nocapture  # how each part and weapon fares against the default
cargo test --release -p mech-sim --test level -- --ignored --nocapture    # how a player who forgets a weapon fares against each level
cargo test --release -p mech-sim --test aces -- --ignored --nocapture     # how often each ace loses, in each mech and on each level
cargo test --release -p mech-sim --test aces level_table -- --ignored --nocapture   # how often a simple pilot wins each mission on each level
cargo test --release -p mech-sim --test campaign -- --ignored --nocapture   # how hard, how long and how quiet each mission is, in the mechs that are there by then
cargo test --release -p mech-sim --test battle -- --ignored --nocapture   # how battles between bots go, and what a step of one costs
cargo test --release -p mech-sim --test crowd -- --ignored --nocapture    # how a player fares in a battle: far out, beside friends, alone in the middle
cargo test --release -p mech-sim --test grab -- --ignored --nocapture     # how often bots grab each other, and what that does to who wins
cargo test --release -p mech-sim --test topple -- --ignored --nocapture   # how often towers come down on somebody, and what that does to who wins
cargo test --release -p mech-sim --test combat -- --ignored --nocapture   # when a dodge works, how bots fare, what 5,000 shots cost
```

Fixed-point math and the basics of the sound are adapted from `calculus-belli` and the gamepad sticks from `bellum-magnum`, both by
the same author and under the same license. The menu's letters are
[Saira Stencil One and Saira Condensed](https://github.com/Omnibus-Type/Saira) by Omnibus-Type, under the Open Font License, which is
next to them in `crates/mech-app/assets/fonts`.

## Checks on a pull request

`.github/workflows/ci.yml` tests the simulation and the app on Linux, macOS and Windows, lints both
the game and the art viewer, and checks formatting. Its last job, **Merge gate**, passes only when all
the others did, so it is the one check to require on `main`. Built libraries are cached: a pull request
starts from what `main` last built, and only a change to `Cargo.lock` or `vendor` compiles any of Bevy again.

The jobs run side by side. The simulation's longest fights, listed in `.github/long-fights.txt`, are played apart from its
other tests: before a merge on Linux only, on `main` after it on all three. `.github/test-simulation.sh short` or `long`
runs the same here, with [cargo-nextest](https://nexte.st) installed. `cargo test` runs everything without it.

## Builds for somebody else

`.github/workflows/builds.yml` makes one archive each for Windows, Mac (Apple chips only) and Linux, with the program, a text on
how to start it, and the licenses. It runs only when it is started by hand (`gh workflow run builds.yml`), publishes nothing, and
throws the archives away in the end unless `keep` is set. With `keep` they stay with the run for three days, where anybody with a
GitHub account can download them as long as this repository is public.

Such a build has the feature `packaged`: it keeps `garage/`, `logs/` and `crashes/` where the system wants programs to keep things, shows the
folder of a crash report when it writes one, and opens no second window for the log on Windows. No certificate stands behind it, so
Windows and macOS warn before the first start. The text that goes along says what to click.

`tools/builds/package.py` packs them, and fails if a file in there says who made the game. `tools/builds/try.sh` then unpacks each on its own system,
plays a fight without a window and with one, and makes it crash to read the report.
