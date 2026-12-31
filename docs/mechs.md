# Mechs

The ready-made mechs, and every part of one that you build yourself. Back to the [README](../README.md).

## Build a mech

A mech is a part or weapon in each of eight slots, and room for two small fittings and a core. Heavier ones speed up, turn and stop slower, and hits shove them less.

Pick **Hangar** at the end of the list of mechs, which Tab opens from the menu, or △ (Y) on a gamepad: a second Tab goes on to the
hangar. Whatever you change there is what you fly from then on, and a pause leads straight back to it. It opens on the finished mechs, each with a word on
what it is like. Take one as it is, or as a start. What the mech has is on the left, and what could go there is on the right, each
with its kind and one line about it. Point at a choice to try it. Five bars show what it makes of the whole mech: armor, speed, dash,
energy and firepower. Under the list are the few things you would notice in a fight, better (green) and worse (red). F, or △ (Y) on a
gamepad, shows every number instead. T, or □ (X), narrows a long list to one type, such as light mechs or guns, and so does a click on it.
Click, Enter or ✕ (A) fits a choice. Parts that are only on some of the finished mechs aren't in the lists, but a mech that has one keeps
it, and you can take it off and put it back until you leave the hangar. Q and E, or the bumpers, go to the bot's mech.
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

There are `standard` (the default), `juggernaut`, `kestrel`, `gunsmith`, `lamplighter`, `dray`, `gatekeeper`, `avalanche`, `bellwether`, `surveyor`, `weathervane`, `falconer`, `undertow`, `highwayman`, `portcrane`, `ammonite`, `hermit`, `thumbsplitter`, `man_o_war`, `fiddler`, `wrecklight`, `volans`, `penitent`, `verdict`, `vigil`, `cinder` and `marshal`, in `designs/`. Copy one, change it, and give
the path of your file instead of a name.

`ammonite`, `hermit`, `thumbsplitter`, `man_o_war`, `fiddler`, `wrecklight`, `volans`, `penitent`, `verdict`, `vigil`, `cinder` and `marshal` are signature mechs: the pieces of each are its own, built around one idea. They can be flown as they are,
and their pieces go on any other mech too.

## The ready-made mechs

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

**Two guns take both hands.** Marlin's rifle takes half a second from the pull to the shot, and then the beam is there at once. A
faint line follows its target first. Then the rifle flashes, the line stands still and brightens, and two more close in on it from both
sides for 0.4 seconds. When they meet it fires, so a dash before that gets clear. Held steady it slows the mech to less than half, the
view narrows, and the shot goes farther and hits harder.
Groundswell's cannon charges for a little over two seconds, or half of that dug in. Let go, and after a flash its beam burns for 1.8
seconds. It turns after its target, but slowly. Let go sooner and the beam is thinner, shorter and weaker, and with less than a
quarter in it nothing comes. An afterburner puts it out, and so does a stagger. The flash tells you to dash: a step to the side is not
enough. The numbers are `rifle_*`, `swell_*` and `brace_*` in the tuning panel.

**No arm lies in a gun.** Seawall's rifle and Groundswell's cannon have a grip at their very end, and all the rest is ahead of the fist
(`end_grip` in `plates.py`). The rifle is carried level and clear of the knees, and leads the way in a launch (`BESIDE`, `DRAWN_UP` and
`SPEARHEAD` in `mech.rs`), and `holds.rs` says where both hands are on the cannon. The check in `clearance.rs` plays both mechs through
walks, dashes, launches and shots, and fails if any part of an arm gets into the gun. A mech on four legs carries its guns level over
its front knees, which come up where they would hang otherwise (`OVER_KNEES`), also while it fires (`LOWERS`), and great fists are
drawn back beside the hips instead of into the shoulders (`COCKED`). The same check plays Dray and Thumbsplitter for those.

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

`cargo test --release -p mech-sim --test weapons guard::lineup_table -- --ignored --nocapture` has bots fight with all of them.

These work in the file of a design, but the hangar doesn't offer them, since each is much like another one. You get them with a finished
mech that wears them: the heads `anchorite`, `ocelli` and `souwester`; the torsos `rampart`, `whorl`, `hogback` and `doublet`; the arms
`stevedore`, `pugilist` and `palps`; the legs `heron`, `pedestal`, `outrigger`, `hobnail` and `fleche`; and the engines `dragonfly`,
`bellows` and `snuffer`. The parts of [the aces](fighting.md) come to the hangar once you have beaten the one who wears them.

| Slot | Choices, the default first |
| --- | --- |
| `head` | `watchman`; `lookout` has a visor that drops once you hold your aim on somebody: then it locks from twice as far and shots spread less, but a dash throws it up again; `anchorite` is hard to daze and sees far, but is slow to lock; `masthead` locks from the farthest, in its own time; `ocelli` sees to all sides and locks soon, but not far; `gimlet` sees to all sides and locks at once, but not far; `lorgnette` has whoever is straight ahead at once, and nobody else; `souwester` sees far and wide, in its own time; `diadem` locks soon and from farther, in a narrower cone; `cowl` is hard to stagger, and sees only what is right ahead |
| `torso` | `cuirass`; `rampart` has more armor and less energy; `crucible` wears scales over a furnace, which lift as its engines run hot: then it is faster and refills sooner, but hits hurt more; `portcullis` has a pair of rotary cannons behind doors in its chest; `whorl` has more armor and a deeper tank that fills slowly; `barbette` is a battleship's turret, armored, with little room for a tank, and loads shells faster; `hogback` is a coat of sliding shells that takes a beating without a stagger; `canopy` is a dome that catches the air: it sinks slowly and fills the tank up there, but it is thin; `doublet` is slim and never short of breath, but thin; `keelson` is a spine and ribs that bend and don't break, and turn quickly, with little armor; `corselet` has a bow like a ship, and is soon over a stagger; `sackcloth` is a coat of plates, hard to stagger, that fills the tank a little slower |
| `arms` | `journeyman`; `stonemason` carries a shield in two halves, which shuts when you stand still and halves the damage from ahead, but it is slow to turn; `stevedore` swings great beams round sooner and keeps the mech moving under them; `bosun` loads the shoulders sooner; `pugilist` draws hammers sooner and fires scatter guns without a kick; `palps` gather lightning sooner; `braggart` is one sword arm and an engine: its firebrand is out sooner, burns longer and reaches farther; `longshore` hauls harder on a harpoon's line and takes the kick out of guns; `openhand` holds nothing: needles and missiles are ready sooner; `penance` raises a greatsword sooner, but turns slower |
| `legs` | `strider`; `buttress` opens its calves to stop in half the distance, and a jump right out of that goes higher; `heron` jumps and climbs; `trestle` has four legs, stands firm under the heaviest guns and steps over ledges, but jumps low and turns slowly; `pedestal` has the most armor and the slowest walk; `outrigger` has four long ones that no gun pushes back and that step over low walls, but turns and jumps like a ship; `hobnail` has cleats and a tail, is quick off the mark and hard to push over, but hardly climbs; `pendant` never touches the ground, glides on where others stop and stays in the air for next to nothing; `fleche` leaps off the mark and stops as short, but is easier to stagger; `wader` jumps highest of all and is off at once, on thin legs; `procession` strides twice as fast as others walk, but jumps low; `pilgrim` walks fast, is hard to push over, and climbs badly |
| `engines` | `tradewind`; `thunderhead` has the spines of a lionfish, which burst open with the afterburner: it steers in that as others do in a dash, but is slower off the mark; `dragonfly` for dashes; `bellows` lifts and climbs; `stokehold` burns long and fills the tank quickly, but is slow to dash again; `catapult` dashes hard and soon again, and burns dirty in the air; `siphon` is strong upward and in the air, and slow to get going on the ground; `coattails` dashes again and again, and climbs badly; `snuffer` has hoods over its flames and hardly drinks, but burns slower; `regalia` fills the tank quickly on the move, and takes its time with dashes and the afterburner; `censer` dashes harder and for longer, but hardly turns in it |
| `right_hand`, `left_hand` | Lasers `sunspear` and `daybreaker`, plasma `breakwater` and `landslide`, the rotary cannon `millstone`, the shell cannon `bellringer`, the scatter cannon `thresher`, `chandelier`, whose shell opens high up and rains bomblets, `stormglass`, which is lightning, `loom`, a fan of beams, and `floodgate`, a shield. By default `sunspear` and `breakwater`. The beam cannon `solstice` and the rail gun `plumbline` take both hands, and so do `volute`, the coil, `epitaph`, three great guns, `haymaker`, a pair of hammers, `medusa`, a storm on cables, `estoc`, a sword whose cuts fly on, `gaffer`, a harpoon on a line, `entourage`, fourteen spines that shoot needles, `vow`, a greatsword, and `foregone`, a rail gun with two rounds |
| `shoulders` | `hailstorm` with 16 missiles; `monsoon` with 32; `hammerfall` with 6 great ones; `stampede` with 40 rockets that don't home; `carillon` with 8 siege mortars; `wolfpack` with 6 drones; `brood` with 6 slower ones that stay closer, and for longer; `quiver` with 6 fast, heavy javelins; `falselight`, a decoy lamp; `vestment` with 10 heavy missiles in pairs; `litany` with 6 siege mortars that toll one after another; `vespers` with 4 heavy ones that come down together; `brazier` with 20 hot rockets in two bursts; `ensigns` with 12 shells in two files and a lane between them; `mantle`, which is only armor |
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

`foregone` is a rail gun longer than its mech, for both hands, with two rounds in it. It points at where your target will be when it
fires, so keeping on the same way is no way out, and a wall isn't either. The left hand's trigger braces you: you are slow then, and
it charges twice as fast. The second round can follow the first soon, and after that it loads for five seconds. `mantle`, which goes
on the shoulders, is no weapon at all but armor.

`lychgate` is a cannon in the chest behind a shield in two halves, for both hands. The left hand's trigger shuts the shield, and then
nothing from ahead gets through until it has taken too much. You can fire from behind it, but it opens for that from when the gun glows
until just after the shot (`guard_gap`), and stops nothing meanwhile.

`misericords` are two long knives, for both hands. The right hand's trigger is a stab at the end of a lunge, to be sidestepped, and the
left one's a cut with both of them, to be jumped over (`sword_kind`). They hit less hard than `vow` and are ready again in half the time. They go well with
`athanor`, a torso whose fire burns the brighter the more armor is gone: up to `ember_speed` percent faster, with a tank that refills
`ember_sooner` percent sooner, and the arms strike sooner as well.

`precedence` is a lance, for one hand but with both triggers. The right hand's is a thrust, the left one's a run of more than 100 m with the point
ahead, and both are sidestepped. `ensigns` are two standards that go up over the shoulders with every salvo: its shells come down in pairs along
both sides of the way to the target, `mortar_ranks` metres apart, the nearest first. While they are up, light mechs of the same side within `mortar_rally_reach`
metres load `mortar_rally` percent sooner.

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
