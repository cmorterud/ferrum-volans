//! Armor, energy, charge, weapons, speed and height near the middle; frame times and the keys at the edges.

use crate::Draw;
use crate::Options;
use crate::frame_stats::FrameStats;
use crate::loading::Loading;
use crate::look::{Look, Style};
use crate::sim::{PLAYER, Shown, Sim};
use bevy::prelude::*;
use mech_sim::{CHEST, CoreKind, Loadout, Slot, TICKS_PER_SECOND, Weapon};

/// `{}` stands for what is in the right hand, on the shoulders and in the left hand.
const HELP: &str = "\
WASD / left stick      {move}
Mouse / right stick    look and aim
Left click / RT        {}
Right click / X        {}
Q / Y                  {}
F / R3                 view follows the target
T / wheel / D-pad right  next target
{gates}{core}
Space / LB or A        {up}
C / B                  {down}
Shift / LT             quick boost
E / RB (hold)          charge the afterburner, let go to launch
                       it goes where you look: up too
                       quick boost or pull back to break off
X / L3                 boost on and off
R restart   N next arena   Esc menu
H / D-pad down         hide everything but the picture
P / D-pad up           free camera, in free roam
F11 full screen   V vsync
M sound on and off   - and = volume
F1 hide this   F2 tuning   F4 plain look   F6 sharpness";

/// What a kind of weapon is called over its bar and among the keys, and its color.
fn label(weapon: Weapon) -> (&'static str, &'static str, Color) {
    match weapon {
        Weapon::Cannon => ("CANNON", "laser cannon", Color::srgb(0.45, 0.8, 1.0)),
        Weapon::Missile => ("MISSILES", "missile barrage", Color::srgb(1.0, 0.75, 0.35)),
        Weapon::Plasma => ("PLASMA", "plasma volley", Color::srgb(0.35, 1.0, 0.75)),
        Weapon::Rotary => ("ROTARY", "rotary cannon, hold", Color::srgb(1.0, 0.6, 0.3)),
        Weapon::Shell => ("SHELL", "shell cannon", Color::srgb(1.0, 0.5, 0.4)),
        Weapon::Scatter => ("SCATTER", "scatter cannon", Color::srgb(1.0, 0.65, 0.4)),
        Weapon::Rocket => ("ROCKETS", "rocket volley", Color::srgb(1.0, 0.7, 0.3)),
        Weapon::Mortar => ("MORTARS", "siege mortars", Color::srgb(1.0, 0.55, 0.3)),
        Weapon::Cluster | Weapon::Bomblet => ("CLUSTER", "cluster shell", Color::srgb(1.0, 0.7, 0.45)),
        Weapon::Rail => ("RAIL GUN", "rail gun, hold", Color::srgb(0.85, 0.92, 1.0)),
        Weapon::Arc => ("LIGHTNING", "lightning", Color::srgb(0.65, 0.7, 1.0)),
        Weapon::Drone => ("DRONES", "pack of drones", Color::srgb(0.8, 0.95, 0.6)),
        Weapon::Ward => ("SHIELD", "shield, hold", Color::srgb(0.6, 0.85, 1.0)),
        Weapon::Fan => ("FAN", "fan of beams", Color::srgb(0.5, 0.95, 1.0)),
        Weapon::Coil => ("COIL", "coil, hold and let go", Color::srgb(1.0, 0.8, 0.5)),
        Weapon::Beam => ("BEAM", "beam cannon, hold", Color::srgb(0.7, 0.9, 1.0)),
    }
}

/// What a mech may have on top of its three weapons. Each has a bar like theirs.
#[derive(Clone, Copy, PartialEq)]
enum Extra {
    Core,
    Chest,
    Flares,
}

impl Extra {
    const ALL: [Self; 3] = [Self::Core, Self::Chest, Self::Flares];

    fn label(self) -> (&'static str, Color) {
        match self {
            Self::Core => ("CORE", Color::srgb(0.75, 0.7, 1.0)),
            Self::Chest => ("CHEST", Color::srgb(1.0, 0.6, 0.3)),
            Self::Flares => ("FLARES", Color::srgb(1.0, 0.85, 0.55)),
        }
    }

    fn is_on(self, loadout: &Loadout) -> bool {
        match self {
            Self::Core => loadout.core().is_some(),
            Self::Chest => loadout.has_chest_guns(),
            Self::Flares => loadout.has_flares(),
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq)]
enum Piece {
    Armor,
    ArmorNumber,
    /// How near a weapon is to ready.
    Loaded(Slot),
    WeaponName(Slot),
    /// The same for what only some mechs have, and the whole of that, name and all.
    Extra(Extra),
    ExtraColumn(Extra),
    Score,
    Energy,
    Charge,
    Speed,
    Height,
    State,
    Frames,
    Help,
    Loading,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, (bars, words, shown_or_not).in_set(Draw::Hud));
}

/// Letters of this size, with a shadow that keeps them readable over snow and fire.
pub fn small(size: f32) -> (TextFont, TextShadow) {
    let shadow = TextShadow { offset: Vec2::splat(1.5), color: Color::linear_rgba(0.0, 0.0, 0.0, 0.8) };
    (TextFont { font_size: FontSize::Px(size), ..default() }, shadow)
}

fn build(mut commands: Commands, options: Res<Options>, sim: Res<Sim>) {
    let loadout = &sim.player().loadout;
    let grey = TextColor(Color::srgba(0.85, 0.9, 0.95, 0.85));
    // Everything around the middle of the screen hangs from one centred column.
    let middle = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    commands.spawn((
        middle,
        children![(Node { width: px(5), height: px(5), ..default() }, BackgroundColor(Color::srgba(0.6, 1.0, 0.9, 0.9)))],
    ));
    let bar = |piece: Piece, height: f32, color: Color| {
        let frame = Node { width: px(360), height: px(height), ..default() };
        let fill = Node { width: percent(100), height: percent(100), ..default() };
        (frame, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)), children![(piece, fill, BackgroundColor(color))])
    };
    // Speed, the two bars, height, in one row along the bottom.
    let reading = |piece: Piece, justify: Justify| {
        (piece, Text::default(), small(24.0), grey, TextLayout::justify(justify), Node { width: px(130), ..default() })
    };
    let row = Node {
        position_type: PositionType::Absolute,
        bottom: px(26),
        width: percent(100),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        column_gap: px(16),
        ..default()
    };
    // How near each weapon is to ready, over the bars.
    let column = Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(2), ..default() };
    let load = |piece: Piece, color: Color| {
        let frame = Node { width: px(114), height: px(6), ..default() };
        let fill = Node { width: percent(100), height: percent(100), ..default() };
        (frame, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)), children![(piece, fill, BackgroundColor(color))])
    };
    let weapon = |slot: Slot| {
        let (name, _, color) = label(loadout.weapon(slot));
        let name = (Piece::WeaponName(slot), Text::new(name), small(13.0), grey);
        (column.clone(), children![name, load(Piece::Loaded(slot), color)])
    };
    let extra = |extra: Extra| {
        let (name, color) = extra.label();
        (
            Piece::ExtraColumn(extra),
            Node { display: Display::None, ..column.clone() },
            // `bars` colors what has a background.
            BackgroundColor(Color::NONE),
            children![(Text::new(name), small(13.0), grey), load(Piece::Extra(extra), color)],
        )
    };
    let weapons = Node {
        position_type: PositionType::Absolute,
        bottom: px(84),
        width: percent(100),
        justify_content: JustifyContent::Center,
        column_gap: px(9),
        ..default()
    };
    commands.spawn((weapons, children![weapon(Slot::RightHand), weapon(Slot::Shoulders), weapon(Slot::LeftHand)])).with_children(
        |row| {
            for one in Extra::ALL {
                row.spawn(extra(one));
            }
        },
    );
    let top = Node {
        position_type: PositionType::Absolute,
        top: px(34),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    commands.spawn((top, children![(Piece::Score, Text::default(), small(20.0), grey)]));
    commands.spawn(row).with_children(|row| {
        row.spawn(reading(Piece::Speed, Justify::Right));
        row.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(5), ..default() }).with_children(|bars| {
            bars.spawn(bar(Piece::Charge, 8.0, Color::srgb(1.0, 0.55, 0.15)));
            bars.spawn(bar(Piece::Energy, 12.0, Color::WHITE));
            bars.spawn(bar(Piece::Armor, 12.0, Color::WHITE));
        });
        row.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|column| {
            column.spawn(reading(Piece::Height, Justify::Left));
            column.spawn(reading(Piece::ArmorNumber, Justify::Left));
        });
    });
    // What it is doing, above the middle, where the mech never covers it.
    commands
        .spawn((above_middle(), children![(Piece::State, Text::default(), small(22.0), TextColor(Color::srgb(1.0, 0.7, 0.35)))]));
    let corner = |top: Val, bottom: Val| Node { position_type: PositionType::Absolute, left: px(14), top, bottom, ..default() };
    commands.spawn((Piece::Frames, Text::default(), small(15.0), grey, corner(px(12), auto())));
    // Nobody is at the keys in a scripted run, and they would cover its pictures.
    let keys = if options.scripted() { Visibility::Hidden } else { Visibility::Inherited };
    commands.spawn((keys, Piece::Help, Text::new(help(loadout, sim.in_space())), small(14.0), grey, corner(auto(), px(14))));
    let bottom = Node { bottom: px(80), top: auto(), ..above_middle() };
    commands.spawn((bottom, children![(Piece::Loading, Text::default(), small(22.0), grey)]));
}

fn help(loadout: &Loadout, in_space: bool) -> String {
    let (ahead, up, down) = if in_space {
        ("fly, and forward is where you look", "straight up", "straight down")
    } else {
        ("move", "jump, hold to climb", "hover on and off, in the air")
    };
    let gates = if loadout.has_chest_guns() { "G / D-pad left         open the chest guns, or close them\n" } else { "" };
    let core = if loadout.core().is_some() { "Z / D-pad up           spend the core, once it is full\n" } else { "" };
    let text = HELP.replace("{gates}", gates).replace("{core}", core);
    let text = text.replace("{move}", ahead).replace("{up}", up).replace("{down}", down);
    Slot::MOUNTS.iter().fold(text, |text, slot| text.replacen("{}", label(loadout.weapon(*slot)).1, 1))
}

fn above_middle() -> Node {
    Node {
        position_type: PositionType::Absolute,
        top: percent(24),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn bars(sim: Res<Sim>, mut bars: Query<(&Piece, &mut Node, &mut BackgroundColor)>) {
    let mech = sim.player();
    let rig = sim.world.rig(PLAYER);
    let tuning = &rig.body;
    let full: f32 = tuning.energy_max.to_num();
    // Dim while it loads and bright when it is ready.
    let load = |wait: u16, reload: mech_sim::Fp, color: Color| {
        let left = f32::from(wait) / (reload.to_num::<f32>() * TICKS_PER_SECOND as f32).max(1.0);
        (percent((1.0 - left).clamp(0.0, 1.0) * 100.0), if wait == 0 { color } else { color.with_alpha(0.4) })
    };
    for (piece, mut node, mut color) in &mut bars {
        match *piece {
            Piece::Energy => {
                node.width = percent(mech.energy.to_num::<f32>() / full * 100.0);
                color.0 = if mech.burnout { Color::srgb(1.0, 0.2, 0.12) } else { Color::srgb(0.35, 0.85, 1.0) };
            }
            Piece::Charge => {
                let charge: f32 = if mech.charging { mech.charge.to_num() } else { 0.0 };
                node.width = percent(charge * 100.0);
                color.0 = if charge >= 1.0 { Color::WHITE } else { Color::srgb(1.0, 0.55, 0.15) };
            }
            Piece::Armor => {
                let left = mech.armor.to_num::<f32>() / tuning.armor_max.to_num::<f32>();
                node.width = percent(left * 100.0);
                color.0 = if left < 0.3 { Color::srgb(1.0, 0.25, 0.15) } else { Color::srgb(0.85, 0.9, 0.8) };
            }
            Piece::Extra(extra) => {
                let (guns, (_, bright)) = (&rig.weapons[CHEST], extra.label());
                (node.width, color.0) = match extra {
                    // While they fire, what is left in the drums.
                    Extra::Chest if mech.gates_open() => {
                        (percent(f32::from(mech.chest.left) / guns.rotary_rounds.to_num::<f32>() * 100.0), bright)
                    }
                    // It pulses for as long as it waits to be spent.
                    Extra::Core if mech.core_ready() => {
                        let pulse = 0.5 + 0.5 * (sim.world.tick as f32 * 0.16).sin();
                        (percent(100), bright.mix(&Color::WHITE, pulse))
                    }
                    Extra::Core if mech.core.left > 0 => {
                        let whole = match mech.loadout.core() {
                            Some(CoreKind::Floodtide) => tuning.flood_time,
                            Some(CoreKind::Broadside) => tuning.broadside_time,
                            _ => tuning.molt_time,
                        };
                        let whole = whole.to_num::<f32>() * TICKS_PER_SECOND as f32;
                        (percent(f32::from(mech.core.left) / whole.max(1.0) * 100.0), Color::WHITE)
                    }
                    Extra::Core => (percent(mech.core.charge.to_num::<f32>() * 100.0), bright.with_alpha(0.55)),
                    Extra::Chest => load(mech.chest.wait, guns.rotary_reload, bright),
                    Extra::Flares => load(mech.flares.wait, tuning.flare_reload, bright),
                };
            }
            Piece::ExtraColumn(extra) => {
                let display = if extra.is_on(&mech.loadout) { Display::Flex } else { Display::None };
                if node.display != display {
                    node.display = display;
                }
            }
            Piece::Loaded(slot) => {
                let (state, weapon) = (mech.weapons[slot.mount()], mech.loadout.weapon(slot));
                let (own, (_, _, bright)) = (&rig.weapons[slot.mount()], label(weapon));
                (node.width, color.0) = match weapon {
                    Weapon::Cannon => load(state.wait, own.cannon_reload, bright),
                    Weapon::Missile => load(state.wait, own.missile_reload, bright),
                    Weapon::Plasma => load(state.wait, own.plasma_reload, bright),
                    Weapon::Shell => load(state.wait, own.shell_reload, bright),
                    Weapon::Scatter => load(state.wait, own.scatter_reload, bright),
                    Weapon::Rocket => load(state.wait, own.volley_reload, bright),
                    Weapon::Mortar => load(state.wait, own.mortar_reload, bright),
                    Weapon::Cluster | Weapon::Bomblet => load(state.wait, own.cluster_reload, bright),
                    // While it fires, what is left in the drum.
                    Weapon::Rotary if state.left > 0 => {
                        (percent(f32::from(state.left) / own.rotary_rounds.to_num::<f32>() * 100.0), bright)
                    }
                    Weapon::Rotary => load(state.wait, own.rotary_reload, bright),
                    // It fills with white light, and then runs out as it burns.
                    Weapon::Beam | Weapon::Rail if mech.beam.is_some() && state.windup > 0 => {
                        let full = sim.world.charge(PLAYER).map_or(0.0, |full| full.to_num::<f32>());
                        (percent(full * 100.0), Color::WHITE)
                    }
                    // White while it winds, and then it runs out.
                    Weapon::Coil if mech.beam.is_some() => {
                        let full = sim.world.charge(PLAYER).map_or(0.0, |full| full.to_num::<f32>());
                        (percent(full * 100.0), if state.left > 0 { bright } else { Color::WHITE })
                    }
                    Weapon::Coil => load(state.wait, own.coil_vent, bright),
                    Weapon::Rail => load(state.wait, own.rail_reload, bright),
                    Weapon::Arc => load(state.wait, own.arc_reload, bright),
                    Weapon::Fan if state.left > 0 => {
                        let whole = own.fan_burn.to_num::<f32>() * TICKS_PER_SECOND as f32;
                        (percent(f32::from(state.left) / whole.max(1.0) * 100.0), bright)
                    }
                    Weapon::Fan => load(state.wait, own.fan_reload, bright),
                    // How many of them are still up.
                    Weapon::Drone if sim.world.drones.iter().any(|drone| usize::from(drone.owner) == PLAYER) => {
                        let up = sim.world.drones.iter().filter(|drone| usize::from(drone.owner) == PLAYER).count();
                        (percent(up as f32 / own.drone_count.to_num::<f32>().max(1.0) * 100.0), bright)
                    }
                    Weapon::Drone => load(state.wait, own.drone_reload, bright),
                    // How much it has swallowed.
                    Weapon::Ward if state.left > 0 => {
                        let store = mech.wards[usize::from(slot == Slot::LeftHand)].to_num::<f32>();
                        (percent((store / own.ward_most.to_num::<f32>().max(1.0)).max(0.03) * 100.0), Color::WHITE)
                    }
                    Weapon::Ward => load(state.wait, own.ward_reload, bright),
                    Weapon::Beam if mech.beam.is_some() => {
                        let whole = own.beam_burn.to_num::<f32>() * TICKS_PER_SECOND as f32;
                        (percent(f32::from(state.left) / whole.max(1.0) * 100.0), bright)
                    }
                    Weapon::Beam => load(state.wait, own.beam_vent, bright),
                };
            }
            _ => {}
        }
    }
}

fn words(
    time: Res<Time<Real>>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    stats: Res<FrameStats>,
    look: Res<Look>,
    loading: Res<Loading>,
    mut texts: Query<(&Piece, &mut Text)>,
    mut wait: Local<f32>,
) {
    // Numbers that change every frame can't be read, and each change costs a new layout.
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 0.08;
    let mech = sim.player();
    for (piece, mut text) in &mut texts {
        let words = match piece {
            Piece::Speed => format!("{:.0} m/s", shown.player().velocity.length()),
            // Off the ground there is nothing to be high over.
            Piece::Height if sim.in_space() => String::new(),
            // Down is only ever in a crevasse.
            Piece::Height if shown.player().position.y < -0.5 => format!("{:.0} m down", -shown.player().position.y),
            Piece::Height => format!("{:.0} m up", shown.player().position.y.max(0.0)),
            Piece::State => {
                let state = if sim.world.battle.as_ref().is_some_and(|battle| battle.winner.is_some()) {
                    // Who won is all there is to say.
                    ""
                } else if !mech.alive() {
                    "DESTROYED"
                } else if mech.stagger_ticks > 0 {
                    "STAGGERED: QUICK BOOST OUT"
                } else if sim.at_the_edge() > 0.4 {
                    "EDGE OF THE FIELD: TURN BACK"
                } else if sim.world.thin_ice_under(PLAYER).is_some_and(|worn| worn > 0.3) {
                    "THIN ICE: KEEP MOVING"
                } else if mech.gates_open() {
                    "CHEST OPEN: HITS HURT MORE"
                } else if mech.burnout {
                    "BURNOUT"
                } else if mech.burn_ticks > 0 {
                    "AFTERBURNER"
                } else if mech.charging && mech.charge == 1 {
                    "CHARGED: LET GO"
                } else if mech.charging {
                    "CHARGING"
                } else if mech.hovering {
                    "HOVER"
                } else if !mech.boosting {
                    "BOOST OFF"
                } else {
                    ""
                };
                state.to_string()
            }
            Piece::Loading if look.wanted != look.shown && loading.played => "Loading the detailed look".to_string(),
            Piece::Loading => String::new(),
            Piece::Frames if stats.recent.frames > 0 && look.shown == Style::Plain => format!("{}   plain look", stats.recent),
            Piece::ArmorNumber => format!("{:.0} AP", mech.armor),
            Piece::Score if sim.alone() => "free roam".to_string(),
            // It has readouts of its own (mission.rs).
            Piece::Score if sim.world.mission.is_some() => String::new(),
            Piece::Score if sim.world.battle.is_some() => format!("you destroyed {}", mech.kills),
            Piece::Score => {
                let lost: u16 = sim.world.mechs[1..].iter().map(|mech| mech.kills).sum();
                format!("you {} : {lost} bot", mech.kills)
            }
            Piece::WeaponName(slot) => label(mech.loadout.weapon(*slot)).0.into(),
            Piece::Help => help(&mech.loadout, sim.in_space()),
            Piece::Frames if stats.recent.frames > 0 => stats.recent.to_string(),
            _ => continue,
        };
        if text.0 != words {
            text.0 = words;
        }
    }
}

fn shown_or_not(keys: Res<ButtonInput<KeyCode>>, mut pieces: Query<(&Piece, &mut Visibility)>) {
    for (piece, mut visibility) in &mut pieces {
        if *piece == Piece::Help && keys.just_pressed(KeyCode::F1) {
            *visibility = if *visibility == Visibility::Hidden { Visibility::Inherited } else { Visibility::Hidden };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keys_on_the_screen_say_what_they_do_with_and_without_gravity() {
        let (ground, space) = (help(&Loadout::default(), false), help(&Loadout::default(), true));
        assert!(ground.contains("C / B                  hover on and off") && ground.contains("laser cannon"));
        assert!(space.contains("C / B                  straight down") && !space.contains("hover"));
        for text in [ground, space] {
            assert!(!text.contains(['{', '}']), "{text}");
        }
    }
}
