# Missions

The campaign, mission by mission. It tells what happens in them. Back to the [README](../README.md).

## The campaign

`cargo run --release -- --mission landfall` skips the menu and starts one, and so do `--mission perigee`,
`--mission flashover`, `--mission blowout`, `--mission liftoff`, `--mission aftershock`, `--mission breakaway`,
`--mission umbra`, `--mission freefall`, `--mission rearguard`, `--mission last-light` and the bonus missions, `--mission whiteout` and `--mission slackwater`. What to do is at the top of the screen, and orange marks show where. Every goal reached mends some of your armor. Once you are destroyed you can go on from
the last goal, or start over.

What a mission is about is told over the radio while you fly: a line or two at a time under the middle of the screen, with the
emblem of whoever says it. There is nothing to press. A line waits until there is nothing to dodge, and one that is there makes
way at once if something comes. If you lose and go on, you don't hear it all again. The settings have how large the words are and how loud the radio is.

How hard it is stands beside Launch, and in the pause. On **easy** what hits you does much less than on **normal**, on **hard** it
does more, and the rival plays on that level. In breakaway the level is only how well the rival plays. How much of a hit counts on each
level is `counts` in a mission's `Plan`. It goes up from the first mission to the last, so that the campaign gets harder as it goes on;
`tests/missions/campaign.rs` measures that.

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
  firebrand, which never goes out in here. The view follows your rival, so that your blade is between you and theirs. Parry
  what they strike with, and lunge while they reel, or step round them after they have struck, when they don't turn for a moment.
  Each time they are down by a quarter, or once the time is up, the hall goes: get through the door before the fire does. Girders come down where the sparks fall, the deck drops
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
- **breakaway**: the Halyard is a space station with an arm almost four kilometres long, and Anneke Twice is waiting on it.
  You come in at full speed with the firebrand out. Anywhere within about 180 metres of the lit line on the hull the metal
  pulls the blade in by itself, lights the engines and takes you along: down the arm's back, over its edge, along its side
  and under its belly, in about twelve seconds. It cuts a trench that glows behind you, and puts out the guns beside it.
  Before the three bends there are arrows: look or push where they point to keep your speed. If you don't, you go round
  slowly, but you never lose the line. Anneke flies ahead of you with a blade of their own and strikes every few seconds.
  Parry that and they tumble along beside you, open for a lunge. Whatever throws you off the line, the blade takes hold again
  by itself, and what is cut stays cut. Jump to get loose. Then cut the neck that holds the arm: it takes you round all four
  sides in one go. The arm breaks off and drifts away from the station with both of you on it, and that is where the duel
  ends. It goes to pieces from its crown on, the first two pieces within fifteen seconds and one every eighteen after that,
  and whoever is still on one that goes is hurt. With the first of them it rolls over, and the planet is above you. The
  firebrand never goes out in here. Once the last piece goes, the mission is lost.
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
  Break three of the four, while its crew jump off its back to stop you, or watch it go: it doesn't get far. Marrow comes for a look at you through the fire, gets serious at
  half of their armor, and leaves once two thirds of it are gone.
- **rearguard**: the last lifts go up the cable to orbit, and an army comes over the water to cut it. You start in the front row of
  your own side's charge. When the water lights up, jump: the current that runs out over it strikes whoever stands in it. That works on
  the three crawlers that wade in too. Shoot off the mast on one, and the next surge blows it up. Two siege guns stand under a tower and
  a bridge: shoot what holds those up, and they come down on the guns. Then Marshal, who commands
  that army, breaks the line with another heavy mech. Hold out, because somebody you have fought before comes back, on your side this
  time. Beat the two of them together, and get on the last lift.
- **last-light**: the last duel, against Volans. The two of you fall out of orbit among the wreckage of a fortress, and the
  further down you are, the more of the air burns round you. How far down that is follows the fight, not a clock. In the first
  half you have all that you carry, and so does Volans, who hardly feels a shot while its needles are in their fan. Once they are
  out, for a ring round you or a volley, Volans stands **OPEN**: that is the time to hit it. The fire closes in from all sides, and
  pushes whoever gets into it back to the middle. At half of its armor the heat burns the guns off both of you, and there is
  nothing left to fight with but the firebrand, which never goes out in here. Then it throws you apart and you come at each other
  one last time: strike as the ring closes. After that there is one more order, and what you do about it is up to you.

### The bonus missions

They stand below the three acts and can be flown at any time. The campaign is complete without them, and they have the same three marks to earn.

- **whiteout**: a city is snowed in, on a night that was meant for a feast, because a command bunker from the war is still on and
  drinks its heat. You stood there so long that you begin under the snow. Your engines are iced, so there is no afterburner until
  you reach the square. Follow the dark strip up the main street, where the pipes keep the snow away. There are mechs under the drifts, and
  they get up as you come near: one that still lies there can be shot first. All round the square they get up at once.
  **Snow hangs from the fronts** over their heads, tons of it. One shot breaks it off, and a moment later it buries whoever stands under it, and that goes for
  you as well. Cinder is still on guard there, and lets you by once you have shown them that you mean it. Then run: the snow comes down on
  both sides of the street behind you. The bunker has a shield and no armor at all, so nothing wears it down. It takes **three shots that
  sit**, from any weapon there is, and nothing locks on to them. The first has to hit the bare patch that runs over the shield. The second has to come in the moment in which the eye
  opens, at the end of each breath: a shot that is too early only feeds it, and it lets that go as a ring over the ground that you have to jump over. For the third it
  looks for you with a light, holds it still on you, and burns along it: shoot back into the light while it holds still, and then get out of the way.
- **slackwater**: a submarine that was written off years ago still keeps its watch round a harbour a thousand meters down, and nobody is
  aboard. Everything is **heavier in the water**: you skate slowly, sink slowly and hardly ever run hot. But a short dash pushes you off from the
  water itself and is ready again sooner, so short dashes one after another are how you move. Blasts reach much further than in the
  air, yours as well. Your lamp shows what is ahead, and the lamps of the old road show the way in. Mines hang over it on chains: one
  shot sets one off, and it takes those beside it along, and whoever stands under them. Vigil is still on watch at the gate, and lets you by
  once you have shown them that you mean it. Then the basin, and the submarine over it. No gun of yours does anything to it. **Mines from
  the cradles on the floor** do: one shot opens a cradle, and the mine rises and is drawn to the steel, so let it go just before the keel is
  over it. The mark on a cradle grows when the moment is right. The submarine calls out now and then, and a ring of sound runs out
  over the floor. If it finds you, torpedoes come: shoot them, or **keep a rock between you** as the ring goes by. After the first hit its
  lamps go out, and it only hears you then, so the afterburner gives you away. Look for what glows in the water round it. After the second it
  comes straight for you, low and fast, and shoots at whatever rises ahead of it. Keep a loaded cradle between you, step out of its way, and let
  that mine go when its bow has passed.

## Mechs in the campaign

The campaign has its own mechs: the [ready-made ones](mechs.md#the-ready-made-mechs) that have a model. You begin with `seawall`, and the first
win of a mission can open another. The page of the mission says which one, and the page after the win says so again. Pick one with
**Mech** beside Launch, or with Tab. What you built in the hangar is on that list too, and always there. Free play has the same list
with all of them open from the start, and remembers its own pick, and so does a mission started with `--mission`.

## Hunts

Seven rivals can be hunted after the missions. Four are of the eight: Hush on the glacier, Old Patience on the frozen sea, Merrin
Gale over the refinery and Penitent in the star forge. The other three aren't on the list, because nobody ever told them that the war
is over: Verdict in the wreck of shipfall, Vigil on the back of the starship and Cinder on the plain under the tether. They open after
Flashover, Breakaway and Perigee, and from then on their names stand under the eight. Nobody has to hunt anybody. Each is a duel against the last and strongest of their mechs, opens
once its mission is won, and has the same three marks. Whoever goes down in one comes back, but not unbeaten. `--hunt hush` (or
`patience`, `merrin`, `penitent`, `verdict`, `vigil`, `cinder`) starts one right away.

**Hush has to be found.** Three lamps stand on the ice, and one of them burns, with a shaft of light over it that can be seen from
anywhere. Walk up to it and it goes out: that is when Hush, who waits behind something close by, steps out and spends everything at
once. A dark line runs over the ice from each lamp to where they are, with a light running along it. Follow that instead, come up to
them before the lamp goes out, and they stand there for a moment without a shot. Then they fight as they always do, until there is
smoke and the next lamp burns somewhere else. No mark and no arrow shows where they are while they wait. After the third lamp, or
with half of their armor gone, there is nowhere left to hide.

**All others don't take the first no for an answer.** Beat them, and they get up once more with nearly half of their armor.
Nothing hurts them while they do.
