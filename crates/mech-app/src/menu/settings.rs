//! What the settings page shows, and the file it is kept in. Whatever is on that page is kept
//! however it was changed: there, with a key in the middle of a fight, or in the tuning panel.

use super::{Menu, after};
use crate::Options;
use crate::bindings::Bindings;
use crate::campaign::{self, Campaign};
use crate::controls::Controls;
use crate::design::{Design, Designs};
use crate::editor::Editor;
use crate::grab;
use crate::graphics::{Edges, Graphics, Preset, Shadows};
use crate::kept;
use crate::look::{Look, Style};
use crate::nerve;
use crate::offscreen::Offscreen;
use crate::replay::booth::Booth;
use crate::replay::shelf::Shelf;
use crate::replay::tape::Recorder;
use crate::resolution::Resolution;
use crate::sim::{Fight, Sim};
use crate::survival::Run;
use crate::view_tuning::{ViewParam, ViewTuning};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::window::{MonitorSelection, PresentMode, PrimaryWindow, WindowMode};
use mech_sim::{Ace, Army, Level, Place, Target};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const FILE: &str = "settings.toml";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    /// One of the numbers of [`ViewTuning`], by its name there.
    Number(&'static str),
    Invert,
    /// Whether near misses and speed are rewarded.
    Nerve,
    /// Whether a blade's finishing cut is shown slowly.
    Cuts,
    /// Whether two mechs that launch at each other lock, or only crash.
    Joust,
    /// Whether an enemy who is badly hit loses an arm.
    Arms,
    /// All of the picture's costs at once.
    Graphics,
    Sharpness,
    Shadows,
    Edges,
    Extras,
    Detail,
    FullScreen,
    Vsync,
}

/// In the order of the page, with what each is called. Where a gamepad can't be shaken there is no line for it.
pub const ALL: &[(Setting, &str)] = &[
    (Setting::Number("volume"), "Volume"),
    (Setting::Number("music_volume"), "Music"),
    (Setting::Number("engine_volume"), "Engines"),
    (Setting::Number("warning_volume"), "Warnings"),
    (Setting::Number("radio_volume"), "Radio"),
    (Setting::Number("radio_size"), "Radio text"),
    (Setting::Number("mouse_speed"), "Mouse speed"),
    (Setting::Number("pad_speed"), "Stick speed"),
    (Setting::Invert, "Up and down"),
    (Setting::Nerve, "Nerve and speed"),
    (Setting::Cuts, "Finishing cuts"),
    (Setting::Joust, "Head-on clash"),
    (Setting::Arms, "Enemy arms"),
    (Setting::Number("shake"), "Camera shake"),
    #[cfg(not(target_os = "macos"))]
    (Setting::Number("rumble"), "Gamepad rumble"),
    (Setting::Graphics, "Graphics"),
    (Setting::Sharpness, "Sharpness"),
    (Setting::Shadows, "Shadows"),
    (Setting::Edges, "Edges"),
    (Setting::Extras, "Extra light"),
    (Setting::Detail, "Look"),
    (Setting::FullScreen, "Screen"),
    (Setting::Vsync, "Vertical sync"),
];

/// The first line about the picture, which begins the second column.
pub const PICTURE: usize = {
    let mut at = 0;
    while !matches!(ALL[at].0, Setting::Graphics) {
        at += 1;
    }
    at
};

/// A setting as it stands: in words, and as a share of the most it can be if it is an amount.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub words: String,
    pub share: Option<f32>,
}

/// Everything the settings turn.
#[derive(SystemParam)]
pub struct Knobs<'w, 's> {
    view: ResMut<'w, ViewTuning>,
    look: ResMut<'w, Look>,
    resolution: ResMut<'w, Resolution>,
    graphics: ResMut<'w, Graphics>,
    pub bindings: ResMut<'w, Bindings>,
    pub sim: ResMut<'w, Sim>,
    pub campaign: ResMut<'w, Campaign>,
    pub run: ResMut<'w, Run>,
    pub recorder: Res<'w, Recorder>,
    pub shelf: ResMut<'w, Shelf>,
    pub booth: ResMut<'w, Booth>,
    window: Query<'w, 's, &'static mut Window, With<PrimaryWindow>>,
    offscreen: Option<Res<'w, Offscreen>>,
}

fn param(name: &str) -> &'static ViewParam {
    ViewTuning::PARAMS.iter().find(|param| param.name == name).expect("a test reads every setting")
}

/// Steps as large as a list wants them: the panel's are for fine tuning.
fn step(param: &ViewParam) -> f32 {
    param.step.max(0.1)
}

impl Knobs<'_, '_> {
    /// Where the mouse is, in the window's own pixels.
    pub fn cursor(&self) -> Option<Vec2> {
        self.offscreen.as_ref().map_or_else(|| self.window.single().ok()?.physical_cursor_position(), |to| to.mouse)
    }

    pub fn read(&self, setting: Setting) -> Reading {
        let window = self.window.single().ok();
        let words = match setting {
            Setting::Number(name) => {
                let (param, value) = (param(name), param(name).get(&self.view));
                let share = (value - param.min) / (param.max - param.min);
                return Reading { words: format!("{:.0}%", value * 100.0), share: Some(share) };
            }
            Setting::Invert if self.view.invert_y > 0.5 => "Turned round",
            Setting::Invert => "Normal",
            Setting::Nerve if self.sim.shown_rules().rewards_nerve() => "Rewarded",
            Setting::Nerve => "Off",
            Setting::Cuts if self.view.slow_cuts > 0.5 => "Slowed down",
            Setting::Cuts => "At full speed",
            Setting::Joust if self.sim.shown_rules().joust_on > 0 => "On",
            Setting::Joust => "Off",
            Setting::Arms if self.sim.shown_rules().limb_on > 0 => "Can be shot off",
            Setting::Arms => "Stay on",
            Setting::Detail if self.look.wanted == Style::Art => "Detailed",
            Setting::Detail => "Plain blocks",
            Setting::Graphics => match Preset::of(&self.graphics, self.resolution.chosen()) {
                Some(preset) => return Reading { words: capital(Preset::NAMES[preset as usize]), share: None },
                None => "Your own mix",
            },
            Setting::Shadows => return Reading { words: capital(Shadows::NAMES[self.graphics.shadows as usize]), share: None },
            Setting::Edges => return Reading { words: capital(Edges::NAMES[self.graphics.edges as usize]), share: None },
            Setting::Extras if self.graphics.extras => "On",
            Setting::Extras => "Off",
            Setting::Sharpness => return Reading { words: capital(Resolution::NAMES[self.resolution.chosen()]), share: None },
            Setting::FullScreen if window.is_some_and(|window| window.mode != WindowMode::Windowed) => "Full screen",
            Setting::FullScreen => "Window",
            Setting::Vsync if window.is_none_or(|window| window.present_mode == PresentMode::AutoVsync) => "On",
            Setting::Vsync => "Off",
        };
        Reading { words: words.into(), share: None }
    }

    /// Turns it up or down by so many steps. What has only a few choices goes round.
    pub fn turn(&mut self, setting: Setting, steps: i32) {
        match setting {
            Setting::Number(name) => {
                let (param, step) = (param(name), step(param(name)));
                // Onto the next whole step, so that it never shows 83%.
                let now = (param.get(&self.view) / step).round();
                param.set(&mut self.view, (now + steps as f32) * step);
            }
            Setting::Invert => self.view.invert_y = 1.0 - self.view.invert_y.round(),
            Setting::Nerve => {
                let on = !self.sim.shown_rules().rewards_nerve();
                self.sim.reward(on);
            }
            Setting::Cuts => self.view.slow_cuts = 1.0 - self.view.slow_cuts.round(),
            Setting::Joust => {
                let tuning = self.sim.rules();
                tuning.joust_on = grab::switch(tuning.joust_on == 0);
            }
            Setting::Arms => {
                let tuning = self.sim.rules();
                tuning.limb_on = grab::switch(tuning.limb_on == 0);
            }
            Setting::Detail => self.look.wanted = if self.look.wanted == Style::Art { Style::Plain } else { Style::Art },
            Setting::Graphics => {
                let most = Preset::ALL.len() as i32;
                // Out of a mix it goes to the nearest end.
                let next = match Preset::of(&self.graphics, self.resolution.chosen()) {
                    Some(preset) => (preset as i32 + steps).rem_euclid(most),
                    None if steps < 0 => most - 1,
                    None => 0,
                };
                self.set_graphics(Preset::ALL[next as usize]);
            }
            Setting::Shadows => self.graphics.shadows = after(&Shadows::ALL, self.graphics.shadows, steps),
            Setting::Edges => self.graphics.edges = after(&Edges::ALL, self.graphics.edges, steps),
            Setting::Extras => self.graphics.extras = !self.graphics.extras,
            Setting::Sharpness => {
                let next = (self.resolution.chosen() as i32 + steps).rem_euclid(Resolution::NAMES.len() as i32);
                self.resolution.choose(next as usize);
            }
            Setting::FullScreen => {
                if let Ok(mut window) = self.window.single_mut() {
                    let windowed = window.mode == WindowMode::Windowed;
                    window.mode = screen(windowed);
                }
            }
            Setting::Vsync => {
                if let Ok(mut window) = self.window.single_mut() {
                    let on = window.present_mode == PresentMode::AutoVsync;
                    window.present_mode = present(!on);
                }
            }
        }
    }

    fn set_graphics(&mut self, preset: Preset) {
        *self.graphics = preset.graphics();
        self.resolution.choose(preset.sharpness());
    }

    /// Sets an amount to a share of the most it can be, for a click on its bar.
    pub fn set(&mut self, setting: Setting, share: f32) {
        if let Setting::Number(name) = setting {
            let (param, step) = (param(name), step(param(name)));
            let value = param.min + (param.max - param.min) * share.clamp(0.0, 1.0);
            param.set(&mut self.view, (value / step).round() * step);
        }
    }

    fn as_table(&self) -> toml::Table {
        let mut table = toml::Table::new();
        for (setting, _) in ALL {
            let (name, value): (_, toml::Value) = match *setting {
                // Through text, or 0.8 would be saved as 0.800000011920929.
                Setting::Number(name) => {
                    (name, format!("{:.3}", param(name).get(&self.view)).parse::<f64>().expect("a number").into())
                }
                Setting::Invert => ("invert_look", (self.view.invert_y > 0.5).into()),
                Setting::Nerve => ("nerve", self.sim.own_tuning().rewards_nerve().into()),
                Setting::Cuts => ("slow_cuts", (self.view.slow_cuts > 0.5).into()),
                Setting::Joust => ("head_on_clash", (self.sim.own_tuning().joust_on > 0).into()),
                Setting::Arms => ("lose_arms", (self.sim.own_tuning().limb_on > 0).into()),
                Setting::Detail => ("detailed", (self.look.wanted == Style::Art).into()),
                // The lines that it sets say it all.
                Setting::Graphics => continue,
                Setting::Shadows => ("shadows", Shadows::NAMES[self.graphics.shadows as usize].into()),
                Setting::Edges => ("edges", Edges::NAMES[self.graphics.edges as usize].into()),
                Setting::Extras => ("extra_light", self.graphics.extras.into()),
                Setting::Sharpness => ("sharpness", Resolution::NAMES[self.resolution.chosen()].into()),
                Setting::FullScreen | Setting::Vsync => {
                    let Ok(window) = self.window.single() else { continue };
                    match setting {
                        Setting::FullScreen => ("full_screen", (window.mode != WindowMode::Windowed).into()),
                        _ => ("vsync", (window.present_mode == PresentMode::AutoVsync).into()),
                    }
                }
            };
            table.insert(name.into(), value);
        }
        let keys = self.bindings.as_table();
        if !keys.is_empty() {
            table.insert("keys".into(), keys.into());
        }
        table
    }

    /// Takes over what was kept, and says what it could not use.
    fn take(&mut self, table: &toml::Table, options: &Options) -> Vec<String> {
        let mut trouble = Vec::new();
        for (name, value) in table {
            let number = value.as_float().or(value.as_integer().map(|whole| whole as f64)).filter(|number| number.is_finite());
            let own = ALL.iter().any(|(setting, _)| *setting == Setting::Number(param_name(name)));
            match (name.as_str(), value.as_bool(), number) {
                // The fight's, read elsewhere.
                (
                    "arena" | "enemy" | "fight" | "level" | "rival" | "army" | "goals" | "weapons" | "target" | "mech" | "flown"
                    | "joined" | "pilot" | "online",
                    ..,
                ) => {}
                ("keys", ..) if value.is_table() => {
                    let (bindings, wrong) = Bindings::from_table(value.as_table().expect("it is one"));
                    *self.bindings = bindings;
                    trouble.extend(wrong);
                }
                ("invert_look", Some(on), _) => self.view.invert_y = f32::from(u8::from(on)),
                ("slow_cuts", Some(on), _) => self.view.slow_cuts = f32::from(u8::from(on)),
                // From when there was a choice. Everybody has the lunge and the parry now.
                ("blade_strikes" | "heavy_strikes", ..) => {}
                ("head_on_clash", Some(on), _) => self.sim.world.tuning.joust_on = grab::switch(on || options.joust),
                ("lose_arms", Some(on), _) => self.sim.world.tuning.limb_on = grab::switch(on || options.limbs),
                ("nerve", Some(on), _) => nerve::switch(&mut self.sim.world, on),
                // What the command line asks for wins.
                ("detailed", Some(on), _) => {
                    self.look.wanted = if on && !options.plain { Style::Art } else { Style::Plain };
                }
                // Named on the command line, all four of them are.
                ("sharpness" | "shadows" | "edges" | "extra_light", ..) if options.graphics.is_some() => {}
                ("shadows", ..) => match Shadows::NAMES.iter().position(|known| value.as_str() == Some(known)) {
                    Some(which) => self.graphics.shadows = Shadows::ALL[which],
                    None => trouble.push(format!("shadows is one of: {}", Shadows::NAMES.join(", "))),
                },
                ("edges", ..) => match Edges::NAMES.iter().position(|known| value.as_str() == Some(known)) {
                    Some(which) => self.graphics.edges = Edges::ALL[which],
                    None => trouble.push(format!("edges is one of: {}", Edges::NAMES.join(", "))),
                },
                ("extra_light", Some(on), _) => self.graphics.extras = on,
                ("sharpness", ..) => match Resolution::NAMES.iter().position(|known| value.as_str() == Some(known)) {
                    Some(which) => self.resolution.choose(which),
                    None => trouble.push(format!("sharpness is one of: {}", Resolution::NAMES.join(", "))),
                },
                ("full_screen", Some(on), _) => {
                    if let Ok(mut window) = self.window.single_mut() {
                        window.mode = screen(on);
                    }
                }
                ("vsync", Some(on), _) => {
                    if let Ok(mut window) = self.window.single_mut() {
                        window.present_mode = present(on && !options.no_vsync);
                    }
                }
                (_, _, Some(number)) if own => param(name).set(&mut self.view, number as f32),
                _ => trouble.push(format!("{name} is not a setting, or not in the right form")),
            }
        }
        trouble
    }
}

/// The name as the list of settings has it, or nothing it could have.
fn param_name(name: &str) -> &'static str {
    ViewTuning::PARAMS.iter().find(|param| param.name == name).map_or("", |param| param.name)
}

fn screen(full: bool) -> WindowMode {
    if full { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed }
}

fn present(vsync: bool) -> PresentMode {
    if vsync { PresentMode::AutoVsync } else { PresentMode::AutoNoVsync }
}

fn capital(words: &str) -> String {
    let mut letters = words.chars();
    letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect())
}

/// Where it is all kept, and what was last written there.
#[derive(Resource, Default)]
pub struct Kept {
    /// None in a scripted run, which reads and keeps nothing.
    path: Option<PathBuf>,
    table: toml::Table,
}

impl Kept {
    pub fn in_folder(folder: &Path) -> Self {
        Self { path: Some(folder.join(FILE)), table: default() }
    }

    fn write(&mut self, table: toml::Table) {
        let Some(path) = &self.path else { return };
        if table == self.table {
            return;
        }
        if let Err(why) = kept::write(path, &table.to_string()) {
            warn!("could not save {}: {why}", path.display());
        }
        self.table = table;
    }
}

/// At the start, after the tuning panel has read its own file.
pub fn load(
    options: Res<Options>,
    card: Option<Res<RenderAdapterInfo>>,
    designs: Res<Designs>,
    mut kept: ResMut<Kept>,
    mut knobs: Knobs,
    mut menu: ResMut<Menu>,
) {
    let Some(path) = &kept.path else { return };
    let read = match kept::read(path) {
        Ok(text) => text.parse::<toml::Table>().map_err(|why| why.to_string()),
        Err(why) if why.kind() == ErrorKind::NotFound => Ok(default()),
        Err(why) => Err(why.to_string()),
    };
    match read {
        Ok(table) => {
            // What nobody has said yet goes by the card.
            if let (Some(card), None) = (card, options.graphics) {
                let preset = Preset::for_card(&card);
                info!("on this card the graphics start at {}", Preset::NAMES[preset as usize]);
                knobs.set_graphics(preset);
            }
            knobs.take(&table, &options).iter().for_each(|trouble| warn!("{}: {trouble}", path.display()));
            let level = table.get("level").and_then(|name| name.as_str()).and_then(Level::named);
            menu.level = options.level.or(level).unwrap_or(menu.level);
            let army = table.get("army").and_then(|name| name.as_str()).and_then(Army::named);
            menu.army = options.army.or(army).unwrap_or(menu.army);
            menu.goals = table.get("goals").and_then(|goals| goals.as_bool()).unwrap_or(menu.goals);
            // Whoever has never seen the offer sees it once, new or not.
            menu.flown = table.get("flown").and_then(|flown| flown.as_bool()).unwrap_or(false);
            let text = |name: &str| table.get(name).and_then(|text| text.as_str()).unwrap_or_default().to_owned();
            // What was named to the program is where it goes.
            if menu.joins.is_empty() {
                menu.joins = text("joined");
            }
            menu.pilot = mech_net::name_of(&text("pilot"));
            menu.together |= text("online") == BATTLE;
            // One that was named to the program is flown.
            if options.designs[0].is_none() {
                let named = table.get("mech").and_then(|name| name.as_str());
                menu.mech = named.map_or_else(|| first_mech(&designs.chosen[0]), campaign::mech_named);
            }
            if !options.straight() {
                let target = table.get("target").and_then(|name| name.as_str()).and_then(Target::named);
                menu.target = target.unwrap_or(menu.target);
                menu.rival = table.get("rival").and_then(|name| name.as_str()).and_then(Ace::named);
                menu.sabers = table.get("weapons").and_then(|name| name.as_str()) == Some(BLADES);
            }
            if !options.straight() {
                let place = table.get("arena").and_then(|name| name.as_str()).and_then(Place::named);
                menu.place = place.unwrap_or(menu.place);
                let fight = table.get("fight").and_then(|name| name.as_str()).and_then(Fight::named);
                menu.fight = fight.filter(|fight| fight.fits(menu.place)).unwrap_or(menu.fight);
            }
        }
        Err(why) => warn!("{}: {why}", path.display()),
    }
    // What is there now is no news.
    kept.table = all(&knobs, &menu);
}

/// The mech for whoever has never picked one: the first of the ready-made, or what they had put together before there was a
/// choice.
fn first_mech(own: &Design) -> usize {
    let mechs = campaign::mechs();
    let same = mechs.iter().position(|mech| mech.design == *own);
    same.unwrap_or(if *own == Design::default() { 0 } else { mechs.len() })
}

/// What a duel is fought with, if that is nothing but blades.
const BLADES: &str = "blades";

/// What two people fight, if that isn't a duel.
const BATTLE: &str = "battle";

fn all(knobs: &Knobs, menu: &Menu) -> toml::Table {
    let mut table = knobs.as_table();
    let (place, fight) = menu.picked();
    table.insert("arena".into(), place.name().into());
    table.insert("fight".into(), fight.name().into());
    table.insert("level".into(), menu.level.name().into());
    table.insert("target".into(), menu.target.name().into());
    table.insert("army".into(), menu.army.name().into());
    table.insert("goals".into(), menu.goals.into());
    table.insert("flown".into(), menu.flown.into());
    table.insert("mech".into(), campaign::name_of(menu.mech).into());
    table.insert("weapons".into(), if menu.sabers { BLADES } else { "all" }.into());
    table.insert("online".into(), if menu.together { BATTLE } else { "duel" }.into());
    for (name, text) in [("joined", &menu.joins), ("pilot", &menu.pilot)] {
        if !text.is_empty() {
            table.insert(name.into(), text.as_str().into());
        }
    }
    if let Some(ace) = menu.rival {
        table.insert("rival".into(), ace.id().into());
    }
    table
}

/// Whenever play starts or stops, and on the way out.
pub fn keep(
    knobs: Knobs,
    menu: Res<Menu>,
    editor: Res<Editor>,
    controls: Res<Controls>,
    mut exit: MessageReader<AppExit>,
    mut kept: ResMut<Kept>,
    mut was: Local<(bool, bool)>,
) {
    let now = (controls.playing, menu.in_settings());
    let leaving = exit.read().count() > 0;
    // The editor always shows the detailed look, whatever was chosen.
    if (now != *was || leaving) && !editor.is_open() {
        *was = now;
        kept.write(all(&knobs, &menu));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    fn world(folder: &Path) -> World {
        let mut world = World::new();
        world.insert_resource(Kept::in_folder(folder));
        world.insert_resource(Look { wanted: Style::Art, shown: Style::Plain });
        world.init_resource::<ViewTuning>();
        world.init_resource::<Resolution>();
        world.init_resource::<Graphics>();
        world.init_resource::<Bindings>();
        world.init_resource::<Campaign>();
        world.init_resource::<Run>();
        world.insert_resource(Designs::named(&[None, None]));
        world.insert_resource(Sim::new(default(), default(), default(), &[default(); 2]));
        world.init_resource::<Options>();
        world.init_resource::<Menu>();
        world.init_resource::<Editor>();
        world.init_resource::<Controls>();
        world.init_resource::<crate::replay::tape::Recorder>();
        world.init_resource::<crate::replay::shelf::Shelf>();
        world.init_resource::<crate::replay::booth::Booth>();
        world.init_resource::<Messages<AppExit>>();
        world.spawn((Window::default(), PrimaryWindow));
        world
    }

    #[test]
    fn what_is_set_is_there_at_the_next_start() {
        let folder = std::env::temp_dir().join(format!("ferrum-volans-{}-settings", std::process::id()));
        let mut first = world(&folder);
        first.run_system_once(load).unwrap();
        assert!(!std::mem::replace(&mut first.resource_mut::<Menu>().flown, true), "nobody has flown before the first start");
        // Down, if it is at its most already.
        let turn_all = |mut knobs: Knobs| {
            for (setting, _) in ALL {
                let full = knobs.read(*setting).share == Some(1.0);
                knobs.turn(*setting, if full { -1 } else { 1 });
            }
        };
        first.run_system_once(turn_all).unwrap();
        first.resource_mut::<Menu>().place = Place::Shipfall;
        first.resource_mut::<Menu>().fight = Fight::Roam;
        first.resource_mut::<Menu>().level = Level::Easy;
        first.resource_mut::<Menu>().target = Target::Stands;
        first.resource_mut::<Menu>().army = Army::Rockets;
        first.resource_mut::<Menu>().goals = false;
        first.resource_mut::<Menu>().rival = Some(Ace::Odile);
        first.resource_mut::<Menu>().sabers = true;
        first.resource_mut::<Menu>().mech = 3;
        first.resource_mut::<Menu>().joins = "100.101.102.103".into();
        first.resource_mut::<Menu>().together = true;
        first.resource_mut::<Menu>().pilot = "Somebody".into();
        let kick = crate::bindings::Key::Board(KeyCode::KeyK);
        first.resource_mut::<Bindings>().put(crate::bindings::Act::Blade, 0, kick);
        first.resource_mut::<Controls>().playing = true;
        first.run_system_once(keep).unwrap();

        let read_all = |knobs: Knobs| ALL.iter().map(|(setting, _)| knobs.read(*setting).words).collect::<Vec<_>>();
        let set = first.run_system_once(read_all).unwrap();
        let mut second = world(&folder);
        let before = second.run_system_once(read_all).unwrap();
        second.run_system_once(load).unwrap();
        let after = second.run_system_once(read_all).unwrap();
        let _ = std::fs::remove_dir_all(&folder);
        assert_eq!(after, set);
        for ((before, after), (setting, _)) in before.iter().zip(&after).zip(ALL) {
            assert_ne!(before, after, "{setting:?} did not change");
        }
        let menu = second.resource::<Menu>();
        assert!(menu.place == Place::Shipfall && menu.fight == Fight::Roam && menu.level == Level::Easy);
        assert_eq!((menu.rival, menu.sabers, menu.target, menu.flown), (Some(Ace::Odile), true, Target::Stands, true));
        assert_eq!((menu.army, menu.goals, menu.mech), (Army::Rockets, false, 3));
        assert_eq!((&*menu.joins, &*menu.pilot, menu.together), ("100.101.102.103", "Somebody", true));
        assert_eq!(second.resource::<Bindings>(), first.resource::<Bindings>());
        assert_ne!(*second.resource::<Bindings>(), Bindings::default());
    }

    #[test]
    fn whoever_never_picked_a_mech_flies_what_they_built_or_else_the_first() {
        assert_eq!(first_mech(&Design::read(&Design::default().write()).unwrap()), 0);
        assert_eq!(first_mech(&Design::find("skipjack").unwrap()), campaign::mech_named("skipjack"));
        assert_eq!(first_mech(&Design::find("kestrel").unwrap()), campaign::mechs().len());
    }

    #[test]
    fn a_choice_of_graphics_sets_its_lines_and_a_change_to_one_of_them_makes_it_a_mix() {
        let mut world = world(Path::new("nowhere"));
        let mut turn = |setting: Setting, steps: i32| {
            let turned = move |mut knobs: Knobs| {
                knobs.turn(setting, steps);
                [Setting::Graphics, Setting::Sharpness, Setting::Shadows, Setting::Edges, Setting::Extras]
                    .map(|setting| knobs.read(setting).words)
            };
            world.run_system_once(turned).unwrap()
        };
        assert_eq!(turn(Setting::Graphics, 1), ["Best", "Every pixel", "Finest", "Smooth", "On"]);
        assert_eq!(turn(Setting::Graphics, 1), ["Low", "Coarse", "Simple", "Quick", "Off"]);
        assert_eq!(turn(Setting::Extras, 1)[0], "Your own mix");
        assert_eq!(turn(Setting::Graphics, 1)[0], "Low");
        assert_eq!(turn(Setting::Graphics, 2), ["High", "Balanced", "Full", "Smooth", "On"]);
    }

    #[test]
    fn a_bad_file_is_reported_and_the_rest_of_it_used() {
        let mut world = world(Path::new("nowhere"));
        let table: toml::Table =
            "fight = \"duel\"\nlevel = \"hard\"\nvolume = 0.3\nwings = 2\nkeys = { wing = [\"Q\"] }\nsharpness = \"very\"\nshadows = \"none\"\nvsync = \"no\"\nfov = 90"
                .parse()
                .unwrap();
        let take = move |mut knobs: Knobs, options: Res<Options>| knobs.take(&table, &options).len();
        assert_eq!(world.run_system_once(take).unwrap(), 6);
        assert_eq!(world.resource::<ViewTuning>().volume, 0.3);
        assert_eq!(world.resource::<ViewTuning>().fov, ViewTuning::default().fov);
    }

    #[test]
    fn an_amount_goes_in_whole_steps_and_stops_at_its_ends() {
        let mut world = world(Path::new("nowhere"));
        world.resource_mut::<ViewTuning>().volume = 0.83;
        let volume = Setting::Number("volume");
        let mut turn = |steps: i32| {
            let turned = move |mut knobs: Knobs| {
                knobs.turn(volume, steps);
                knobs.read(volume).words
            };
            world.run_system_once(turned).unwrap()
        };
        assert_eq!([turn(1), turn(1), turn(1), turn(-20), turn(1)], ["90%", "100%", "100%", "0%", "10%"]);
    }
}
