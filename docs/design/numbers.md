# Every number

This list is written by `python3 scripts/design_numbers.py` from the table in the code. Don't edit it by hand. It has each number
that shapes play, with its default and how far it may go. Parts of a mech change some of them, as [the list of parts](parts.md) says.
A switch is a number too: 1 is on and 0 is off.

There are 1085 of them. The groups are those of the code:

[dash](#dash), [water](#water), [movement](#movement), [aim](#aim), [weapons](#weapons), [beam](#beam), [coil](#coil), [hammer](#hammer), [flares](#flares), [scatter](#scatter), [bolts](#bolts), [volley](#volley), [salvo](#salvo), [mortar](#mortar), [cluster](#cluster), [drone](#drone), [ward](#ward), [guard](#guard), [rifle](#rifle), [swell](#swell), [brace](#brace), [cores](#cores), [rail](#rail), [arc](#arc), [sting](#sting), [crescent](#crescent), [harpoon](#harpoon), [lure](#lure), [quill](#quill), [sword](#sword), [twin](#twin), [fan](#fan), [gates](#gates), [moving](#moving), [blade](#blade), [cut](#cut), [parry](#parry), [props](#props), [walls](#walls), [topple](#topple), [acts](#acts), [ice](#ice), [space](#space), [nerve](#nerve), [commit](#commit), [grab](#grab), [joust](#joust), [limb](#limb), [practice](#practice), [bot](#bot), [levels](#levels), [battle](#battle), [kinds](#kinds), [cover](#cover), [mission](#mission), [keep](#keep), [blaze](#blaze), [gale](#gale), [launch](#launch), [stand](#stand), [white](#white), [deep](#deep), [rend](#rend), [gnomon](#gnomon), [giant](#giant), [drop](#drop), [survival](#survival), [plunge](#plunge), [goals](#goals).

## dash

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `dash_speed` | 165 m/s | 10 to 400 | Speed of a held dash, once its first burst is over |
| `dash_turn` | 150 deg/s | 0 to 720 | How fast a held dash curves to where you push |
| `dash_reverse` | 900 m/s2 | 50 to 5000 | WEIGHT: how hard it throws itself round when you push the other way |
| `dash_drain` | 55 energy/s | 0 to 300 | Cost of holding it, after what its first burst costs |
| `dash_level` | 12 deg | 0 to 90 | VIEW: a dash goes where you look, but up to this far up or down it stays level. 90 is always level |
| `dash_lift` | 60 % | 0 to 500 | VIEW: how much more energy a dash costs that goes straight up |
| `vault_speed` | 330 % of a jump | 100 to 800 | UP: speed of the burst that a climb begins with, which is all there is of a tap |
| `vault_time` | 0.1167 s | 0.02 to 1 | UP: how long that burst holds its speed |
| `vault_cost` | 17 energy | 0 to 100 | UP: what that burst costs |
| `vault_rest` | 0.5 s | 0 to 3 | UP: from one burst to the next |
| `vault_lands` | 140 % of heavy_landing | 50 to 500 | UP: how hard it has to land to have to recover, so that a tap doesn't end in that |
| `vault_bot` | 20 % | 0 to 100 | UP: how often the bot dodges with one instead of a dash |
| `rise_speed` | 220 % of climb_speed | 50 to 600 | UP: how fast it climbs with the button held |
| `rise_accel` | 250 % of climb_accel | 50 to 1000 | UP: how hard the thrusters lift it then |
| `rise_drain` | 250 % of climb_drain | 0 to 1000 | UP: what that costs |
| `dash_upset` | 260 m/s | 50 to 5000 | AIM: a change of speed this big throws the aim off all the way. Higher is steadier |
| `dash_sway` | 60 % of all the way | 0 to 100 | AIM: how far off it stays while a dash is held. Over 50 the lock slips |
| `dash_spread` | 7 deg | 0 to 30 | AIM: how far shots stray when it is off all the way |
| `dash_settle` | 0.9 s | 0.05 to 5 | AIM: from off all the way to steady again |
| `chain_time` | 0.55 s | 0.05 to 5 | CHAIN: a full charge of the afterburner, wound up in a held dash |
| `burn_tap` | 73 % of full | 10 to 100 | AFTERBURNER: speed of a tap. From there it grows with the charge, the more the longer it is held |
| `burn_even` | 50 % | 0 to 100 | AFTERBURNER: how evenly a longer hold pays. At 100 each moment adds as much as the last, at 0 the end adds the most |
| `burn_surge` | 60 % faster | 0 to 100 | SURGE: how much faster a full charge kicks off. It settles to burn_speed as it burns, and a tap has none of it |
| `burst_window` | 0.13 s | 0 to 1 | BURST: let go of a charge this soon after it is full, or half of that before, and the launch is a burst. 0 is never |
| `burst_speed` | 118 % of the usual | 100 to 200 | BURST: how fast it launches |
| `burst_time` | 0.7 s | 0 to 5 | BURST: how long it is that fast |
| `burst_cost` | 50 % of the usual | 0 to 100 | BURST: what the launch costs |
| `burst_bot` | 50 % | 0 to 100 | BURST: how often the bot gets it right |
| `glide_from` | 110 m/s | 80 to 400 | GLIDE: pressing the afterburner's button again at this speed or faster cuts the engines and keeps the speed |
| `glide_brake` | 35 m/s2 | 0 to 500 | GLIDE: how fast the speed bleeds off. A third of that in space |
| `glide_steer` | 20 deg/s | 0 to 360 | GLIDE: how far the stick can still bend its way |
| `glide_fall` | 35 % of gravity | 0 to 100 | GLIDE: how hard it falls |
| `glide_turn` | 200 % of the usual | 100 to 500 | GLIDE: how fast it turns to face where you look, and how fast its aim settles |
| `glide_regen` | 60 energy/s | 0 to 500 | GLIDE: refill while the engines rest |
| `glide_bot` | 40 % | 0 to 100 | GLIDE: how often the bot ends a launch with one |
| `heat_dash` | 20 % per s | 0 to 100 | HEAT: what a held dash adds |
| `heat_quick` | 10 % | 0 to 50 | HEAT: what the burst that a dash begins with adds |
| `heat_burn` | 34 % per s | 0 to 100 | HEAT: what the afterburner adds |
| `heat_cool` | 18 % per s | 0 to 100 | HEAT: what goes while the engines aren't burning |
| `heat_glide` | 35 % per s | 0 to 200 | HEAT: what goes with the engines cut, and no launch being wound up |
| `heat_hot` | 60 % | 10 to 100 | HEAT: from here on the engines run hot and push harder |
| `heat_push` | 15 % | 0 to 100 | HEAT: how much harder that is, for dashes and the afterburner |
| `blast_damage` | 260 armor | 0 to 2000 | EXHAUST: what a full launch does to whoever is right behind it |
| `blast_impact` | 55 impact | 0 to 500 | EXHAUST: how far that goes toward a stagger |
| `blast_push` | 130 m/s | 0 to 400 | EXHAUST: how hard that throws them back |
| `blast_reach` | 55 m | 0 to 200 | EXHAUST: how far behind it is felt. Half of that behind a dash |
| `blast_burn` | 360 armor/s | 0 to 2000 | EXHAUST: what the afterburner's flame does to whoever is in it |
| `blast_shove` | 80 m/s2 | 0 to 400 | EXHAUST: how hard the flame pushes them |
| `blast_dash` | 45 % of that | 0 to 200 | EXHAUST: how strong the flame of a dash is |
| `blast_hot` | 40 % | 0 to 200 | EXHAUST: how much stronger all of it is from hot engines |
| `dash_bot` | 45 % | 0 to 100 | How often a dash of the bot's is a held one, and not a tap |

## water

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `water_walk` | 72 % of normal | 10 to 200 | UNDER WATER: how fast it walks |
| `water_boost` | 65 % of normal | 10 to 200 | UNDER WATER: how fast it skates and flies |
| `water_push` | 62 % of normal | 10 to 200 | UNDER WATER: how hard its engines get it going, and how fast they turn it |
| `water_burst` | 94 % of normal | 10 to 200 | UNDER WATER: speed of the burst that a dash begins with. It pushes off from the water itself |
| `water_stops` | 210 % of normal | 10 to 500 | UNDER WATER: how hard the water stops that burst, and what is left of a launch |
| `water_rest` | 70 % of normal | 10 to 200 | UNDER WATER: how long until the next burst |
| `water_costs` | 80 % of normal | 0 to 200 | UNDER WATER: what bursts cost |
| `water_dash` | 74 % of normal | 10 to 200 | UNDER WATER: speed of a held dash |
| `water_burn` | 78 % of normal | 10 to 200 | UNDER WATER: speed of the afterburner, which tears a hole in the water and flies in that |
| `water_weight` | 24 % of normal | 0 to 200 | UNDER WATER: how hard it is pulled down |
| `water_sinks` | 28 % of normal | 1 to 200 | UNDER WATER: how fast it sinks at most |
| `water_rise` | 66 % of normal | 10 to 200 | UNDER WATER: how fast it climbs |
| `water_floats` | 30 % of normal | 0 to 200 | UNDER WATER: what climbing and hovering cost |
| `water_cools` | 300 % of normal | 0 to 1000 | UNDER WATER: how fast the engines cool |
| `water_heat` | 45 % of normal | 0 to 200 | UNDER WATER: how much heat they make |
| `water_fills` | 135 % of normal | 10 to 500 | UNDER WATER: how fast the energy comes back, since the engines never run hot |
| `water_blast` | 160 % of normal | 10 to 500 | UNDER WATER: how far a blast reaches |

## movement

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `walk_speed` | 22 m/s | 0 to 150 | Top speed with boost off |
| `walk_accel` | 140 m/s2 | 10 to 2000 | How fast walking reaches top speed |
| `boost_speed` | 78 m/s | 10 to 250 | Top speed with boost on |
| `boost_accel` | 185 m/s2 | 10 to 2000 | Boost pickup on the ground, and how hard it turns |
| `boost_spool` | 0.5 s | 0 to 2 | WEIGHT: how long boost takes to build to full thrust |
| `boost_kick` | 35 % of thrust | 5 to 100 | WEIGHT: how much thrust boost starts with |
| `air_accel` | 150 m/s2 | 10 to 2000 | The same in the air |
| `ground_brake` | 125 m/s2 | 10 to 2000 | Slowing on the ground with the stick let go |
| `air_brake` | 45 m/s2 | 0 to 2000 | Slowing in the air with the stick let go |
| `quick_speed` | 210 m/s | 10 to 400 | DASH: speed of the burst it begins with, which is all there is of a tap |
| `quick_windup` | 0.05 s | 0 to 0.5 | WEIGHT: from the press of a dash to its burst |
| `quick_time` | 0.2 s | 0.02 to 1 | DASH: how long that burst holds its speed |
| `quick_accel` | 4000 m/s2 | 100 to 20000 | DASH: how fast the burst gets to speed |
| `quick_brake` | 520 m/s2 | 10 to 5000 | How fast its extra speed bleeds off after |
| `quick_cooldown` | 0.5 s | 0 to 3 | DASH: from one to the next |
| `quick_cost` | 17 energy | 0 to 100 | DASH: what the burst costs |
| `burn_charge_time` | 0.9 s | 0.05 to 5 | AFTERBURNER: holding it this long is a full charge |
| `burn_least_charge` | 35 % of full | 0 to 100 | AFTERBURNER: let go sooner and it waits for this much |
| `burn_brace_speed` | 14 m/s | 0 to 100 | AFTERBURNER: top speed while charging |
| `burn_brace_brake` | 130 m/s2 | 10 to 2000 | AFTERBURNER: how hard charging digs in |
| `burn_speed` | 400 m/s | 50 to 900 | AFTERBURNER: speed on a full charge |
| `burn_accel` | 2400 m/s2 | 50 to 10000 | AFTERBURNER: how hard the launch kicks |
| `burn_time` | 1.3 s | 0.1 to 6 | AFTERBURNER: how long a full charge burns |
| `burn_weakest` | 55 % of full | 10 to 100 | AFTERBURNER: how long an empty charge burns |
| `burn_turn` | 70 deg/s | 0 to 720 | AFTERBURNER: how fast it steers to the aim |
| `burn_coast_brake` | 150 m/s2 | 10 to 2000 | AFTERBURNER: how fast the speed bleeds off after, and after a held dash |
| `burn_cost` | 40 energy | 0 to 100 | AFTERBURNER: what a launch costs |
| `jump_speed` | 38 m/s | 0 to 150 | Upward speed of a jump |
| `climb_delay` | 0.18 s | 0 to 1 | From a jump to the thrusters lifting, with jump held |
| `climb_speed` | 46 m/s | 0 to 150 | Top speed going up on thrusters |
| `climb_accel` | 130 m/s2 | 10 to 1000 | How hard the thrusters lift |
| `climb_drain` | 19 energy/s | 0 to 200 | Cost of going up |
| `hover_accel` | 190 m/s2 | 10 to 1000 | How fast a hover stops a fall |
| `hover_drain` | 7 energy/s | 0 to 200 | Cost of hovering |
| `air_boost_drain` | 5 energy/s | 0 to 200 | What boosting in the air takes off the refill there |
| `gravity` | 62 m/s2 | 0 to 300 | Pull downward |
| `fall_speed` | 95 m/s | 5 to 250 | Fastest fall |
| `heavy_landing` | 50 m/s | 0 to 250 | WEIGHT: landing faster than this makes the mech recover |
| `landing_time` | 0.3 s | 0 to 2 | WEIGHT: how long that recovery takes (a dash cuts it short) |
| `landing_grip` | 30 % of normal | 0 to 100 | WEIGHT: how well it moves off while recovering |
| `energy_max` | 200 energy | 10 to 1000 | A full tank |
| `regen_delay` | 0.4 s | 0 to 3 | From the last spend to refilling |
| `regen_ground` | 124 energy/s | 0 to 500 | Refill standing or walking |
| `regen_boost` | 68 energy/s | 0 to 500 | Refill boosting along the ground |
| `regen_air` | 60 energy/s | 0 to 500 | Refill in the air, unless it climbs or hovers |
| `burnout_until` | 45 % of tank | 0 to 100 | An emptied tank locks the thrusters until this full |
| `turn_speed` | 420 deg/s | 30 to 3000 | How fast the body turns to the aim |
| `step_height` | 2.5 m | 0 to 8 | Ledges this low are walked straight over |

## aim

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `aim_up` | 55 deg | 10 to 90 | How steeply up it can point its guns |
| `aim_down` | 80 deg | 10 to 90 | How steeply down in the air, and any way in open space |
| `aim_down_ground` | 45 deg | 10 to 90 | How steeply down on its feet |

## weapons

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `lock_range` | 900 m | 50 to 2000 | How far off a target can be locked |
| `lock_cone` | 16 deg | 2 to 60 | How far from the middle of the view it can be |
| `lock_time` | 0.5 s | 0 to 5 | How long a lock takes |
| `cannon_damage` | 270 armor | 0 to 2000 | LASER CANNON: damage |
| `cannon_speed` | 1400 m/s | 50 to 3000 | LASER CANNON: speed of the bolt |
| `cannon_reload` | 1.5 s | 0.05 to 10 | LASER CANNON: from one shot to the next |
| `cannon_windup` | 0.4 s | 0 to 3 | LASER CANNON: it glows this long before it fires, which is the warning |
| `cannon_flash` | 0.15 s | 0 to 2 | LASER CANNON: how long before that it flashes and holds its aim. This is the time to dodge |
| `cannon_impact` | 40 impact | 0 to 500 | LASER CANNON: how far one hit goes toward a stagger |
| `cannon_push` | 34 m/s | 0 to 200 | LASER CANNON: how hard a hit shoves the target |
| `cannon_recoil` | 16 m/s | 0 to 200 | LASER CANNON: how hard a shot shoves the shooter |
| `missile_count` | 16 | 1 to 64 | MISSILES: how many in a barrage |
| `missile_gap` | 0.0334 s | 0 to 0.5 | MISSILES: from one to the next in a barrage |
| `missile_reload` | 4.5 s | 0.1 to 30 | MISSILES: from one barrage to the next |
| `missile_damage` | 34 armor | 0 to 1000 | MISSILES: damage of each |
| `missile_impact` | 9 impact | 0 to 500 | MISSILES: how far each goes toward a stagger |
| `missile_push` | 5 m/s | 0 to 200 | MISSILES: how hard each shoves the target |
| `missile_speed` | 250 m/s | 20 to 1000 | MISSILES: top speed |
| `missile_accel` | 420 m/s2 | 10 to 5000 | MISSILES: how fast they get there |
| `missile_fan` | 0.3 s | 0 to 3 | MISSILES: how long they fan out before they home |
| `missile_turn` | 190 deg/s | 0 to 720 | MISSILES: how fast they turn on the way in |
| `missile_last` | 150 m | 0 to 1000 | MISSILES: this near they commit, and turn no faster than below |
| `missile_last_turn` | 50 deg/s | 0 to 720 | MISSILES: how fast they turn at the end. Lower is easier to dodge |
| `missile_life` | 6 s | 0.5 to 20 | MISSILES: how long they fly |
| `missile_blast` | 10 m | 0 to 60 | MISSILES: reach of a blast on a wall or the ground |
| `plasma_windup` | 0.6 s | 0 to 3 | PLASMA: it gathers this long before it leaves, which is the warning |
| `plasma_flash` | 0.1 s | 0 to 2 | PLASMA: how long before that it flashes and holds its aim. This is the time to dodge |
| `plasma_reload` | 2.8 s | 0.1 to 30 | PLASMA: from one shot to the next |
| `plasma_speed` | 700 m/s | 10 to 3000 | PLASMA: how fast it leaves. Lower is easier to dodge |
| `plasma_size` | 3 m | 0.5 to 12 | PLASMA: half its width |
| `plasma_damage` | 360 armor | 0 to 2000 | PLASMA: damage |
| `plasma_melts` | 290 % of that | 100 to 600 | PLASMA: damage to guns, generators and whatever else is built into a place |
| `plasma_impact` | 50 impact | 0 to 500 | PLASMA: how far it goes toward a stagger |
| `plasma_push` | 40 m/s | 0 to 200 | PLASMA: how hard it shoves the target |
| `plasma_recoil` | 8 m/s | 0 to 200 | PLASMA: how hard a shot shoves the shooter |
| `plasma_blast` | 16 m | 0 to 80 | PLASMA: how far it reaches where it bursts |
| `rotary_rounds` | 26 | 1 to 200 | ROTARY CANNON: rounds in a drum |
| `rotary_gap` | 0.0834 s | 0.0167 to 1 | ROTARY CANNON: from one round to the next |
| `rotary_windup` | 0.6 s | 0 to 3 | ROTARY CANNON: how long it spins up before the first round |
| `rotary_reload` | 4 s | 0.1 to 30 | ROTARY CANNON: from starting on one drum to the next one being in |
| `rotary_speed` | 950 m/s | 50 to 3000 | ROTARY CANNON: speed of a round |
| `rotary_turn` | 22 deg/s | 0 to 720 | ROTARY CANNON: how fast the stream follows the aim. Lower is easier to outrun |
| `rotary_spread` | 0.7 deg | 0 to 15 | ROTARY CANNON: how far off its line a round can go |
| `rotary_damage` | 84 armor | 0 to 1000 | ROTARY CANNON: damage of each round |
| `rotary_impact` | 6 impact | 0 to 500 | ROTARY CANNON: how far each goes toward a stagger |
| `rotary_push` | 4 m/s | 0 to 200 | ROTARY CANNON: how hard each shoves the target |
| `rotary_recoil` | 1.5 m/s | 0 to 200 | ROTARY CANNON: how hard each shoves the shooter |
| `shell_reload` | 2.4 s | 0.05 to 30 | SHELL CANNON: from one shell to the next |
| `shell_windup` | 0.5 s | 0 to 3 | SHELL CANNON: its barrel glows this long before it fires, which is the warning |
| `shell_flash` | 0.15 s | 0 to 2 | SHELL CANNON: how long before that it flashes and holds its aim. This is the time to dodge |
| `shell_speed` | 640 m/s | 50 to 3000 | SHELL CANNON: speed of the shell |
| `shell_damage` | 520 armor | 0 to 2000 | SHELL CANNON: damage |
| `shell_impact` | 62 impact | 0 to 500 | SHELL CANNON: how far one hit goes toward a stagger |
| `shell_push` | 60 m/s | 0 to 200 | SHELL CANNON: how hard a hit shoves the target |
| `shell_recoil` | 38 m/s | 0 to 200 | SHELL CANNON: how hard a shot shoves the shooter |
| `shell_blast` | 18 m | 0 to 60 | SHELL CANNON: reach of a blast on a wall or the ground |
| `armor_max` | 2400 armor | 50 to 20000 | What a mech takes before it is destroyed |
| `stagger_limit` | 100 impact | 10 to 2000 | Impact that staggers a mech |
| `stagger_fade` | 24 impact/s | 0 to 500 | How fast impact wears off |
| `stagger_time` | 1.1 s | 0 to 5 | How long a stagger lasts. A dash still works |
| `respawn_time` | 3.5 s | 0.5 to 30 | From being destroyed to starting again |

## beam

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `beam_charge` | 1.1 s | 0 to 5 | BEAM CANNON: held this long, it fires. This is the warning |
| `beam_burn` | 2 s | 0.1 to 10 | BEAM CANNON: how long it burns if it is held |
| `beam_vent` | 6 s | 0.1 to 30 | BEAM CANNON: how long it cools after a whole burn, and less after a shorter one |
| `beam_damage` | 40 armor | 0 to 1000 | BEAM CANNON: damage, 12 times a second |
| `beam_impact` | 7 impact | 0 to 500 | BEAM CANNON: how far each of those goes toward a stagger |
| `beam_push` | 3 m/s | 0 to 200 | BEAM CANNON: how hard each of those shoves the target |
| `beam_turn` | 16 deg/s | 0 to 720 | BEAM CANNON: how fast it swings to the aim. Lower is easier to dodge |
| `beam_size` | 3 m | 0.5 to 20 | BEAM CANNON: half as wide as it is. Over 4 it breaks all that it reaches to each side, too |
| `beam_reach` | 1400 m | 50 to 2000 | BEAM CANNON: how far it reaches |
| `beam_brace` | 55 % of normal | 5 to 100 | BEAM CANNON: how fast the shooter still moves |
| `beam_recoil` | 50 m/s2 | 0 to 500 | BEAM CANNON: how hard it pushes the shooter back |

## coil

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `coil_wind` | 3 s | 0.2 to 15 | COIL: held this long, all of it is wound. It waits like that |
| `coil_fuse` | 0.3 s | 0 to 3 | COIL: from letting go to the beam. This is the warning |
| `coil_burn` | 2.6 s | 0.1 to 10 | COIL: how long the beam burns if all of it was wound |
| `coil_vent` | 5 s | 0.1 to 30 | COIL: how long it cools after that, and less if less was wound |
| `coil_damage` | 56 armor | 0 to 1000 | COIL: damage, 12 times a second |
| `coil_impact` | 9 impact | 0 to 500 | COIL: how far each of those goes toward a stagger |
| `coil_push` | 5 m/s | 0 to 200 | COIL: how hard each of those shoves the target |
| `coil_turn` | 16 deg/s | 0 to 720 | COIL: how fast the beam swings to the aim. Lower is easier to dodge |
| `coil_reach` | 1800 m | 50 to 2000 | COIL: how far it reaches |
| `coil_brace` | 70 % of normal | 5 to 100 | COIL: how fast the shooter still moves |
| `coil_recoil` | 80 m/s2 | 0 to 500 | COIL: how hard it pushes the shooter back |

## hammer

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `hammer_draw` | 0.8 s | 0.1 to 5 | HAMMERS: held this long, the springs are drawn all the way. They wait like that |
| `hammer_leap` | 0.42 s | 0.05 to 3 | HAMMERS: how long the leap lasts if nobody is in the way |
| `hammer_speed` | 290 m/s | 20 to 800 | HAMMERS: how fast it leaps with the springs drawn all the way |
| `hammer_turn` | 110 deg/s | 0 to 720 | HAMMERS: how fast the leap bends after its target. Lower is easier to dodge |
| `hammer_seeks` | 170 m | 10 to 600 | HAMMERS: a locked target this near is leapt at |
| `hammer_reach` | 42 m | 5 to 300 | HAMMERS: how far in front of them the air bursts |
| `hammer_arc` | 95 deg | 10 to 360 | HAMMERS: how wide it bursts |
| `hammer_damage` | 560 armor | 0 to 3000 | HAMMERS: damage of both, close by |
| `hammer_impact` | 85 impact | 0 to 500 | HAMMERS: how far that goes toward a stagger |
| `hammer_push` | 110 m/s | 0 to 400 | HAMMERS: how hard it throws its target |
| `hammer_reload` | 1.7 s | 0.1 to 30 | HAMMERS: from one strike until they can be drawn again |

## flares

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `flare_count` | 12 | 2 to 60 | FLARES: how many in a salvo |
| `flare_gap` | 0.07 s | 0 to 1 | FLARES: from one pair to the next |
| `flare_reload` | 14 s | 1 to 60 | FLARES: from one salvo to the next |
| `flare_speed` | 230 m/s | 10 to 600 | FLARES: how fast they leave the back |
| `flare_burn` | 3.2 s | 0.5 to 15 | FLARES: how long each burns |
| `flare_fools` | 65 % of missiles | 0 to 100 | FLARES: how many missiles go after them. The rest must be dodged |

## scatter

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `scatter_slugs` | 14 | 1 to 40 | SCATTER CANNON: slugs in one shot |
| `scatter_spread` | 6 deg | 0 to 30 | SCATTER CANNON: how far off its line a slug can go |
| `scatter_reload` | 2.4 s | 0.1 to 30 | SCATTER CANNON: from one shot to the next |
| `scatter_windup` | 0.4 s | 0 to 3 | SCATTER CANNON: its shutters open and it glows this long before it fires, which is the warning |
| `scatter_flash` | 0.2 s | 0 to 2 | SCATTER CANNON: how long before that it flashes and holds its aim. This is the time to dodge |
| `scatter_speed` | 800 m/s | 50 to 3000 | SCATTER CANNON: speed of the slugs |
| `scatter_damage` | 80 armor | 0 to 1000 | SCATTER CANNON: damage of each slug |
| `scatter_impact` | 8 impact | 0 to 500 | SCATTER CANNON: how far each goes toward a stagger |
| `scatter_push` | 7 m/s | 0 to 200 | SCATTER CANNON: how hard each shoves the target |
| `scatter_recoil` | 44 m/s | 0 to 200 | SCATTER CANNON: how hard a shot shoves the shooter |

## bolts

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `scatter_light` | 0 | 0 to 1 | SCATTER CANNON: 1 makes its slugs bolts of light |

## volley

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `volley_count` | 40 | 2 to 100 | ROCKETS: how many in all |
| `volley_gap` | 0.0167 s | 0.0167 to 1 | ROCKETS: from one to the next |
| `volley_reload` | 8 s | 0.5 to 30 | ROCKETS: from one volley to the next |
| `volley_windup` | 0.5 s | 0 to 3 | ROCKETS: the tubes glow this long before the first volley, which is the warning |
| `volley_flash` | 0.25 s | 0 to 2 | ROCKETS: how long before each volley they flash and hold their aim. This is the time to dodge |
| `volley_rolls` | 4 | 1 to 20 | ROCKETS: how many volleys they come in |
| `volley_rest` | 0.6 s | 0 to 5 | ROCKETS: from one of those to the next |
| `volley_speed` | 600 m/s | 20 to 1500 | ROCKETS: how fast they fly |
| `volley_spread` | 2 deg | 0 to 20 | ROCKETS: how far off its line each can go |
| `volley_damage` | 60 armor | 0 to 1000 | ROCKETS: damage of each |
| `volley_impact` | 6 impact | 0 to 500 | ROCKETS: how far each goes toward a stagger |
| `volley_push` | 5 m/s | 0 to 200 | ROCKETS: how hard each shoves the target |
| `volley_blast` | 11 m | 0 to 60 | ROCKETS: reach of a blast on a wall or the ground |

## salvo

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `shell_count` | 1 | 1 to 12 | SHELL CANNON: barrels that fire one after another on one pull |
| `shell_gap` | 0.5 s | 0.0167 to 2 | SHELL CANNON: from one barrel to the next |

## mortar

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `mortar_count` | 8 | 1 to 40 | MORTARS: shells in a salvo |
| `mortar_gap` | 0.18 s | 0.0167 to 2 | MORTARS: from one to the next |
| `mortar_reload` | 9 s | 0.5 to 60 | MORTARS: from one salvo to the next |
| `mortar_fall` | 1.6 s | 0.4 to 6 | MORTARS: from a place being marked to the shell landing on it. This is the warning |
| `mortar_scatter` | 20 m | 0 to 120 | MORTARS: how far from the target a place can be |
| `mortar_ranks` | 0 m | 0 to 120 | MORTARS: how far apart two files of shells are that come down all along both sides of the way to the target. At 0 they come down round it |
| `mortar_rally` | 0 % | 0 to 200 | STANDARDS: how much sooner light mechs near them load, while they are up |
| `mortar_rally_reach` | 160 m | 0 to 600 | STANDARDS: how near is near |
| `mortar_damage` | 360 armor | 0 to 2000 | MORTARS: damage in the middle of the blast |
| `mortar_impact` | 55 impact | 0 to 500 | MORTARS: how far that goes toward a stagger |
| `mortar_push` | 60 m/s | 0 to 200 | MORTARS: how hard that shoves the target |
| `mortar_blast` | 26 m | 0 to 80 | MORTARS: reach of the blast |

## cluster

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `cluster_reload` | 3.4 s | 0.1 to 30 | CLUSTER SHELL: from one shell to the next |
| `cluster_speed` | 560 m/s | 50 to 3000 | CLUSTER SHELL: speed of the shell |
| `cluster_height` | 40 m | 5 to 200 | CLUSTER SHELL: how high over the target it opens |
| `cluster_count` | 22 | 1 to 60 | CLUSTER SHELL: bomblets in it |
| `cluster_spread` | 34 m/s | 0 to 200 | CLUSTER SHELL: how fast they fly apart |
| `cluster_damage` | 110 armor | 0 to 1000 | CLUSTER SHELL: damage of each bomblet |
| `cluster_impact` | 14 impact | 0 to 500 | CLUSTER SHELL: how far each goes toward a stagger |
| `cluster_push` | 9 m/s | 0 to 200 | CLUSTER SHELL: how hard each shoves the target |
| `cluster_blast` | 12 m | 0 to 60 | CLUSTER SHELL: reach of each blast |
| `cluster_recoil` | 26 m/s | 0 to 200 | CLUSTER SHELL: how hard a shot shoves the shooter |

## drone

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `drone_count` | 6 | 1 to 24 | DRONES: in a pack |
| `drone_reload` | 20 s | 0.5 to 120 | DRONES: from one pack to the next |
| `drone_gap` | 0.12 s | 0 to 2 | DRONES: from one leaving the rack to the next |
| `drone_life` | 12 s | 0.5 to 120 | DRONES: how long they fly |
| `drone_armor` | 80 armor | 1 to 2000 | DRONES: what one takes before it is destroyed |
| `drone_speed` | 105 m/s | 10 to 500 | DRONES: top speed. A mech that is faster gets away from them |
| `drone_thrust` | 150 m/s2 | 5 to 1000 | DRONES: how hard they turn and speed up |
| `drone_circle` | 50 m | 5 to 200 | DRONES: how far from the target they circle |
| `drone_fire` | 2.7 s | 0.5 to 20 | DRONES: from one volley of the pack to the next |
| `drone_row` | 1.1 s | 0 to 5 | DRONES: how long before that they fly into a row and light their sights. This is the warning |
| `drone_flash` | 0.3 s | 0 to 3 | DRONES: how long before that they flash and hold their aim. This is the time to dodge |
| `drone_bolt` | 600 m/s | 20 to 3000 | DRONES: speed of a shot |
| `drone_spread` | 1 deg | 0 to 20 | DRONES: how far a shot strays |
| `drone_damage` | 62 armor | 0 to 1000 | DRONES: damage of a shot |
| `drone_impact` | 8 impact | 0 to 500 | DRONES: how far that goes toward a stagger |

## ward

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `ward_time` | 3 s | 0.1 to 20 | SHIELD: the longest it stays up |
| `ward_reload` | 7 s | 0.1 to 60 | SHIELD: from putting it up to when it can go up again |
| `ward_most` | 900 armor | 0 to 10000 | SHIELD: the most damage it throws back. It swallows more than that |
| `ward_least` | 150 armor | 0 to 5000 | SHIELD: damage of the wave if nothing was swallowed |
| `ward_impact` | 25 impact | 0 to 500 | SHIELD: how far the wave goes toward a stagger, and a tenth of what it swallowed |
| `ward_push` | 70 m/s | 0 to 200 | SHIELD: how hard the wave shoves the target |
| `ward_speed` | 430 m/s | 20 to 3000 | SHIELD: speed of the wave |
| `ward_recoil` | 30 m/s | 0 to 200 | SHIELD: how hard the wave shoves the shooter |

## guard

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `guard_most` | 900 armor | 50 to 10000 | GUARD: how much damage it takes on itself before it breaks |
| `guard_through` | 30 % | 0 to 100 | GUARD: how much of each hit gets through it |
| `guard_mends` | 6 s | 0.5 to 60 | GUARD: how long it takes to mend from nothing, while it is down |
| `guard_gone` | 5 s | 0.5 to 60 | GUARD: how long it is gone once it broke |
| `guard_moment` | 0.22 s | 0 to 1 | GUARD: how long after it is raised it takes everything for nothing |
| `guard_again` | 0.9 s | 0 to 5 | GUARD: how long it has to be down before there is such a moment again |
| `guard_bite` | 100 % of guard_most | 0.5 to 100 | GUARD: the most that one bite of a beam wider than 8 m wears away, 12 times a second. 100: all that it does |
| `guard_stands` | 6 m | 4 to 20 | GUARD: how far before its mech it stands. What it stops ends there |
| `guard_wide` | 0 m | 0 to 20 | GUARD: how far to each side it is a wall, and stops what would miss its mech, too. 0: it is no wider than that |
| `guard_gap` | 0 s | 0 to 3 | GUARD: how long after a shot of the gun behind it its seam stays open. It opens when that glows, and stops nothing meanwhile. 0: it has none |
| `guard_fires` | 0 | 0 to 1 | GUARD: 1 lets the other hand fire from behind it |

## rifle

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `rifle_windup` | 0.52 s | 0 to 3 | RIFLE: it glows this long before it fires, which is the warning |
| `rifle_flash` | 0.4 s | 0 to 2 | RIFLE: how long before that it flashes and holds its aim. This is the time to dodge |
| `rifle_reload` | 1.2 s | 0.05 to 10 | RIFLE: from one shot to the next |
| `rifle_damage` | 400 armor | 0 to 3000 | RIFLE: damage to everybody on the line |
| `rifle_impact` | 60 impact | 0 to 500 | RIFLE: how far that goes toward a stagger |
| `rifle_push` | 40 m/s | 0 to 200 | RIFLE: how hard it shoves them |
| `rifle_recoil` | 18 m/s | 0 to 200 | RIFLE: how hard a shot shoves the shooter, and twice that if it was steady |
| `rifle_reach` | 900 m | 50 to 4000 | RIFLE: how far it reaches |
| `rifle_far` | 2200 m | 50 to 4000 | RIFLE: how far if it was held steady |
| `rifle_sharp` | 175 % | 100 to 500 | RIFLE: how much of its damage it does then |

## swell

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `swell_charge` | 2.2 s | 0.1 to 10 | GREAT CANNON: held this long, no more goes in. It waits like that |
| `swell_hurry` | 190 % | 100 to 500 | GREAT CANNON: how fast it charges once its mech is braced |
| `swell_burden` | 80 % of normal | 5 to 100 | GREAT CANNON: how fast its mech still moves while it charges |
| `swell_fuse` | 0.3 s | 0 to 3 | GREAT CANNON: from letting go to the beam. This is the warning |
| `swell_flash` | 0.25 s | 0 to 2 | GREAT CANNON: how long before that it flashes and holds its aim |
| `swell_burn` | 1.8 s | 0.1 to 10 | GREAT CANNON: how long the beam burns if it was full |
| `swell_reload` | 0.8 s | 0.05 to 10 | GREAT CANNON: from the end of the beam to when it can charge again |
| `swell_size` | 14 m | 0.5 to 20 | GREAT CANNON: half as wide as the beam is if it was full |
| `swell_reach` | 1400 m | 50 to 2000 | GREAT CANNON: how far the beam reaches |
| `swell_turn` | 17 deg/s | 0 to 720 | GREAT CANNON: how fast the beam swings to the aim. Lower is easier to dodge |
| `swell_damage` | 140 armor | 0 to 1000 | GREAT CANNON: damage, 12 times a second |
| `swell_impact` | 18 impact | 0 to 500 | GREAT CANNON: how far each of those goes toward a stagger |
| `swell_push` | 7 m/s | 0 to 200 | GREAT CANNON: how hard each of those shoves the target |
| `swell_brace` | 50 % of normal | 5 to 100 | GREAT CANNON: how fast its mech still moves while the beam burns |
| `swell_recoil` | 70 m/s2 | 0 to 500 | GREAT CANNON: how hard the beam pushes the shooter back |

## brace

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `brace_settle` | 0.8 s | 0 to 5 | BRACE: how long it takes until the gun is the better for it |
| `brace_speed` | 45 % of normal | 0 to 100 | BRACE: how fast its mech still moves |
| `brace_sees` | 100 % | 50 to 400 | BRACE: how far off it can lock on then |

## cores

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `core_need` | 2200 armor | 50 to 20000 | CORE: damage dealt and taken, together, that fills it |
| `flood_time` | 8 s | 0.5 to 60 | FLOODTIDE: how long the energy doesn't run dry, and the engines give more than they should |
| `flood_speed` | 130 % of the usual | 100 to 300 | FLOODTIDE: how fast it boosts, climbs and dashes then |
| `flood_load` | 50 % more | 0 to 100 | FLOODTIDE: how much sooner every weapon has loaded |
| `flood_quick` | 50 % of the usual | 10 to 100 | FLOODTIDE: time from one dash to the next |
| `broadside_time` | 1.35 s | 0.1 to 10 | BROADSIDE: how long it holds every trigger down |
| `molt_time` | 0.4 s | 0.05 to 5 | MOLT: how long the plates fly |
| `molt_reach` | 70 m | 5 to 500 | MOLT: how far they fly. Shots they meet go off |
| `molt_damage` | 260 armor | 0 to 5000 | MOLT: damage to enemies they meet |
| `molt_impact` | 70 impact | 0 to 500 | MOLT: how far that goes toward a stagger |
| `molt_push` | 70 m/s | 0 to 200 | MOLT: how hard it shoves them |
| `molt_weight` | 26 t | 0 to 80 | MOLT: how much lighter it is afterwards |
| `molt_weak` | 130 % of the damage | 100 to 500 | MOLT: what a hit does to it from then on |

## rail

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `rail_charge` | 1.2 s | 0 to 5 | RAIL GUN: held this long, it fires. The line shows for as long, which is the warning |
| `rail_reload` | 4.5 s | 0.1 to 30 | RAIL GUN: from one shot to when it can charge again |
| `rail_rounds` | 1 | 1 to 6 | RAIL GUN: shots before it has to load again |
| `rail_next` | 1 s | 0.1 to 10 | RAIL GUN: from one of those shots to when the next can charge |
| `rail_leads` | 0 s | 0 to 1 | RAIL GUN: it points at where a locked target will be in so long. The line stands still for 0.18 s before the shot |
| `rail_steady` | 2 times | 1 to 4 | RAIL GUN: how much faster one for both hands charges once its mech has braced |
| `rail_damage` | 860 armor | 0 to 5000 | RAIL GUN: damage to everybody on the line |
| `rail_impact` | 110 impact | 0 to 500 | RAIL GUN: how far that goes toward a stagger |
| `rail_push` | 90 m/s | 0 to 200 | RAIL GUN: how hard it shoves them |
| `rail_recoil` | 90 m/s | 0 to 200 | RAIL GUN: how hard a shot shoves the shooter |
| `rail_turn` | 55 deg/s | 0 to 720 | RAIL GUN: how fast it swings to the aim while it charges. Lower is easier to dodge |
| `rail_reach` | 2000 m | 50 to 4000 | RAIL GUN: how far it reaches |

## arc

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `arc_windup` | 0.45 s | 0 to 3 | LIGHTNING: it crackles this long before it leaps, which is the warning |
| `arc_reload` | 2.6 s | 0.1 to 30 | LIGHTNING: from one bolt to the next |
| `arc_reach` | 280 m | 10 to 1500 | LIGHTNING: how far it leaps from the gun |
| `arc_jump` | 90 m | 0 to 500 | LIGHTNING: how far it leaps from one enemy to the next |
| `arc_jumps` | 6 | 0 to 30 | LIGHTNING: how many more it leaps to |
| `arc_keeps` | 85 % of the last | 0 to 100 | LIGHTNING: what is left of it after each leap |
| `arc_damage` | 250 armor | 0 to 2000 | LIGHTNING: damage to the first |
| `arc_impact` | 30 impact | 0 to 500 | LIGHTNING: how far that goes toward a stagger |
| `arc_drain` | 28 energy | 0 to 100 | LIGHTNING: what it takes out of the target's tank |

## sting

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `sting_windup` | 0.5 s | 0 to 5 | STORM: it gathers this long before it strikes, which is the warning |
| `sting_time` | 2.8 s | 0.1 to 20 | STORM: how long it can go on without a pause |
| `sting_gap` | 0.2 s | 0.05 to 3 | STORM: from one strike at everybody near to the next |
| `sting_reload` | 3.4 s | 0.1 to 30 | STORM: how long it rests after all of it, and less after a part |
| `sting_reach` | 85 m | 5 to 500 | STORM: how near they have to be |
| `sting_cables` | 8 | 0 to 30 | STORM: how many it strikes at once. Those that find nobody strike missiles, shells and plasma |
| `sting_damage` | 66 armor | 0 to 1000 | STORM: damage of each strike |
| `sting_impact` | 8 impact | 0 to 500 | STORM: how far each goes toward a stagger |
| `sting_drain` | 5 energy | 0 to 100 | STORM: what each takes out of the target's tank |
| `sting_pull` | 18 m/s | 0 to 200 | STORM: how hard each draws the target in |
| `sting_height` | 18 m | 0 to 300 | STORM: this far below it, a target gets all of it |
| `sting_above` | 140 % of the damage | 100 to 500 | STORM: what all of it is |

## crescent

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `crescent_windup` | 0.3 s | 0 to 3 | FLYING CUT: the sword is drawn back this long before the first, which is the warning |
| `crescent_cuts` | 3 | 1 to 9 | FLYING CUT: how many in a row. The first is flat, the next upright, and the last both |
| `crescent_gap` | 0.42 s | 0.05 to 3 | FLYING CUT: from one to the next |
| `crescent_reload` | 2.2 s | 0.1 to 30 | FLYING CUT: how long the arm rests after all of them, and less after fewer |
| `crescent_speed` | 330 m/s | 50 to 1000 | FLYING CUT: how fast they fly |
| `crescent_reach` | 260 m | 20 to 1000 | FLYING CUT: how far they fly until they fade |
| `crescent_width` | 34 m | 2 to 120 | FLYING CUT: how wide each is, from one end of its edge to the other |
| `crescent_damage` | 215 armor | 0 to 2000 | FLYING CUT: damage of each |
| `crescent_impact` | 26 impact | 0 to 500 | FLYING CUT: how far each goes toward a stagger |
| `crescent_push` | 26 m/s | 0 to 200 | FLYING CUT: how hard each shoves the target |
| `crescent_step` | 26 m/s | 0 to 200 | FLYING CUT: how far into each the mech steps |

## harpoon

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `harpoon_windup` | 0.2 s | 0 to 3 | HARPOON: from the press to the shot |
| `harpoon_reload` | 4.6 s | 0.1 to 30 | HARPOON: from one shot to the next. A third of that if it only struck a wall |
| `harpoon_speed` | 430 m/s | 50 to 2000 | HARPOON: how fast it flies |
| `harpoon_reach` | 270 m | 20 to 1000 | HARPOON: how much line there is |
| `harpoon_recoil` | 20 m/s | 0 to 200 | HARPOON: how hard the shot shoves the shooter |
| `harpoon_damage` | 240 armor | 0 to 2000 | HARPOON: damage going in |
| `harpoon_tear` | 400 armor | 0 to 2000 | HARPOON: damage coming out again, after half a second or more on the hook |
| `harpoon_impact` | 34 impact | 0 to 500 | HARPOON: how far either goes toward a stagger |
| `harpoon_push` | 40 m/s | 0 to 200 | HARPOON: how hard it shoves the target toward the shooter when it comes out |
| `harpoon_hold` | 1 s | 0.1 to 10 | HARPOON: how long the reel pulls at the most |
| `harpoon_bites` | 0.33 s | 0 to 5 | HARPOON: for so long not even a dash snaps the line |
| `harpoon_reel` | 230 m/s | 10 to 600 | HARPOON: how fast it pulls whoever is on the hook |
| `harpoon_haul` | 620 m/s2 | 10 to 3000 | HARPOON: how soon they are that fast |

## lure

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `lure_reload` | 15 s | 0.5 to 120 | FALSE LIGHT: from one to the next |
| `lure_burn` | 4.5 s | 0.5 to 60 | FALSE LIGHT: how long it burns |
| `lure_throw` | 75 m | 5 to 300 | FALSE LIGHT: how far to the side it goes |
| `lure_reach` | 450 m | 20 to 2000 | FALSE LIGHT: from how far off it is taken for its mech |
| `lure_armor` | 420 armor | 1 to 5000 | FALSE LIGHT: what it takes before it bursts |
| `lure_damage` | 260 armor | 0 to 2000 | FALSE LIGHT: damage of the burst |
| `lure_impact` | 50 impact | 0 to 500 | FALSE LIGHT: how far that goes toward a stagger |
| `lure_push` | 50 m/s | 0 to 200 | FALSE LIGHT: how hard it shoves |
| `lure_blast` | 42 m | 0 to 200 | FALSE LIGHT: how far the burst reaches |

## quill

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `quill_windup` | 0.5 s | 0 to 5 | NEEDLES: the spines open this long before the first one leaves |
| `quill_out` | 0.7 s | 0.05 to 5 | NEEDLES: how long they take to their places round the target |
| `quill_hang` | 0.34 s | 0 to 3 | NEEDLES: they hang there and flash this long before they close in. This is the time to dodge |
| `quill_ring` | 44 m | 5 to 200 | NEEDLES: how far from its middle they stand in the fan |
| `quill_speed` | 520 m/s | 50 to 2000 | NEEDLES: how fast they close in |
| `quill_reload` | 4.8 s | 0.1 to 30 | NEEDLES: from one fan to the next |
| `quill_count` | 14 | 2 to 40 | NEEDLES: how many in a fan |
| `quill_damage` | 54 armor | 0 to 2000 | NEEDLES: damage of each |
| `quill_impact` | 8 impact | 0 to 500 | NEEDLES: how far each goes toward a stagger |
| `quill_push` | 2 m/s | 0 to 200 | NEEDLES: how hard each shoves the target |
| `quill_few` | 4 | 2 to 40 | NEEDLES: how many on the other trigger, from both sides |
| `quill_few_reload` | 1.9 s | 0.1 to 30 | NEEDLES: from one of those to the next |
| `quill_hurry` | 65 % of the time | 10 to 200 | NEEDLES: how much sooner those are there and close in |

## sword

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `sword_windup` | 0.6 s | 0.05 to 5 | GREATSWORD: it is raised this long before a blow, which is the warning |
| `sword_flash` | 0.2 s | 0 to 2 | GREATSWORD: how long before that it flashes and goes the way it is meant to. This is the time to dodge |
| `sword_speed` | 250 m/s | 20 to 800 | GREATSWORD: how fast its mech goes along with a blow |
| `sword_lunge` | 0.4 s | 0.05 to 3 | GREATSWORD: for how long at most. Half of that for a cleave |
| `sword_reach` | 34 m | 5 to 200 | GREATSWORD: how far the blade reaches from the middle of its mech |
| `sword_high` | 10 m | 1 to 60 | SWEEP: it goes through under whoever is this far off the ground |
| `sword_damage` | 780 armor | 0 to 5000 | SWEEP: damage |
| `sword_cleave` | 880 armor | 0 to 5000 | CLEAVE: damage of the blade itself |
| `sword_impact` | 76 impact | 0 to 500 | GREATSWORD: how far a blow goes toward a stagger. Half of that for the split in the ground |
| `sword_push` | 110 m/s | 0 to 400 | GREATSWORD: how hard a blow throws its target. Half of that for the split in the ground |
| `sword_rift` | 520 armor | 0 to 5000 | CLEAVE: damage of the split that runs ahead along the ground |
| `sword_rift_speed` | 300 m/s | 20 to 1000 | CLEAVE: how fast that runs |
| `sword_rift_reach` | 240 m | 10 to 1000 | CLEAVE: how far it runs |
| `sword_guard` | 40 % | 0 to 100 | GREATSWORD: what gets past the blade of a hit from ahead, from when it is raised until it has struck |
| `sword_kind` | 0 | 0 to 2 | GREATSWORD: 0 is one for both hands, 1 a long knife in each, 2 a lance |
| `sword_reload` | 1.2 s | 0.1 to 30 | GREATSWORD: from one blow until it can be raised again |

## twin

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `twin_windup` | 0.45 s | 0 to 3 | TWIN BEAMS: a gun glows this long before it burns, which is the warning |
| `twin_flash` | 0.2 s | 0 to 2 | TWIN BEAMS: how long before that it flashes and holds its aim. This is the time to dodge |
| `twin_burn` | 0.35 s | 0.05 to 5 | TWIN BEAMS: how long one gun burns |
| `twin_turn` | 28 deg/s | 0 to 720 | TWIN BEAMS: how fast one follows its target while it burns. Lower is easier to dodge |
| `twin_reload` | 1.7 s | 0.1 to 30 | TWIN BEAMS: from one shot of a gun to its next |
| `twin_damage` | 62 armor | 0 to 1000 | TWIN BEAMS: damage of one gun, 12 times a second |
| `twin_impact` | 9 impact | 0 to 500 | TWIN BEAMS: how far each of those goes toward a stagger |
| `twin_push` | 7 m/s | 0 to 200 | TWIN BEAMS: how hard each of those shoves the target |
| `twin_reach` | 1200 m | 50 to 2000 | TWIN BEAMS: how far they reach, alone and joined |
| `twin_recoil` | 30 m/s2 | 0 to 500 | TWIN BEAMS: how hard one pushes the shooter back |
| `twin_join_charge` | 0.8 s | 0.1 to 5 | BOTH BEAMS: they gather this long before they burn as one, which is the warning |
| `twin_join_burn` | 1.1 s | 0.1 to 10 | BOTH BEAMS: how long that burns |
| `twin_join_damage` | 84 armor | 0 to 1000 | BOTH BEAMS: damage, 12 times a second |
| `twin_join_impact` | 13 impact | 0 to 500 | BOTH BEAMS: how far each of those goes toward a stagger |
| `twin_join_push` | 8 m/s | 0 to 200 | BOTH BEAMS: how hard each of those shoves the target |
| `twin_join_size` | 5 m | 0.5 to 12 | BOTH BEAMS: half as wide as they are joined |
| `twin_join_turn` | 14 deg/s | 0 to 720 | BOTH BEAMS: how fast they swing to the aim. Lower is easier to dodge |
| `twin_join_recoil` | 90 m/s2 | 0 to 500 | BOTH BEAMS: how hard they push the shooter back |
| `twin_brace` | 65 % of normal | 5 to 100 | BOTH BEAMS: how fast the shooter still moves |
| `twin_empty` | 2.5 s | 0.1 to 30 | BOTH BEAMS: how long both guns are empty after that |

## fan

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `fan_windup` | 0.6 s | 0 to 3 | FAN: it glows this long before it burns, which is the warning |
| `fan_burn` | 1.1 s | 0.1 to 10 | FAN: how long it takes to sweep from one side to the other |
| `fan_reload` | 4.6 s | 0.1 to 30 | FAN: from one to the next |
| `fan_beams` | 8 | 1 to 24 | FAN: beams in it |
| `fan_wide` | 60 deg | 0 to 170 | FAN: how far round it sweeps |
| `fan_comb` | 14 deg | 0 to 170 | FAN: how far apart its outermost beams are |
| `fan_turn` | 20 deg/s | 0 to 720 | FAN: how fast its middle swings after the aim. It never follows up or down, so that is the way out of it |
| `fan_reach` | 420 m | 10 to 2000 | FAN: how far it reaches |
| `fan_damage` | 140 armor | 0 to 1000 | FAN: damage of each beam, 12 times a second |
| `fan_impact` | 9 impact | 0 to 500 | FAN: how far each of those goes toward a stagger |
| `fan_push` | 1 m/s | 0 to 200 | FAN: how hard each of those shoves the target |

## gates

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `gates_weak` | 150 % of normal | 100 to 300 | CHEST GUNS: what a hit does while the gates are open |

## moving

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `stop_brake` | 100 % | 100 to 500 | AIR BRAKES: how hard it brakes with the stick let go. More than 100 needs legs that have some |
| `stop_jump` | 100 % | 50 to 300 | AIR BRAKES: how fast a jump out of a hard stop leaves the ground |
| `stop_spring` | 0.6 s | 0 to 3 | AIR BRAKES: how long after the stop that lasts |
| `shield_takes` | 100 % of normal | 0 to 100 | SHIELD: what a hit from ahead does while it is shut. Less than 100 needs arms that carry one |
| `shield_time` | 0.25 s | 0 to 3 | SHIELD: to shut, or to open again |
| `shield_from` | 14 m/s | 0 to 200 | SHIELD: below this it shuts, with the stick let go |
| `shield_until` | 30 m/s | 0 to 300 | SHIELD: above this it is torn open, however it got that fast |
| `visor_range` | 100 % | 100 to 400 | VISOR: how far it locks while it is down. More than 100 needs a head with one |
| `visor_spread` | 100 % | 0 to 100 | VISOR: how far shots stray while it is down |
| `visor_time` | 0.5 s | 0 to 5 | VISOR: how long to aim at somebody until it drops |
| `scale_speed` | 0 % | 0 to 100 | SCALES: how much faster it boosts with its engines as hot as they get |
| `scale_refill` | 0 % | 0 to 300 | SCALES: how much sooner its tank refills then |
| `ember_speed` | 0 % | 0 to 100 | EMBERS: how much faster it boosts once there is nothing left of its armor |
| `ember_sooner` | 0 % | 0 to 300 | EMBERS: how much sooner its tank refills and its blades are up again then |
| `scale_weak` | 0 % | 0 to 100 | SCALES: how much more a hit does then |

## blade

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `blade_draw` | 0.55 s | 0.05 to 5 | BLADE: from the press to the blade burning |
| `blade_stow` | 0.6 s | 0.05 to 5 | BLADE: from the press to the guns being back |
| `blade_time` | 10 s | 0.5 to 120 | BLADE: how long it burns until it is too hot, if it cuts nothing |
| `blade_vent` | 1.8 s | 0.05 to 10 | BLADE: how long the armor stays open once it got too hot |
| `blade_cool` | 14 s | 0.5 to 120 | BLADE: how long it takes to cool down, put away |
| `blade_ready` | 35 % of the heat | 0 to 100 | BLADE: it can be drawn once there is no more than this left |
| `blade_fill` | 50 % of the tank | 0 to 100 | BLADE: energy that it brings when it lights up |
| `blade_relief` | 20 % of the heat | 0 to 100 | BLADE: what cutting a full mech takes off, and a light one that is only in the way a quarter of |
| `blade_speed` | 145 % of the usual | 100 to 300 | BLADE: how fast the mech boosts, turns and climbs with its armor open |
| `blade_quick` | 130 % of the usual | 100 to 300 | BLADE: how fast it dashes, and how hard it turns in one |
| `blade_quick_wait` | 60 % of the usual | 10 to 100 | BLADE: time from one dash to the next |
| `blade_quick_cost` | 60 % of the usual | 0 to 100 | BLADE: what a dash costs, held or not |
| `blade_weak` | 160 % of the damage | 100 to 500 | BLADE: what a hit does to the mech while its armor is open |
| `blade_rush` | 50 % more | 0 to 300 | BLADE: damage on top for a strike out of a dash |
| `blade_stop` | 0.0834 s | 0 to 0.5 | BLADE: how long both hang there when it goes in |
| `blade_hesitate` | 0.18 s | 0 to 5 | BLADE: how long a hard bot lets a chance to strike go by, on average |
| `blade_flank` | 75 % | 0 to 100 | BLADE: how often a hard bot goes round a guard and doesn't just strike at it |
| `blade_rest` | 8 s | 0 to 60 | BLADE: how long a bot keeps to its guns, at least, once it has put it away |
| `lunge_reach` | 130 m | 10 to 500 | LUNGE: how near an enemy has to be for it to go after them |
| `lunge_windup` | 0.2 s | 0 to 2 | LUNGE: from the press to the mech flying at them. This is the warning |
| `lunge_speed` | 430 m/s | 50 to 600 | LUNGE: how fast it flies |
| `lunge_time` | 0.35 s | 0.05 to 2 | LUNGE: how long it flies at most |
| `lunge_turn` | 100 deg/s | 0 to 720 | LUNGE: how fast it follows. Lower is easier to dodge |
| `lunge_wait` | 0.95 s | 0 to 10 | LUNGE: from one strike to the next |
| `lunge_next` | 0.3 s | 0 to 10 | LUNGE: and how long after it went into somebody, if that is sooner |
| `lunge_glide` | 25 m/s | 0 to 430 | LUNGE: how fast the mech still goes after that. One that ends somebody goes on through them |
| `lunge_past` | 10 % of the speed | 0 to 100 | LUNGE: what is left once whoever it was after is behind it, uncut. 100: it flies on to its end |
| `lunge_cost` | 100 % of a dash | 0 to 500 | LUNGE: the energy it takes, of what a dash held for as long would. Without enough for the start of one the mech strikes where it stands |
| `lunge_stands` | 12 m | 0 to 100 | LUNGE: how far the blade reaches then |
| `lunge_miss` | 0.45 s | 0 to 5 | LUNGE: how long the mech slides if it cut nobody |
| `lunge_damage` | 390 armor | 0 to 5000 | LUNGE: damage |
| `lunge_impact` | 70 impact | 0 to 500 | LUNGE: how far it goes toward a stagger |
| `lunge_push` | 80 m/s | 0 to 200 | LUNGE: how hard it shoves the target |
| `sweep_reach` | 24 m | 5 to 100 | SWEEP: how far it cuts |
| `sweep_step` | 18 m | 0 to 100 | SWEEP: how far out of reach an enemy in front may be for the mech to step in and cut them. 0: never |
| `sweep_speed` | 170 m/s | 0 to 400 | SWEEP: how fast it steps in |
| `sweep_arc` | 230 deg | 10 to 360 | SWEEP: how far round it cuts |
| `sweep_windup` | 0.1334 s | 0 to 2 | SWEEP: from the press to the blade coming round |
| `sweep_time` | 0.2 s | 0.0167 to 2 | SWEEP: how long it takes to come round. It cuts missiles out of the air for as long |
| `sweep_wait` | 0.75 s | 0 to 10 | SWEEP: from one strike to the next |
| `sweep_damage` | 270 armor | 0 to 5000 | SWEEP: damage |
| `sweep_impact` | 45 impact | 0 to 500 | SWEEP: how far it goes toward a stagger |
| `sweep_push` | 60 m/s | 0 to 200 | SWEEP: how hard it shoves whom it cuts |
| `guard_arc` | 150 deg | 0 to 360 | GUARD: how far round to the front a blade that is out catches another's strikes by itself. 0: never |
| `guard_lunge` | 40 % of the heat | 0 to 200 | GUARD: what catching a lunge puts on the blade |
| `guard_sweep` | 30 % of the heat | 0 to 200 | GUARD: what catching a sweep puts on it |
| `guard_push` | 120 m/s | 0 to 390 | GUARD: how hard whoever struck is thrown back |
| `guard_slide` | 75 m/s | 0 to 390 | GUARD: how hard whoever caught it is pushed back |
| `guard_wait` | 0.55 s | 0 to 5 | GUARD: how long until whoever struck can strike again. The other one can almost at once |
| `guard_broken` | 1 s | 0 to 5 | GUARD: how long a mech reels whose blade got too hot from catching strikes |
| `blade_endless` | 0 | 0 to 1 | 1: the blade never goes out and only catching strikes heats it |
| `guard_cool` | 6 s | 0.5 to 60 | GUARD: how long a whole blade's heat takes to go, if it never goes out |
| `guard_rest` | 1.2 s | 0 to 10 | GUARD: and how long after a strike it caught that begins |
| `clash_heat` | 12 % of the heat | 0 to 100 | BLADES THAT MEET: what it puts on both, though it never breaks a guard |
| `clash_lock` | 0.25 s | 0 to 1 | BLADES THAT MEET: how long they are locked before they are thrown back |
| `clash_push` | 150 m/s | 0 to 390 | BLADES THAT MEET: how hard both mechs are thrown back |
| `clash_wait` | 0.5 s | 0 to 5 | BLADES THAT MEET: how long until either can strike again |

## cut

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `cut_windup` | 0.1 s | 0 to 2 | LIGHT CUT: from the press to the mech flying at them |
| `cut_stop` | 0.0667 s | 0 to 0.5 | LIGHT CUT: how long the blade catches in what it cuts |
| `cut_next` | 0.2 s | 0 to 5 | LIGHT CUT: how long after it went in until the next strike |
| `cut_glide` | 40 m/s | 0 to 430 | LIGHT CUT: how fast the mech still goes after it |
| `cut_relief` | 1 % of the heat | 0 to 100 | LIGHT CUT: what it takes off the blade |

## parry

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `parry_on` | 0 | 0 to 1 | PARRIES: 1 puts a parry in place of the sweep, which turns aside a strike that arrives while it lasts, and then a blade guards nothing by itself. 0: a blade that is out catches strikes by itself |
| `parry_time` | 0.3 s | 0.05 to 3 | PARRY: for how long from the press it turns a strike aside, against a hard bot |
| `normal_parry_time` | 0.4 s | 0.05 to 3 | NORMAL: the same |
| `easy_parry_time` | 0.7 s | 0.05 to 3 | EASY: the same |
| `parry_misses` | 0.55 s | 0 to 5 | PARRY: how long whoever parries nothing has no blade to use, if there is another one near. A dash still works |
| `parry_calm` | 1.5 s | 0 to 10 | PARRY: how long after that another one is still a hurried one |
| `parry_hurried` | 35 % of the time | 0 to 100 | PARRY: how long a hurried one lasts |
| `parry_grazes` | 30 % of the damage | 0 to 200 | EASY AND NORMAL: what is left of a strike at somebody who parried it too early |
| `parry_spam` | 100 % of the damage | 0 to 300 | PARRY: what a strike does to somebody whose hurried one met nothing, or to anybody who parried nothing against a hard bot |
| `parry_opens` | 1.1 s | 0 to 5 | PARRY: how long whoever struck reels after it |
| `parry_pays` | 190 % of the damage | 0 to 500 | PARRY: what a strike at them does meanwhile |
| `parry_shot` | 4 % of the heat | 0 to 100 | PARRY: what stopping a shot takes off the blade. A strike takes off as much as a cut |
| `parry_stop` | 0.15 s | 0 to 1 | PARRY: how long both hang there as the blades meet |
| `parry_answers` | 0.05 s | 0 to 2 | PARRY: from the click to the lunge at whoever reels from one. Everybody else sees it coming for longer |
| `parry_push` | 100 % of the push | 0 to 200 | PARRY: how hard it throws both apart, against what a guard does |
| `block_lunge` | 34 % of it | 0 to 200 | BLOCK: what a lunge wears away. Whoever has none left has it broken |
| `block_holds` | 8 s | 0.5 to 120 | BLOCK: how long it lasts if it is only held up. That alone doesn't break it, but the next strike does |
| `block_mends` | 4 s | 0.5 to 60 | BLOCK: how long all of it takes to come back, while it is down |
| `block_rest` | 1 s | 0 to 10 | BLOCK: and how long after it was last up that begins |
| `block_pace` | 45 % of the speed | 0 to 100 | BLOCK: how fast the mech is meanwhile |
| `parry_warns` | 0.35 s | 0 to 3 | LUNGE: from the click to the mech flying at somebody who has a blade out too, so that it can be seen coming |
| `normal_warns` | 0.5 s | 0 to 3 | NORMAL: the same for a bot |
| `easy_warns` | 0.65 s | 0 to 3 | EASY: the same for a bot |
| `parry_duel` | 50 % of the damage | 10 to 200 | BOTH STRIKES: what is left of it against somebody whose own blade is out |
| `parry_early` | 0.2 s | 0 to 2 | BOTH STRIKES: how long a click that comes too early still counts |
| `parry_bot` | 55 % | 0 to 100 | How often a hard bot parries a lunge that it sees coming |
| `normal_parry` | 20 % | 0 to 100 | NORMAL: the same |
| `easy_parry` | 15 % | 0 to 100 | EASY: the same |
| `parry_reads` | 100 % | 0 to 100 | How well a hard bot reads somebody who only keeps clicking: 100 parries all of it |
| `normal_reads` | 100 % | 0 to 100 | NORMAL: the same |
| `easy_reads` | 20 % | 0 to 100 | EASY: the same |
| `parry_rival` | 30 % of normal | 1 to 500 | DUEL OF BLADES: what a hit does to the rival where strikes can be parried |
| `parry_player` | 35 % of normal | 1 to 500 | DUEL OF BLADES: what a hit does to the player there |
| `parry_guess` | 15 % | 0 to 100 | How often a bot parries too early, on a guess |
| `parry_sees` | 90 % | 0 to 100 | How often a hard bot strikes at somebody who reels or has no guard |
| `normal_sees` | 55 % | 0 to 100 | NORMAL: the same |
| `easy_sees` | 15 % | 0 to 100 | EASY: the same |

## props

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `smash_speed` | 40 m/s | 5 to 500 | A mech this fast goes through containers, tanks and masts |
| `smash_wall_speed` | 150 m/s | 5 to 500 | And this fast through a low wall |
| `smash_slows` | 5 % of speed | 0 to 100 | What going through something costs |
| `cargo_armor` | 60 armor | 1 to 5000 | What breaks a container |
| `mast_armor` | 40 armor | 1 to 5000 | What breaks a mast |
| `barrier_armor` | 360 armor | 1 to 5000 | What breaks a low wall |
| `tank_armor` | 60 armor | 1 to 5000 | What sets off a fuel tank |
| `tank_blast` | 42 m | 0 to 120 | FUEL TANK: reach of the explosion. It hurts everybody, whoever set it off |
| `tank_damage` | 420 armor | 0 to 5000 | FUEL TANK: damage at the middle of it |
| `tank_impact` | 70 impact | 0 to 500 | FUEL TANK: how far it goes toward a stagger |
| `tank_push` | 90 m/s | 0 to 200 | FUEL TANK: how hard it throws a mech |

## walls

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `wall_armor` | 550 armor | 50 to 10000 | BUILDINGS: damage in one place that blasts a hole. Shells, mortars and great beams do four times theirs |
| `crush_damage` | 700 armor | 0 to 5000 | BUILDINGS: damage to whoever is under one that comes down |
| `crush_impact` | 110 impact | 0 to 500 | BUILDINGS: how far that goes toward a stagger |
| `crush_push` | 70 m/s | 0 to 200 | BUILDINGS: how hard it throws whoever is under it |

## topple

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `topple_on` | 0 | 0 to 1 | LANDMARKS: 1 lets the great towers and bridges be brought down whole, 0 leaves that out |
| `topple_armor` | 2200 armor | 50 to 20000 | LANDMARKS: what one takes. Great weapons do two or three times their damage to it, light ones half |
| `topple_time` | 0.16 s | 0.05 to 1 | LANDMARKS: how long one takes to fall, times the root of its height in metres |
| `topple_bends` | 28 deg | 0 to 90 | LANDMARKS: how far from the way of the shot it still goes for an enemy |
| `topple_damage` | 950 armor | 0 to 5000 | LANDMARKS: damage to whoever is under one |
| `topple_impact` | 160 impact | 0 to 500 | LANDMARKS: how far that goes toward a stagger |
| `topple_push` | 85 m/s | 0 to 200 | LANDMARKS: how hard it throws them aside |
| `topple_shock` | 240 armor | 0 to 5000 | LANDMARKS: damage to whoever is on the ground right beside it |
| `topple_reach` | 28 m | 0 to 120 | LANDMARKS: how far that goes |
| `topple_bot` | 70 % | 0 to 100 | LANDMARKS: how often the bot shoots at one that would fall on somebody |
| `normal_topples` | 40 % | 0 to 100 | NORMAL: the same |
| `easy_topples` | 10 % | 0 to 100 | EASY: the same |

## acts

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `acts_on` | 0 | 0 to 1 | RIVALS: 1 lets each come and leave in their own way, and fight in another one once half of their armor is gone. 0: they all fall from the sky and fly off |

## ice

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `crust_armor` | 300 armor | 1 to 5000 | THIN ICE: what breaks a plate of it |
| `crust_holds` | 1.7 s | 0.1 to 30 | THIN ICE: how long a plate bears a mech, all in all. A light one, twice as long |
| `crust_smash` | 75 m/s | 5 to 500 | THIN ICE: a mech that lands this fast goes straight through |
| `crust_landing` | 55 % of armor | 0 to 100 | THIN ICE: what landing at nearly that speed does to it |
| `crust_spreads` | 30 % of armor | 0 to 100 | THIN ICE: what a plate that breaks does to each one beside it |

## space

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `space_accel` | 125 m/s2 | 10 to 2000 | IN SPACE: boost pickup, and how hard it changes direction |
| `space_brake` | 26 m/s2 | 0 to 2000 | IN SPACE: how fast it slows with the stick let go. 0 drifts for ever |
| `space_weight` | 1.6 x | 0 to 3 | IN SPACE: how much more weight counts there than on the ground |
| `space_regen` | 84 energy/s | 0 to 500 | IN SPACE: refill while flying |
| `space_drain` | 0 energy/s | 0 to 200 | IN SPACE: cost of flying. 0 is free |
| `space_troop_speed` | 46 m/s | 0 to 150 | IN SPACE: how fast a light mech flies |

## nerve

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `nerve_on` | 0 | 0 to 1 | NEAR MISSES AND SPEED: 1 rewards both, 0 plays without them |
| `near_reach` | 15 m | 1 to 60 | NEAR MISSES: how near a shot has to go by the armor |
| `near_cools` | 3 % of the heat | 0 to 100 | NEAR MISSES: what the nearest takes off a blade that burns |
| `near_speed` | 35 m/s | 0 to 200 | NEAR MISSES: how fast you have to be for one to count |
| `nerve_need` | 600 armor | 50 to 20000 | NEAR MISSES: damage dodged, all in all, that fills the nerve. Less than a graze counts for less |
| `reprisal_windup` | 0.3 s | 0 to 3 | REPRISAL: it flares up this long before the first spear leaves, which is the warning |
| `reprisal_spears` | 24 | 2 to 80 | REPRISAL: how many spears |
| `reprisal_damage` | 38 armor | 0 to 1000 | REPRISAL: damage of each |
| `reprisal_impact` | 7 impact | 0 to 500 | REPRISAL: how far each goes toward a stagger |
| `reprisal_push` | 5 m/s | 0 to 200 | REPRISAL: how hard each shoves the target |
| `reprisal_speed` | 430 m/s | 50 to 2000 | REPRISAL: how fast they fly |
| `reprisal_turn` | 240 deg/s | 0 to 1440 | REPRISAL: how fast they turn. Lower is easier to dodge |
| `reprisal_fan` | 0.2 s | 0 to 3 | REPRISAL: how long they fan out before they home |
| `reprisal_blast` | 9 m | 0 to 60 | REPRISAL: reach of a blast on a wall or the ground |
| `momentum_most` | 60 % more | 0 to 300 | SPEED: what a shot at afterburner speed adds to its damage. A third of that at boost speed |
| `momentum_builds` | 0.5 s | 0 to 5 | SPEED: how long the whole of it takes to build up |
| `momentum_fades` | 0.35 s | 0 to 5 | SPEED: how long it takes to go, after slowing down or in a dash |
| `ram_speed` | 130 m/s | 20 to 600 | RAMMING: two mechs that meet this fast are both staggered. A dash alone does not do it |
| `ram_damage` | 420 armor | 0 to 5000 | RAMMING: damage to the other one at afterburner speed |
| `ram_costs` | 35 % of that | 0 to 200 | RAMMING: damage to the one that rams |
| `ram_push` | 90 m/s | 0 to 200 | RAMMING: how hard it throws the other one |

## commit

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `commit_on` | 0 | 0 to 1 | COMMIT: 1 makes holding the reprisal's button slow time down to decide on a move, 0 leaves that out. It needs nerve_on too |
| `commit_waste` | 50 % | 0 to 100 | COMMIT: how much of a full nerve it costs to call it off |
| `commit_hold` | 0.17 s | 0.0167 to 1 | COMMIT: held for less than this it is a reprisal |
| `commit_time` | 0.65 s | 0.1 to 3 | COMMIT: how long it flies |
| `commit_speed` | 270 m/s | 20 to 600 | COMMIT: how fast |
| `commit_accel` | 3000 m/s2 | 100 to 20000 | COMMIT: how fast it gets to that |
| `commit_turn` | 170 deg/s | 0 to 720 | COMMIT: how fast its way bends from where you push to where you look |
| `commit_brake` | 900 m/s2 | 50 to 10000 | COMMIT: how hard it digs in at the end |
| `commit_after` | 0.3 s | 0 to 3 | COMMIT: how long after that until it does what you press again |
| `commit_heat` | 85 % | 0 to 95 | COMMIT: how hot the engines are at the end, at the least |

## grab

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `grab_on` | 0 | 0 to 1 | GRAB: 1 gets hold of whoever is hit squarely on the afterburner, 0 leaves that out |
| `grab_least` | 185 m/s | 50 to 600 | GRAB: how fast it takes to be. A launch with hardly any charge is slower |
| `grab_still` | 0.1 s | 0 to 0.5 | WEIGHT: how long both hang there as they meet, and half of that at every building they go through |
| `grab_bend` | 130 deg/s | 0 to 720 | GRAB: how fast a launch that nearly hits bends to them |
| `grab_speed` | 270 m/s | 50 to 500 | GRAB: how fast it goes on with them |
| `grab_turn` | 105 deg/s | 0 to 720 | GRAB: how fast that steers to the aim |
| `grab_time` | 1.8 s | 0.2 to 6 | GRAB: how long it holds on, if nothing ends it sooner |
| `grab_costs` | 0.08 s | 0 to 1 | GRAB: how much of that every hole in a building takes |
| `grab_throw` | 330 m/s | 50 to 600 | THROW: how fast they leave its hands |
| `grab_flies` | 1.3 s | 0.1 to 5 | THROW: how long they can't do anything about that, at most |
| `grab_tumble` | 0.4 s | 0 to 3 | THROW: after so long a dash rights them |
| `grab_ring` | 0.55 s | 0.1 to 3 | ESCAPE: from the grab until the first ring is shut |
| `grab_beat` | 0.6 s | 0.2 to 3 | ESCAPE: from one ring to the next |
| `grab_window` | 0.2 s | 0.0333 to 1 | ESCAPE: how long a dash breaks free, half of it before the ring is shut and half after |
| `grab_reels` | 0.7 s | 0 to 5 | ESCAPE: how long the other one staggers then |
| `grab_rest` | 4 s | 0 to 30 | GRAB: how long nobody gets hold of the same one again |
| `grab_damage` | 160 armor | 0 to 2000 | GRAB: damage of the hit |
| `grab_grind` | 90 armor/s | 0 to 2000 | GRAB: damage of being dragged along the ground or a wall, or skidding over it after a throw |
| `grab_smash` | 45 armor | 0 to 2000 | GRAB: damage of going through a container. Half of it for a mast, twice for a low wall |
| `grab_wall` | 150 armor | 0 to 2000 | GRAB: damage of going through a building |
| `grab_crash` | 340 armor | 0 to 2000 | GRAB: damage of ending up against something that holds, or somebody |
| `grab_bot` | 45 % | 0 to 100 | GRAB: how many of the bot's launches are for that |
| `grab_escapes` | 45 % | 0 to 100 | ESCAPE: how many rings the bot gets out by |
| `normal_grabs` | 25 % | 0 to 100 | NORMAL: how many of the bot's launches are for that |
| `normal_escapes` | 25 % | 0 to 100 | NORMAL: how many rings the bot gets out by |
| `easy_grabs` | 5 % | 0 to 100 | EASY: how many of the bot's launches are for that |
| `easy_escapes` | 10 % | 0 to 100 | EASY: how many rings the bot gets out by |
| `grab_shield` | 70 % | 0 to 100 | GRAB: how much of a blast the one it holds keeps off it |

## joust

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `joust_on` | 0 | 0 to 1 | HEAD-ON: 1 locks two that launch at each other, 0 has them only crash. It takes grab_on as well |
| `joust_least` | 330 m/s | 50 to 1200 | HEAD-ON: how fast they have to fly at each other |
| `joust_slack` | 4 m | 0 to 20 | HEAD-ON: how far past each other they could fly and still lock |
| `joust_still` | 0.1 s | 0 to 0.5 | WEIGHT: how long nothing moves as they meet |
| `joust_ring` | 0.95 s | 0.3 to 3 | LOCK: how long the ring takes to shut |
| `joust_late` | 0.2 s | 0 to 1 | LOCK: how long after that a press still counts |
| `joust_wind` | 0.05 s | 0 to 0.5 | LOCK: how much closer a full charge makes a press than it was, next to a tap |
| `joust_even` | 0.0167 s | 0 to 0.5 | LOCK: as good as each other are two presses that are no further apart than this |
| `joust_damage` | 460 armor | 0 to 2000 | LOCK: damage to whoever is smashed through |
| `joust_draw` | 230 armor | 0 to 2000 | LOCK: damage to both if they are blown apart. It never destroys anybody |
| `joust_throw` | 400 m/s | 50 to 600 | LOCK: how fast the loser flies off. Both go three quarters as fast if there is none |
| `joust_goes_on` | 240 m/s | 0 to 600 | LOCK: how fast the winner goes on |
| `joust_blast` | 85 m | 0 to 400 | LOCK: how far off the shock of it breaks things and throws light mechs |
| `joust_wave` | 260 armor | 0 to 2000 | LOCK: what it does to them close by |
| `joust_bot` | 55 % | 0 to 100 | HEAD-ON: how often the bot answers a launch at it with its own |
| `joust_off` | 0.05 s | 0 to 0.5 | LOCK: how far off the bot's press is, on average |
| `joust_rest` | 12 s | 0 to 120 | HEAD-ON: how long the bot doesn't answer after it did, at least |
| `normal_jousts` | 50 % | 0 to 100 | NORMAL: how often the bot answers a launch at it with its own |
| `normal_off` | 0.1 s | 0 to 0.5 | NORMAL: how far off the bot's press is, on average |
| `easy_jousts` | 40 % | 0 to 100 | EASY: how often the bot answers a launch at it with its own |
| `easy_off` | 0.17 s | 0 to 0.5 | EASY: how far off the bot's press is, on average |

## limb

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `limb_on` | 0 | 0 to 1 | COMING APART: 1 has enemy mechs lose an arm once they are badly hit, 0 leaves that out |
| `limb_at` | 40 % of the armor | 0 to 100 | COMING APART: with this much left |
| `limb_reels` | 0.5 s | 0 to 5 | COMING APART: how long whoever loses one staggers |
| `limb_slow` | 50 % longer | 0 to 300 | COMING APART: how much longer a weapon for both hands takes in one |

## practice

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `practice_nerve` | 1 s | 0 to 60 | PRACTICE RANGE: how long your nerve takes to fill by itself |
| `practice_core` | 2 s | 0 to 60 | PRACTICE RANGE: how long your core does, once what it did is over |

## bot

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `bot_fights` | 1 | 0 to 1 | 0 makes the bot hold its fire |
| `bot_moves` | 1 | 0 to 1 | 0 makes the bot stand still |
| `bot_aim` | 150 deg/s | 10 to 1000 | How fast the bot turns its aim |
| `bot_dodge` | 55 % | 0 to 100 | How often the bot tries to dodge what is about to hit it |
| `bot_range` | 190 m | 50 to 900 | How far off the bot likes to fight |
| `bot_wait` | 0.7 s | 0 to 10 | How long, on average, the bot waits with a weapon ready |

## levels

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `normal_miss` | 3.5 deg | 0 to 20 | NORMAL: how far off its line a shot can go. Less at somebody who is slow, and nothing at somebody who stands |
| `normal_aim` | 120 deg/s | 10 to 1000 | NORMAL: how fast the bot turns its aim |
| `normal_dodge` | 35 % | 0 to 100 | NORMAL: how often it tries to dodge |
| `normal_late` | 0.05 s | 0 to 1 | NORMAL: how much later it does than it could |
| `normal_wait` | 0.9 s | 0 to 10 | NORMAL: how long, on average, it waits with a weapon ready |
| `normal_gap` | 0.4 s | 0 to 5 | NORMAL: at least this long between opening fire with two weapons |
| `normal_attack` | 9 s | 0.5 to 60 | NORMAL: how long, on average, it attacks before it holds its fire |
| `normal_lull` | 2.5 s | 0 to 30 | NORMAL: and how long it holds it. 0 is never |
| `normal_nerve` | 4 s | 0 to 60 | NORMAL: how long, on average, it takes to use the reprisal it has ready |
| `normal_reprisal` | 30 % | 0 to 200 | NORMAL: how much of its damage the reprisal of a bot does. Speed adds nothing to its shots |
| `normal_flank` | 25 % | 0 to 100 | NORMAL: how often it goes round a guard and doesn't just strike at it |
| `normal_blade` | 12 % | 0 to 100 | NORMAL: how readily it draws its blade, next to a hard one |
| `normal_hesitate` | 4 s | 0 to 10 | NORMAL: how long it lets a chance to strike with its blade go by, on average |
| `easy_miss` | 6 deg | 0 to 20 | EASY: how far off its line a shot can go. Less at somebody who is slow, and nothing at somebody who stands |
| `easy_aim` | 80 deg/s | 10 to 1000 | EASY: how fast the bot turns its aim |
| `easy_dodge` | 15 % | 0 to 100 | EASY: how often it tries to dodge |
| `easy_late` | 0.1 s | 0 to 1 | EASY: how much later it does than it could |
| `easy_wait` | 1.3 s | 0 to 10 | EASY: how long, on average, it waits with a weapon ready |
| `easy_gap` | 0.8 s | 0 to 5 | EASY: at least this long between opening fire with two weapons |
| `easy_attack` | 7 s | 0.5 to 60 | EASY: how long, on average, it attacks before it holds its fire |
| `easy_lull` | 3.5 s | 0 to 30 | EASY: and how long it holds it. 0 is never |
| `easy_nerve` | 9 s | 0 to 60 | EASY: how long, on average, it takes to use the reprisal it has ready |
| `easy_reprisal` | 10 % | 0 to 200 | EASY: how much of its damage the reprisal of a bot does. Speed adds nothing to its shots |
| `easy_flank` | 0 % | 0 to 100 | EASY: how often it goes round a guard and doesn't just strike at it |
| `easy_blade` | 6 % | 0 to 100 | EASY: how readily it draws its blade, next to a hard one |
| `easy_hesitate` | 5 s | 0 to 10 | EASY: how long it lets a chance to strike with its blade go by, on average |

## battle

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `battle_strength` | 200 | 1 to 2000 | What each side can lose before it has lost: a full mech is 4 and a light one 1. From the next restart |
| `troop_armor` | 130 armor | 10 to 5000 | LIGHT MECH: what it takes before it is destroyed |
| `troop_speed` | 34 m/s | 0 to 150 | LIGHT MECH: how fast it goes |
| `troop_accel` | 90 m/s2 | 10 to 2000 | LIGHT MECH: how fast it gets to speed, stops and turns |
| `troop_turn` | 160 deg/s | 10 to 3000 | LIGHT MECH: how fast it turns to its target |
| `troop_range` | 170 m | 30 to 600 | LIGHT MECH: how far from its target it stands. One with rockets stands half as far again |
| `troop_reload` | 3.2 s | 0.2 to 30 | LIGHT MECH: from one shot to the next |
| `troop_gap` | 0.55 s | 0 to 5 | LIGHT MECH: at least this long between two of them opening fire on the same full mech |
| `troop_spread` | 1.2 deg | 0 to 15 | LIGHT MECH: how far off its line a shot can go |
| `troop_trample` | 95 m/s | 10 to 500 | LIGHT MECH: a full mech this fast goes straight through it |
| `lance_damage` | 120 armor | 0 to 2000 | LANCE: damage |
| `lance_speed` | 430 m/s | 50 to 3000 | LANCE: speed of the bolt. Lower is easier to dodge |
| `lance_windup` | 0.6 s | 0 to 3 | LANCE: it glows this long before it fires, which is the warning |
| `lance_impact` | 20 impact | 0 to 500 | LANCE: how far one hit goes toward a stagger |
| `lance_push` | 14 m/s | 0 to 200 | LANCE: how hard a hit shoves the target |
| `rocket_count` | 4 | 1 to 24 | ROCKETS: how many at a time |
| `rocket_damage` | 44 armor | 0 to 1000 | ROCKETS: damage of each |
| `rocket_speed` | 190 m/s | 20 to 1000 | ROCKETS: top speed |
| `rocket_impact` | 8 impact | 0 to 500 | ROCKETS: how far each goes toward a stagger |

## kinds

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `army_more` | 15 % | 0 to 200 | MIXED ARMY: how much more its side can lose, as none of them has rockets. From the next restart |
| `fleet_less` | 10 % | 0 to 95 | MIXED ARMY: in open space it can lose this much less, as those are better than what they stand in for |
| `chatter_damage` | 12 armor | 0 to 500 | MACHINE GUN: damage of each round of a Drummer or a Skate |
| `chatter_speed` | 560 m/s | 50 to 3000 | MACHINE GUN: speed of a round |
| `chatter_gap` | 0.0667 s | 0.0167 to 1 | MACHINE GUN: from one round to the next |
| `chatter_spread` | 1 deg | 0 to 15 | MACHINE GUN: how far off its line a round can go |
| `chatter_impact` | 2 impact | 0 to 500 | MACHINE GUN: how far each goes toward a stagger |
| `chatter_push` | 1 m/s | 0 to 200 | MACHINE GUN: how hard each shoves the target |
| `wreck_push` | 40 m/s | 0 to 400 | WRECKS: how hard one that bursts throws those beside it |
| `drum_armor` | 170 armor | 10 to 5000 | DRUMMER: what it takes before it is destroyed |
| `drum_speed` | 26 m/s | 0 to 150 | DRUMMER: how fast it walks |
| `drum_range` | 150 m | 30 to 600 | DRUMMER: how far from its target it stands |
| `drum_windup` | 0.7 s | 0 to 3 | DRUMMER: its gun spins this long before the first round, which is the warning |
| `drum_rounds` | 40 | 1 to 200 | DRUMMER: rounds in one stream |
| `drum_reload` | 7 s | 0.2 to 30 | DRUMMER: from the start of one stream to the next. What is left after the stream is the time to hit back |
| `drum_turn` | 11 deg/s | 0 to 360 | DRUMMER: how fast the stream follows. Lower is easier to outrun |
| `drum_most` | 3 | 1 to 60 | DRUMMER: at most so many fire at the same target at a time |
| `drum_burst` | 340 armor | 0 to 2000 | DRUMMER: what its drum does to those of its side beside it when it is shot down |
| `drum_reach` | 38 m | 0 to 200 | DRUMMER: how far that reaches |
| `drum_fuse` | 0.2 s | 0.0167 to 2 | DRUMMER: how long after that the drum goes up |
| `stoke_armor` | 480 armor | 10 to 5000 | STOKER: what it takes before it is destroyed, while its guns don't glow |
| `stoke_speed` | 20 m/s | 0 to 150 | STOKER: how fast it walks |
| `stoke_range` | 210 m | 30 to 600 | STOKER: how far from its target it stands |
| `stoke_windup` | 1.5 s | 0.1 to 5 | STOKER: its guns glow this long before they fire, and one hit blows it up |
| `stoke_flash` | 0.3 s | 0 to 2 | STOKER: how long before that its aim stands still. This is the time to dodge |
| `stoke_reload` | 6.5 s | 0.2 to 30 | STOKER: from one time that it opens fire to the next |
| `stoke_most` | 2 | 1 to 60 | STOKER: at most so many have their guns glow for the same target |
| `stoke_damage` | 240 armor | 0 to 2000 | STOKER: damage of each of its two bolts |
| `stoke_bolt` | 560 m/s | 50 to 3000 | STOKER: speed of a bolt |
| `stoke_size` | 3 m | 0.5 to 12 | STOKER: half the width of a bolt |
| `stoke_blast` | 12 m | 0 to 80 | STOKER: how far a bolt reaches where it bursts |
| `stoke_impact` | 34 impact | 0 to 500 | STOKER: how far a bolt goes toward a stagger |
| `stoke_push` | 36 m/s | 0 to 200 | STOKER: how hard a bolt shoves the target |
| `stoke_spark` | 25 armor | 0 to 1000 | STOKER: a hit this hard sets off guns that glow |
| `stoke_burst` | 700 armor | 0 to 2000 | STOKER: what that does to those of its side beside it |
| `stoke_reach` | 46 m | 0 to 200 | STOKER: how far that reaches |
| `skate_armor` | 90 armor | 10 to 5000 | SKATE: what it takes before it is destroyed |
| `skate_speed` | 62 m/s | 0 to 300 | SKATE: how fast it circles |
| `skate_accel` | 120 m/s2 | 10 to 2000 | SKATE: how fast it gets to speed and turns |
| `skate_range` | 170 m | 30 to 600 | SKATE: how far from its target it circles |
| `skate_height` | 70 m | 0 to 300 | SKATE: and how high over it |
| `skate_windup` | 0.6 s | 0 to 3 | SKATE: from when its gun begins to spin to its dive, which is the warning |
| `skate_dive` | 100 m/s | 0 to 300 | SKATE: how fast it comes down, in a straight line |
| `skate_time` | 2 s | 0.1 to 10 | SKATE: how long it dives at most |
| `skate_rounds` | 22 | 1 to 200 | SKATE: rounds in one dive |
| `skate_reload` | 6 s | 0.2 to 30 | SKATE: from one dive to the next |
| `skate_turn` | 14 deg/s | 0 to 360 | SKATE: how fast the stream follows as it dives |
| `skate_burst` | 300 armor | 0 to 2000 | SKATE: what its wreck does to those of its side where it comes down |
| `skate_reach` | 26 m | 0 to 200 | SKATE: how far that reaches |
| `gar_armor` | 90 armor | 10 to 5000 | GARFISH: what it takes before it is destroyed |
| `gar_speed` | 105 m/s | 0 to 300 | GARFISH: how fast it darts |
| `gar_accel` | 360 m/s2 | 10 to 2000 | GARFISH: how fast it turns and stops |
| `gar_range` | 170 m | 30 to 600 | GARFISH: how far from its target it keeps |
| `gar_dart` | 0.7 s | 0.1 to 5 | GARFISH: how long it goes one way |
| `gar_windup` | 0.6 s | 0.1 to 3 | GARFISH: it stands still and glows this long before it fires. This is the time to hit it, and to dodge |
| `gar_reload` | 3 s | 0.2 to 30 | GARFISH: from one shot to the next |
| `gar_damage` | 120 armor | 0 to 2000 | GARFISH: damage |
| `gar_bolt` | 560 m/s | 50 to 3000 | GARFISH: speed of the bolt |
| `group_armor` | 460 armor | 10 to 5000 | GROUPER: what it takes before it is destroyed, from ahead |
| `group_behind` | 300 % | 100 to 1000 | GROUPER: what a hit from behind counts, where its tanks are |
| `group_speed` | 24 m/s | 0 to 300 | GROUPER: how fast it flies |
| `group_turn` | 32 deg/s | 0 to 3000 | GROUPER: how fast it turns. Lower is easier to get behind |
| `group_range` | 320 m | 30 to 900 | GROUPER: how far from its target it keeps |
| `group_windup` | 1.4 s | 0.1 to 5 | GROUPER: it glows this long before it fires, which is the warning |
| `group_flash` | 0.35 s | 0 to 2 | GROUPER: how long before that its aim stands still. This is the time to dodge |
| `group_reload` | 6 s | 0.2 to 30 | GROUPER: from one shot to the next |
| `group_most` | 2 | 1 to 60 | GROUPER: at most so many have their guns glow for the same target |
| `group_damage` | 440 armor | 0 to 2000 | GROUPER: damage |
| `group_bolt` | 760 m/s | 50 to 3000 | GROUPER: speed of the bolt |
| `group_size` | 4 m | 0.5 to 12 | GROUPER: half the width of the bolt |
| `group_blast` | 10 m | 0 to 80 | GROUPER: how far it reaches where it bursts |
| `group_impact` | 60 impact | 0 to 500 | GROUPER: how far it goes toward a stagger |
| `group_push` | 50 m/s | 0 to 200 | GROUPER: how hard it shoves the target |
| `group_burst` | 460 armor | 0 to 2000 | GROUPER: what its tanks do to those of its side beside it when it is shot down |
| `group_reach` | 60 m | 0 to 200 | GROUPER: how far that reaches |
| `group_fuse` | 0.35 s | 0.0167 to 2 | GROUPER: how long after that they go up |

## cover

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `cover_near` | 200 m | 20 to 900 | DEPTH: whoever is this near counts for how deep in it you are |
| `cover_foes` | 7 | 1 to 60 | DEPTH: so many more enemies than friends near you is as deep as it gets. A full mech counts for 3 |
| `cover_gap` | 1.6 s | 0 to 10 | LIGHT MECH: from one that aims at you to the next, at the edge. The others miss on purpose |
| `cover_deep_gap` | 0.4 s | 0 to 10 | LIGHT MECH: the same in the thick of it |
| `cover_easy` | 30 % | 0 to 100 | EASY: how much less deep in it you count as |
| `cover_hard` | 35 % | 0 to 100 | HARD: how much deeper in it you count as |
| `cover_two` | 12 % | 0 to 100 | TWO PEOPLE: how much more a side can lose that has both of them. What isn't aimed at them costs it more of the others. From the next battle |
| `troop_lag` | 80 % | 0 to 300 | LIGHT MECH: how far its shots can fall behind a full mech at boost speed, of the way it goes until they arrive. Twice as fast, twice that |

## mission

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `tank_burn` | 42 s | 0 to 300 | How long the tanks for the way in feed the afterburner. From the next restart |
| `goal_repair` | 900 armor | 0 to 20000 | What the player gets back for each goal reached |
| `target_repair` | 600 armor | 0 to 20000 | And for each thing destroyed that had to be |
| `gun_pace` | 100 % of normal | 10 to 500 | GUNS: how fast they take turns |
| `gun_warning` | 0.8 s | 0.1 to 5 | GUNS: how long a line follows its target before it stands still |
| `gun_holds` | 0.45 s | 0.05 to 3 | GUNS: how long it stands still before it burns. That is the time to get off it |
| `gun_impact` | 12 impact | 0 to 500 | GUNS: how far one hit goes toward a stagger |
| `gun_armor` | 240 armor | 10 to 20000 | GUNS: what one takes before it is destroyed |
| `needle_damage` | 170 armor | 0 to 5000 | NEEDLE: damage of its one beam |
| `scythe_damage` | 210 armor | 0 to 5000 | SCYTHE: damage of its sweeping beam |
| `rake_damage` | 140 armor | 0 to 5000 | RAKE: damage of each of its beams |
| `lamp_damage` | 500 armor | 0 to 5000 | THE LAMP: damage |
| `lamp_armor` | 2600 armor | 10 to 20000 | THE LAMP: what it takes |
| `generator_armor` | 1500 armor | 10 to 20000 | GENERATORS: what one takes |
| `drive_armor` | 1200 armor | 10 to 20000 | THE DRIVES: what one takes while it is open |
| `drive_burns` | 3.5 s | 0 to 20 | THE DRIVES: how long one burns, and is shut |
| `drive_opens` | 3.2 s | 0.1 to 20 | THE DRIVES: and how long it stands open after that |
| `plume_damage` | 420 armor/s | 0 to 5000 | THE DRIVES: what their fire does to whoever is in it |
| `chunk_damage` | 260 armor | 0 to 5000 | BURNING PIECES: what flying into one costs |
| `fall_time` | 170 s | 10 to 900 | THE FALL: how long there is for the drives |
| `head_gains` | 150 m/s | 0 to 300 | THE FALL: how fast its head comes nearer to whoever holds the great cannon |
| `last_fall` | 100 s | 10 to 900 | THE FALL: how long there is for the heart |
| `shot_charge` | 5.5 s | 0.2 to 20 | THE GREAT SHOT: how long it gathers |
| `shot_burn` | 2.2 s | 0.2 to 10 | THE GREAT SHOT: how long it burns |
| `heart_holds` | 1.2 s | 0.1 to 10 | THE HEART: how long it stands up to the great shot |
| `house_armor` | 700 armor | 1 to 20000 | HOUSES: what a low one takes |
| `gate_armor` | 900 armor | 1 to 20000 | GATE: what a leaf of it takes. A mech on its afterburner goes through |

## keep

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `dynamo_armor` | 420 armor | 10 to 20000 | DYNAMOS: what one takes with its shell up |
| `dynamo_shell` | 12 % | 0 to 100 | DYNAMOS: how much of a shot gets through the shell |
| `dynamo_hears` | 430 m | 50 to 2000 | DYNAMOS: how near somebody has to be for one to wake |
| `dynamo_gathers` | 1.7 s | 0.2 to 20 | DYNAMOS: how long one gathers before it strikes. That is the warning |
| `dynamo_reach` | 130 m | 10 to 1000 | DYNAMOS: how far that reaches, to every side |
| `dynamo_damage` | 320 armor | 0 to 5000 | DYNAMOS: what it does |
| `dynamo_opens` | 3.6 s | 0.2 to 30 | DYNAMOS: how long the shell is up after that |
| `dynamo_rests` | 1.8 s | 0 to 30 | DYNAMOS: how long it is shut before it gathers again |
| `lamp_rests` | 3.5 s | 0 to 60 | THE LAMP: from one beam to the next once it has nothing else left |
| `brace_armor` | 900 armor | 10 to 20000 | BRACES: what the foot of one takes. The lamp's beam burns through one |
| `hinge_armor` | 1200 armor | 10 to 20000 | THE HINGE: what the last thing that holds the lighthouse takes |

## blaze

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `duel_rival` | 80 % of normal | 1 to 500 | DUEL OF BLADES: what a hit does to the rival |
| `duel_player` | 80 % of normal | 1 to 500 | DUEL OF BLADES: what a hit does to the player |
| `duel_windup` | 0.4 s | 0.05 to 2 | DUEL OF BLADES: how long the rival winds up. That is the warning |
| `hall_time` | 50 s | 5 to 600 | BURNING SHIP: how long a hall holds if nobody has lost enough before that |
| `last_hall_time` | 85 s | 10 to 600 | BURNING SHIP: and the last one, which is all the time there is |
| `front_waits` | 1.2 s | 0 to 20 | WALL OF FIRE: how long it waits once a hall goes |
| `front_speed` | 72 m/s | 5 to 400 | WALL OF FIRE: how fast it comes |
| `front_burn` | 420 armor/s | 0 to 20000 | WALL OF FIRE: what it does to whoever is in it |
| `ring_burn` | 180 armor/s | 0 to 20000 | RING OF FIRE: the same for the last hall |
| `vent_burn` | 150 armor/s | 0 to 20000 | ENGINES: what the fire from the deck does |
| `well_burn` | 200 armor | 0 to 20000 | THE WELL: what falling into it costs |
| `girder_damage` | 380 armor | 0 to 20000 | GIRDERS: what it costs to be under one |
| `girder_impact` | 100 impact | 0 to 500 | GIRDERS: how far that goes toward a stagger |
| `girder_armor` | 300 armor | 1 to 5000 | GIRDERS: what cuts through one that lies there |
| `girder_gap` | 3.2 s | 0.2 to 60 | GIRDERS: from one to the next, on average |
| `plate_gap` | 1.7 s | 0.1 to 60 | THE WELL: from one plate of its deck to the next, on average |

## gale

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `air_speed` | 44 m/s | 0 to 150 | THE BREACH: how fast the air carries whoever flies, far from the hole. Beside it, twice that |
| `air_feet` | 30 % of that | 0 to 100 | THE BREACH: and whoever has their feet on the ground |
| `air_weight` | 50 % | 0 to 100 | THE BREACH: how much of a difference tons make to that. 100 blows a mech of 200 tons half as far |
| `gust_adds` | 45 % | 0 to 200 | GUSTS: how much harder it blows in one |
| `air_out` | 7 s | 0.5 to 60 | OUTSIDE: how long the player has to get back in |
| `wreck_gap` | 0.55 s | 0.05 to 20 | WRECKAGE: from one piece to the next, at least. Up to twice that, and half of it in a gust |
| `wreck_damage` | 100 % of normal | 0 to 500 | WRECKAGE: what being struck by it costs |
| `tower_damage` | 300 armor | 0 to 5000 | THE TOWER: what being in its way costs |
| `lash_damage` | 260 armor | 0 to 5000 | CABLES: what one does to a full mech when it is cut and whips across the street |
| `breach_rival` | 80 % of normal | 1 to 500 | THE BREACH: what a hit does to the rival |
| `breach_player` | 50 % of normal | 1 to 500 | THE BREACH: what a hit does to the player |
| `anchor_armor` | 260 armor | 10 to 20000 | CABLES: what the anchor of one takes. One cut of the blade is more |
| `ram_armor` | 2000 armor | 10 to 20000 | RAMS: what one takes |

## launch

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `rocket_armor` | 10000 armor | 100 to 30000 | THE ROCKET: what its hull takes. From the next restart |
| `rocket_repair` | 1000 armor | 0 to 20000 | THE ROCKET: what it gets back for each goal reached |
| `rocket_share` | 60 % | 0 to 500 | THE ROCKET: how much of a light mech's damage gets through its hull |
| `siege_time` | 18 s | 5 to 120 | THE PAD: how long the siege guns have before the next attack |
| `raid_time` | 13 s | 5 to 120 | THE PAD: how long the raiders have |
| `torch_time` | 16 s | 6 to 120 | THE PAD: how long the beam from space has until the rocket is off |
| `light_time` | 5 s | 1 to 60 | THE ENGINES: how long they burn before the clamps let go |
| `chase_speed` | 330 m/s | 50 to 390 | THE CHASE: how fast the rocket gets until it is caught |
| `chase_slow` | 110 m/s | 10 to 390 | THE CHASE: how far it throttles back for whoever fell behind, once |
| `chase_again` | 14 s | 4 to 60 | THE CHASE: how long it does that for |
| `climb_time` | 18 s | 1 to 120 | THE CLIMB: how long until its boosters are nearly spent |
| `spent_time` | 11 s | 1 to 60 | THE CLIMB: how long there is to get above them |
| `breaker_armor` | 2200 armor | 10 to 20000 | SIEGE GUNS: what one takes |
| `breaker_damage` | 420 armor | 0 to 5000 | SIEGE GUNS: damage to a mech in their beam |
| `breaker_bite` | 950 armor | 0 to 20000 | SIEGE GUNS: what one beam takes off the rocket |
| `charge_weak` | 300 % of the usual | 100 to 1000 | SIEGE GUNS, RAIDERS, GUNSHIPS: damage to one that is about to shoot |
| `raider_armor` | 420 armor | 10 to 20000 | RAIDERS: what one takes |
| `raider_bite` | 650 armor | 0 to 20000 | RAIDERS: what one beam takes off the rocket |
| `spotter_armor` | 440 armor | 10 to 20000 | BEAM FROM SPACE: what the one takes that shows it the way |
| `torch_bite` | 3000 armor | 0 to 20000 | BEAM FROM SPACE: what it takes off the rocket if it gets there |
| `torch_damage` | 900 armor per s | 0 to 10000 | BEAM FROM SPACE: damage to a mech in it |
| `gunship_armor` | 740 armor | 10 to 20000 | GUNSHIPS: what one takes |
| `gunship_damage` | 210 armor | 0 to 5000 | GUNSHIPS: damage of their sweeping beam |
| `gunship_bite` | 120 armor | 0 to 20000 | GUNSHIPS: what one beam takes off the rocket |
| `backwash_damage` | 150 armor | 0 to 5000 | EXHAUST: what falling off the rocket costs. It throws you back up |

## stand

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `stand_charge` | 24 s | 5 to 120 | THE CHARGE: how long it goes on if nobody gets through |
| `stand_breaks` | 7 | 1 to 100 | THE CHARGE: how many of them the player has to break for it to be over sooner |
| `stand_crawl` | 26 m/s | 0 to 100 | CRAWLERS: how fast they wade in |
| `stand_mast` | 620 armor | 10 to 20000 | CRAWLERS: what the mast on one takes |
| `stand_cuts` | 2.5 % per s | 0 to 50 | CRAWLERS: what one takes off the cable once it is there |
| `stand_blast` | 160 armor | 0 to 5000 | CRAWLERS: damage to whoever is beside one that blows up |
| `stand_repair` | 350 armor | 0 to 20000 | CRAWLERS: what the player gets back for each |
| `stand_stay` | 700 armor | 10 to 20000 | SIEGE GUNS: what holds up the tower over one takes |
| `stand_bite` | 13 % | 0 to 100 | SIEGE GUNS: what one beam takes off the cable |
| `stand_line` | 26 s | 5 to 120 | THE LINE: how long it holds at most |
| `stand_slam` | 1600 armor | 0 to 5000 | THE FRIEND: what coming down beside somebody does to them |
| `stand_shared` | 40 % of normal | 1 to 500 | THE FRIEND: what a hit does to the player while there are two of them |
| `stand_waits` | 26 s | 5 to 300 | THE LIFT: how long until the cable starts to give |
| `stand_frays` | 2.5 % per s | 0 to 50 | THE LIFT: how fast it does |

## white

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `white_shelf` | 40 armor | 1 to 5000 | SNOW ON THE FRONTS: what it takes to break it off |
| `white_slide` | 240 armor | 0 to 5000 | SNOW ON THE FRONTS: damage to a full mech under it |
| `white_cools` | 420 armor | 0 to 5000 | SNOW ON THE FRONTS: what it takes off Cinder, who is hot. It stops them for a moment as well |
| `white_guard` | 45 % of normal | 1 to 500 | CINDER: what a hit of theirs does to the player here |
| `white_bored` | 70 s | 5 to 600 | CINDER: how long until they let the player by anyway |
| `white_mark` | 13 m | 2 to 60 | THE THREE SHOTS: how near to the middle of the mark one has to be |
| `white_eye` | 1 s | 0.1 to 10 | SECOND SHOT: how long the eye is open. Longer on easy, shorter on hard |
| `white_holds` | 0.95 s | 0.1 to 10 | THIRD SHOT: how long the light stands still before it fires. Longer on easy, shorter on hard |
| `white_ring` | 190 armor | 0 to 5000 | THE SHIELD: damage of a ring that it lets go, right beside it |
| `white_light` | 420 armor | 0 to 5000 | THIRD SHOT: damage of the light when it fires |

## deep

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `deep_mine_armor` | 40 armor | 1 to 5000 | MINES: what it takes to set one off, or to open a cradle |
| `deep_mine` | 900 armor | 0 to 5000 | MINES: damage right beside one. It hurts everybody |
| `deep_mine_reach` | 46 m | 5 to 300 | MINES: how far that reaches, and how near another one has to be to go off as well |
| `deep_guard` | 60 % of normal | 1 to 500 | VIGIL: what a hit of theirs does to the player here |
| `deep_bored` | 75 s | 5 to 600 | VIGIL: how long until they let the player by anyway |
| `deep_speed` | 42 m/s | 5 to 200 | SUBMARINE: how fast it goes round with its lamps lit |
| `deep_dark_speed` | 50 m/s | 5 to 200 | SUBMARINE: and with its lamps out |
| `deep_run_speed` | 118 m/s | 20 to 300 | SUBMARINE: how fast it comes at the player |
| `deep_listens` | 10 s | 2 to 60 | SONAR: from one ring to the next. Longer on easy, shorter on hard |
| `deep_torpedo` | 420 armor | 0 to 5000 | TORPEDOES: damage of each |
| `deep_torpedo_reach` | 26 m | 1 to 200 | TORPEDOES: how far a burst reaches |
| `deep_torpedo_speed` | 88 m/s | 10 to 300 | TORPEDOES: how fast they run |
| `deep_charge` | 620 armor | 0 to 5000 | CHARGES: damage of each that falls from its belly |
| `deep_charge_reach` | 38 m | 1 to 200 | CHARGES: how far a burst reaches |
| `deep_ram` | 700 armor | 0 to 5000 | SUBMARINE: damage of its bow at speed |
| `deep_crush` | 60 armor | 0 to 1000 | THE TRENCH: what the weight of the water takes three times a second, deep in it |

## rend

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `rend_most` | 320 m/s | 110 to 600 | BLADE IN THE HULL: how fast it goes down the long line |
| `rend_round` | 260 m/s | 110 to 600 | BLADE IN THE HULL: how fast it goes round the neck |
| `rend_spine` | 98 % | 5 to 100 | BLADE IN THE HULL: how much of the line along the arm has to be cut |
| `rend_neck` | 60 % | 5 to 100 | BLADE IN THE HULL: how much of each line round the neck has to be. The rest tears |
| `chase_first` | 1.2 s | 0 to 20 | THE CHASE: how long the rival keeps ahead of whoever cuts before they strike |
| `chase_every` | 2.1 s | 0.2 to 20 | THE CHASE: and before each further strike. Longer on easy and normal |
| `station_rival` | 80 % of normal | 1 to 500 | DUEL ON THE STATION: what a hit does to the rival |
| `station_player` | 35 % of normal | 1 to 500 | DUEL ON THE STATION: what a hit does to the player |
| `station_spares` | 75 % of armor | 0 to 100 | DUEL ON THE STATION: what the rival keeps until the arm comes free |
| `wreck_rival` | 100 % of normal | 1 to 1000 | THE WRECK: what a hit does to the rival |
| `wreck_player` | 95 % of normal | 1 to 1000 | THE WRECK: what a hit does to the player |
| `wreck_spares` | 40 % of armor | 0 to 100 | THE WRECK: what the rival keeps until the first piece goes, and half of it until the second |
| `wreck_first` | 7.5 s | 1 to 60 | THE WRECK: how long until the first piece goes, and from there to the second |
| `wreck_time` | 120 s | 10 to 600 | THE WRECK: how long until the last of it goes |
| `wreck_hurts` | 420 armor | 0 to 5000 | THE WRECK: what being on a piece of it that goes costs |

## gnomon

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `gnomon_first` | 4.5 s | 1 to 60 | THE GNOMON: how long until it takes aim for the first time |
| `gnomon_rests` | 5.4 s | 1 to 60 | THE GNOMON: how long it rests after a shot |
| `gnomon_gathers` | 3.2 s | 0.5 to 20 | THE GNOMON: how long it gathers for the next one |
| `gnomon_holds` | 0.8 s | 0 to 5 | THE GNOMON: how much of that its aim stands still for |
| `gnomon_burns` | 1.2 s | 0.2 to 10 | THE GNOMON: how long it burns |
| `gnomon_hurts` | 30 % of armor | 0 to 100 | THE GNOMON: what a whole shot costs the player |
| `gnomon_rival` | 100 % of armor | 0 to 100 | THE GNOMON: what a whole shot costs the rival |
| `gnomon_wreck` | 2 shots | 1 to 20 | THE GNOMON: how many a large wreck keeps from somebody before it comes apart |
| `gnomon_duel` | 6 s | 1 to 60 | THE GNOMON: how long it rests during the duel |
| `gnomon_bore` | 10 s | 1 to 60 | THE GNOMON: how long it rests before the way down its barrel |
| `seat_time` | 45 s | 5 to 300 | AT THE GNOMON: how long until the ships fire |
| `seat_charge` | 2.6 s | 0.2 to 20 | AT THE GNOMON: how long the trigger is held for a full charge |
| `seat_burns` | 4.6 s | 0.5 to 20 | AT THE GNOMON: how long it burns, and can be dragged across the ships |

## giant

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `giant_speed` | 12 m/s | 0 to 60 | THE WALKING FORTRESS: how fast it walks on all of its spars |
| `giant_drags` | 5 m/s | 0 to 60 | THE WALKING FORTRESS: how fast it drags itself on, with half of them gone |
| `ankle_armor` | 900 armor | 10 to 20000 | THE WALKING FORTRESS: what the joint of a spar takes |
| `lock_armor` | 500 armor | 10 to 20000 | THE WALKING FORTRESS: what a lock of its hatch takes |
| `furnace_armor` | 2100 armor | 10 to 20000 | THE WALKING FORTRESS: what its furnace takes |
| `maw_burns` | 5.5 s | 1 to 30 | ITS MAIN GUN: how long it burns |
| `maw_speed` | 92 m/s | 10 to 400 | ITS MAIN GUN: how fast its beam runs after the player, the first time |
| `maw_damage` | 360 armor | 0 to 5000 | ITS MAIN GUN: what being in the beam costs |
| `giant_repair` | 100 armor | 0 to 20000 | THE WALKING FORTRESS: what the player gets back for each joint and each lock |
| `step_damage` | 300 armor | 0 to 5000 | ITS STEPS: what the ring that goes out from one does to whoever is on the ground, close by |
| `step_reach` | 150 m | 10 to 1000 | ITS STEPS: how far that ring goes |
| `step_crush` | 1100 armor | 0 to 10000 | ITS STEPS: what being under one costs |
| `heave_damage` | 260 armor | 0 to 5000 | SHAKING OFF: what it costs whoever stands on it when it heaves |
| `heave_reels` | 2 s | 0 to 10 | SHAKING OFF: how long whoever guards its hatch reels then |
| `spoke_damage` | 420 armor | 0 to 5000 | THE FURNACE: what one of its beams does |
| `giant_fuse` | 17 s | 2 to 120 | THE FURNACE: how long there is to get away once it is broken |

## drop

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `flak_damage` | 200 armor | 0 to 2000 | FLAK: what a burst does to whoever is in it |
| `flak_warning` | 2.1 s | 0.5 to 5 | FLAK: how long a burst can be seen coming |
| `shell_reach` | 96 m | 10 to 300 | THE SHELL: how far around it wrecks things when it strikes. A third more if it was left late |
| `wake_gap` | 6 s | 0.5 to 120 | THE GARRISON: from one row of light mechs that wakes up to the next |
| `lifter_armor` | 900 armor | 10 to 20000 | THE CARRIER: what one of its engines takes |
| `start_time` | 50 s | 5 to 600 | THE CARRIER: how long until it goes, whatever is left of it |

## survival

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `run_easy` | 28 % of normal | 1 to 200 | A RUN: what a hit does to the player in the first fight, on easy |
| `run_normal` | 34 % of normal | 1 to 200 | A RUN: the same on normal |
| `run_hard` | 36 % of normal | 1 to 200 | A RUN: the same on hard |
| `run_grows` | 3 % of normal | 0 to 50 | A RUN: how much more that is with every fight |
| `run_worn` | 90 % of its armor | 10 to 100 | A RUN: what a full mech has left in the first fight |
| `run_wears` | 2 % of its armor | 0 to 50 | A RUN: how much more that is with every fight |
| `run_rival` | 65 % of normal | 1 to 200 | A RUN: what a hit does to a rival who waits at the end of a leg |
| `run_mends` | 8 % of all armor | 0 to 100 | A RUN: what the player gets back for every fight that is won |
| `run_repair` | 45 % of all armor | 0 to 100 | A RUN: what a repair gives back, for whoever picks that |
| `run_hold` | 60 s | 5 to 600 | A RUN: how long a fight lasts that only has to be seen out. It gets longer from one rival to the next |
| `remora_heavy` | 4 % of all armor | 0 to 100 | REMORA: what a strike with the blade gives back that goes into a full mech |
| `remora_light` | 1.5 % of all armor | 0 to 100 | REMORA: and into a light one |
| `moray_near` | 120 m | 10 to 900 | MORAY, ARCHERFISH: nearer than this is close |
| `moray_far` | 250 m | 10 to 900 | MORAY, ARCHERFISH: further off than this is far |
| `moray_more` | 40 % more | 0 to 300 | MORAY, ARCHERFISH: how much harder a hit is from where it should come from |
| `moray_less` | 25 % less | 0 to 100 | MORAY, ARCHERFISH: and how much less from where it shouldn't |
| `slip_time` | 1.2 s | 0 to 10 | SLIPSTREAM: how long after a dash it lasts |
| `slip_more` | 50 % more | 0 to 300 | SLIPSTREAM: how much harder a shot hits then |
| `shrimp_reach` | 75 m | 0 to 300 | PISTOL SHRIMP: how far the air bursts around a launch |
| `shrimp_damage` | 320 armor | 0 to 2000 | PISTOL SHRIMP: what that does in the middle of it |
| `firetail_reach` | 180 % of the usual | 100 to 500 | FIRETAIL: how far the flame of the engines reaches |
| `firetail_burn` | 400 % of the usual | 100 to 1000 | FIRETAIL: how hot it is |
| `hammer_more` | 220 % of the usual | 100 to 1000 | HAMMERHEAD: what running into somebody does to them |
| `charge_reach` | 60 m | 0 to 300 | DEPTH CHARGE: how far that which goes up reaches |
| `charge_damage` | 260 armor | 0 to 2000 | DEPTH CHARGE: what it does in the middle of it |
| `cold_loads` | 0.35 s | 0 to 10 | COLD BLOOD: how much sooner every gun is loaded for a near miss |
| `cold_fills` | 14 energy | 0 to 200 | COLD BLOOD: what a near miss puts into the tank |
| `quake_speed` | 42 m/s | 0 to 300 | BREAKER: coming down at least this fast slams the ground |
| `quake_reach` | 80 m | 0 to 300 | BREAKER: how far that is felt |
| `quake_damage` | 300 armor | 0 to 2000 | BREAKER: what it does in the middle of it |
| `wind_armor` | 40 % of all armor | 1 to 100 | SECOND WIND: what it gets up again with |
| `corner_armor` | 35 % of all armor | 1 to 100 | CORNERED: with less than this left, every gun loads twice as fast |
| `husk_time` | 9 s | 0.5 to 60 | HUSK: after so long without a hit, the next one does nothing |
| `husk_least` | 40 armor | 0 to 2000 | HUSK: less than this isn't worth it |
| `mirror_more` | 150 % of what it was | 0 to 1000 | MIRROR SCALES: what a shot does that a parry sends back |

## plunge

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `plunge_open` | 75 % of normal | 1 to 500 | THE FALL: what a hit does to the rival while its needles are out and it stands there |
| `plunge_shut` | 18 % of normal | 1 to 500 | THE FALL: and at any other time |
| `plunge_softens` | 70 s | 5 to 300 | THE FALL: after how long with guns the heat has softened its shell so far that it counts as open at any time |
| `plunge_player` | 33 % of normal | 1 to 500 | THE FALL: what a hit does to the player while there are guns |
| `plunge_rival` | 80 % of normal | 1 to 500 | THE FALL: what a blade does to the rival once there are only blades |
| `plunge_blades` | 120 % of normal | 1 to 500 | THE FALL: and to the player |
| `plunge_parried` | 55 % of normal | 1 to 500 | THE FALL: what a blade does to the rival where strikes can be parried |
| `plunge_parries` | 60 % of normal | 1 to 500 | THE FALL: and to the player there |
| `plunge_mends` | 1000 armor | 0 to 20000 | THE FALL: what the player gets back once the guns are gone |
| `plunge_wears` | 150 % more | 0 to 500 | THE FALL: how much sooner a guard breaks once all of the air burns |
| `plunge_push` | 150 m/s2 | 0 to 1000 | THE FIRE AROUND THEM: how hard it presses back in whoever gets into it |
| `plunge_burn` | 60 armor/s | 0 to 20000 | THE FIRE AROUND THEM: what it does to whoever is deep in it |
| `pass_window` | 0.7 s | 0.05 to 1.6 | THE LAST PASS: how long before they meet a strike goes in |
| `pass_costs` | 260 armor | 0 to 5000 | THE LAST PASS: what it costs to have missed it. It never ends the player |

## goals

| Name | Default | Range | What it is |
| --- | --- | --- | --- |
| `relay_ring` | 55 m | 10 to 200 | A RELAY: whoever is this near it counts there |
| `relay_time` | 5 s | 0.5 to 60 | A RELAY: how long one full mech takes to make it its side's. Three light ones are as good as that, and with more it goes up to twice as fast |
| `goal_charge` | 50 s | 2 to 600 | THE SIEGE GUN: how long a side that holds one relay more than the other takes to call it down. With two more it is half of that |
| `goal_comes` | 4 s | 0.5 to 30 | THE SIEGE GUN: how long it takes to come down |
| `goal_aims` | 30 s | 2 to 300 | THE SIEGE GUN: how long there is to break it before it fires |
| `goal_field` | 42 m | 20 to 150 | ITS FIELD: this far around it nothing of the other side's gets in that was fired from outside. Half as far again in open space |
| `goal_cell` | 200 armor | 5 to 5000 | ITS CELLS: what each of the three takes |
| `goal_light` | 35 % of normal | 0 to 500 | ITS CELLS: what light mechs do to one |
| `goal_worth` | 40 strength | 0 to 1000 | THE SIEGE GUN: what its shot costs the other side |
| `goal_lost` | 5 strength | 0 to 1000 | THE SIEGE GUN: what losing it costs its own side |
| `goal_strength` | 40 % more | 0 to 500 | A BATTLE WITH THAT: how much more each side can lose |
