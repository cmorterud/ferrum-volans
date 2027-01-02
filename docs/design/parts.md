# Every part and weapon

This list is written by `python3 scripts/design_numbers.py` from the catalog in the code. Don't edit it by hand.
[Chapter 6](06-mechs.md) says how parts work together. An item without changes has the numbers in [the list of numbers](numbers.md).
The others multiply some of those (×) or add to them (+). A weapon's changes are for that weapon only.

Items marked *put away* are so much like another that the hangar no longer offers them, but old designs and some rivals wear them.

## Head

| Name | Tons | In words | Changes |
| --- | --- | --- | --- |
| Watchman | 3 | Sees well enough at any range | none |
| Lookout | 4 | Hold your aim on somebody and its visor drops: it locks from twice as far and shots fly true. A dash throws it up again | `visor_range` ×2, `visor_spread` ×0.35, `lock_time` ×0.7, `lock_cone` ×0.75 |
| Anchorite *(put away)* | 7 | A thick hood with one slit: hard to daze, and it sees far, but it is slow to find a target | `stagger_limit` ×1.12, `lock_range` ×1.2, `lock_time` ×1.25 |
| Masthead | 8 | A battleship's conning tower with a range finder: it locks from the horizon, in its own time | `lock_range` ×1.5, `lock_cone` ×1.1, `lock_time` ×1.2 |
| Gimlet | 5 | Eyes on stalks that see to all sides at once: whatever comes near is locked before it knows | `lock_cone` ×1.7, `lock_time` ×0.65, `lock_range` ×0.7 |
| Ocelli *(put away)* | 4 | A ring of small eyes without a face: it sees all round and locks at once, but not far | `lock_cone` ×2, `lock_time` ×0.6, `lock_range` ×0.75 |
| Lorgnette | 3 | One great lens held up to a narrow face: it has whoever is straight ahead at once, and nobody else | `lock_time` ×0.5, `lock_cone` ×0.7, `lock_range` ×1.05 |
| Sou'wester *(put away)* | 4 | One good eye and one small one under a wide brim. It sees through any weather, a long way off, and takes its time | `lock_range` ×1.3, `lock_cone` ×1.2, `lock_time` ×1.15 |
| Diadem | 5 | A pale mask under an iron crown, and one level slit to look through. It doesn't flinch, and has you sooner than you would like | `lock_time` ×0.8, `lock_range` ×1.15, `stagger_limit` ×1.05, `lock_cone` ×0.85 |
| Cowl | 6 | A bowed head under an iron hood. It sees what is right before it and nothing else, and no blow makes it look up | `stagger_limit` ×1.15, `lock_cone` ×0.75, `lock_time` ×0.95 |
| Black cap | 5 | A narrow black helm with one red eye. It looks at one thing at a time, from very far away, and has made up its mind before you know | `lock_range` ×1.35, `lock_time` ×0.85, `lock_cone` ×0.65 |
| Armet | 6 | A shut helm with one slot across and one down. It sees a whole field, and is hard to put out of countenance | `lock_range` ×1.15, `lock_cone` ×1.15, `stagger_time` ×0.85, `lock_time` ×1.1 |
| Cresset | 4 | A low helm, swept back, with three slots in place of a face. It has you the moment it sees you, if you are near enough | `lock_time` ×0.8, `lock_range` ×0.88, `stagger_time` ×0.93 |
| Sallet | 6 | A small round helm that looks over a high collar. It is not easily startled, and sees who is coming from either side | `stagger_limit` ×1.1, `lock_cone` ×1.2, `lock_time` ×1.05 |

## Torso

| Name | Tons | In words | Changes |
| --- | --- | --- | --- |
| Cuirass | 24 | Even armor and an even tank | none |
| Rampart *(put away)* | 38 | Slabs of armor that take a beating before it staggers | `armor_max` ×1.22, `stagger_limit` ×1.25, `energy_max` ×0.9 |
| Crucible | 20 | Scales over a furnace. The hotter its engines, the wider they lift: then it is faster and refills sooner, and every hit hurts more | `energy_max` ×1.25, `regen_ground` ×1.1, `regen_boost` ×1.15, `regen_air` ×1.1, `quick_cooldown` ×0.85, `armor_max` ×0.96, `heat_cool` ×0.4, `scale_speed` +20, `scale_refill` +60, `scale_weak` +15 |
| Whorl *(put away)* | 36 | A round boiler of a hull: shots glance off, and its tank is deep but slow to fill | `armor_max` ×1.14, `energy_max` ×1.2, `stagger_limit` ×1.1, `regen_ground` ×0.85, `regen_boost` ×0.85 |
| Barbette | 42 | A dead ship's gun turret: walls of armor and a hoist that feeds shells faster, with little room for a tank | `armor_max` ×1.2, `energy_max` ×0.88, `shell_reload` ×0.92, `mortar_reload` ×0.92, `cluster_reload` ×0.92 |
| Hogback *(put away)* | 34 | Shells that slide over one another, from the neck down: it takes a beating and keeps coming | `armor_max` ×1.12, `stagger_limit` ×1.35, `energy_max` ×0.95 |
| Canopy | 21 | A slim body under a dome that catches the air: it sinks where others fall and fills its tank up there, behind thin armor | `gravity` ×0.7, `fall_speed` ×0.6, `regen_air` ×1.6, `energy_max` ×1.1, `armor_max` ×0.92, `stagger_limit` ×0.95 |
| Doublet *(put away)* | 19 | A narrow waist under a quilted chest: there is little of it to hit, and what is hit hurts, but it never runs short of breath | `energy_max` ×1.12, `regen_ground` ×1.15, `regen_boost` ×1.3, `regen_air` ×1.15, `turn_speed` ×1.15, `armor_max` ×0.96 |
| Keelson | 17 | A spine with ribs round it and a coal behind them. It bends where others break, and there isn't much of it to break | `stagger_limit` ×1.2, `turn_speed` ×1.2, `regen_ground` ×1.2, `armor_max` ×0.95 |
| Portcullis | 31 | Gates in its chest open on a pair of rotary cannons. Open, it takes more from every hit | `armor_max` ×0.9; the guns in its chest: `rotary_rounds` +34, `rotary_gap` ×0.4, `rotary_windup` ×1.25, `rotary_reload` ×4, `rotary_damage` ×0.65, `rotary_spread` ×2.2, `rotary_recoil` ×0.3 |
| Corselet | 27 | A breastplate like the bow of a ship over a narrow frame: hits slide off it to both sides, and it stands back up at once | `armor_max` ×1.05, `stagger_limit` ×1.08, `stagger_time` ×0.7, `energy_max` ×0.95 |
| Sackcloth | 34 | Plain plates laid over one another like a coat that is never taken off. It has been hit before | `armor_max` ×1.18, `stagger_limit` ×1.15, `regen_ground` ×0.9, `energy_max` ×0.95 |
| Tribunal | 25 | Tall black plates that rise into a collar when it braces, and it braces at once. Little of it is made to be hit | `brace_settle` ×0.7, `stagger_limit` ×1.08, `armor_max` ×0.97, `energy_max` ×1.05 |
| Tabard | 29 | A coat of plates with a brass row down the middle, worn shut. It takes a lot to throw whoever wears it, and longer to make them move | `armor_max` ×1.12, `stagger_limit` ×1.25, `energy_max` ×1.05, `boost_accel` ×0.92 |
| Athanor | 27 | Tiles over a fire that is fed with armor. The less of that is left the wider they lift: it runs faster, its tank refills sooner, and so does the arm that strikes | `armor_max` ×0.97, `ember_speed` +35, `ember_sooner` +80 |
| Gatehouse | 43 | Walls round a gun port, and little else. It takes more than any other hull does, and there was no room left for a big tank | `armor_max` ×1.2, `stagger_limit` ×1.15, `energy_max` ×0.86, `heavy_landing` ×1.2 |

## Arms

| Name | Tons | In words | Changes |
| --- | --- | --- | --- |
| Journeyman | 12 | Steady with anything | none |
| Stonemason | 18 | Two halves of a shield, at its sides while it moves. Stop, and they shut: a hit from ahead does half as much. It is slow to turn | `shield_takes` ×0.5, `turn_speed` ×0.6, `cannon_recoil` ×0.5, `rotary_recoil` ×0.5, `shell_recoil` ×0.5, `beam_recoil` ×0.5, `scatter_recoil` ×0.5, `cluster_recoil` ×0.5, `rail_recoil` ×0.5, `plasma_recoil` ×0.5 |
| Stevedore *(put away)* | 19 | A dock worker's arms: they swing a great beam round sooner, and brace it so that the mech still moves | `coil_turn` ×1.2, `beam_turn` ×1.2, `coil_brace` ×1.15, `beam_brace` ×1.15, `coil_recoil` ×0.6, `beam_recoil` ×0.6, `armor_max` ×1.03 |
| Bosun | 17 | Arms that pass ammunition: whatever sits on the shoulders is loaded again sooner | `missile_reload` ×0.86, `volley_reload` ×0.86, `mortar_reload` ×0.86, `drone_reload` ×0.86 |
| Pugilist *(put away)* | 18 | A boxer's arms: they draw a hammer's springs sooner, and shrug at the kick of what is fired close by | `hammer_draw` ×0.85, `hammer_reload` ×0.9, `scatter_recoil` ×0.4, `scatter_reload` ×0.9, `armor_max` ×1.04 |
| Palps *(put away)* | 12 | Long arms full of coils: lightning gathers in them sooner, they hold a little more energy, and there is less armor round it | `arc_reload` ×0.85, `arc_windup` ×0.85, `sting_windup` ×0.8, `sting_reload` ×0.92, `energy_max` ×1.04, `armor_max` ×0.97 |
| Braggart | 20 | One arm for a sword, as long as a leg and armored to the wrist, and an engine where the other would be. Its cuts come sooner, and its firebrand is out in a moment, burns longer and reaches farther | `crescent_windup` ×0.85, `crescent_reload` ×0.9, `blade_draw` ×0.6, `blade_time` ×1.3, `lunge_reach` ×1.2, `sweep_reach` ×1.2, `quick_speed` ×1.05 |
| Longshore | 17 | Too long and too thin, and used to hauling: they don't let go when it is shaken, guns kick them half as hard, and what they pull at comes | `stagger_limit` ×1.06, `cannon_recoil` ×0.5, `shell_recoil` ×0.5, `scatter_recoil` ×0.5, `harpoon_recoil` ×0.5, `harpoon_haul` ×1.2, `harpoon_reload` ×0.9, `scatter_reload` ×0.93 |
| Open hand | 13 | Long arms and bare hands, because it has never needed them: the spines on its back open sooner, and so does whatever is on its shoulders | `quill_windup` ×0.8, `quill_reload` ×0.92, `quill_few_reload` ×0.92, `missile_reload` ×0.92, `turn_speed` ×1.1 |
| Penance | 17 | Arms that have carried something heavy for a long time. A greatsword is up sooner in them, and a blade reaches further | `sword_windup` ×0.85, `sword_reload` ×0.88, `lunge_reach` ×1.1, `hammer_draw` ×0.9, `armor_max` ×1.03, `turn_speed` ×0.9 |
| Epaulets | 13 | Fringes on the shoulders and long brass cuffs. Whatever they strike with goes further out, and mortars come down sooner | `sword_reach` ×1.12, `mortar_fall` ×0.9, `mortar_reload` ×0.92, `lunge_reach` ×1.08, `armor_max` ×1.04, `turn_speed` ×0.95 |
| Brands | 12 | A pipe with a fire in it, and tiles round that. Whatever they swing goes further, and is ready again sooner | `sword_speed` ×1.12, `sword_reload` ×0.85, `lunge_reach` ×1.12, `volley_reload` ×0.92, `turn_speed` ×1.06, `armor_max` ×0.98 |
| Wardens | 19 | Arms as thick as gateposts. Whatever shield they hold is whole again sooner, and they are armor themselves | `guard_mends` ×0.8, `guard_gone` ×0.8, `ward_reload` ×0.88, `armor_max` ×1.05 |
| Bailiff | 14 | Long arms that can hold a gun longer than their mech at the end of one hand. A rail gun is loaded sooner in them and swings to its target faster | `rail_reload` ×0.9, `rail_turn` ×1.15, `rifle_reload` ×0.92, `brace_settle` ×0.85, `lock_time` ×0.95 |

## Legs

| Name | Tons | In words | Changes |
| --- | --- | --- | --- |
| Strider | 28 | Walks, jumps and lands without fuss | none |
| Buttress | 40 | Let go of the stick and its calves fly open: it stops in half the distance, and a jump straight out of a hard stop goes higher | `stop_brake` ×2.3, `stop_jump` ×1.6, `armor_max` ×1.1, `stagger_limit` ×1.15, `heavy_landing` ×1.7, `jump_speed` ×0.9 |
| Heron *(put away)* | 21 | Long and light, for leaping and climbing | `jump_speed` ×1.3, `climb_speed` ×1.2, `climb_drain` ×0.75, `walk_speed` ×1.3, `armor_max` ×0.92 |
| Trestle | 46 | Four legs: guns hardly push it and it steps over ledges, but it is slow to turn, jump and climb | `cannon_recoil` ×0.35, `rotary_recoil` ×0.35, `shell_recoil` ×0.35, `beam_recoil` ×0.35, `scatter_recoil` ×0.35, `cluster_recoil` ×0.35, `stagger_limit` ×1.3, `ground_brake` ×1.8, `heavy_landing` ×1.6, `step_height` ×1.4, `walk_speed` ×1.15, `walk_accel` ×1.3, `jump_speed` ×0.7, `climb_speed` ×0.8, `climb_drain` ×1.25, `turn_speed` ×0.8 |
| Pedestal *(put away)* | 44 | Piers to stand on under anything: the most armor of all legs, and the slowest walk | `armor_max` ×1.16, `stagger_limit` ×1.25, `heavy_landing` ×1.6, `walk_speed` ×0.8, `jump_speed` ×0.8, `ground_brake` ×1.3 |
| Outrigger *(put away)* | 50 | Four long legs with their knees up: hardly any gun moves it and it steps over low walls, but it turns and jumps like a ship | `cannon_recoil` ×0.25, `rotary_recoil` ×0.25, `shell_recoil` ×0.25, `beam_recoil` ×0.25, `scatter_recoil` ×0.25, `cluster_recoil` ×0.25, `stagger_limit` ×1.3, `ground_brake` ×1.8, `heavy_landing` ×1.5, `step_height` ×1.8, `walk_speed` ×1.35, `walk_accel` ×1.3, `jump_speed` ×0.65, `climb_speed` ×0.8, `climb_drain` ×1.25, `turn_speed` ×0.75 |
| Hobnail *(put away)* | 36 | Short, thick legs with cleats, and a tail to lean on: quick off the mark and hard to push over, but they hardly climb | `boost_accel` ×1.15, `walk_accel` ×1.3, `ground_brake` ×1.6, `stagger_limit` ×1.1, `armor_max` ×1.05, `climb_speed` ×0.8, `jump_speed` ×0.9 |
| Pendant | 18 | Blades that never touch the ground: it hangs over it, glides on when others stop, and stays in the air for next to nothing | `hover_drain` ×0.2, `climb_drain` ×0.6, `air_boost_drain` ×0.4, `walk_speed` ×1.8, `ground_brake` ×0.55, `landing_time` ×0.2, `armor_max` ×0.94 |
| Fleche *(put away)* | 22 | Long springs on the points of its toes: it leaps off the mark and stops as short, but a hard hit sits it down | `boost_accel` ×1.3, `ground_brake` ×1.5, `jump_speed` ×1.25, `landing_time` ×0.5, `turn_speed` ×1.1, `stagger_limit` ×0.94, `armor_max` ×0.96 |
| Wader | 21 | The legs of a wading bird: high, thin and sudden. It is up and away before anybody has seen it bend them | `jump_speed` ×1.4, `boost_accel` ×1.2, `climb_speed` ×1.1, `landing_time` ×0.6, `stagger_limit` ×0.94, `armor_max` ×0.96 |
| Procession | 30 | The legs of somebody who has never had to hurry: long, level strides that cover ground, and a poor jump | `walk_speed` ×2.2, `walk_accel` ×1.3, `boost_speed` ×1.04, `heavy_landing` ×1.3, `jump_speed` ×0.85 |
| Pilgrim | 33 | Heavy feet under the skirts of a coat. They have come a long way on the ground, and nothing stops them on it | `walk_speed` ×1.6, `walk_accel` ×1.4, `armor_max` ×1.05, `stagger_limit` ×1.15, `boost_speed` ×0.96, `climb_speed` ×0.88 |
| Parade | 25 | High boots under a long coat, always in step. They walk fast and never stumble, and don't care to be hurried | `walk_speed` ×1.5, `armor_max` ×1.05, `heavy_landing` ×1.25, `stagger_limit` ×1.08, `boost_speed` ×0.97 |
| Ashwalk | 22 | Long legs in a scorched coat, made to run and nothing else. They are off at once, and don't like to land | `boost_speed` ×1.07, `boost_accel` ×1.2, `walk_speed` ×1.3, `armor_max` ×0.95, `heavy_landing` ×0.9 |
| Footings | 38 | Legs like the piers of a bridge. Little moves them, not even their own mech when it wants to be quick | `armor_max` ×1.1, `stagger_limit` ×1.2, `boost_speed` ×0.94, `walk_speed` ×1.5, `walk_accel` ×1.3, `jump_speed` ×0.9 |
| Gown | 29 | Long legs behind long black plates that hang down to the ground. They stand and they stride, and have never been seen to run | `walk_speed` ×1.9, `walk_accel` ×1.3, `brace_speed` ×1.4, `stagger_time` ×0.85, `jump_speed` ×0.9 |

## Engines

| Name | Tons | In words | Changes |
| --- | --- | --- | --- |
| Tradewind | 18 | Strong at everything | none |
| Thunderhead | 25 | Fins that burst open with the afterburner: it steers in it as others do in a dash, but it is slow off the mark | `burn_turn` ×2.2, `burn_speed` ×1.1, `burn_accel` ×1.2, `boost_spool` ×1.5, `boost_accel` ×0.9 |
| Dragonfly *(put away)* | 14 | Dashes come sooner, cost less and turn tighter, and the afterburner is shorter | `quick_cooldown` ×0.7, `quick_cost` ×0.8, `dash_drain` ×0.8, `dash_turn` ×1.3, `boost_spool` ×0.7, `burn_speed` ×0.88, `burn_time` ×0.8 |
| Bellows *(put away)* | 22 | Low on the sides, they breathe deep: strong lift and a cheap climb, a modest top speed | `climb_speed` ×1.25, `climb_accel` ×1.2, `climb_drain` ×0.75, `boost_accel` ×1.15, `boost_speed` ×0.95, `burn_speed` ×0.95 |
| Stokehold | 26 | Two ship's furnaces under funnels: slow to answer a dash, but they burn long and fill the tank quickly | `regen_ground` ×1.2, `regen_boost` ×1.2, `burn_time` ×1.25, `boost_accel` ×1.1, `quick_cooldown` ×1.15 |
| Catapult | 22 | Square ducts that only know straight ahead: a dash like a kick, and soon the next, but they burn dirty in the air | `quick_speed` ×1.1, `quick_cooldown` ×0.85, `dash_speed` ×1.08, `dash_turn` ×0.8, `climb_drain` ×1.2, `regen_air` ×0.85 |
| Siphon | 17 | It draws in and lets go, like something that swims: strong upward and in the air, slow to get going on the ground | `climb_speed` ×1.25, `climb_accel` ×1.2, `air_accel` ×1.2, `boost_accel` ×0.88, `quick_speed` ×1.05, `quick_cooldown` ×1.1 |
| Coattails | 16 | Two long tails of small jets that throw it aside as if somebody had pulled: dash after dash, and little for going up | `quick_cooldown` ×0.72, `quick_cost` ×0.85, `dash_drain` ×0.85, `dash_turn` ×1.25, `boost_speed` ×1.03, `climb_speed` ×0.85, `climb_drain` ×1.15 |
| Snuffer *(put away)* | 14 | Hoods over the flames, like the cap that puts out a candle: little to see, little to spare, and it hardly drinks | `dash_drain` ×0.8, `quick_cost` ×0.8, `climb_drain` ×0.8, `regen_boost` ×1.2, `burn_speed` ×0.94 |
| Regalia | 21 | Two slim engines between tall plates. They fill the tank quickly on the move, but they never hurry a dash or a launch | `regen_boost` ×1.2, `boost_accel` ×1.1, `quick_speed` ×0.95, `burn_charge_time` ×1.15 |
| Censer | 20 | Two slow fires behind iron lattice. They smoulder, and give all they have straight ahead: a dash that goes on and on | `dash_speed` ×1.1, `dash_drain` ×0.8, `dash_turn` ×0.75, `boost_accel` ×1.1, `quick_cooldown` ×1.15, `climb_drain` ×1.15 |
| Cortege | 16 | A slim pair that keeps an even pace. They burn for a long time, and are slow to dash | `burn_time` ×1.3, `climb_drain` ×0.85, `regen_boost` ×1.12, `quick_cooldown` ×1.15 |
| Flue | 15 | Two long pipes along the spine, burnt blue. They draw hard: a dash is soon ready again, but in the air the tank fills slowly | `quick_cooldown` ×0.8, `quick_speed` ×1.05, `regen_air` ×0.8 |
| Curfew | 21 | Two banked fires in square chimneys. They never blaze up and never go out: the tank fills fast, whatever else is going on | `regen_ground` ×1.15, `regen_boost` ×1.15, `regen_air` ×1.1, `boost_accel` ×0.94, `quick_speed` ×0.95 |
| Adjournment | 18 | Four slim vents that hold a full tank ready and hardly ever need it. When it does leave, it leaves at once | `energy_max` ×1.12, `quick_speed` ×1.08, `quick_cooldown` ×1.1, `regen_boost` ×0.92 |

## Weapons for one hand

| Name | Tons | In words | Fires | Changes |
| --- | --- | --- | --- | --- |
| Sunspear | 6 | Laser cannon: a glow, a flash, and one fast, heavy bolt | cannon | none |
| Daybreaker | 12 | Siege laser: a long glow, then a bolt that nearly staggers by itself | cannon | `cannon_damage` ×1.65, `cannon_impact` ×2.1, `cannon_push` ×1.8, `cannon_recoil` ×2.2, `cannon_reload` ×2.2, `cannon_windup` ×2, `cannon_speed` ×1.2 |
| Breakwater | 5 | Plasma cannon: it gathers for half a second, then one heavy bolt goes off and bursts where it lands | plasma | none |
| Landslide | 9 | Great plasma cannon: gathers for a whole second, then a bolt as wide as a house that hurts everything around it | plasma | `plasma_windup` ×1.9, `plasma_reload` ×2, `plasma_size` ×2, `plasma_damage` ×2.4, `plasma_impact` ×2.1, `plasma_push` ×2.5, `plasma_recoil` ×2, `plasma_blast` ×2.5 |
| Millstone | 9 | Rotary cannon: spins up, then pours out heavy rounds for as long as you hold it. The stream is slow to swing after whoever dashes across it | rotary | none |
| Bellringer | 10 | Heavy cannon: its barrel glows, and one great shell throws whatever it hits, and kicks as hard | shell | none |
| Thresher | 9 | Scatter cannon: its shutters open, it flashes, and out come fourteen heavy slugs at once. Brutal close by, and wasted past a hundred metres | scatter | none |
| Chandelier | 10 | Its shell opens high over the target and rains burning bomblets, behind cover too | cluster | none |
| Floodgate | 9 | Hold it for a shield that swallows all fire from the front for up to three seconds, let go and it throws that back as one wave | ward | none |
| Stormglass | 8 | Lightning that leaps to your target and on to everybody near it. A dash at the right moment breaks it | arc | none |
| Loom | 9 | A comb of eight thin beams that sweeps once across, low over the ground. Hard to outrun, easy to jump over | fan | none |

## Weapons for both hands

| Name | Tons | In words | Fires | Changes |
| --- | --- | --- | --- | --- |
| Solstice | 18 | Beam cannon for both hands: hold it to charge, then sweep a great beam. The other trigger fires a quick bolt | beam and cannon | `cannon_damage` ×1.2, `cannon_reload` ×1.2, `cannon_impact` ×1.2 |
| Volute | 34 | A coil on the back and a cannon over the shoulder. Hold it to wind up a colossal beam, let go and it burns for as long as you wound it. The other trigger fires a heavy bolt | coil and cannon | `cannon_damage` ×1.5, `cannon_impact` ×1.5, `cannon_reload` ×1.7, `cannon_windup` ×1.5 |
| Epitaph | 36 | The three guns of a battleship, bolted to the chest. They fire one after another, each with a flash of its own and a shell as heavy as a truck. The other trigger empties grapeshot from the middle one | shell and scatter | `shell_count` +2, `shell_reload` ×2.5, `scatter_reload` ×1.5 |
| Haymaker | 26 | A hammer on a spring over each fist. Hold it to draw the springs, let go to leap at your target and hit it so hard that the air bursts. The other trigger empties the stub guns over the knuckles | hammer and scatter | `scatter_slugs` +2, `scatter_spread` ×1.3, `scatter_damage` ×0.8 |
| Medusa | 24 | Ten cables on a hoop, and a storm in them. Hold it, and lightning strikes at everybody who is near, all round, and harder at whoever is below. It strikes missiles and plasma out of the air too. The other trigger throws one great bolt | sting and arc | `arc_reload` ×1.05, `arc_damage` ×0.85 |
| Estoc | 18 | A sword as long as its mech. Hold it, and each cut flies on as an edge of light as wide as a street: a flat one, an upright one, and then both at once. They cut missiles and shells out of the air. The other trigger fires a quick bolt of plasma from the other sleeve | crescent and plasma | `plasma_windup` ×0.7, `plasma_damage` ×0.8, `plasma_reload` ×0.85 |
| Gaffer | 20 | A harpoon on a line. Hold it, and the reel hauls whoever is on the hook in to you, and then tears it out again. Stuck in a wall, it pulls you there. Only a dash snaps the line. The other trigger is a boat gun for whoever arrives | harpoon and scatter | `scatter_slugs` +2, `scatter_spread` ×1.4, `scatter_reload` ×1.15 |
| Entourage | 12 | Needles from the spines on its back. They stand round your target like an open fan, flash, and close in on it all at once. The other trigger sends four, two from each side, and sooner. The way out is toward you or away | quill and quill | none |
| Vow | 22 | A slab of a sword as long as its mech. You go along with every blow. One trigger sweeps it level, through everybody before you and beside you: they have to jump. The other brings it down, and the ground splits and runs on ahead: they have to step aside | greatsword and greatsword | none |
| Lychgate | 17 | A gun in the chest, and a shield in two halves before it. Hold that shut and nothing gets through, until it has taken too much. You can fire from behind it, but the seam opens for that from when the gun glows until just after the shot | shell and guard | `shell_reload` ×1.15, `shell_windup` ×1.3, `shell_flash` ×1.4, `shell_speed` ×1.35, `shell_damage` ×1.08, `shell_impact` ×1.15, `shell_blast` ×1.2, `guard_through` ×0, `guard_most` ×1.25, `guard_mends` ×1.3, `guard_fires` +1, `guard_gap` +0.35, `guard_stands` ×1.2, `guard_wide` +4 |
| Precedence | 12 | A lance longer than whoever carries it. One trigger is a thrust, and the other a long run with the point ahead. Both go straight, and the way out of either is to the side | greatsword and greatsword | `sword_kind` +2, `sword_windup` ×0.85, `sword_speed` ×1.15, `sword_reach` ×1.3, `sword_damage` ×0.95, `sword_cleave` ×1.2, `sword_impact` ×0.8, `sword_push` ×1.2, `sword_reload` ×0.75, `sword_guard` +20 |
| Misericords | 9 | Two long knives, one in each hand. One trigger is a lunge with the point ahead, and the way out of that is to the side. The other crosses them, level, and that is to be jumped over. They are up again at once, but stop nothing | greatsword and greatsword | `sword_kind` +1, `sword_windup` ×0.7, `sword_flash` ×1.1, `sword_speed` ×1.4, `sword_lunge` ×1.2, `sword_reach` ×0.75, `sword_damage` ×0.78, `sword_cleave` ×0.88, `sword_impact` ×0.5, `sword_push` ×0.5, `sword_reload` ×0.5, `sword_guard` +60 |
| Foregone | 15 | A rail gun longer than its mech, with two rounds in it. Hold it to charge, and one shot goes through walls and everybody behind them. The other trigger braces you: slow on your feet, but it charges twice as fast. After the second round it loads for a long time | rail and brace | `rail_rounds` +1, `rail_leads` +0.2, `rail_damage` ×1.12, `rail_impact` ×1.3, `rail_next` ×0.6, `rail_reload` ×1.1, `rail_charge` ×1.2, `rail_turn` ×0.85, `brace_sees` ×1.4 |
| Plumbline | 17 | Rail gun for both hands: hold it to charge, and one slug goes through walls and everybody behind them. The other trigger pours out rounds | rail and rotary | `rotary_rounds` -8, `rotary_reload` ×1.1 |

## Shoulders

| Name | Tons | In words | Fires | Changes |
| --- | --- | --- | --- | --- |
| Hailstorm | 4 | Sixteen missiles that arrive together | missile | none |
| Monsoon | 11 | Thirty-two missiles that fill the sky | missile | `missile_count` +16, `missile_gap` ×0.75, `missile_reload` ×1.5, `missile_damage` ×0.8, `missile_impact` ×0.7 |
| Hammerfall | 8 | Six great missiles, slower to arrive, that shake whatever they hit | missile | `missile_count` -10, `missile_gap` ×3, `missile_damage` ×2.9, `missile_impact` ×3.2, `missile_push` ×4, `missile_blast` ×2, `missile_speed` ×0.9 |
| Stampede | 10 | Forty rockets in four rolls of ten, with a flash before each. They don't home, and go where the target was headed | rocket | none |
| Carillon | 12 | Siege mortars: eight great shells fall on places that are marked a moment before | mortar | none |
| Litany | 11 | Three bells on each shoulder. They toll one after another, slowly, and what falls after each is heavy | mortar | `mortar_count` -2, `mortar_gap` ×2.6, `mortar_damage` ×1.5, `mortar_impact` ×1.2, `mortar_blast` ×1.15, `mortar_scatter` ×0.5 |
| Ensigns | 11 | Two standards that go up over the shoulders. Shells come down in two files, all the way to the target, and between them is a lane. While they are up, light mechs of yours near them load sooner | mortar | `mortar_count` +4, `mortar_ranks` +46, `mortar_scatter` ×3, `mortar_gap` ×0.6, `mortar_fall` ×0.95, `mortar_blast` ×0.85, `mortar_damage` ×1.1, `mortar_reload` ×0.75, `mortar_rally` +60 |
| Brazier | 8 | Embers from under the tiles of its shoulders: two rolls of ten, wide and hot, and soon ready again | rocket | `volley_count` ×0.5, `volley_rolls` -2, `volley_reload` ×0.75, `volley_damage` ×1.45, `volley_impact` ×1.3, `volley_spread` ×1.6, `volley_speed` ×0.85, `volley_blast` ×1.2 |
| Vespers | 12 | Two bells behind each shoulder. They ring almost at once, and four great shells come down round whoever it is for | mortar | `mortar_count` -4, `mortar_gap` ×0.5, `mortar_damage` ×1.65, `mortar_impact` ×1.2, `mortar_blast` ×1.25, `mortar_fall` ×1.15, `mortar_scatter` ×0.8, `mortar_reload` ×0.9 |
| Mantle | 6 | A black drape of plates over one shoulder and a high cap on the other. There is no weapon in it: it takes what would have hit you | bare | `armor_max` ×1.15, `stagger_limit` ×1.08 |
| Wolfpack | 9 | Six small jets that circle whoever you lock, line up, flash and fire as one. They can be shot down, or left behind | drone | none |
| Brood | 8 | Six small bells that drift after whoever you lock: slower than jets and easier to shoot, but they stay close, and for longer | drone | `drone_life` ×1.4, `drone_speed` ×0.88, `drone_circle` ×0.7, `drone_armor` ×0.8, `drone_reload` ×1.1 |
| Quiver | 5 | Six javelins, thrown one after another: few, but fast, and each as heavy as a truck | missile | `missile_count` -10, `missile_gap` ×4, `missile_damage` ×3.3, `missile_impact` ×3, `missile_push` ×3, `missile_speed` ×1.3, `missile_accel` ×1.6, `missile_turn` ×0.95, `missile_blast` ×0.7 |
| Vestment | 9 | Three plates over each shoulder, and under them ten missiles that come in pairs, a moment after one another | missile | `missile_count` -6, `missile_gap` ×3, `missile_damage` ×1.7, `missile_impact` ×1.5, `missile_reload` ×1.05, `missile_speed` ×1.05 |
| False light | 7 | A lamp that leaves its boom and hangs in the air. Whoever has you locked aims at that instead, and so do their missiles. Then it bursts in their eyes | lure | none |

## Fittings

| Name | Tons | In words | Changes |
| --- | --- | --- | --- |
| Flares | 3 | Fire themselves out of the back when missiles are fired at you, and draw most of them off | none |
| Gyros | 3 | Half the recoil, and back on its feet sooner after a hard landing | `cannon_recoil` ×0.5, `rotary_recoil` ×0.5, `shell_recoil` ×0.5, `beam_recoil` ×0.5, `scatter_recoil` ×0.5, `cluster_recoil` ×0.5, `rail_recoil` ×0.5, `landing_time` ×0.5, `heavy_landing` ×1.2 |
| Spare tank | 5 | A third more energy, and it comes back sooner in the air | `energy_max` ×1.35, `regen_air` ×1.15 |
| Range finder | 2 | Marks the place where your shots will meet the target, and locks in a wider cone | `lock_cone` ×1.4 |

## Cores

| Name | Tons | In words | Changes |
| --- | --- | --- | --- |
| Floodtide | 4 | For eight seconds its energy doesn't run dry, its engines burn white and push it a third faster, and its weapons load sooner | none |
| Broadside | 4 | Loads every weapon at once and fires all of them together | none |
| Molt | 3 | Throws off its outer armor in all directions, which stops missiles. From then on it is lighter, faster and easier to destroy | none |

## The ready-made mechs

Each of these mechs is made of parts of its own, which nobody else can wear.

### Seawall

| Part | Tons | In words | Changes |
| --- | --- | --- | --- |
| head | 4 | A visor under a brow like a parapet | none |
| torso | 34 | Square and thick: it stands where it is put | `energy_max` ×1.35 |
| arms | 13 | One for the gun, and one for the wall | none |
| legs | 27 | Broad feet and heavy knees | none |
| engines | 16 | Two plain engines that never surprise it | none |
| beam and guard | 6 | A beam cannon with a short charge on one arm: hold it and sweep the beam. On the other a wall. Raise it just before something hits, and it takes all of that | `beam_charge` ×0.45, `beam_burn` ×0.9, `beam_vent` ×0.35, `beam_size` ×1.8, `beam_turn` ×2.6, `beam_brace` ×1.4, `beam_recoil` ×0.5 |

### Groundswell

| Part | Tons | In words | Changes |
| --- | --- | --- | --- |
| head | 4 | A low turret with a slot | none |
| torso | 38 | Three charge cells across a back like a boiler | `armor_max` ×1.15, `stagger_limit` ×1.2, `heavy_landing` ×1.2, `energy_max` ×1.35 |
| arms | 14 | Thick enough to hold what they hold | none |
| legs | 30 | They dig in behind the heel when it fires | none |
| engines | 16 | Slow to push it, and never in a hurry | `walk_speed` ×0.89, `boost_speed` ×0.89, `quick_speed` ×0.89, `dash_speed` ×0.89, `burn_speed` ×0.89, `climb_speed` ×0.89, `climb_drain` ×0.84 |
| swell and brace | 8 | One cannon, longer than its mech. Hold it to charge and let go, and a beam far wider than you are tall burns away all that is in it. The other trigger digs you in: you stand still and it charges in half the time | `brace_speed` ×0, `brace_settle` ×0.6 |

### Carapace

| Part | Tons | In words | Changes |
| --- | --- | --- | --- |
| head | 4 | A blunt beak under a heavy brow | none |
| torso | 38 | Belly plates in front, and a shell behind that leaves it | `armor_max` ×1.15, `stagger_limit` ×1.2, `heavy_landing` ×1.2, `energy_max` ×1.35 |
| arms | 14 | One leads the shell, and one the gun | none |
| legs | 29 | Short and wide | none |
| engines | 16 | Tucked in under the shell | `walk_speed` ×0.89, `boost_speed` ×0.89, `quick_speed` ×0.89, `dash_speed` ×0.89, `burn_speed` ×0.89, `climb_speed` ×0.89, `climb_drain` ×0.84 |
| scatter and guard | 9 | A short, thick beam gun, and six plates that stand before you and stop everything until they have had enough. You can shoot from behind them | `scatter_light` +1, `guard_through` ×0, `guard_fires` +1, `guard_moment` ×0, `guard_most` ×0.65, `guard_bite` ×0.04, `guard_stands` +4.5, `guard_wide` +9, `guard_mends` ×3, `guard_gone` ×1.6 |

### Skipjack

| Part | Tons | In words | Changes |
| --- | --- | --- | --- |
| head | 3 | A pointed helm, swept back | none |
| torso | 26 | One pale keel, and little armor behind it | `armor_max` ×0.78, `energy_max` ×1.5, `quick_cost` ×0.85, `dash_drain` ×0.85 |
| arms | 11 | Quick to come up | none |
| legs | 24 | Long springs | none |
| engines | 20 | Most of what it is | `walk_speed` ×1.18, `boost_speed` ×1.18, `quick_speed` ×1.18, `dash_speed` ×1.18, `burn_speed` ×1.18, `climb_speed` ×1.18 |
| slug and guard | 6 | A long rifle: one slug for each pull of the trigger, six in the magazine. Leave it alone for a moment and there is a full one in it. The other arm has a small shield, soon up and soon gone | `shell_count` +5, `shell_gap` ×0.6, `shell_reload` ×0.9, `shell_windup` ×0, `shell_flash` ×0, `shell_speed` ×2.8, `shell_damage` ×0.11, `shell_impact` ×0.24, `shell_push` ×0.25, `shell_recoil` ×0.16, `shell_blast` ×0.35, `guard_most` ×0.35, `guard_gone` ×0.9 |

### Cloudburst

| Part | Tons | In words | Changes |
| --- | --- | --- | --- |
| head | 3 | Three upright slots between the racks | none |
| torso | 31 | Belts of rounds run down both sides of it | `energy_max` ×1.5 |
| arms | 17 | They are guns from the elbow on | none |
| legs | 26 | Planted wide against the recoil | none |
| engines | 15 | Enough to get it there | none |
| downpour and missile | 8 | A rotary cannon worn over each arm, both on one trigger. The hotter they get the faster they fire, but let them glow all through and they stop to cool. The other trigger empties both racks on its back: forty-eight missiles in three waves | `rotary_rounds` +84, `rotary_gap` ×0.4, `rotary_windup` ×0.7, `rotary_reload` ×0.7, `rotary_damage` ×0.48, `rotary_impact` ×0.4, `rotary_push` ×0.4, `rotary_recoil` ×0.3, `rotary_turn` ×1.1, `missile_count` +32, `missile_gap` ×0.5, `missile_reload` ×1.6, `missile_damage` ×0.55, `missile_impact` ×0.4 |

### Crosscurrent

| Part | Tons | In words | Changes |
| --- | --- | --- | --- |
| head | 3 | A head far wider than it is deep, with one slit from end to end | none |
| torso | 31 | A narrow waist between two reservoirs | `energy_max` ×1.35 |
| arms | 13 | A gun in each hand | none |
| legs | 27 | Set apart, to stand still between two beams | none |
| engines | 16 | Slim, and close to the back | none |
| twin and twin | 10 | A beam cannon in each hand, and a trigger for each. Pull both, and their beams join into one as wide as a mech. Then both are empty for a while | none |

### Marlin

| Part | Tons | In words | Changes |
| --- | --- | --- | --- |
| head | 3 | A helm that narrows to an edge | none |
| torso | 29 | Lean, with a long back | `energy_max` ×1.35 |
| arms | 12 | Long, and very steady | none |
| legs | 28 | As long as legs get | none |
| engines | 17 | Two long blades of engines | none |
| rifle and brace | 11 | One long beam rifle for both hands, thin and through everybody on its line. The other trigger steadies it: slower on your feet, you see further and hit far harder | `brace_sees` ×1.6 |

## The finished mechs

What nobody chose is the default of its slot, which is the first of each list above.

| Name | In words | Made of |
| --- | --- | --- |
| Ammonite | It winds up one colossal beam in the coil on its back. Watch the coil: once it glows all the way round, all of it comes out at once. | Anchorite, Whorl, Stevedore, Pedestal, Bellows, Volute, Hailstorm, Gyros, Flares |
| Avalanche | Everything falls at once: slugs up close, rockets in a roll. | Buttress, Dragonfly, Thresher, Stampede, Gyros, Flares, Broadside |
| Bellwether | It never needs to see you: great shells from above, and fire that rains behind cover. | Lookout, Rampart, Chandelier, Carillon, Bellringer, Range finder, Spare tank, Molt |
| Carapace | Six plates that leave its back and stand before it. Ready-made: every part is its own. | its own parts |
| Cinder | A furnace with two knives. It was never meant to come home, and nobody told it to stop. The less is left of it, the brighter it burns. | Cresset, Athanor, Brands, Ashwalk, Flue, Misericords, Brazier, Gyros, Flares |
| Cloudburst | Two gatling arms, and a barrage from both shoulders. Ready-made: every part is its own. | its own parts |
| Crosscurrent | A beam cannon in each hand, and a tank for each on its hips. Ready-made: every part is its own. | its own parts |
| Dray | Four legs under the two guns that kick the hardest. It doesn't dance: it walks up and stands its ground. | Rampart, Trestle, Bellringer, Hammerfall, Daybreaker |
| Falconer | Lets the pack hunt, and stands behind its shield while it does. | Sunspear, Wolfpack, Floodgate, Flares, Range finder, Molt |
| Fiddler | All sword arm. Where the other arm would be it has an engine, and nothing on it is as long as the blade. Its cuts fly on as edges of light: over the flat one, round the upright one, and then hope. | Lorgnette, Doublet, Braggart, Fleche, Coattails, Estoc, Quiver, Spare tank, Flares |
| Gatekeeper | Iron doors in its chest, and two rotary cannons behind them. It wants to be close. | Portcullis, Stonemason, Millstone, Monsoon, Bellringer, Flares, Gyros, Broadside |
| Groundswell | One cannon, longer than the mech that carries it. Ready-made: every part is its own. | its own parts |
| Gunsmith | Nothing but shells and casings. | Stonemason, Bellringer, Hammerfall, Millstone, Range finder, Gyros, Molt |
| Hermit | A crab that moved into the gun turret of a dead battleship. It has the ship's three guns, its siege mortars and its range finder, and it knows how to use them from very far away. | Masthead, Barbette, Bosun, Outrigger, Stokehold, Epitaph, Carillon, Range finder, Flares |
| Highwayman | Comes out of the dark at full burn, and is gone before the cloak has settled. | Lookout, Crucible, Thunderhead, Plumbline, Stampede, Spare tank, Range finder, Floodtide |
| Juggernaut | As heavy as it gets: slow to start, hard to stop, and every weapon the biggest of its kind. | Rampart, Stonemason, Buttress, Thunderhead, Daybreaker, Monsoon, Landslide, Flares, Gyros, Broadside |
| Kestrel | Light and restless: quick boosts one after another, and a drum of rounds on the way past. | Crucible, Heron, Dragonfly, Millstone, Flares, Spare tank, Molt |
| Lamplighter | One great beam cannon in both hands, and arms that can bear it. | Lookout, Stonemason, Solstice, Hammerfall, Gyros, Spare tank, Floodtide |
| Man-o'-War | A storm in a bell. It hangs in the air under a dome twelve metres wide, on legs that have never set foot on anything, and strikes at whatever its cables come near. Get out from under it. | Ocelli, Canopy, Palps, Pendant, Siphon, Medusa, Brood, Spare tank, Flares |
| Marlin | One long beam cannon for both hands. Ready-made: every part is its own. | its own parts |
| Marshal | A commander with a lance and two standards. It believes in order above all, and everything near it fights the better for it. | Armet, Tabard, Epaulets, Parade, Cortege, Precedence, Ensigns, Gyros, Range finder |
| Penitent | It once did something with that sword, and has sworn not to draw it again. So it comes with folded hands. In yours the sword is out from the start. | Cowl, Sackcloth, Penance, Pilgrim, Censer, Vow, Litany, Spare tank, Gyros |
| Portcrane | Whatever fell off the ships it used to unload, it wears. | Rampart, Stonemason, Buttress, Thunderhead, Bellringer, Carillon, Floodgate, Gyros, Flares, Molt |
| Seawall | The all-rounder: a beam cannon with a short charge on one arm and a wall on the other. Ready-made: every part is its own, and there is nothing to put on Q. | its own parts |
| Skipjack | The fast one: a gun that fires once for each pull, and a small shield. Ready-made: every part is its own. | its own parts |
| Standard | The default mech. What a design leaves out is as it is here. | Watchman, Cuirass, Journeyman, Strider, Tradewind, Sunspear, Hailstorm, Breakwater |
| Surveyor | A rail gun in both hands, eyes to aim it with, and little else. | Lookout, Stonemason, Plumbline, Hailstorm, Gyros, Range finder, Floodtide |
| Thumbsplitter | A shrimp that hits: hunched and humped, four engines on its back, and a hammer the size of a car on each arm. It has to come close to do anything with them, and once it has, whatever it was after flies. | Gimlet, Hogback, Pugilist, Hobnail, Catapult, Haymaker, Stampede, Gyros, Flares |
| Undertow | Takes everything you have from the front, gives it back, and is on you with the scatter cannon. | Rampart, Stonemason, Floodgate, Hammerfall, Thresher, Gyros, Spare tank, Broadside |
| Verdict | It believes that every shot must be deserved, and so it fires hardly any. The rifle is longer than the mech. | Black cap, Tribunal, Bailiff, Gown, Adjournment, Foregone, Mantle, Spare tank, Gyros |
| Vigil | It has stood where it stands for longer than anybody remembers, and it does not step back. Its shield is a gate, and the gun comes out through the seam. | Sallet, Gatehouse, Wardens, Footings, Curfew, Lychgate, Vespers, Spare tank, Gyros |
| Volans | The last flagship: a tall, still figure with fourteen spines round its back, and nothing in its hands. When the spines open it stands where it is, and so should nobody else. | Diadem, Corselet, Open hand, Procession, Regalia, Entourage, Vestment, Spare tank, Flares |
| Weathervane | Lightning in one hand, a fan of beams in the other: made for being outnumbered. | Heron, Stormglass, Stampede, Loom, Flares, Spare tank, Floodtide |
| Wrecklight | A hunter in a torn oilskin. Whoever looks for it finds the lamp on its boom, hung out where it isn't. Then the harpoon comes out from under the coat. | Sou'wester, Keelson, Longshore, Wader, Snuffer, Gaffer, False light, Spare tank, Gyros |

### What rivals fly

| Name | In words | Made of |
| --- | --- | --- |
| After You | Whatever you came in. These parts only stand in for yours. | the defaults |
| Same Again | The other way round. | Crucible, Breakwater, Monsoon, Sunspear, Flares |
| You First | Your own move, with an edge on it. | Lorgnette, Doublet, Braggart, Fleche, Coattails, Estoc, Monsoon, Spare tank, Flares |
| Ember | The tiles lie flat. One could think that it is cold. | Cresset, Athanor, Brands, Ashwalk, Flue, Misericords, Brazier, Gyros, Flares |
| Blaze | The second. It was put together from what they found. | Cresset, Athanor, Brands, Ashwalk, Flue, Misericords, Brazier, Gyros, Flares, Floodtide |
| White heat | There is more scorch than armor on it by now. | Cresset, Athanor, Brands, Ashwalk, Flue, Misericords, Brazier, Gyros, Flares, Molt |
| Nobody Home | You will hear it land. That is all you will hear. | Heron, Dragonfly, Bellringer, Stampede, Thresher, Gyros |
| Left a Light On | Lightning first, and then you know where it stood. | Crucible, Heron, Dragonfly, Stormglass, Hammerfall, Landslide, Spare tank |
| Under the Floor | Where you see the lamp, they are not. By the time you know where it is, it is where you are. | Sou'wester, Keelson, Longshore, Wader, Snuffer, Gaffer, False light, Spare tank, Gyros |
| Doorstop | Marrow's first: a door for a chest, and engines to throw it at people with. | Thunderhead, Bellringer, Stampede, Thresher, Gyros |
| No Door | What was left of it, without the door. Lighter, quicker, and in a worse mood. | Crucible, Heron, Thunderhead, Breakwater, Stampede, Thresher, Molt |
| Open House | The door is gone. What was behind it has two hammers. | Gimlet, Hogback, Pugilist, Hobnail, Catapult, Haymaker, Hammerfall, Gyros, Flares |
| On parade | Everything is polished. It has given this order many times before. | Armet, Tabard, Epaulets, Parade, Cortege, Precedence, Ensigns, Gyros, Range finder |
| At the gates | It has read the report on the last time, and has drawn its conclusions. | Armet, Tabard, Epaulets, Parade, Cortege, Precedence, Ensigns, Gyros, Flares, Broadside |
| The last order | There is nobody left to give orders to. It gives them anyway. | Armet, Tabard, Epaulets, Parade, Cortege, Precedence, Ensigns, Gyros, Flares, Molt |
| Never Down Long | It lands when it has to, and it hates that. | Crucible, Heron, Chandelier, Hailstorm, Millstone, Spare tank |
| Hard Rain | More of everything that falls. | Crucible, Heron, Dragonfly, Sunspear, Monsoon, Chandelier, Spare tank, Flares |
| No Ceiling | A storm that has hung there for days. Get out from under it. | Ocelli, Canopy, Palps, Pendant, Siphon, Medusa, Hammerfall, Gyros, Flares |
| Second Orbit | Odile Tarn's first: a long gun, good eyes, and room to go round. | Lookout, Stonemason, Dragonfly, Plumbline, Hailstorm, Range finder, Spare tank |
| Arm's Length | For those who came too close the last time: drones to keep them busy, and a fan to keep them off. | Lookout, Heron, Dragonfly, Sunspear, Wolfpack, Loom, Range finder, Flares |
| Far Side | The turret of a dead battleship on four legs, and enough missiles to keep its target busy between the shells. | Masthead, Barbette, Bosun, Outrigger, Stokehold, Epitaph, Monsoon, Range finder, Flares, Floodtide |
| The Long Wait | It walks. It has never been late. | Rampart, Stonemason, Buttress, Sunspear, Hailstorm, Floodgate, Gyros |
| Still Here | Four legs, because standing is what it does best. | Rampart, Stonemason, Trestle, Bellringer, Carillon, Floodgate, Flares |
| Last Grain | No shield any more, only patience: one great beam, wound up in the coil on its back while small jets keep watch. The sand is nearly through. | Anchorite, Whorl, Stevedore, Pedestal, Bellows, Volute, Wolfpack, Gyros, Flares, Broadside |
| Contrition | The coat is still whole, and so is every seal on the sword. It walks. | Cowl, Sackcloth, Penance, Pilgrim, Censer, Vow, Litany, Gyros, Flares, Molt |
| Confession | It has been here before, and the seals have been put back on by hand. | Cowl, Sackcloth, Penance, Pilgrim, Censer, Vow, Litany, Spare tank, Gyros, Floodtide |
| Satisfaction | What is left of the coat is scorched, and it has stopped counting what it owes. | Cowl, Sackcloth, Penance, Pilgrim, Censer, Vow, Litany, Spare tank, Flares, Broadside |
| Hearing | The plates are polished, and nobody has argued yet. | Black cap, Tribunal, Bailiff, Gown, Adjournment, Foregone, Mantle, Gyros, Flares, Molt |
| Appeal | The same case, a second time. It has not changed its mind. | Black cap, Tribunal, Bailiff, Gown, Adjournment, Foregone, Mantle, Spare tank, Gyros, Floodtide |
| Last instance | There is nobody left to ask. | Black cap, Tribunal, Bailiff, Gown, Adjournment, Foregone, Mantle, Spare tank, Flares, Broadside |
| First watch | The first watch of the night. Nothing has got past it yet. | Sallet, Gatehouse, Wardens, Footings, Curfew, Lychgate, Vespers, Gyros, Flares, Molt |
| Second watch | The second. It was not relieved. | Sallet, Gatehouse, Wardens, Footings, Curfew, Lychgate, Vespers, Spare tank, Gyros, Floodtide |
| Last watch | The hour before morning, which is the longest. | Sallet, Gatehouse, Wardens, Footings, Curfew, Lychgate, Vespers, Spare tank, Flares, Broadside |
| First Audience | It comes at a stride and with its spines shut. It has seen this before. | Diadem, Corselet, Open hand, Procession, Regalia, Entourage, Vestment, Gyros, Flares, Floodtide |
| Second Audience | The same mech, and it has kept the scars. It doesn't think it needs more than that. | Diadem, Corselet, Open hand, Procession, Regalia, Entourage, Vestment, Spare tank, Flares |
| Last Audience | Burned black, and in no more of a hurry than before. Once in a fight everything it has goes off together. | Diadem, Corselet, Open hand, Procession, Regalia, Entourage, Vestment, Spare tank, Gyros, Broadside |
