# 3. How a mech moves

A mech should feel like a machine of a hundred tons that is thrown about by jet engines: slow to begin, hard to stop, and very fast. Nearly every number here is a compromise between that weight and a pilot's wish to be somewhere else at once. The dash is the answer to being shot at. The afterburner is the answer to distance. Everything else fills the space between the two.

All numbers in this chapter are for the default mech, which weighs 100 tons. Chapter 6 says what parts and weight make of them.

## At a glance

| | Speed | Costs | Aim |
| --- | --- | --- | --- |
| Walk (boost off) | 22 m/s | nothing | steady |
| Cruise (boost on, the usual) | 78 m/s | nothing | steady |
| Dash, the first burst | 210 m/s for 0.2 s | 17 energy | thrown off |
| Dash, held | 165 m/s | 55 energy a second | thrown off for as long as it lasts |
| Afterburner, a tap | about 290 m/s | 40 energy | steady |
| Afterburner, full | 640 m/s at first, then 400 m/s | 40 energy | steady |
| Glide | what it had, slowly less | nothing, and the tank refills | settles twice as fast |
| Burst up | about 125 m/s for 0.12 s | 17 energy | thrown off |
| Climb | about 100 m/s | 47 energy a second | steady |

The tank holds **200 energy** (`energy_max`).

## Every tick

```text
step(mech, input):
    count down all timers, and note which buttons were just pressed
    a press of the afterburner's button in flight cuts the engines (glide)
    carry a held dash on, or end it
    see whether a glide is over
    turn the body toward the view
    start a dash, or charge and launch the afterburner
    build up or lose thrust
    then exactly one of these sets the velocity:
        a lunge with the blade        (chapter 5)
        a planned move                (chapter 7)
        an afterburner burn
        flight without gravity
        or: along the ground, and then up or down
    work out how far this tick's change of speed throws the aim off
    heat or cool the engines
    move the body through the world (chapter 2)
    end a burn that struck a wall
    refill the tank
```

The **view** and the **body** are two things. The view is where the player looks, at once. The body turns after it at **420 degrees a second** (`turn_speed`). The stick is always read against the view.

## Walking and cruising

Boost is on from the start, and X turns it off for those who want to walk. The mech is pushed toward the speed that the stick asks for:

- Top speed is **78 m/s** (`boost_speed`), or **22 m/s** (`walk_speed`) without boost.
- On the ground it gains up to **185 m/s²** (`boost_accel`), in the air **150 m/s²** (`air_accel`).
- The engines have to spool up. They begin with **35 %** of their thrust (`boost_kick`) and take **0.5 s** (`boost_spool`) to give all of it. Let go, and it is gone in a quarter of a second. This is most of what makes the start feel heavy.
- With the stick let go it slows by **125 m/s²** (`ground_brake`) on the ground and **45 m/s²** (`air_brake`) in the air.
- Speed above the cruise, left over from something faster, bleeds off at **520 m/s²** (`quick_brake`) after a tap of the dash, and at **150 m/s²** (`burn_coast_brake`) after a held dash or a launch. That second case is called **coasting**. Above 150 m/s a mech that isn't coasting brakes harder the faster it is, at five times what it has over that.

## The dash

A dash is a tap or a hold of one button.

**The burst.** **0.05 s** (`quick_windup`) after the press the mech is thrown to **210 m/s** (`quick_speed`) in the direction that was chosen at the press, and held at it for **0.2 s** (`quick_time`). The next can begin **0.5 s** (`quick_cooldown`) after the last was pressed. Held down, a press that comes too early waits for its turn. A burst stops a fall, breaks off a charge or a launch, and cuts short the recovery from a hard landing.

**Holding it.** As long as the button stays down and there is energy, the mech goes on at **165 m/s** (`dash_speed`), and **55 energy** (`dash_drain`) go every second. It curves toward the stick at **150 degrees** a second (`dash_turn`) without losing speed. Pushed more than about 107 degrees away from where it goes, it doesn't curve: it brakes and is off the other way, at **900 m/s²** (`dash_reverse`). That is a **reversal**, and it throws the aim off the most.

**Where it goes.** It goes where the pilot looks, up and down included:

- Forward is along the view, back is straight away from it, and to the side is always level.
- A view within **12 degrees** (`dash_level`) of level counts as level, because whoever fights nearly always looks a little up or down. Beyond that the tilt catches up with the view at twice the angle, so that at 24 degrees it goes exactly where one looks.
- On the ground a dash never points down, and back is along the ground. Only forward leaves it.
- With the stick let go it goes forward.
- Going straight up costs **60 %** more energy (`dash_lift`), and less than straight up costs that share of it.

**What it costs: the aim.** Each mech has a **sway** from 0 to 1. Every change of velocity in a dash or a burst up adds its size divided by **260 m/s** (`dash_upset`), so a burst from a standstill adds about 0.8. While a dash is held it doesn't settle below **60 %** (`dash_sway`). Otherwise it goes from 1 to 0 in **0.9 s** (`dash_settle`). Shots go up to **7 degrees** (`dash_spread`) times the sway off their line, in a direction that changes every 9 ticks, so a beam is dragged about and doesn't just tremble. While the sway is over a half, the lock slips. So the rhythm of a good pilot is: dash out of the way, settle, shoot.

## Up and down

Gravity is **62 m/s²** (`gravity`), over six times that on Earth, because a building that falls and jumps at true speed looks like it is under water at this scale. Nothing falls faster than **95 m/s** (`fall_speed`).

**A tap on jump** is a burst straight up. On the ground the legs give **38 m/s** (`jump_speed`), and the burst makes that **330 %** (`vault_speed`), for **0.1167 s** (`vault_time`) without gravity. That is about 35 m, twice the height of the mech. It costs **17 energy** (`vault_cost`) and can be done again after **0.5 s** (`vault_rest`), in the air too. It dodges as well as a dash, and throws the aim off like one.

**Held on**, the thrusters take over and the mech climbs at **46 m/s** (`climb_speed`) times **220 %** (`rise_speed`). That takes **19 energy** a second (`climb_drain`) times **250 %** (`rise_drain`), which empties a tank in about four seconds. What is left of the rise goes soon after the button is let go, down to half the speed of a jump. So a tap always has the same height.

**Hover** holds the height for **7 energy** a second (`hover_drain`).

**Landing** faster than **50 m/s** (`heavy_landing`) times **140 %** (`vault_lands`) makes the mech recover for **0.3 s** (`landing_time`), with **30 %** of its grip (`landing_grip`). It is long enough to feel and short enough not to annoy. A dash cuts it short.

A jump up to 7 ticks after walking off a ledge still counts as one from the ground.

## The afterburner

Hold the button to charge, and let go to launch. It is the boldest thing a mech can do and should look and sound like it.

**Charging** takes **0.9 s** (`burn_charge_time`) and braces the mech: it slows to **14 m/s** (`burn_brace_speed`) and hangs in the air where it is. There are two ways round the bracing. In the middle of a held dash the charge winds up in **0.55 s** (`chain_time`) without slowing anything, and the dash flows into the launch. In a glide it winds up without slowing either. A charge that is let go with less than **35 %** (`burn_least_charge`) in it waits for that much and then launches, so a tap is a small launch.

**How fast it is** grows with the charge, and the last part of the charge is worth the most:

```text
share  = (charge - 0.35) / 0.65                       # 0 for a tap, 1 for a full charge
wind   = share * (0.5 + 0.5 * share)                  # burn_even = 50 %
steady = burn_speed * (0.73 + 0.27 * wind)            # burn_tap = 73 %
surge  = wind * min(1, (time left / whole burn) / 0.6)
speed  = steady * (1 + 0.6 * surge)                   # burn_surge = 60 %
```

With **400 m/s** (`burn_speed`) this gives about 290 m/s for a tap and 640 m/s for the first moments of a full one. The surge settles as it burns. A full launch covers nearly 1,200 m and a tap about 500 m.

**The burn** lasts **1.3 s** (`burn_time`) for a full charge, and no less than **55 %** of that (`burn_weakest`). It accelerates at **2400 m/s²** (`burn_accel`), flies where it was aimed, up and down included, and steers toward the view at **70 degrees** a second (`burn_turn`). Pulling the stick back cuts it and brakes hard. A dash breaks out of it. A dash held during it slides the mech to the side. Flying squarely into something that takes away more than half of the speed ends it with a stumble, and a glancing hit slides along.

**A well-timed launch** is a small reward for rhythm. Let go within **0.13 s** (`burst_window`) after the charge is full, or within half of that before, and the launch is a **burst**: **118 %** as fast (`burst_speed`) for **0.7 s** (`burst_time`), at **50 %** of the cost (`burst_cost`). The launch costs **40 energy** (`burn_cost`) otherwise.

## Gliding

A tap on the afterburner's button in the middle of a launch, at **110 m/s** (`glide_from`) or more, **cuts the engines**. The mech keeps its speed and way, which bleed off at only **35 m/s²** (`glide_brake`). It falls with **35 %** of gravity (`glide_fall`), bends its way by **20 degrees** a second (`glide_steer`) at most, turns its body twice as fast and settles its aim twice as fast. The tank refills and the engines cool.

It is for flying past somebody and shooting behind you. It is also easy to lead a shot on, so it isn't free. It ends when the speed is down to nearly a cruise, or with a jump. A dash out of it takes over all of the speed and swings it round to the new way. If the button that cut the engines stays down for more than 9 ticks, the next launch begins to wind up.

## Energy

- Every cost is taken at once or by the tick. The last of the tank always buys something. Then the mech is **burnt out**: nothing that costs energy works until the tank is **45 %** full again (`burnout_until`).
- The tank refills **0.4 s** (`regen_delay`) after the last time that energy was spent, wherever the mech is: **124 a second** (`regen_ground`) standing or walking, **68 a second** (`regen_boost`) cruising along the ground, and **60 a second** (`regen_air`) in the air, less **5** (`air_boost_drain`) while it boosts there. A glide gives at least as much as flying.

The idea behind these is that one can stay in the air for good on taps of the jump, but whoever comes down has more dashes.

## Heat

The engines have a heat from 0 to 100 %. A dash adds **10 %** (`heat_quick`) and then **20 %** (`heat_dash`) for every second that it is held. A launch adds **34 %** (`heat_burn`) for every second of it. They lose **18 %** (`heat_cool`) a second otherwise and **35 %** (`heat_glide`) in a glide.

From **60 %** on (`heat_hot`) they **run hot**: dashes and launches are **15 %** stronger (`heat_push`), and the flame turns pale. Heat never does any harm. An early version shut overheated engines down, and was no fun at all.

## Exhaust

What comes out of the engines is dangerous to the other side. It is a cone behind the mech, 4 m wide at the engine and 35 cm wider with every meter. It is strongest at the nozzle and a third as strong at its end, **55 m** behind (`blast_reach`), or half of that behind a dash.

- **A launch** kicks once: up to **260 damage** (`blast_damage`), **55** toward a stagger (`blast_impact`) and a shove of **130 m/s** (`blast_push`), times the charge.
- **The start of a dash** shoves as hard, at the strength of a dash's flame, and does a quarter of the damage.
- **The flame** burns whoever is in it, ten times a second, for **360 damage** a second (`blast_burn`) all in all, and pushes them. That of a dash is **45 %** as strong (`blast_dash`), and hot engines make all of it **40 %** stronger (`blast_hot`).

So a launch away from somebody who has come too close is an attack, and chasing right behind one is a mistake.

## Without gravity

Some places have no ground. Everybody floats there, and up on the screen is always the same way, so nobody gets lost.

- The stick pushes along the view, up and down included. Flying is free.
- A mech changes its speed by **125 m/s²** (`space_accel`), and with the stick let go it slows by only **26 m/s²** (`space_brake`). So it drifts on. Weight counts **1.6 times** as much there (`space_weight`).
- Jump is the same burst and the same climb, and costs the same. Nothing pulls back down afterwards. Hover sinks gently, for nothing.
- Dashes go along the view in all directions, and never cost more for going up.
- The tank refills at **84 a second** (`space_regen`) in flight. A glide loses speed a third as fast.
- On a deck that lies level one stands and walks as anywhere.
- Toward the edge of the place a mech that goes on outward is slowed more and more, down to nothing at the edge itself, and is pushed back in. There is no wall to run into.

## Under water

An arena can be under water. Then a mech's own numbers are multiplied as it moves, before anything else is worked out, so that every rule above stays as it is:

| | Percent of normal |
| --- | --- |
| Walking | **72** (`water_walk`) |
| Cruising and flying | **65** (`water_boost`) |
| How hard the engines push and turn it | **62** (`water_push`) |
| Speed of the burst at the start of a dash | **94** (`water_burst`) |
| How hard that burst is stopped | **210** (`water_stops`) |
| Time until the next burst | **70** (`water_rest`) |
| What bursts cost | **80** (`water_costs`) |
| Speed of a held dash | **74** (`water_dash`) |
| Speed of the afterburner | **78** (`water_burn`) |
| Gravity | **24** (`water_weight`) |
| Greatest speed of a fall | **28** (`water_sinks`) |
| Climbing | **66** (`water_rise`) |
| What climbing and hovering cost | **30** (`water_floats`) |
| Heat made, and cooling | **45** (`water_heat`), **300** (`water_cools`) |
| How fast energy comes back | **135** (`water_fills`) |
| How far a blast reaches | **160** (`water_blast`) |

The idea: slow where you let yourself drift, quick where you swim. Cruising for three seconds takes you 135 m instead of 208 m, but short dashes one after another take you as far as on land, because the water stops each of them and the next comes sooner. So whoever moves in strokes is as fast as ever, and it feels different in the hands. Falling is so slow that height is a place to be and not a moment.

## Lanes

Some decks have strips that carry whatever is on them, or up to 30 m over them, like a moving walkway. Before a mech on a lane moves, the lane's speed is taken off its velocity, and afterwards it is put back. So all of its own moves work on a lane as they do beside it, and the speeds add up. Whoever leaves a lane keeps its speed and coasts.

## Two mechs in one place

Two full mechs that overlap are pushed apart, the lighter one more, and share the speed with which they met. What a hard meeting does, a ram or a grab, is in chapter 7.
