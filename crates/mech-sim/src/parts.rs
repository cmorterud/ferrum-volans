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
    Item { id, name, about, fits, fires: None, also_fires: None, weight, changes, chest: None }
}

const fn weapon(
    fires: Weapon,
    (id, name): (&'static str, &'static str),
    weight: i32,
    about: &'static str,
    changes: &'static [Change],
) -> Item {
    let fits = if matches!(fires, Weapon::Missile | Weapon::Rocket | Weapon::Mortar | Weapon::Drone) {
        Fits::Shoulders
    } else {
        Fits::Hand
    };
    Item { id, name, about, fits, fires: Some(fires), also_fires: None, weight, changes, chest: None }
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
    }
}

pub static ITEMS: &[Item] = &[
    part(Fits::Head, ("watchman", "Watchman"), 3, "Sees well enough at any range", &[]),
    part(
        Fits::Head,
        ("lookout", "Lookout"),
        4,
        "Locks from much farther and sooner, but only near the middle of the view",
        changes![lock_range * "1.4", lock_time * "0.7", lock_cone * "0.7"],
    ),
    part(
        Fits::Head,
        ("anchorite", "Anchorite"),
        7,
        "A thick hood with one slit: hard to daze, and it sees far, but it is slow to find a target",
        changes![stagger_limit * "1.12", lock_range * "1.2", lock_time * "1.25"],
    ),
    part(
        Fits::Head,
        ("masthead", "Masthead"),
        8,
        "A battleship's conning tower with a range finder: it locks from the horizon, in its own time",
        changes![lock_range * "1.5", lock_cone * "1.1", lock_time * "1.2"],
    ),
    //
    part(Fits::Torso, ("cuirass", "Cuirass"), 24, "Even armor and an even tank", &[]),
    part(
        Fits::Torso,
        ("rampart", "Rampart"),
        38,
        "Slabs of armor that take a beating before it staggers",
        changes![armor_max * "1.22", stagger_limit * "1.25", energy_max * "0.9"],
    ),
    part(
        Fits::Torso,
        ("crucible", "Crucible"),
        20,
        "A bigger reactor that drives the engines harder, behind thinner plates",
        changes![
            energy_max * "1.25",
            regen_ground * "1.2",
            regen_boost * "1.3",
            regen_air * "1.5",
            boost_speed * "1.06",
            boost_accel * "1.15",
            quick_cooldown * "0.85",
            armor_max * "0.88"
        ],
    ),
    part(
        Fits::Torso,
        ("whorl", "Whorl"),
        36,
        "A round boiler of a hull: shots glance off, and its tank is deep but slow to fill",
        changes![armor_max * "1.14", energy_max * "1.2", stagger_limit * "1.1", regen_ground * "0.85", regen_boost * "0.85"],
    ),
    part(
        Fits::Torso,
        ("barbette", "Barbette"),
        42,
        "A dead ship's gun turret: walls of armor and a hoist that feeds shells faster, with little room for a tank",
        changes![armor_max * "1.2", energy_max * "0.88", shell_reload * "0.92", mortar_reload * "0.92", cluster_reload * "0.92"],
    ),
    Item {
        chest: Some(changes![
            rotary_rounds + "34",
            rotary_gap * "0.4",
            rotary_windup * "2.5",
            rotary_reload * "4",
            rotary_damage * "0.85",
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
    //
    part(Fits::Arms, ("journeyman", "Journeyman"), 12, "Steady with anything", &[]),
    part(
        Fits::Arms,
        ("stonemason", "Stonemason"),
        18,
        "Thick arms that soak up recoil and load faster",
        changes![
            armor_max * "1.05",
            cannon_recoil * "0.5",
            rotary_recoil * "0.5",
            shell_recoil * "0.5",
            beam_recoil * "0.5",
            scatter_recoil * "0.5",
            cluster_recoil * "0.5",
            rail_recoil * "0.5",
            cannon_reload * "0.88",
            plasma_reload * "0.88",
            rotary_reload * "0.88",
            shell_reload * "0.88",
            beam_vent * "0.88"
        ],
    ),
    part(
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
    ),
    part(
        Fits::Arms,
        ("bosun", "Bosun"),
        17,
        "Arms that pass ammunition: whatever sits on the shoulders is loaded again sooner",
        changes![missile_reload * "0.86", volley_reload * "0.86", mortar_reload * "0.86", drone_reload * "0.86"],
    ),
    //
    part(Fits::Legs, ("strider", "Strider"), 28, "Walks, jumps and lands without fuss", &[]),
    part(
        Fits::Legs,
        ("buttress", "Buttress"),
        40,
        "Wide and planted: it lands from any height and shrugs off hits",
        changes![armor_max * "1.12", stagger_limit * "1.2", heavy_landing * "1.7", ground_brake * "1.5", jump_speed * "0.85"],
    ),
    part(
        Fits::Legs,
        ("heron", "Heron"),
        21,
        "Long and light, for leaping and climbing",
        changes![jump_speed * "1.3", climb_speed * "1.2", climb_drain * "0.75", walk_speed * "1.3", armor_max * "0.92"],
    ),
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
    part(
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
    ),
    part(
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
    ),
    //
    part(Fits::Engines, ("tradewind", "Tradewind"), 18, "Strong at everything", &[]),
    part(
        Fits::Engines,
        ("thunderhead", "Thunderhead"),
        25,
        "Built for the afterburner: a harder, faster, longer launch",
        changes![
            burn_speed * "1.2",
            burn_accel * "1.4",
            burn_time * "1.15",
            burn_charge_time * "1.2",
            burn_cost * "1.15",
            boost_accel * "1.1",
        ],
    ),
    part(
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
    ),
    part(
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
    ),
    part(
        Fits::Engines,
        ("stokehold", "Stokehold"),
        26,
        "Two ship's furnaces under funnels: slow to answer a dash, but they burn long and fill the tank quickly",
        changes![regen_ground * "1.2", regen_boost * "1.2", burn_time * "1.25", boost_accel * "1.1", quick_cooldown * "1.15"],
    ),
    //
    weapon(Weapon::Cannon, ("sunspear", "Sunspear"), 6, "Laser cannon: one fast, heavy bolt", &[]),
    weapon(
        Weapon::Cannon,
        ("daybreaker", "Daybreaker"),
        12,
        "Siege laser: a long glow, then a bolt that nearly staggers by itself",
        changes![
            cannon_damage * "1.9",
            cannon_impact * "2.1",
            cannon_push * "1.8",
            cannon_recoil * "2.2",
            cannon_reload * "2.2",
            cannon_windup * "2",
            cannon_speed * "1.2",
        ],
    ),
    weapon(Weapon::Plasma, ("breakwater", "Breakwater"), 5, "Plasma in three wide waves", &[]),
    weapon(
        Weapon::Plasma,
        ("landslide", "Landslide"),
        9,
        "Three great orbs at a time, each a wrecking ball",
        changes![
            plasma_waves + "-1",
            plasma_orbs + "-4",
            plasma_spread * "1.7",
            plasma_gap * "2",
            plasma_damage * "2.4",
            plasma_impact * "2.2",
            plasma_push * "2.5",
            plasma_blast * "1.8",
            plasma_speed * "1.1",
        ],
    ),
    weapon(
        Weapon::Rotary,
        ("millstone", "Millstone"),
        9,
        "Rotary cannon: spins up, then pours out heavy rounds for as long as you hold it",
        &[],
    ),
    weapon(
        Weapon::Shell,
        ("bellringer", "Bellringer"),
        10,
        "Heavy cannon: one great shell at a time that throws whatever it hits, and kicks as hard",
        &[],
    ),
    weapon(
        Weapon::Scatter,
        ("thresher", "Thresher"),
        9,
        "Scatter cannon: fourteen heavy slugs at once. Brutal close by, and wasted past a hundred metres",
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
        "Beam cannon for both hands: hold it to charge, then sweep a great beam. The left trigger fires a quick bolt",
        changes![cannon_damage * "1.2", cannon_reload * "1.2", cannon_impact * "1.2"],
    ),
    great_weapon(
        (Weapon::Coil, Weapon::Cannon),
        ("volute", "Volute"),
        34,
        "A coil on the back and a cannon over the shoulder. Hold it to wind up a colossal beam, let go and it burns for as long as you wound it. \
         The left trigger fires a heavy bolt",
        changes![cannon_damage * "1.5", cannon_impact * "1.5", cannon_reload * "1.7", cannon_windup * "1.5"],
    ),
    great_weapon(
        (Weapon::Shell, Weapon::Scatter),
        ("epitaph", "Epitaph"),
        36,
        "The three guns of a battleship, bolted to the chest. They fire one after another, each shell as heavy as a truck. The left trigger \
         empties grapeshot from the middle one",
        changes![shell_count + "2", shell_reload * "2.5", scatter_reload * "1.5"],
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
        "Rail gun for both hands: hold it to charge, and one slug goes through walls and everybody behind them. The left trigger pours out rounds",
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
        "Eight thin beams that open like a fan and close again. Hard to get round, easy to jump over",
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
        "Forty rockets in one long roll. They don't home: sweep them where the target will be",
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
        Weapon::Drone,
        ("wolfpack", "Wolfpack"),
        9,
        "Six small jets that circle whoever you lock and fire in turn. They can be shot down, or left behind",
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
        changes![energy_max * "1.35", regen_air * "1.5"],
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
];
