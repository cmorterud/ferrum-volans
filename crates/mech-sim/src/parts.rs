//! Every part and weapon there is. To add one, add it here: the loadouts, the saved designs, the bots
//! and the tests over all combinations pick it up.
//!
//! An item with no changes has the numbers in [`crate::tuning`]. The others say how they differ from
//! those, so tuning one part or weapon tunes all of its kind.

use crate::combat::Weapon;
use crate::loadout::{By, Change, Fits, Item, SLOTS};
use crate::math::Fp;
use crate::tuning::param;

/// What is in a place for a fitting when nothing is.
pub const EMPTY: &str = "empty";
/// What is on the shoulders of a mech that has nothing there.
pub const BARE: &str = "bare";

/// What the default mech is made of, by [`crate::Slot`].
pub(crate) const DEFAULT: [&str; SLOTS] =
    ["watchman", "cuirass", "journeyman", "strider", "tradewind", "sunspear", "hailstorm", "breakwater", EMPTY, EMPTY, EMPTY];

/// `boost_speed * "1.1"` is a tenth more, and `missile_count + "8"` is eight more.
macro_rules! changes {
    ($($param:ident $by:tt $amount:literal),* $(,)?) => {
        &[$(Change { param: &param::$param, by: changes!(@ $by $amount) }),*]
    };
    (@ * $amount:literal) => { By::Times(Fp::lit($amount)) };
    (@ + $amount:literal) => { By::Plus(Fp::lit($amount)) };
}

const fn part(
    fits: Fits,
    (id, name): (&'static str, &'static str),
    weight: i32,
    about: &'static str,
    changes: &'static [Change],
) -> Item {
    Item {
        id,
        name,
        about,
        fits,
        fires: None,
        also_fires: None,
        weight,
        changes,
        chest: None,
        ready_made: false,
        put_away: false,
    }
}

const fn weapon(
    fires: Weapon,
    (id, name): (&'static str, &'static str),
    weight: i32,
    about: &'static str,
    changes: &'static [Change],
) -> Item {
    let fits = if matches!(fires, Weapon::Missile | Weapon::Rocket | Weapon::Mortar | Weapon::Drone | Weapon::Lure | Weapon::Bare)
    {
        Fits::Shoulders
    } else {
        Fits::Hand
    };
    Item {
        id,
        name,
        about,
        fits,
        fires: Some(fires),
        also_fires: None,
        weight,
        changes,
        chest: None,
        ready_made: false,
        put_away: false,
    }
}

/// One weapon in both hands: `fires` on the right hand's trigger, and `also_fires` on the left's.
const fn great_weapon(
    (fires, also_fires): (Weapon, Weapon),
    (id, name): (&'static str, &'static str),
    weight: i32,
    about: &'static str,
    changes: &'static [Change],
) -> Item {
    Item {
        id,
        name,
        about,
        fits: Fits::BothHands,
        fires: Some(fires),
        also_fires: Some(also_fires),
        weight,
        changes,
        chest: None,
        ready_made: false,
        put_away: false,
    }
}

/// One that comes with a ready-made mech and with no other.
const fn own(item: Item) -> Item {
    Item { ready_made: true, ..item }
}

/// One that is so much like another that the hangar doesn't offer both. The finished mechs and aces who wear it keep
/// it, and so does whatever somebody saved with it.
const fn put_away(item: Item) -> Item {
    Item { put_away: true, ..item }
}

pub static ITEMS: &[Item] = &[
    part(Fits::Head, ("watchman", "Watchman"), 3, "Sees well enough at any range", &[]),
    part(
        Fits::Head,
        ("lookout", "Lookout"),
        4,
        "Hold your aim on somebody and its visor drops: it locks from twice as far and shots fly true. A dash throws it up again",
        changes![visor_range * "2", visor_spread * "0.35", lock_time * "0.7", lock_cone * "0.75",],
    ),
    put_away(part(
        Fits::Head,
        ("anchorite", "Anchorite"),
        7,
        "A thick hood with one slit: hard to daze, and it sees far, but it is slow to find a target",
        changes![stagger_limit * "1.12", lock_range * "1.2", lock_time * "1.25"],
    )),
    part(
        Fits::Head,
        ("masthead", "Masthead"),
        8,
        "A battleship's conning tower with a range finder: it locks from the horizon, in its own time",
        changes![lock_range * "1.5", lock_cone * "1.1", lock_time * "1.2"],
    ),
    part(
        Fits::Head,
        ("gimlet", "Gimlet"),
        5,
        "Eyes on stalks that see to all sides at once: whatever comes near is locked before it knows",
        changes![lock_cone * "1.7", lock_time * "0.65", lock_range * "0.7"],
    ),
    put_away(part(
        Fits::Head,
        ("ocelli", "Ocelli"),
        4,
        "A ring of small eyes without a face: it sees all round and locks at once, but not far",
        changes![lock_cone * "2", lock_time * "0.6", lock_range * "0.75"],
    )),
    part(
        Fits::Head,
        ("lorgnette", "Lorgnette"),
        3,
        "One great lens held up to a narrow face: it has whoever is straight ahead at once, and nobody else",
        changes![lock_time * "0.5", lock_cone * "0.7", lock_range * "1.05"],
    ),
    put_away(part(
        Fits::Head,
        ("souwester", "Sou'wester"),
        4,
        "One good eye and one small one under a wide brim. It sees through any weather, a long way off, and takes its time",
        changes![lock_range * "1.3", lock_cone * "1.2", lock_time * "1.15"],
    )),
    part(
        Fits::Head,
        ("diadem", "Diadem"),
        5,
        "A pale mask under an iron crown, and one level slit to look through. It doesn't flinch, and has you sooner than you would like",
        changes![lock_time * "0.8", lock_range * "1.15", stagger_limit * "1.05", lock_cone * "0.85"],
    ),
    part(
        Fits::Head,
        ("cowl", "Cowl"),
        6,
        "A bowed head under an iron hood. It sees what is right before it and nothing else, and no blow makes it look up",
        changes![stagger_limit * "1.15", lock_cone * "0.75", lock_time * "0.95"],
    ),
    part(
        Fits::Head,
        ("blackcap", "Black cap"),
        5,
        "A narrow black helm with one red eye. It looks at one thing at a time, from very far away, and has made up its mind before you know",
        changes![lock_range * "1.35", lock_time * "0.85", lock_cone * "0.65"],
    ),
    part(
        Fits::Head,
        ("armet", "Armet"),
        6,
        "A shut helm with one slot across and one down. It sees a whole field, and is hard to put out of countenance",
        changes![lock_range * "1.15", lock_cone * "1.15", stagger_time * "0.85", lock_time * "1.1"],
    ),
    part(
        Fits::Head,
        ("cresset", "Cresset"),
        4,
        "A low helm, swept back, with three slots in place of a face. It has you the moment it sees you, if you are near enough",
        changes![lock_time * "0.8", lock_range * "0.88", stagger_time * "0.93"],
    ),
    part(
        Fits::Head,
        ("sallet", "Sallet"),
        6,
        "A small round helm that looks over a high collar. It is not easily startled, and sees who is coming from either side",
        changes![stagger_limit * "1.1", lock_cone * "1.2", lock_time * "1.05"],
    ),
    //
    part(Fits::Torso, ("cuirass", "Cuirass"), 24, "Even armor and an even tank", &[]),
    put_away(part(
        Fits::Torso,
        ("rampart", "Rampart"),
        38,
        "Slabs of armor that take a beating before it staggers",
        changes![armor_max * "1.22", stagger_limit * "1.25", energy_max * "0.9"],
    )),
    part(
        Fits::Torso,
        ("crucible", "Crucible"),
        20,
        "Scales over a furnace. The hotter its engines, the wider they lift: then it is faster and refills sooner, and every hit hurts more",
        changes![
            energy_max * "1.25",
            regen_ground * "1.1",
            regen_boost * "1.15",
            regen_air * "1.1",
            quick_cooldown * "0.85",
            armor_max * "0.96",
            heat_cool * "0.4",
            scale_speed + "20",
            scale_refill + "60",
            scale_weak + "15",
        ],
    ),
    put_away(part(
        Fits::Torso,
        ("whorl", "Whorl"),
        36,
        "A round boiler of a hull: shots glance off, and its tank is deep but slow to fill",
        changes![armor_max * "1.14", energy_max * "1.2", stagger_limit * "1.1", regen_ground * "0.85", regen_boost * "0.85"],
    )),
    part(
        Fits::Torso,
        ("barbette", "Barbette"),
        42,
        "A dead ship's gun turret: walls of armor and a hoist that feeds shells faster, with little room for a tank",
        changes![armor_max * "1.2", energy_max * "0.88", shell_reload * "0.92", mortar_reload * "0.92", cluster_reload * "0.92"],
    ),
    put_away(part(
        Fits::Torso,
        ("hogback", "Hogback"),
        34,
        "Shells that slide over one another, from the neck down: it takes a beating and keeps coming",
        changes![armor_max * "1.12", stagger_limit * "1.35", energy_max * "0.95"],
    )),
    part(
        Fits::Torso,
        ("canopy", "Canopy"),
        21,
        "A slim body under a dome that catches the air: it sinks where others fall and fills its tank up there, behind thin armor",
        changes![
            gravity * "0.7",
            fall_speed * "0.6",
            regen_air * "1.6",
            energy_max * "1.1",
            armor_max * "0.92",
            stagger_limit * "0.95"
        ],
    ),
    put_away(part(
        Fits::Torso,
        ("doublet", "Doublet"),
        19,
        "A narrow waist under a quilted chest: there is little of it to hit, and what is hit hurts, but it never runs short of breath",
        changes![
            energy_max * "1.12",
            regen_ground * "1.15",
            regen_boost * "1.3",
            regen_air * "1.15",
            turn_speed * "1.15",
            armor_max * "0.96"
        ],
    )),
    part(
        Fits::Torso,
        ("keelson", "Keelson"),
        17,
        "A spine with ribs round it and a coal behind them. It bends where others break, and there isn't much of it to break",
        changes![stagger_limit * "1.2", turn_speed * "1.2", regen_ground * "1.2", armor_max * "0.95"],
    ),
    Item {
        chest: Some(changes![
            rotary_rounds + "34",
            rotary_gap * "0.4",
            rotary_windup * "1.25",
            rotary_reload * "4",
            rotary_damage * "0.65",
            rotary_spread * "2.2",
            rotary_recoil * "0.3",
        ]),
        ..part(
            Fits::Torso,
            ("portcullis", "Portcullis"),
            31,
            "Gates in its chest open on a pair of rotary cannons. Open, it takes more from every hit",
            changes![armor_max * "0.9"],
        )
    },
    part(
        Fits::Torso,
        ("corselet", "Corselet"),
        27,
        "A breastplate like the bow of a ship over a narrow frame: hits slide off it to both sides, and it stands back up at once",
        changes![armor_max * "1.05", stagger_limit * "1.08", stagger_time * "0.7", energy_max * "0.95"],
    ),
    part(
        Fits::Torso,
        ("sackcloth", "Sackcloth"),
        34,
        "Plain plates laid over one another like a coat that is never taken off. It has been hit before",
        changes![armor_max * "1.18", stagger_limit * "1.15", regen_ground * "0.9", energy_max * "0.95"],
    ),
    part(
        Fits::Torso,
        ("tribunal", "Tribunal"),
        25,
        "Tall black plates that rise into a collar when it braces, and it braces at once. Little of it is made to be hit",
        changes![brace_settle * "0.7", stagger_limit * "1.08", armor_max * "0.97", energy_max * "1.05"],
    ),
    part(
        Fits::Torso,
        ("tabard", "Tabard"),
        29,
        "A coat of plates with a brass row down the middle, worn shut. It takes a lot to throw whoever wears it, and longer to make them move",
        changes![armor_max * "1.12", stagger_limit * "1.25", energy_max * "1.05", boost_accel * "0.92"],
    ),
    part(
        Fits::Torso,
        ("athanor", "Athanor"),
        27,
        "Tiles over a fire that is fed with armor. The less of that is left the wider they lift: it runs faster, its tank refills sooner, \
         and so does the arm that strikes",
        changes![armor_max * "0.97", ember_speed + "35", ember_sooner + "80"],
    ),
    part(
        Fits::Torso,
        ("gatehouse", "Gatehouse"),
        43,
        "Walls round a gun port, and little else. It takes more than any other hull does, and there was no room left for a big tank",
        changes![armor_max * "1.2", stagger_limit * "1.15", energy_max * "0.86", heavy_landing * "1.2"],
    ),
    //
    part(Fits::Arms, ("journeyman", "Journeyman"), 12, "Steady with anything", &[]),
    part(
        Fits::Arms,
        ("stonemason", "Stonemason"),
        18,
        "Two halves of a shield, at its sides while it moves. Stop, and they shut: a hit from ahead does half as much. It is slow to turn",
        changes![
            shield_takes * "0.5",
            turn_speed * "0.6",
            cannon_recoil * "0.5",
            rotary_recoil * "0.5",
            shell_recoil * "0.5",
            beam_recoil * "0.5",
            scatter_recoil * "0.5",
            cluster_recoil * "0.5",
            rail_recoil * "0.5",
            plasma_recoil * "0.5",
        ],
    ),
    put_away(part(
        Fits::Arms,
        ("stevedore", "Stevedore"),
        19,
        "A dock worker's arms: they swing a great beam round sooner, and brace it so that the mech still moves",
        changes![
            coil_turn * "1.2",
            beam_turn * "1.2",
            coil_brace * "1.15",
            beam_brace * "1.15",
            coil_recoil * "0.6",
            beam_recoil * "0.6",
            armor_max * "1.03"
        ],
    )),
    part(
        Fits::Arms,
        ("bosun", "Bosun"),
        17,
        "Arms that pass ammunition: whatever sits on the shoulders is loaded again sooner",
        changes![missile_reload * "0.86", volley_reload * "0.86", mortar_reload * "0.86", drone_reload * "0.86"],
    ),
    put_away(part(
        Fits::Arms,
        ("pugilist", "Pugilist"),
        18,
        "A boxer's arms: they draw a hammer's springs sooner, and shrug at the kick of what is fired close by",
        changes![hammer_draw * "0.85", hammer_reload * "0.9", scatter_recoil * "0.4", scatter_reload * "0.9", armor_max * "1.04"],
    )),
    put_away(part(
        Fits::Arms,
        ("palps", "Palps"),
        12,
        "Long arms full of coils: lightning gathers in them sooner, they hold a little more energy, and there is less armor round it",
        changes![
            arc_reload * "0.85",
            arc_windup * "0.85",
            sting_windup * "0.8",
            sting_reload * "0.92",
            energy_max * "1.04",
            armor_max * "0.97"
        ],
    )),
    part(
        Fits::Arms,
        ("braggart", "Braggart"),
        20,
        "One arm for a sword, as long as a leg and armored to the wrist, and an engine where the other would be. Its cuts come sooner, and its \
         firebrand is out in a moment, burns longer and reaches farther",
        changes![
            crescent_windup * "0.85",
            crescent_reload * "0.9",
            blade_draw * "0.6",
            blade_time * "1.3",
            lunge_reach * "1.2",
            sweep_reach * "1.2",
            quick_speed * "1.05",
        ],
    ),
    part(
        Fits::Arms,
        ("longshore", "Longshore"),
        17,
        "Too long and too thin, and used to hauling: they don't let go when it is shaken, guns kick them half as hard, and what they pull at comes",
        changes![
            stagger_limit * "1.06",
            cannon_recoil * "0.5",
            shell_recoil * "0.5",
            scatter_recoil * "0.5",
            harpoon_recoil * "0.5",
            harpoon_haul * "1.2",
            harpoon_reload * "0.9",
            scatter_reload * "0.93"
        ],
    ),
    part(
        Fits::Arms,
        ("openhand", "Open hand"),
        13,
        "Long arms and bare hands, because it has never needed them: the spines on its back open sooner, and so does whatever is on its shoulders",
        changes![
            quill_windup * "0.8",
            quill_reload * "0.92",
            quill_few_reload * "0.92",
            missile_reload * "0.92",
            turn_speed * "1.1"
        ],
    ),
    part(
        Fits::Arms,
        ("penance", "Penance"),
        17,
        "Arms that have carried something heavy for a long time. A greatsword is up sooner in them, and a blade reaches further",
        changes![
            sword_windup * "0.85",
            sword_reload * "0.88",
            lunge_reach * "1.1",
            hammer_draw * "0.9",
            armor_max * "1.03",
            turn_speed * "0.9"
        ],
    ),
    part(
        Fits::Arms,
        ("epaulets", "Epaulets"),
        13,
        "Fringes on the shoulders and long brass cuffs. Whatever they strike with goes further out, and mortars come down sooner",
        changes![
            sword_reach * "1.12",
            mortar_fall * "0.9",
            mortar_reload * "0.92",
            lunge_reach * "1.08",
            armor_max * "1.04",
            turn_speed * "0.95"
        ],
    ),
    part(
        Fits::Arms,
        ("brands", "Brands"),
        12,
        "A pipe with a fire in it, and tiles round that. Whatever they swing goes further, and is ready again sooner",
        changes![
            sword_speed * "1.12",
            sword_reload * "0.85",
            lunge_reach * "1.12",
            volley_reload * "0.92",
            turn_speed * "1.06",
            armor_max * "0.98"
        ],
    ),
    part(
        Fits::Arms,
        ("wardens", "Wardens"),
        19,
        "Arms as thick as gateposts. Whatever shield they hold is whole again sooner, and they are armor themselves",
        changes![guard_mends * "0.8", guard_gone * "0.8", ward_reload * "0.88", armor_max * "1.05"],
    ),
    part(
        Fits::Arms,
        ("bailiff", "Bailiff"),
        14,
        "Long arms that can hold a gun longer than their mech at the end of one hand. A rail gun is loaded sooner in them and swings to its target faster",
        changes![rail_reload * "0.9", rail_turn * "1.15", rifle_reload * "0.92", brace_settle * "0.85", lock_time * "0.95"],
    ),
    //
    part(Fits::Legs, ("strider", "Strider"), 28, "Walks, jumps and lands without fuss", &[]),
    part(
        Fits::Legs,
        ("buttress", "Buttress"),
        40,
        "Let go of the stick and its calves fly open: it stops in half the distance, and a jump straight out of a hard stop goes higher",
        changes![
            stop_brake * "2.3",
            stop_jump * "1.6",
            armor_max * "1.1",
            stagger_limit * "1.15",
            heavy_landing * "1.7",
            jump_speed * "0.9",
        ],
    ),
    put_away(part(
        Fits::Legs,
        ("heron", "Heron"),
        21,
        "Long and light, for leaping and climbing",
        changes![jump_speed * "1.3", climb_speed * "1.2", climb_drain * "0.75", walk_speed * "1.3", armor_max * "0.92"],
    )),
    part(
        Fits::Legs,
        ("trestle", "Trestle"),
        46,
        "Four legs: guns hardly push it and it steps over ledges, but it is slow to turn, jump and climb",
        changes![
            cannon_recoil * "0.35",
            rotary_recoil * "0.35",
            shell_recoil * "0.35",
            beam_recoil * "0.35",
            scatter_recoil * "0.35",
            cluster_recoil * "0.35",
            stagger_limit * "1.3",
            ground_brake * "1.8",
            heavy_landing * "1.6",
            step_height * "1.4",
            walk_speed * "1.15",
            walk_accel * "1.3",
            jump_speed * "0.7",
            climb_speed * "0.8",
            climb_drain * "1.25",
            turn_speed * "0.8",
        ],
    ),
    put_away(part(
        Fits::Legs,
        ("pedestal", "Pedestal"),
        44,
        "Piers to stand on under anything: the most armor of all legs, and the slowest walk",
        changes![
            armor_max * "1.16",
            stagger_limit * "1.25",
            heavy_landing * "1.6",
            walk_speed * "0.8",
            jump_speed * "0.8",
            ground_brake * "1.3"
        ],
    )),
    put_away(part(
        Fits::Legs,
        ("outrigger", "Outrigger"),
        50,
        "Four long legs with their knees up: hardly any gun moves it and it steps over low walls, but it turns and jumps like a ship",
        changes![
            cannon_recoil * "0.25",
            rotary_recoil * "0.25",
            shell_recoil * "0.25",
            beam_recoil * "0.25",
            scatter_recoil * "0.25",
            cluster_recoil * "0.25",
            stagger_limit * "1.3",
            ground_brake * "1.8",
            heavy_landing * "1.5",
            step_height * "1.8",
            walk_speed * "1.35",
            walk_accel * "1.3",
            jump_speed * "0.65",
            climb_speed * "0.8",
            climb_drain * "1.25",
            turn_speed * "0.75",
        ],
    )),
    put_away(part(
        Fits::Legs,
        ("hobnail", "Hobnail"),
        36,
        "Short, thick legs with cleats, and a tail to lean on: quick off the mark and hard to push over, but they hardly climb",
        changes![
            boost_accel * "1.15",
            walk_accel * "1.3",
            ground_brake * "1.6",
            stagger_limit * "1.1",
            armor_max * "1.05",
            climb_speed * "0.8",
            jump_speed * "0.9"
        ],
    )),
    part(
        Fits::Legs,
        ("pendant", "Pendant"),
        18,
        "Blades that never touch the ground: it hangs over it, glides on when others stop, and stays in the air for next to nothing",
        changes![
            hover_drain * "0.2",
            climb_drain * "0.6",
            air_boost_drain * "0.4",
            walk_speed * "1.8",
            ground_brake * "0.55",
            landing_time * "0.2",
            armor_max * "0.94"
        ],
    ),
    put_away(part(
        Fits::Legs,
        ("fleche", "Fleche"),
        22,
        "Long springs on the points of its toes: it leaps off the mark and stops as short, but a hard hit sits it down",
        changes![
            boost_accel * "1.3",
            ground_brake * "1.5",
            jump_speed * "1.25",
            landing_time * "0.5",
            turn_speed * "1.1",
            stagger_limit * "0.94",
            armor_max * "0.96"
        ],
    )),
    part(
        Fits::Legs,
        ("wader", "Wader"),
        21,
        "The legs of a wading bird: high, thin and sudden. It is up and away before anybody has seen it bend them",
        changes![
            jump_speed * "1.4",
            boost_accel * "1.2",
            climb_speed * "1.1",
            landing_time * "0.6",
            stagger_limit * "0.94",
            armor_max * "0.96"
        ],
    ),
    part(
        Fits::Legs,
        ("procession", "Procession"),
        30,
        "The legs of somebody who has never had to hurry: long, level strides that cover ground, and a poor jump",
        changes![walk_speed * "2.2", walk_accel * "1.3", boost_speed * "1.04", heavy_landing * "1.3", jump_speed * "0.85"],
    ),
    part(
        Fits::Legs,
        ("pilgrim", "Pilgrim"),
        33,
        "Heavy feet under the skirts of a coat. They have come a long way on the ground, and nothing stops them on it",
        changes![
            walk_speed * "1.6",
            walk_accel * "1.4",
            armor_max * "1.05",
            stagger_limit * "1.15",
            boost_speed * "0.96",
            climb_speed * "0.88"
        ],
    ),
    part(
        Fits::Legs,
        ("parade", "Parade"),
        25,
        "High boots under a long coat, always in step. They walk fast and never stumble, and don't care to be hurried",
        changes![walk_speed * "1.5", armor_max * "1.05", heavy_landing * "1.25", stagger_limit * "1.08", boost_speed * "0.97"],
    ),
    part(
        Fits::Legs,
        ("ashwalk", "Ashwalk"),
        22,
        "Long legs in a scorched coat, made to run and nothing else. They are off at once, and don't like to land",
        changes![boost_speed * "1.07", boost_accel * "1.2", walk_speed * "1.3", armor_max * "0.95", heavy_landing * "0.9"],
    ),
    part(
        Fits::Legs,
        ("footings", "Footings"),
        38,
        "Legs like the piers of a bridge. Little moves them, not even their own mech when it wants to be quick",
        changes![
            armor_max * "1.1",
            stagger_limit * "1.2",
            boost_speed * "0.94",
            walk_speed * "1.5",
            walk_accel * "1.3",
            jump_speed * "0.9"
        ],
    ),
    part(
        Fits::Legs,
        ("gown", "Gown"),
        29,
        "Long legs behind long black plates that hang down to the ground. They stand and they stride, and have never been seen to run",
        changes![walk_speed * "1.9", walk_accel * "1.3", brace_speed * "1.4", stagger_time * "0.85", jump_speed * "0.9"],
    ),
    //
    part(Fits::Engines, ("tradewind", "Tradewind"), 18, "Strong at everything", &[]),
    part(
        Fits::Engines,
        ("thunderhead", "Thunderhead"),
        25,
        "Fins that burst open with the afterburner: it steers in it as others do in a dash, but it is slow off the mark",
        changes![burn_turn * "2.2", burn_speed * "1.1", burn_accel * "1.2", boost_spool * "1.5", boost_accel * "0.9",],
    ),
    put_away(part(
        Fits::Engines,
        ("dragonfly", "Dragonfly"),
        14,
        "Dashes come sooner, cost less and turn tighter, and the afterburner is shorter",
        changes![
            quick_cooldown * "0.7",
            quick_cost * "0.8",
            dash_drain * "0.8",
            dash_turn * "1.3",
            boost_spool * "0.7",
            burn_speed * "0.88",
            burn_time * "0.8"
        ],
    )),
    put_away(part(
        Fits::Engines,
        ("bellows", "Bellows"),
        22,
        "Low on the sides, they breathe deep: strong lift and a cheap climb, a modest top speed",
        changes![
            climb_speed * "1.25",
            climb_accel * "1.2",
            climb_drain * "0.75",
            boost_accel * "1.15",
            boost_speed * "0.95",
            burn_speed * "0.95"
        ],
    )),
    part(
        Fits::Engines,
        ("stokehold", "Stokehold"),
        26,
        "Two ship's furnaces under funnels: slow to answer a dash, but they burn long and fill the tank quickly",
        changes![regen_ground * "1.2", regen_boost * "1.2", burn_time * "1.25", boost_accel * "1.1", quick_cooldown * "1.15"],
    ),
    part(
        Fits::Engines,
        ("catapult", "Catapult"),
        22,
        "Square ducts that only know straight ahead: a dash like a kick, and soon the next, but they burn dirty in the air",
        changes![
            quick_speed * "1.1",
            quick_cooldown * "0.85",
            dash_speed * "1.08",
            dash_turn * "0.8",
            climb_drain * "1.2",
            regen_air * "0.85"
        ],
    ),
    part(
        Fits::Engines,
        ("siphon", "Siphon"),
        17,
        "It draws in and lets go, like something that swims: strong upward and in the air, slow to get going on the ground",
        changes![
            climb_speed * "1.25",
            climb_accel * "1.2",
            air_accel * "1.2",
            boost_accel * "0.88",
            quick_speed * "1.05",
            quick_cooldown * "1.1"
        ],
    ),
    part(
        Fits::Engines,
        ("coattails", "Coattails"),
        16,
        "Two long tails of small jets that throw it aside as if somebody had pulled: dash after dash, and little for going up",
        changes![
            quick_cooldown * "0.72",
            quick_cost * "0.85",
            dash_drain * "0.85",
            dash_turn * "1.25",
            boost_speed * "1.03",
            climb_speed * "0.85",
            climb_drain * "1.15"
        ],
    ),
    put_away(part(
        Fits::Engines,
        ("snuffer", "Snuffer"),
        14,
        "Hoods over the flames, like the cap that puts out a candle: little to see, little to spare, and it hardly drinks",
        changes![dash_drain * "0.8", quick_cost * "0.8", climb_drain * "0.8", regen_boost * "1.2", burn_speed * "0.94"],
    )),
    part(
        Fits::Engines,
        ("regalia", "Regalia"),
        21,
        "Two slim engines between tall plates. They fill the tank quickly on the move, but they never hurry a dash or a launch",
        changes![regen_boost * "1.2", boost_accel * "1.1", quick_speed * "0.95", burn_charge_time * "1.15"],
    ),
    part(
        Fits::Engines,
        ("censer", "Censer"),
        20,
        "Two slow fires behind iron lattice. They smoulder, and give all they have straight ahead: a dash that goes on and on",
        changes![
            dash_speed * "1.1",
            dash_drain * "0.8",
            dash_turn * "0.75",
            boost_accel * "1.1",
            quick_cooldown * "1.15",
            climb_drain * "1.15"
        ],
    ),
    part(
        Fits::Engines,
        ("cortege", "Cortege"),
        16,
        "A slim pair that keeps an even pace. They burn for a long time, and are slow to dash",
        changes![burn_time * "1.3", climb_drain * "0.85", regen_boost * "1.12", quick_cooldown * "1.15"],
    ),
    part(
        Fits::Engines,
        ("flue", "Flue"),
        15,
        "Two long pipes along the spine, burnt blue. They draw hard: a dash is soon ready again, but in the air the tank fills slowly",
        changes![quick_cooldown * "0.8", quick_speed * "1.05", regen_air * "0.8"],
    ),
    part(
        Fits::Engines,
        ("curfew", "Curfew"),
        21,
        "Two banked fires in square chimneys. They never blaze up and never go out: the tank fills fast, whatever else is going on",
        changes![regen_ground * "1.15", regen_boost * "1.15", regen_air * "1.1", boost_accel * "0.94", quick_speed * "0.95"],
    ),
    part(
        Fits::Engines,
        ("adjournment", "Adjournment"),
        18,
        "Four slim vents that hold a full tank ready and hardly ever need it. When it does leave, it leaves at once",
        changes![energy_max * "1.12", quick_speed * "1.08", quick_cooldown * "1.1", regen_boost * "0.92"],
    ),
    //
    weapon(Weapon::Cannon, ("sunspear", "Sunspear"), 6, "Laser cannon: a glow, a flash, and one fast, heavy bolt", &[]),
    weapon(
        Weapon::Cannon,
        ("daybreaker", "Daybreaker"),
        12,
        "Siege laser: a long glow, then a bolt that nearly staggers by itself",
        changes![
            cannon_damage * "1.65",
            cannon_impact * "2.1",
            cannon_push * "1.8",
            cannon_recoil * "2.2",
            cannon_reload * "2.2",
            cannon_windup * "2",
            cannon_speed * "1.2",
        ],
    ),
    weapon(
        Weapon::Plasma,
        ("breakwater", "Breakwater"),
        5,
        "Plasma cannon: it gathers for half a second, then one heavy bolt goes off and bursts where it lands",
        &[],
    ),
    weapon(
        Weapon::Plasma,
        ("landslide", "Landslide"),
        9,
        "Great plasma cannon: gathers for a whole second, then a bolt as wide as a house that hurts everything around it",
        changes![
            plasma_windup * "1.9",
            plasma_reload * "2",
            plasma_size * "2",
            plasma_damage * "2.4",
            plasma_impact * "2.1",
            plasma_push * "2.5",
            plasma_recoil * "2",
            plasma_blast * "2.5",
        ],
    ),
    weapon(
        Weapon::Rotary,
        ("millstone", "Millstone"),
        9,
        "Rotary cannon: spins up, then pours out heavy rounds for as long as you hold it. The stream is slow to swing after whoever dashes across it",
        &[],
    ),
    weapon(
        Weapon::Shell,
        ("bellringer", "Bellringer"),
        10,
        "Heavy cannon: its barrel glows, and one great shell throws whatever it hits, and kicks as hard",
        &[],
    ),
    weapon(
        Weapon::Scatter,
        ("thresher", "Thresher"),
        9,
        "Scatter cannon: its shutters open, it flashes, and out come fourteen heavy slugs at once. Brutal close by, and wasted past a hundred metres",
        &[],
    ),
    weapon(
        Weapon::Cluster,
        ("chandelier", "Chandelier"),
        10,
        "Its shell opens high over the target and rains burning bomblets, behind cover too",
        &[],
    ),
    great_weapon(
        (Weapon::Beam, Weapon::Cannon),
        ("solstice", "Solstice"),
        18,
        "Beam cannon for both hands: hold it to charge, then sweep a great beam. The other trigger fires a quick bolt",
        changes![cannon_damage * "1.2", cannon_reload * "1.2", cannon_impact * "1.2"],
    ),
    great_weapon(
        (Weapon::Coil, Weapon::Cannon),
        ("volute", "Volute"),
        34,
        "A coil on the back and a cannon over the shoulder. Hold it to wind up a colossal beam, let go and it burns for as long as you wound it. \
         The other trigger fires a heavy bolt",
        changes![cannon_damage * "1.5", cannon_impact * "1.5", cannon_reload * "1.7", cannon_windup * "1.5"],
    ),
    great_weapon(
        (Weapon::Shell, Weapon::Scatter),
        ("epitaph", "Epitaph"),
        36,
        "The three guns of a battleship, bolted to the chest. They fire one after another, each with a flash of its own and a shell as heavy as a truck. The other trigger \
         empties grapeshot from the middle one",
        changes![shell_count + "2", shell_reload * "2.5", scatter_reload * "1.5"],
    ),
    great_weapon(
        (Weapon::Hammer, Weapon::Scatter),
        ("haymaker", "Haymaker"),
        26,
        "A hammer on a spring over each fist. Hold it to draw the springs, let go to leap at your target and hit it so hard that the air bursts. \
         The other trigger empties the stub guns over the knuckles",
        changes![scatter_slugs + "2", scatter_spread * "1.3", scatter_damage * "0.8"],
    ),
    great_weapon(
        (Weapon::Sting, Weapon::Arc),
        ("medusa", "Medusa"),
        24,
        "Ten cables on a hoop, and a storm in them. Hold it, and lightning strikes at everybody who is near, all round, and harder at \
         whoever is below. It strikes missiles and plasma out of the air too. The other trigger throws one great bolt",
        changes![arc_reload * "1.05", arc_damage * "0.85"],
    ),
    great_weapon(
        (Weapon::Crescent, Weapon::Plasma),
        ("estoc", "Estoc"),
        18,
        "A sword as long as its mech. Hold it, and each cut flies on as an edge of light as wide as a street: a flat one, an upright one, and \
         then both at once. They cut missiles and shells out of the air. The other trigger fires a quick bolt of plasma from the other sleeve",
        changes![plasma_windup * "0.7", plasma_damage * "0.8", plasma_reload * "0.85"],
    ),
    great_weapon(
        (Weapon::Harpoon, Weapon::Scatter),
        ("gaffer", "Gaffer"),
        20,
        "A harpoon on a line. Hold it, and the reel hauls whoever is on the hook in to you, and then tears it out again. Stuck in a wall, it \
         pulls you there. Only a dash snaps the line. The other trigger is a boat gun for whoever arrives",
        changes![scatter_slugs + "2", scatter_spread * "1.4", scatter_reload * "1.15"],
    ),
    great_weapon(
        (Weapon::Quill, Weapon::Quill),
        ("entourage", "Entourage"),
        12,
        "Needles from the spines on its back. They stand round your target like an open fan, flash, and close in on it all at once. The other \
         trigger sends four, two from each side, and sooner. The way out is toward you or away",
        &[],
    ),
    great_weapon(
        (Weapon::Greatsword, Weapon::Greatsword),
        ("vow", "Vow"),
        22,
        "A slab of a sword as long as its mech. You go along with every blow. One trigger sweeps it level, through everybody before you and \
         beside you: they have to jump. The other brings it down, and the ground splits and runs on ahead: they have to step aside",
        &[],
    ),
    great_weapon(
        (Weapon::Shell, Weapon::Guard),
        ("lychgate", "Lychgate"),
        17,
        "A gun in the chest, and a shield in two halves before it. Hold that shut and nothing gets through, until it has taken too much. \
         You can fire from behind it, but the seam opens for that from when the gun glows until just after the shot",
        changes![
            shell_reload * "1.15",
            shell_windup * "1.3",
            shell_flash * "1.4",
            shell_speed * "1.35",
            shell_damage * "1.08",
            shell_impact * "1.15",
            shell_blast * "1.2",
            guard_through * "0",
            guard_most * "1.25",
            guard_mends * "1.3",
            guard_fires + "1",
            guard_gap + "0.35",
            guard_stands * "1.2",
            guard_wide + "4"
        ],
    ),
    great_weapon(
        (Weapon::Greatsword, Weapon::Greatsword),
        ("precedence", "Precedence"),
        12,
        "A lance longer than whoever carries it. One trigger is a thrust, and the other a long run with the point ahead. Both go \
         straight, and the way out of either is to the side",
        changes![
            sword_kind + "2",
            sword_windup * "0.85",
            sword_speed * "1.15",
            sword_reach * "1.3",
            sword_damage * "0.95",
            sword_cleave * "1.2",
            sword_impact * "0.8",
            sword_push * "1.2",
            sword_reload * "0.75",
            sword_guard + "20"
        ],
    ),
    great_weapon(
        (Weapon::Greatsword, Weapon::Greatsword),
        ("misericords", "Misericords"),
        9,
        "Two long knives, one in each hand. One trigger is a lunge with the point ahead, and the way out of that is to the side. \
         The other crosses them, level, and that is to be jumped over. They are up again at once, but stop nothing",
        changes![
            sword_kind + "1",
            sword_windup * "0.7",
            sword_flash * "1.1",
            sword_speed * "1.4",
            sword_lunge * "1.2",
            sword_reach * "0.75",
            sword_damage * "0.78",
            sword_cleave * "0.88",
            sword_impact * "0.5",
            sword_push * "0.5",
            sword_reload * "0.5",
            sword_guard + "60"
        ],
    ),
    great_weapon(
        (Weapon::Rail, Weapon::Brace),
        ("foregone", "Foregone"),
        15,
        "A rail gun longer than its mech, with two rounds in it. Hold it to charge, and one shot goes through walls and everybody behind them. \
         The other trigger braces you: slow on your feet, but it charges twice as fast. After the second round it loads for a long time",
        changes![
            rail_rounds + "1",
            rail_leads + "0.2",
            rail_damage * "1.12",
            rail_impact * "1.3",
            rail_next * "0.6",
            rail_reload * "1.1",
            rail_charge * "1.2",
            rail_turn * "0.85",
            brace_sees * "1.4"
        ],
    ),
    weapon(
        Weapon::Ward,
        ("floodgate", "Floodgate"),
        9,
        "Hold it for a shield that swallows all fire from the front for up to three seconds, let go and it throws that back as one wave",
        &[],
    ),
    great_weapon(
        (Weapon::Rail, Weapon::Rotary),
        ("plumbline", "Plumbline"),
        17,
        "Rail gun for both hands: hold it to charge, and one slug goes through walls and everybody behind them. The other trigger pours out rounds",
        changes![rotary_rounds + "-8", rotary_reload * "1.1"],
    ),
    weapon(
        Weapon::Arc,
        ("stormglass", "Stormglass"),
        8,
        "Lightning that leaps to your target and on to everybody near it. A dash at the right moment breaks it",
        &[],
    ),
    weapon(
        Weapon::Fan,
        ("loom", "Loom"),
        9,
        "A comb of eight thin beams that sweeps once across, low over the ground. Hard to outrun, easy to jump over",
        &[],
    ),
    //
    weapon(Weapon::Missile, ("hailstorm", "Hailstorm"), 4, "Sixteen missiles that arrive together", &[]),
    weapon(
        Weapon::Missile,
        ("monsoon", "Monsoon"),
        11,
        "Thirty-two missiles that fill the sky",
        changes![
            missile_count + "16",
            missile_gap * "0.75",
            missile_reload * "1.5",
            missile_damage * "0.8",
            missile_impact * "0.7"
        ],
    ),
    weapon(
        Weapon::Missile,
        ("hammerfall", "Hammerfall"),
        8,
        "Six great missiles, slower to arrive, that shake whatever they hit",
        changes![
            missile_count + "-10",
            missile_gap * "3",
            missile_damage * "2.9",
            missile_impact * "3.2",
            missile_push * "4",
            missile_blast * "2",
            missile_speed * "0.9",
        ],
    ),
    weapon(
        Weapon::Rocket,
        ("stampede", "Stampede"),
        10,
        "Forty rockets in four rolls of ten, with a flash before each. They don't home, and go where the target was headed",
        &[],
    ),
    weapon(
        Weapon::Mortar,
        ("carillon", "Carillon"),
        12,
        "Siege mortars: eight great shells fall on places that are marked a moment before",
        &[],
    ),
    weapon(
        Weapon::Mortar,
        ("litany", "Litany"),
        11,
        "Three bells on each shoulder. They toll one after another, slowly, and what falls after each is heavy",
        changes![
            mortar_count + "-2",
            mortar_gap * "2.6",
            mortar_damage * "1.5",
            mortar_impact * "1.2",
            mortar_blast * "1.15",
            mortar_scatter * "0.5"
        ],
    ),
    weapon(
        Weapon::Mortar,
        ("ensigns", "Ensigns"),
        11,
        "Two standards that go up over the shoulders. Shells come down in two files, all the way to the target, and between them is \
         a lane. While they are up, light mechs of yours near them load sooner",
        changes![
            mortar_count + "4",
            mortar_ranks + "46",
            mortar_scatter * "3",
            mortar_gap * "0.6",
            mortar_fall * "0.95",
            mortar_blast * "0.85",
            mortar_damage * "1.1",
            mortar_reload * "0.75",
            mortar_rally + "60"
        ],
    ),
    weapon(
        Weapon::Rocket,
        ("brazier", "Brazier"),
        8,
        "Embers from under the tiles of its shoulders: two rolls of ten, wide and hot, and soon ready again",
        changes![
            volley_count * "0.5",
            volley_rolls + "-2",
            volley_reload * "0.75",
            volley_damage * "1.45",
            volley_impact * "1.3",
            volley_spread * "1.6",
            volley_speed * "0.85",
            volley_blast * "1.2"
        ],
    ),
    weapon(
        Weapon::Mortar,
        ("vespers", "Vespers"),
        12,
        "Two bells behind each shoulder. They ring almost at once, and four great shells come down round whoever it is for",
        changes![
            mortar_count + "-4",
            mortar_gap * "0.5",
            mortar_damage * "1.65",
            mortar_impact * "1.2",
            mortar_blast * "1.25",
            mortar_fall * "1.15",
            mortar_scatter * "0.8",
            mortar_reload * "0.9"
        ],
    ),
    weapon(
        Weapon::Bare,
        ("mantle", "Mantle"),
        6,
        "A black drape of plates over one shoulder and a high cap on the other. There is no weapon in it: it takes what would have hit you",
        changes![armor_max * "1.15", stagger_limit * "1.08"],
    ),
    weapon(
        Weapon::Drone,
        ("wolfpack", "Wolfpack"),
        9,
        "Six small jets that circle whoever you lock, line up, flash and fire as one. They can be shot down, or left behind",
        &[],
    ),
    weapon(
        Weapon::Drone,
        ("brood", "Brood"),
        8,
        "Six small bells that drift after whoever you lock: slower than jets and easier to shoot, but they stay close, and for longer",
        changes![drone_life * "1.4", drone_speed * "0.88", drone_circle * "0.7", drone_armor * "0.8", drone_reload * "1.1"],
    ),
    weapon(
        Weapon::Missile,
        ("quiver", "Quiver"),
        5,
        "Six javelins, thrown one after another: few, but fast, and each as heavy as a truck",
        changes![
            missile_count + "-10",
            missile_gap * "4",
            missile_damage * "3.3",
            missile_impact * "3",
            missile_push * "3",
            missile_speed * "1.3",
            missile_accel * "1.6",
            missile_turn * "0.95",
            missile_blast * "0.7"
        ],
    ),
    weapon(
        Weapon::Missile,
        ("vestment", "Vestment"),
        9,
        "Three plates over each shoulder, and under them ten missiles that come in pairs, a moment after one another",
        changes![
            missile_count + "-6",
            missile_gap * "3",
            missile_damage * "1.7",
            missile_impact * "1.5",
            missile_reload * "1.05",
            missile_speed * "1.05"
        ],
    ),
    weapon(
        Weapon::Lure,
        ("falselight", "False light"),
        7,
        "A lamp that leaves its boom and hangs in the air. Whoever has you locked aims at that instead, and so do their missiles. Then it \
         bursts in their eyes",
        &[],
    ),
    //
    part(Fits::Nothing, (EMPTY, "Empty"), 0, "Nothing, and no weight", &[]),
    part(
        Fits::Fitting,
        (crate::flares::FLARES, "Flares"),
        3,
        "Fire themselves out of the back when missiles are fired at you, and draw most of them off",
        &[],
    ),
    part(
        Fits::Fitting,
        ("gyros", "Gyros"),
        3,
        "Half the recoil, and back on its feet sooner after a hard landing",
        changes![
            cannon_recoil * "0.5",
            rotary_recoil * "0.5",
            shell_recoil * "0.5",
            beam_recoil * "0.5",
            scatter_recoil * "0.5",
            cluster_recoil * "0.5",
            rail_recoil * "0.5",
            landing_time * "0.5",
            heavy_landing * "1.2",
        ],
    ),
    part(
        Fits::Fitting,
        ("spare_tank", "Spare tank"),
        5,
        "A third more energy, and it comes back sooner in the air",
        changes![energy_max * "1.35", regen_air * "1.15"],
    ),
    part(
        Fits::Fitting,
        (crate::combat::RANGE_FINDER, "Range finder"),
        2,
        "Marks the place where your shots will meet the target, and locks in a wider cone",
        changes![lock_cone * "1.4"],
    ),
    //
    part(
        Fits::Core,
        ("floodtide", "Floodtide"),
        4,
        "For eight seconds its energy doesn't run dry, its engines burn white and push it a third faster, and its weapons load sooner",
        &[],
    ),
    part(Fits::Core, ("broadside", "Broadside"), 4, "Loads every weapon at once and fires all of them together", &[]),
    part(
        Fits::Core,
        ("molt", "Molt"),
        3,
        "Throws off its outer armor in all directions, which stops missiles. From then on it is lighter, faster and easier to destroy",
        &[],
    ),
    //
    // The ready-made mechs. Each is six items of its own that only go together, one of them a weapon for both hands: one
    // trigger fires it one way, and the other the other way. Nothing is on their shoulders. The slow ones go about 85% as
    // fast as an average one, and the fast one 125%, weight included.
    own(weapon(Weapon::Bare, (BARE, "Bare"), 0, "Nothing on the shoulders", &[])),
    // Seawall.
    own(part(Fits::Head, ("seawall_head", "Seawall"), 4, "A visor under a brow like a parapet", &[])),
    own(part(
        Fits::Torso,
        ("seawall_torso", "Seawall"),
        34,
        "Square and thick: it stands where it is put",
        changes![energy_max * "1.35"],
    )),
    own(part(Fits::Arms, ("seawall_arms", "Seawall"), 13, "One for the gun, and one for the wall", &[])),
    own(part(Fits::Legs, ("seawall_legs", "Seawall"), 27, "Broad feet and heavy knees", &[])),
    own(part(Fits::Engines, ("seawall_engines", "Seawall"), 16, "Two plain engines that never surprise it", &[])),
    own(great_weapon(
        (Weapon::Beam, Weapon::Guard),
        ("seawall_gun", "Seawall"),
        6,
        "A beam cannon with a short charge on one arm: hold it and sweep the beam. On the other a wall. Raise it just before something hits, and it takes all of that",
        changes![
            beam_charge * "0.45",
            beam_burn * "0.9",
            beam_vent * "0.35",
            beam_size * "1.8",
            beam_turn * "2.6",
            beam_brace * "1.4",
            beam_recoil * "0.5"
        ],
    )),
    // Groundswell.
    own(part(Fits::Head, ("groundswell_head", "Groundswell"), 4, "A low turret with a slot", &[])),
    own(part(
        Fits::Torso,
        ("groundswell_torso", "Groundswell"),
        38,
        "Three charge cells across a back like a boiler",
        changes![armor_max * "1.15", stagger_limit * "1.2", heavy_landing * "1.2", energy_max * "1.35"],
    )),
    own(part(Fits::Arms, ("groundswell_arms", "Groundswell"), 14, "Thick enough to hold what they hold", &[])),
    own(part(Fits::Legs, ("groundswell_legs", "Groundswell"), 30, "They dig in behind the heel when it fires", &[])),
    own(part(
        Fits::Engines,
        ("groundswell_engines", "Groundswell"),
        16,
        "Slow to push it, and never in a hurry",
        changes![
            walk_speed * "0.89",
            boost_speed * "0.89",
            quick_speed * "0.89",
            dash_speed * "0.89",
            burn_speed * "0.89",
            climb_speed * "0.89",
            // As high on a tank as any other, only later.
            climb_drain * "0.84"
        ],
    )),
    own(great_weapon(
        (Weapon::Swell, Weapon::Brace),
        ("groundswell_gun", "Groundswell"),
        8,
        "One cannon, longer than its mech. Hold it to charge and let go, and a beam far wider than you are tall burns away all that is in it. The other trigger digs you in: you stand still and it charges in half the time",
        changes![brace_speed * "0", brace_settle * "0.6"],
    )),
    // Carapace.
    own(part(Fits::Head, ("carapace_head", "Carapace"), 4, "A blunt beak under a heavy brow", &[])),
    own(part(
        Fits::Torso,
        ("carapace_torso", "Carapace"),
        38,
        "Belly plates in front, and a shell behind that leaves it",
        changes![armor_max * "1.15", stagger_limit * "1.2", heavy_landing * "1.2", energy_max * "1.35"],
    )),
    own(part(Fits::Arms, ("carapace_arms", "Carapace"), 14, "One leads the shell, and one the gun", &[])),
    own(part(Fits::Legs, ("carapace_legs", "Carapace"), 29, "Short and wide", &[])),
    own(part(
        Fits::Engines,
        ("carapace_engines", "Carapace"),
        16,
        "Tucked in under the shell",
        changes![
            walk_speed * "0.89",
            boost_speed * "0.89",
            quick_speed * "0.89",
            dash_speed * "0.89",
            burn_speed * "0.89",
            climb_speed * "0.89",
            // A full tank still gets it as high as the others.
            climb_drain * "0.84"
        ],
    )),
    own(great_weapon(
        (Weapon::Scatter, Weapon::Guard),
        ("carapace_gun", "Carapace"),
        9,
        "A short, thick beam gun, and six plates that stand before you and stop everything until they have had enough. You can shoot from behind them",
        changes![
            scatter_light + "1",
            guard_through * "0",
            guard_fires + "1",
            guard_moment * "0",
            guard_most * "0.65",
            // A whole beam of Groundswell's, which does five times what it can take, leaves a sixth of it. A second one right after
            // that breaks it.
            guard_bite * "0.04",
            guard_stands + "4.5",
            guard_wide + "9",
            guard_mends * "3",
            guard_gone * "1.6"
        ],
    )),
    // Skipjack.
    own(part(Fits::Head, ("skipjack_head", "Skipjack"), 3, "A pointed helm, swept back", &[])),
    own(part(
        Fits::Torso,
        ("skipjack_torso", "Skipjack"),
        26,
        "One pale keel, and little armor behind it",
        changes![armor_max * "0.78", energy_max * "1.5", quick_cost * "0.85", dash_drain * "0.85"],
    )),
    own(part(Fits::Arms, ("skipjack_arms", "Skipjack"), 11, "Quick to come up", &[])),
    own(part(Fits::Legs, ("skipjack_legs", "Skipjack"), 24, "Long springs", &[])),
    own(part(
        Fits::Engines,
        ("skipjack_engines", "Skipjack"),
        20,
        "Most of what it is",
        changes![
            walk_speed * "1.18",
            boost_speed * "1.18",
            quick_speed * "1.18",
            dash_speed * "1.18",
            burn_speed * "1.18",
            climb_speed * "1.18"
        ],
    )),
    own(great_weapon(
        (Weapon::Slug, Weapon::Guard),
        ("skipjack_gun", "Skipjack"),
        6,
        "A long rifle: one slug for each pull of the trigger, six in the magazine. Leave it alone for a moment and there is a full one \
         in it. The other arm has a small shield, soon up and soon gone",
        changes![
            shell_count + "5",
            shell_gap * "0.6",
            shell_reload * "0.9",
            shell_windup * "0",
            shell_flash * "0",
            shell_speed * "2.8",
            shell_damage * "0.11",
            shell_impact * "0.24",
            shell_push * "0.25",
            shell_recoil * "0.16",
            shell_blast * "0.35",
            guard_most * "0.35",
            guard_gone * "0.9",
        ],
    )),
    // Cloudburst.
    own(part(Fits::Head, ("cloudburst_head", "Cloudburst"), 3, "Three upright slots between the racks", &[])),
    own(part(
        Fits::Torso,
        ("cloudburst_torso", "Cloudburst"),
        31,
        "Belts of rounds run down both sides of it",
        changes![energy_max * "1.5"],
    )),
    own(part(Fits::Arms, ("cloudburst_arms", "Cloudburst"), 17, "They are guns from the elbow on", &[])),
    own(part(Fits::Legs, ("cloudburst_legs", "Cloudburst"), 26, "Planted wide against the recoil", &[])),
    own(part(Fits::Engines, ("cloudburst_engines", "Cloudburst"), 15, "Enough to get it there", &[])),
    own(great_weapon(
        (Weapon::Downpour, Weapon::Missile),
        ("cloudburst_gun", "Cloudburst"),
        8,
        "A rotary cannon worn over each arm, both on one trigger. The hotter they get the faster they fire, but let them glow all through \
         and they stop to cool. The other trigger empties both racks on its back: forty-eight missiles in three waves",
        changes![
            rotary_rounds + "84",
            rotary_gap * "0.4",
            rotary_windup * "0.7",
            rotary_reload * "0.7",
            rotary_damage * "0.48",
            rotary_impact * "0.4",
            rotary_push * "0.4",
            rotary_recoil * "0.3",
            rotary_turn * "1.1",
            missile_count + "32",
            missile_gap * "0.5",
            missile_reload * "1.6",
            missile_damage * "0.55",
            missile_impact * "0.4",
        ],
    )),
    // Crosscurrent.
    own(part(
        Fits::Head,
        ("crosscurrent_head", "Crosscurrent"),
        3,
        "A head far wider than it is deep, with one slit from end to end",
        &[],
    )),
    own(part(
        Fits::Torso,
        ("crosscurrent_torso", "Crosscurrent"),
        31,
        "A narrow waist between two reservoirs",
        changes![energy_max * "1.35"],
    )),
    own(part(Fits::Arms, ("crosscurrent_arms", "Crosscurrent"), 13, "A gun in each hand", &[])),
    own(part(Fits::Legs, ("crosscurrent_legs", "Crosscurrent"), 27, "Set apart, to stand still between two beams", &[])),
    own(part(Fits::Engines, ("crosscurrent_engines", "Crosscurrent"), 16, "Slim, and close to the back", &[])),
    own(great_weapon(
        (Weapon::Twin, Weapon::Twin),
        ("crosscurrent_gun", "Crosscurrent"),
        10,
        "A beam cannon in each hand, and a trigger for each. Pull both, and their beams join into one as wide as a mech. Then both are empty for a while",
        &[],
    )),
    // Marlin.
    own(part(Fits::Head, ("marlin_head", "Marlin"), 3, "A helm that narrows to an edge", &[])),
    own(part(Fits::Torso, ("marlin_torso", "Marlin"), 29, "Lean, with a long back", changes![energy_max * "1.35"])),
    own(part(Fits::Arms, ("marlin_arms", "Marlin"), 12, "Long, and very steady", &[])),
    own(part(Fits::Legs, ("marlin_legs", "Marlin"), 28, "As long as legs get", &[])),
    own(part(Fits::Engines, ("marlin_engines", "Marlin"), 17, "Two long blades of engines", &[])),
    own(great_weapon(
        (Weapon::Rifle, Weapon::Brace),
        ("marlin_gun", "Marlin"),
        11,
        "One long beam rifle for both hands, thin and through everybody on its line. The other trigger steadies it: slower on your feet, you see further and hit far harder",
        changes![brace_sees * "1.6"],
    )),
];
