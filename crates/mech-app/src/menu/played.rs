//! From the title into fights and out of them again with nothing but a PlayStation controller. Everything between its
//! buttons and the simulation is what runs in the game, from where Bevy hears of a gamepad on. Only the controller itself is
//! made up, and nothing is drawn. Two such copies also meet over the network, by what is typed on their keys.

use super::*;
use crate::{cinema, controls, online, sony_pads};
use GamepadButton::*;
use bevy::app::{RunFixedMainLoop, RunFixedMainLoopSystems};
use bevy::ecs::message::MessageCursor;
use bevy::input::{ButtonState, InputPlugin};
use bevy::time::TimeUpdateStrategy;
use bevy::window::{CursorOptions, PrimaryWindow, WindowFocused};
use mech_sim::{EventKind, Fp, MissionKind, Outcome, Strikes, TICKS_PER_SECOND};
use std::time::Duration;

const STILL: [f32; 4] = [0.0; 4];

struct Play {
    app: App,
    /// Everything that has happened in a fight, since somebody last asked.
    heard: MessageCursor<crate::sim::Happened>,
}

impl Play {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins((bevy::time::TimePlugin, InputPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(1) / TICKS_PER_SECOND as u32))
            .insert_resource(Options::default())
            .insert_resource(Menu { page: Some(Page::Title), home: Page::Title, ..default() })
            .insert_resource(Designs::named(&[None, None]))
            .insert_resource(Look { wanted: Style::Plain, shown: Style::Plain })
            .insert_resource(Time::<Fixed>::from_hz(f64::from(TICKS_PER_SECOND)))
            .init_resource::<Loading>()
            .init_resource::<Record>()
            .init_resource::<Campaign>()
            .init_resource::<Editor>()
            .init_resource::<crate::view_tuning::ViewTuning>()
            .init_resource::<crate::resolution::Resolution>()
            .init_resource::<crate::graphics::Graphics>()
            .add_message::<WindowFocused>()
            .add_message::<crate::sim::Happened>()
            .add_message::<MissionWon>()
            .add_plugins((controls::plugin, sony_pads::gamepads))
            .add_systems(PreUpdate, (systems(), mission::again, cinema::skip).chain().after(InputSystems))
            .add_systems(FixedUpdate, (crate::sim::step, campaign::count).chain());
        // The bot is there to be fought with, and does nothing about it.
        let tuning = mech_sim::Tuning { bot_fights: Fp::ZERO, bot_moves: Fp::ZERO, ..crate::nerve::tuning(true) };
        let tuning = mech_sim::Tuning { commit_on: Fp::ONE, ..tuning }.with_strikes(Strikes::Parry);
        app.insert_resource(Sim::new(default(), Fight::Roam, tuning, &[default()]));
        app.world_mut().spawn((Window::default(), CursorOptions::default(), PrimaryWindow));
        app.world_mut().resource_mut::<Loading>().ready = true;
        let mut play = Self { app, heard: default() };
        play.hold(&[], STILL, 5);
        play
    }

    /// So many frames with these held and the sticks like that.
    fn hold(&mut self, buttons: &[GamepadButton], sticks: [f32; 4], frames: u32) {
        sony_pads::hold(&mut self.app, Some((buttons, sticks)));
        (0..frames).for_each(|_| self.app.update());
    }

    /// Presses a button as a thumb does, and gives the screen time to go dark and come back.
    fn tap(&mut self, button: GamepadButton) {
        self.hold(&[button], STILL, 4);
        self.hold(&[], STILL, 40);
    }

    fn taps<const N: usize>(&mut self, buttons: [GamepadButton; N]) {
        buttons.into_iter().for_each(|button| self.tap(button));
    }

    fn menu(&self) -> &Menu {
        self.app.world().resource()
    }

    fn page(&self) -> Option<Page> {
        self.menu().page
    }

    /// Down the page to this row, and picks it.
    fn pick(&mut self, row: Row) {
        for _ in 0..self.menu().rows().len() {
            if self.menu().rows()[self.menu().row] == row {
                return self.tap(South);
            }
            self.tap(DPadDown);
        }
        panic!("{:?} has no {row:?}", self.page());
    }

    fn sim(&mut self) -> Mut<'_, Sim> {
        self.app.world_mut().resource_mut()
    }

    fn controls(&self) -> &Controls {
        self.app.world().resource()
    }

    fn plays(&self) -> bool {
        self.controls().playing && self.page().is_none()
    }

    /// Whether the player's mech did this since the last time somebody asked for anything.
    fn did(&mut self, what: impl Fn(&EventKind) -> bool) -> bool {
        let all = self.app.world().resource::<Messages<crate::sim::Happened>>();
        self.heard.read(all).filter(|event| event.0.mech == crate::sim::PLAYER).any(|event| what(&event.0.kind))
    }

    /// Holds these for so long, and says whether that made the mech do this.
    fn does(&mut self, buttons: &[GamepadButton], sticks: [f32; 4], frames: u32, what: fn(&EventKind) -> bool) -> bool {
        self.did(|_| false);
        // Nothing that is said stays for longer than two frames.
        let mut done = false;
        for _ in 0..frames {
            self.hold(buttons, sticks, 1);
            done |= self.did(what);
        }
        self.hold(&[], STILL, 1);
        done | self.did(what)
    }

    /// All that takes a while is over, and the mech is whole and stands far enough off to be left alone.
    fn rest(&mut self) {
        self.hold(&[], STILL, 180);
        let mut sim = self.sim();
        let full = sim.world.tuning_of(0).armor_max;
        sim.world.mechs[0].armor = full;
    }
}

/// The keys, for what a controller can't do.
impl Play {
    /// As a system says it: which key it is, and the letter that comes of it.
    fn key(&mut self, key: KeyCode, typed: Typed) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            let text = match &typed {
                Typed::Character(letter) if state == ButtonState::Pressed => Some(letter.clone()),
                _ => None,
            };
            let logical_key = typed.clone();
            let window = Entity::PLACEHOLDER;
            self.app.world_mut().write_message(KeyboardInput { key_code: key, logical_key, state, text, repeat: false, window });
            (0..4).for_each(|_| self.app.update());
        }
    }

    fn types(&mut self, text: &str) {
        for letter in text.chars() {
            // What these two do on every other page, they don't do here.
            let key = match letter {
                's' => KeyCode::KeyS,
                'w' => KeyCode::KeyW,
                _ => KeyCode::F20,
            };
            self.key(key, Typed::Character(letter.to_string().into()));
        }
    }

    fn enter(&mut self) {
        self.key(KeyCode::Enter, Typed::Enter);
        self.hold(&[], STILL, 40);
    }

    /// A copy that can meet others, whose host waits at this port.
    fn at_port(port: u16) -> Self {
        let mut play = Self::new();
        let wanted = online::Wanted { port, ..default() };
        let online = online::Online::new(wanted, &Options::default(), false);
        let meets = online::meet.before(controls::start_or_pause).in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop);
        play.app.insert_resource(online).add_systems(RunFixedMainLoop, meets);
        play
    }

    fn told(&self) -> online::Told {
        self.app.world().resource::<online::Online>().told()
    }

    fn says(&self) -> String {
        self.told().says.join(" ")
    }
}

/// A port that nothing waits at right now.
fn free_port() -> u16 {
    std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

/// Lets both go on, about as fast as they would, until that is so.
fn until(copies: &mut [Play; 2], what: &str, so: impl Fn(&[Play; 2]) -> bool) {
    for _ in 0..6_000 {
        if so(copies) {
            return;
        }
        copies.iter_mut().for_each(|play| play.app.update());
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("never: {what}. {:?}, {:?}", copies[0].told(), copies[1].told());
}

#[test]
fn an_address_and_a_name_are_typed_in_and_the_keys_do_nothing_else_meanwhile() {
    let mut play = Play::new();
    play.pick(Row::Online);
    assert_eq!(play.page(), Some(Page::Online));
    play.pick(Row::Pilot);
    play.types("ws <>s");
    play.key(KeyCode::Backspace, Typed::Backspace);
    assert_eq!((&*play.menu().pilot, play.menu().rows()[play.menu().row]), ("ws ", Row::Pilot));
    play.enter();
    assert!(!play.menu().is_asking() && play.page() == Some(Page::Online));

    // Whoever never was anywhere can type at once.
    play.pick(Row::Join);
    play.types("192.0.2.7 !");
    assert_eq!((&*play.menu().joins, &play.menu().calls), ("192.0.2.7", &None));
    play.enter();
    assert_eq!(play.menu().calls, Some(Call::Guest("192.0.2.7".into())));
    play.tap(East);
    assert_eq!((play.page(), &play.menu().calls), (Some(Page::Online), &None), "going back is giving up");
    // The next time the address is still there, and one press goes to it.
    play.pick(Row::Join);
    play.tap(South);
    assert!(play.menu().calls.is_some());
    play.tap(DPadUp);
    play.tap(South);
    play.types("0");
    assert_eq!((&*play.menu().joins, &play.menu().calls), ("192.0.2.70", &None), "another address is another try");
    let menu = &mut *play.app.world_mut().resource_mut::<Menu>();
    menu.paste("Join me at 100.101.102.103, I'm waiting.");
    assert_eq!(menu.joins, "100.101.102.103");
    menu.paste("\nmy-computer.tail1234.ts.net\n");
    assert_eq!(menu.joins, "my-computer.tail1234.ts.net");
}

#[test]
fn whoever_only_picks_a_mech_or_a_place_for_an_online_duel_comes_back_to_it() {
    let mut play = Play::new();
    play.pick(Row::Online);
    play.pick(Row::YourMech);
    assert_eq!(play.page(), Some(Page::Mechs));
    play.taps([DPadDown, South]);
    assert_eq!((play.page(), play.menu().mech), (Some(Page::Online), 1));
    let place = play.menu().place;
    play.pick(Row::Place);
    assert!(play.page() == Some(Page::Online) && play.menu().place != place);
    play.tap(East);
    assert_eq!(play.page(), Some(Page::Title));
    play.pick(Row::FreePlay);
    play.pick(Row::YourMech);
    play.tap(East);
    assert_eq!(play.page(), Some(Page::FreePlay), "and to free play from there");
}

/// Two whole copies of the game, but for what is drawn, and a real way between them.
#[test]
fn two_copies_meet_by_the_menu_fight_and_can_do_it_again() {
    let port = free_port();
    let mut copies = [Play::at_port(port), Play::at_port(port)];
    // The guest is there too early, and is told so.
    copies[1].app.world_mut().resource_mut::<Menu>().pilot = "Guest".into();
    copies[1].pick(Row::Online);
    copies[1].pick(Row::Join);
    copies[1].types(&format!("127.0.0.1:{port}"));
    copies[1].enter();
    until(&mut copies, "nobody waits there", |copies| copies[1].says().contains("no game waits on it"));
    copies[0].pick(Row::Online);
    copies[0].pick(Row::Host);
    let fights = |play: &Play| {
        let sim = play.app.world().resource::<Sim>();
        play.plays() && sim.fight() == Fight::Online && sim.ticks() > 30
    };
    until(&mut copies, "both fight", |copies| copies.iter().all(fights));

    // One of them has enough. The other one waits again, and knows why.
    copies[1].tap(Start);
    copies[1].pick(Row::Leave);
    assert_eq!((copies[1].page(), &copies[1].menu().calls), (Some(Page::Title), &None));
    until(&mut copies, "the host waits again", |copies| {
        copies[0].page() == Some(Page::Host) && copies[0].says() == "Guest has left. Waiting for somebody again."
    });
    copies[1].pick(Row::Online);
    copies[1].pick(Row::Join);
    copies[1].tap(South);
    until(&mut copies, "both fight again", |copies| copies.iter().all(fights));

    // The other way round, the guest is where one press leads back.
    copies[0].tap(Start);
    copies[0].pick(Row::Leave);
    until(&mut copies, "the guest is told", |copies| copies[1].page() == Some(Page::Join));
    assert!(copies[1].menu().calls.is_none() && copies[1].says().ends_with("has left."), "{}", copies[1].says());
    assert_eq!(copies[1].menu().rows()[copies[1].menu().row], Row::Knock);
}

#[test]
fn two_who_cannot_play_each_other_both_read_why() {
    let port = free_port();
    let mut copies = [Play::at_port(port), Play::at_port(port)];
    copies[1].app.world_mut().resource_mut::<online::Online>().be_another_version();
    copies[0].pick(Row::Online);
    copies[0].pick(Row::Host);
    let waits = copies[0].says();
    assert!(waits.starts_with("Nobody is here yet"), "{waits}");
    copies[1].pick(Row::Online);
    copies[1].pick(Row::Join);
    copies[1].types(&format!("127.0.0.1:{port}"));
    copies[1].enter();
    until(&mut copies, "the guest reads it", |copies| copies[1].says().starts_with("Other version"));
    assert!(copies[1].menu().calls.is_none() && copies[1].page() == Some(Page::Join));
    until(&mut copies, "the host reads it", |copies| copies[0].says().contains("another version of the game"));
    assert!(copies[0].menu().calls.is_some(), "and goes on waiting");

    // A second copy on the same computer can't wait there as well.
    copies[1].tap(East);
    copies[1].pick(Row::Host);
    assert!(copies[1].says().contains("waits there already"), "{}", copies[1].says());
}

fn duel() -> Play {
    let mut play = Play::new();
    // What the player built themselves, which has a weapon on every button.
    play.app.world_mut().resource_mut::<Menu>().mech = campaign::mechs().len();
    play.taps([Start, South]);
    assert!(play.plays() && play.sim().fight() == Fight::Duel, "{:?}", play.page());
    play.hold(&[], STILL, 60);
    play
}

#[test]
fn every_move_of_a_fight_is_on_the_controller() {
    let mut play = duel();
    let position = |play: &mut Play| play.sim().player().position;
    let from = position(&mut play);
    play.hold(&[], [0.0, 1.0, 0.0, 0.0], 60);
    assert!((position(&mut play) - from).length() > 5.0, "it walks");
    let yaw = play.controls().yaw;
    play.hold(&[], [0.0, 0.0, 1.0, 0.0], 20);
    assert_ne!(play.controls().yaw, yaw, "it looks about");
    let yaw = play.controls().yaw;
    play.hold(&[], [0.09, -0.08, 0.1, 0.07], 60);
    assert_eq!(play.controls().yaw, yaw, "a stick that is worn out hangs a little to one side");

    let boosts = play.sim().player().boosting;
    play.tap(LeftThumb);
    assert_ne!(play.sim().player().boosting, boosts);
    play.tap(LeftThumb);
    let follows = play.controls().tracking;
    play.tap(RightThumb);
    assert_ne!(play.controls().tracking, follows);
    play.tap(RightThumb);

    assert!(play.does(&[South], STILL, 40, |kind| matches!(kind, EventKind::Jumped | EventKind::Vaulted)));
    assert!(!play.sim().player().grounded);
    play.tap(East);
    assert!(play.sim().player().hovering);
    play.tap(East);
    play.rest();
    let dashes = |kind: &EventKind| matches!(kind, EventKind::QuickBoost { .. });
    assert!(play.does(&[LeftTrigger2], [1.0, 0.0, 0.0, 0.0], 10, dashes));
    play.rest();

    // Both thumbs stay on the sticks while it charges.
    play.hold(&[RightTrigger], [0.0, 1.0, 0.3, 0.0], 45);
    assert!(play.sim().player().charging);
    assert!(play.does(&[], [0.0, 1.0, 0.0, 0.0], 5, |kind| matches!(kind, EventKind::Afterburner { .. })));
    play.rest();

    let fires = |kind: &EventKind| {
        matches!(
            kind,
            EventKind::Launched { .. } | EventKind::CannonWindup | EventKind::PlasmaWindup | EventKind::Released { .. }
        )
    };
    for button in [RightTrigger2, LeftTrigger, West] {
        // Missiles wait for a lock, and that for the enemy to be in sight.
        let look = play.controls().pitch;
        let eye = play.sim().player().position;
        let way = play.sim().world.mechs[1].position - eye;
        let yaw = (-way.x.to_num::<f32>()).atan2(-way.z.to_num::<f32>()).rem_euclid(std::f32::consts::TAU);
        play.app.world_mut().resource_mut::<Controls>().yaw = yaw;
        assert!(look.abs() < 0.3, "it looks ahead");
        play.hold(&[], STILL, 120);
        assert!(play.does(&[button], STILL, 90, fires), "{button:?} does nothing");
        play.rest();
    }
}

#[test]
fn the_blade_strikes_sweeps_and_parries_with_the_triggers_of_both_hands() {
    let mut play = duel();
    assert!(play.does(&[North], STILL, 4, |kind| matches!(kind, EventKind::BladeDrawn)));
    play.hold(&[], STILL, 60);
    assert!(play.sim().player().blade.lit());
    assert!(
        play.does(&[RightTrigger2], STILL, 30, |kind| matches!(kind, EventKind::BladeSwung { .. } | EventKind::Lunges { .. }))
    );
    play.rest();
    assert!(play.does(&[LeftTrigger], STILL, 10, |kind| matches!(kind, EventKind::ParryRaised)));
    play.hold(&[], STILL, 60);
    assert!(play.does(&[North], STILL, 60, |kind| matches!(kind, EventKind::BladeStowed)));

    let mut play = duel();
    let sim = &mut *play.sim();
    sim.world.tuning = sim.world.tuning.with_strikes(Strikes::Quick);
    play.hold(&[North], STILL, 4);
    play.hold(&[], STILL, 60);
    let swings = |kind: &EventKind| matches!(kind, EventKind::BladeSwung { .. });
    assert!(play.does(&[LeftTrigger], STILL, 30, swings), "without parries it sweeps");
}

#[test]
fn both_sticks_hold_time_still_and_a_trigger_ends_it() {
    let mut play = duel();
    let sim = &mut *play.sim();
    sim.world.mechs[0].nerve.charge = Fp::ONE;
    assert!(play.does(&[LeftThumb, RightThumb], STILL, 60, |kind| matches!(kind, EventKind::Poised)));
    // Nobody has to steer with both sticks pressed in.
    play.hold(&[], [1.0, 0.0, 0.0, 0.0], 30);
    assert!(play.sim().player().commit.poised, "it waits after they are let go of");
    // What draws the dash ahead says when it has.
    play.app.world_mut().resource_mut::<Controls>().chooses = true;
    assert!(play.does(&[RightTrigger2], STILL, 30, |kind| matches!(kind, EventKind::Committed { .. })));
}

#[test]
fn the_pause_the_settings_and_the_page_with_the_buttons_are_a_few_presses_away() {
    let mut play = duel();
    play.tap(Start);
    assert_eq!(play.page(), Some(Page::Pause));
    play.pick(Row::Settings);
    // The stick does what the cross does.
    let row = play.menu().row;
    play.hold(&[], [0.0, -1.0, 0.0, 0.0], 3);
    play.hold(&[], STILL, 3);
    assert_eq!(play.menu().row, row + 1);
    let speed = settings::ALL.iter().position(|(_, name)| *name == "Stick speed").unwrap();
    while play.menu().row != speed {
        play.tap(DPadDown);
    }
    let before = play.app.world().resource::<crate::view_tuning::ViewTuning>().pad_speed;
    play.tap(DPadRight);
    assert!(play.app.world().resource::<crate::view_tuning::ViewTuning>().pad_speed > before);
    play.pick(Row::Keys);
    assert_eq!(play.page(), Some(Page::Pad(Make::PlayStation)), "and not the one with the keys");
    play.tap(East);
    assert_eq!((play.page(), play.menu().row), (Some(Page::Settings), settings::ALL.len()));
    play.taps([East, East]);
    assert!(play.plays());
    play.tap(Start);
    play.pick(Row::Leave);
    assert_eq!(play.page(), Some(Page::Title));
}

#[test]
fn a_controller_that_goes_in_the_middle_of_a_fight_stops_it_until_it_is_back() {
    let mut play = duel();
    play.hold(&[RightTrigger2], [0.0, 1.0, 0.0, 0.0], 5);
    sony_pads::hold(&mut play.app, None);
    (0..5).for_each(|_| play.app.update());
    assert!(play.page() == Some(Page::Pause) && play.controls().lost_pad);
    let tick = play.sim().world.tick;
    (0..60).for_each(|_| play.app.update());
    assert_eq!(play.sim().world.tick, tick, "nothing happens meanwhile");
    play.hold(&[], STILL, 5);
    assert!(play.page() == Some(Page::Pause) && !play.controls().lost_pad, "nobody is thrown back into it");
    play.tap(East);
    assert!(play.plays());
    let tick = play.sim().world.tick;
    play.hold(&[], [0.0, 1.0, 0.0, 0.0], 30);
    assert!(play.sim().world.tick > tick && play.controls().on_pad());
    // One that lies about while somebody plays with the keys stops nothing.
    play.app.world_mut().resource_mut::<Controls>().pad = None;
    sony_pads::hold(&mut play.app, None);
    (0..5).for_each(|_| play.app.update());
    assert!(play.plays());
}

#[test]
fn a_battle_starts_over_once_everybody_has_seen_how_it_ended() {
    let mut play = Play::new();
    play.taps([Start, DPadDown, DPadDown, DPadRight, DPadUp, DPadUp, South]);
    assert!(play.plays() && matches!(play.sim().fight(), Fight::Battle { .. }));
    play.hold(&[], STILL, 60);
    play.sim().world.battle.as_mut().unwrap().winner = Some(0);
    // Whoever still climbs hasn't asked for another.
    play.tap(South);
    assert!(play.sim().battle_over());
    play.hold(&[], STILL, 100);
    play.hold(&[South], STILL, 4);
    assert!(!play.sim().battle_over() && play.plays());
}

#[test]
fn a_mission_is_flown_lost_tried_again_and_won() {
    let mut play = Play::new();
    play.pick(Row::Campaign);
    assert_eq!(play.page(), Some(Page::Mission));
    play.pick(Row::Go);
    let mission = |play: &mut Play| play.sim().world.mission.as_ref().map(|mission| (mission.kind, mission.outcome));
    assert!(play.plays() && mission(&mut play).is_some_and(|(_, outcome)| outcome.is_none()));
    for _ in 0..600 {
        if play.sim().stage.now().is_some() {
            break;
        }
        play.hold(&[], STILL, 1);
    }
    assert!(play.sim().stage.now().is_some(), "it begins with a scene");
    play.tap(Select);
    play.hold(&[], STILL, 60);
    assert!(play.sim().stage.now().is_none(), "one press ends it");
    play.sim().world.mission.as_mut().unwrap().outcome = Some(Outcome::Lost);
    for _ in 0..1200 {
        if mission::told(&play.sim()) {
            break;
        }
        play.hold(&[], STILL, 1);
    }
    play.tap(South);
    assert!(play.plays() && mission(&mut play).is_some_and(|(_, outcome)| outcome.is_none()), "once more");
    play.sim().world.mission.as_mut().unwrap().outcome = Some(Outcome::Won);
    for _ in 0..1200 {
        if mission::told(&play.sim()) {
            break;
        }
        play.hold(&[], STILL, 1);
    }
    play.tap(South);
    assert_eq!(play.page(), Some(Page::Won));
    play.pick(Row::Next);
    assert_eq!(play.page(), Some(Page::Mission));
    let first = campaign::numbered(0);
    assert!(play.menu().fight != first && matches!(first, Fight::Mission(MissionKind::Freefall)));
}
