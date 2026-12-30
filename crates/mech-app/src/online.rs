//! A duel against somebody at another copy of the game: `--host` in one of them, and `--join ADDRESS` in the other.
//!
//! `mech-net` has the fight and sees to it that both copies have the same one. Here it is given a clock, what is pressed and
//! somewhere to be seen: [`Sim::world`] is the fight from this side, with the player in the first mech as always, so
//! everything that draws or tells of a fight does so without knowing where the other pilot sits.

use crate::controls::{Controls, start_or_pause};
use crate::design::{Design, Designs};
use crate::editor::Editor;
use crate::hud::{loud, small};
use crate::interface::Cover;
use crate::letters::{BONE, FAINT, ORANGE, PLATE};
use crate::loading::Loading;
use crate::look::Look;
use crate::menu::{Menu, Page};
use crate::sim::{Fight, PLAYER, Sim, vec3};
use crate::{Draw, Options};
use bevy::app::{RunFixedMainLoop, RunFixedMainLoopSystems};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use mech_net::{Bad, Duel, Line, Link, PORT, Pilot, Rules, Side, Stage, Udp, Why, Worse, fingerprint, name_of};
use mech_sim::math::ticks;
use mech_sim::{Bot, Buttons, Level, Slot, TICKS_PER_SECOND};
use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;
use web_time::Instant;

/// How readily a bot at the controls draws its blade, from 0 for never to 100.
const EAGER: u8 = 40;
/// At the title: joins once more.
const AGAIN: KeyCode = KeyCode::KeyJ;
/// Seconds that it says how it ended before it goes back to the title.
const PARTS: f32 = 4.0;
/// Seconds without a word from the other one after which that is said.
const QUIET: f32 = 0.8;
/// Seconds between two lines about it in the log.
const TELLS: f32 = 10.0;

/// What the command line says about it.
#[derive(Clone, Debug, PartialEq)]
pub struct Wanted {
    /// Whose fight to join. Without it somebody can join this one.
    pub join: Option<SocketAddr>,
    pub port: u16,
    /// Makes the line worse than it is, to try the game on a bad one: milliseconds more there and back, up to so many more for
    /// each message, and how many of a hundred get lost each way.
    pub lag: u32,
    pub jitter: u32,
    pub loss: u32,
    /// How many ticks later than it is pressed something counts. It hides so much of the way.
    pub delay: u32,
    /// A bot flies this copy's mech, for whoever tries it alone.
    pub flown: bool,
    pub name: Option<String>,
}

impl Default for Wanted {
    fn default() -> Self {
        Self { join: None, port: PORT, lag: 0, jitter: 0, loss: 0, delay: 2, flown: false, name: None }
    }
}

impl Wanted {
    fn bad(&self) -> Bad {
        let millis = |millis: u32| Duration::from_micros(u64::from(millis) * 500);
        Bad { delay: millis(self.lag), jitter: millis(self.jitter) * 2, loss: self.loss.min(90) }
    }
}

type Wire = Link<Box<dyn Line + Send + Sync>>;

#[derive(Resource)]
pub struct Online {
    wanted: Wanted,
    rules: Rules,
    link: Option<Wire>,
    print: u64,
    began: Instant,
    /// The fight has been put up for the two who met.
    up: bool,
    /// Seconds since it ended.
    over: f32,
    /// It is over, and nobody is looked for until somebody says so.
    through: bool,
    bot: Option<Bot>,
    level: Level,
    /// Where to find this copy, for whoever is told.
    here: String,
    /// The tick of the match that was shown last.
    tick: u32,
    counts: Counts,
}

/// How well it goes, for the log.
#[derive(Clone, Copy, Debug, Default)]
struct Counts {
    ticks: u32,
    /// Ticks that were played again, and the most at once.
    again: u32,
    most: u32,
    /// Ticks in which it had to wait.
    waits: u32,
    /// How often their mech was somewhere else than it had been shown, by more than half a meter, and the most of that.
    jumps: u32,
    far: f32,
    since: f32,
}

pub fn plugin(app: &mut App) {
    let options = app.world().resource::<Options>();
    let Some(wanted) = options.online.clone() else { return };
    let scripted = options.scripted();
    let line = if wanted.join.is_some() { Udp::anywhere() } else { Udp::at(wanted.port) };
    if let Err(why) = &line {
        eprintln!("no way to the network at port {}: {why}", wanted.port);
        std::process::exit(2);
    }
    drop(line);
    let flown = wanted.flown || scripted;
    let online = Online::new(wanted, options, flown);
    app.world_mut().resource_mut::<Controls>().watched = flown;
    app.insert_resource(online)
        .add_systems(Startup, build)
        .add_systems(RunFixedMainLoop, meet.before(start_or_pause).in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop))
        .add_systems(Update, (tell, note).in_set(Draw::Hud))
        .add_systems(Last, leave);
}

/// This machine's own address in the network that it is in. Nothing is sent for that.
fn here() -> String {
    let own = UdpSocket::bind("0.0.0.0:0").and_then(|socket| {
        // One that is kept for examples, so that nobody is there.
        socket.connect("192.0.2.1:9")?;
        socket.local_addr()
    });
    own.map_or_else(|_| "THIS COMPUTER'S ADDRESS".into(), |own| own.ip().to_string())
}

impl Online {
    fn new(wanted: Wanted, options: &Options, flown: bool) -> Self {
        let port = if wanted.port == PORT { String::new() } else { format!(":{}", wanted.port) };
        Self {
            rules: Rules { place: options.arena, strikes: options.strikes().unwrap_or_default(), ..default() },
            link: None,
            print: fingerprint(),
            began: Instant::now(),
            up: false,
            over: 0.0,
            through: false,
            bot: flown.then(|| Bot::new(if wanted.join.is_some() { 31 } else { 17 }, 0).with_blade(EAGER)),
            level: options.level.unwrap_or(Level::Normal),
            here: here() + &port,
            tick: 0,
            counts: default(),
            wanted,
        }
    }

    fn now(&self) -> Duration {
        self.began.elapsed()
    }

    /// One tick of the fight, if it can go on.
    pub fn step(&mut self, sim: &mut Sim, controls: &mut Controls) {
        let now = self.now();
        let Some(link) = self.link.as_mut().filter(|link| link.stage() == Stage::Playing) else {
            sim.stand_still();
            return;
        };
        let Some(fight) = link.fight() else { return };
        // It counts that much later, and the pilot may be deciding on a move by then. What goes off then is what they pick.
        let commit = &sim.player().commit;
        let soon =
            commit.held > 0 && u32::from(commit.held) + fight.delay() + 1 >= u32::from(ticks(sim.world.tuning.commit_hold));
        let mut input = match &mut self.bot {
            Some(bot) if !commit.poised => {
                // Only for what it sees: the fight itself knows no levels.
                sim.world.set_level(PLAYER, self.level);
                let mut input = bot.think(&sim.world, PLAYER);
                if self.wanted.join.is_none() && controls.scripted && sim.world.can_commit(PLAYER) {
                    input.buttons = input.buttons.with(Buttons::REPRISAL);
                }
                controls.flown(input)
            }
            _ => controls.take(&sim.world),
        };
        if soon {
            let goes = Slot::MOUNTS.map(Slot::button).into_iter().fold(Buttons::QUICK_BOOST, Buttons::with);
            input.buttons = input.buttons.without(goes);
        }
        let Some(shown) = link.advance(now, input) else {
            self.counts.waits += 1;
            sim.stand_still();
            return;
        };
        let counts = &mut self.counts;
        let jumped = vec3(shown.jumped);
        counts.ticks += 1;
        counts.again += shown.again;
        counts.most = counts.most.max(shown.again);
        counts.jumps += u32::from(jumped.length() > 0.5);
        counts.far = counts.far.max(jumped.length());
        let Some(fight) = link.fight() else { return };
        let begins = shown.world.tick < self.tick || self.tick == 0;
        self.tick = shown.world.tick;
        sim.follow(shown.world, fight.duel().tick, fight.theirs(), jumped);
        if begins {
            controls.look_along(sim.player().aim_yaw);
        }
    }

    /// How it went, for the log and for a scripted run.
    fn summary(&self) -> String {
        let Counts { ticks, again, most, waits, jumps, far, .. } = self.counts;
        let ping = self.link.as_ref().and_then(Wire::ping).map_or("unknown".into(), |ping| format!("{ping:.0} ms"));
        let share = |part: u32| f64::from(part) / f64::from(ticks.max(1));
        format!(
            "ping {ping}, {ticks} ticks, {:.2} played again for each and {most} at most, {waits} waited, {jumps} corrections of more than half a meter, {far:.1} m at most",
            share(again)
        )
    }

    /// The same, with whether both copies had the same fight to the end.
    pub fn result(&self) -> Option<String> {
        let link = self.link.as_ref()?;
        let (tick, sum) = link.fight()?.latest_sum()?;
        let agree = if link.stage() == Stage::Over(Why::Apart) { "the two copies came apart" } else { "both copies agree" };
        let won = link.fight()?.certain().won;
        Some(format!("{agree}, checksum {sum:016x} after tick {tick}, matches won {won:?}, {}", self.summary()))
    }
}

/// Whoever this copy flies for, and what the two would fight.
fn offer(online: &Online, designs: &Designs, menu: &Menu, options: &Options, sim: &Sim) -> (Pilot, Rules) {
    let own = designs.own();
    let written = own.marks.name.clone().filter(|name| !name.trim().is_empty());
    let name = name_of(&online.wanted.name.clone().or(written).unwrap_or_else(|| own.name.clone()));
    let pilot = Pilot { name, mech: own.loadout, design: name_of(&own.name) };
    if options.scripted() {
        return (pilot, online.rules);
    }
    let picked = if options.arena_named { options.arena } else { menu.picked().0 };
    let place = if Fight::Online.fits(picked) { picked } else { default() };
    (pilot, Rules { place, strikes: sim.own_tuning().strikes(), ..online.rules })
}

/// Hears what the other copy says, puts the fight up once there is somebody, and goes back to the title when it is over.
fn meet(
    options: Res<Options>,
    loading: Res<Loading>,
    look: Res<Look>,
    editor: Res<Editor>,
    real: Res<Time<Real>>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    mut online: ResMut<Online>,
    mut menu: ResMut<Menu>,
    mut sim: ResMut<Sim>,
    mut designs: ResMut<Designs>,
    mut controls: ResMut<Controls>,
    mut time: ResMut<Time<Virtual>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut exit: MessageWriter<AppExit>,
) {
    let online = &mut *online;
    let now = online.now();
    let scripted = options.scripted();
    let home = if scripted { !online.up } else { menu.is_at_home() && !editor.is_open() };
    let there = sim.fight() == Fight::Online;
    if online.through && home && !menu.is_asking() && keys.is_some_and(|keys| keys.just_pressed(AGAIN)) {
        (online.through, online.link) = (false, None);
    }
    if online.link.is_none() && home && !online.through {
        let line = match online.wanted.join {
            Some(_) => Udp::anywhere(),
            None => Udp::at(online.wanted.port),
        };
        match line {
            Ok(line) => {
                let (me, rules) = offer(online, &designs, &menu, &options, &sim);
                let side = online.wanted.join.map_or(Side::Host, Side::Guest);
                let line = Worse::new(line, online.wanted.bad(), u64::from(std::process::id()));
                online.link = Some(Link::new(Box::new(line), side, me, rules, online.print, online.wanted.delay));
                (online.up, online.over, online.tick, online.counts) = (false, 0.0, 0, default());
            }
            Err(why) => {
                warn!("no way to the network: {why}");
                online.through = true;
            }
        }
    }
    let Some(link) = &mut online.link else { return };
    if link.stage() == Stage::Alone && home {
        let mut own = link.me().clone();
        let mech = designs.own().loadout;
        // Only what may have been picked since, as everything else takes a moment to put together.
        if own.mech != mech || link.is_host() && !scripted && link.rules().place != menu.picked().0 && !options.arena_named {
            let (me, rules) = {
                let online = &*online;
                offer(online, &designs, &menu, &options, &sim)
            };
            own = me;
            online.link.as_mut().expect("it is there").offer(own, rules);
        }
    }
    let Some(link) = &mut online.link else { return };
    // Whoever is in another fight, or puts a mech together, isn't there for anybody.
    if link.stage() == Stage::Alone && !home {
        return;
    }
    link.poll(now);
    let stage = link.stage();
    let runs = stage == Stage::Playing;
    if let Some(far) = sim.far.as_mut().filter(|far| far.runs != runs) {
        far.runs = runs;
    }
    match stage {
        Stage::Loading | Stage::Playing if !online.up => {
            // Whoever is still at something else has a moment to get to the end of it.
            if !home || !scripted && !loading.ready {
                return;
            }
            let Some(other) = link.other() else { return };
            let (own, seat) = (link.me().mech, usize::from(!link.is_host()));
            let mechs = if seat == 0 { [own, other.mech] } else { [other.mech, own] };
            let world = Duel::new(link.rules(), mechs).world;
            let world = if seat == 0 { world } else { world.mirrored() };
            info!("met {}, who flies {}, in the {}", other.name, other.design, link.rules().place.name());
            designs.met = Some(Design::of_somebody(&other.design, other.mech));
            if scripted {
                *sim = Sim::online(world, sim.own_tuning());
            } else {
                menu.meet(world);
            }
            online.up = true;
        }
        Stage::Loading if there => {
            if loading.ready && look.shown == look.wanted && (scripted || menu.is_away()) {
                link.set_ready(now);
            }
        }
        Stage::Playing if there => {
            // Whoever is ahead of the other one lets them catch up.
            time.set_relative_speed(link.pace());
            let elsewhere = window.is_some_and(|window| !window.focused);
            if elsewhere && controls.playing && !controls.watched {
                controls.end = true;
            }
        }
        Stage::Over(why) => {
            if online.over == 0.0 {
                info!("over: {why:?}. {}", online.summary());
                time.set_relative_speed(1.0);
            }
            online.over += real.delta_secs().max(0.001);
            // One who wasn't let in is still at the title.
            online.through |= !online.up;
            if scripted {
                exit.write(AppExit::Success);
            } else if online.over > PARTS && online.up && there && menu.is_out() {
                menu.leave();
            }
        }
        _ => {}
    }
    // Back at the title, whoever wanted that.
    if online.up && !scripted && !there && menu.is_at_home() {
        time.set_relative_speed(1.0);
        designs.met = None;
        if let Some(mut link) = online.link.take() {
            // Whoever is a guest doesn't come back by themselves, or the host could never get to the title.
            online.through = !link.is_host();
            link.leave(now);
        }
        online.up = false;
    }
}

/// Says goodbye on the way out.
fn leave(mut exit: MessageReader<AppExit>, mut online: ResMut<Online>) {
    if exit.read().count() > 0 {
        let now = online.now();
        if let Some(link) = &mut online.link {
            link.leave(now);
        }
    }
}

/// A line in the log now and then, to find out what somebody had who says that it felt bad.
fn note(time: Res<Time<Real>>, mut online: ResMut<Online>) {
    let online = &mut *online;
    online.counts.since += time.delta_secs();
    if online.counts.since > TELLS && online.link.as_ref().is_some_and(|link| link.stage() == Stage::Playing) {
        online.counts.since = 0.0;
        info!("online: {}", online.summary());
    }
}

#[derive(Component, Clone, Copy, PartialEq)]
enum Piece {
    /// Large, over the middle, and what stands under it.
    Big,
    Under,
    /// Who it is against and how good the line is, over the armor.
    Line,
    /// At the title: that somebody could join.
    Waits,
}

/// What the last of these stands on.
#[derive(Component)]
struct Card;

fn build(mut commands: Commands) {
    let across = |top: Val, right: Val| Node {
        position_type: PositionType::Absolute,
        width: if right == Val::Auto { percent(100) } else { Val::Auto },
        top,
        right,
        flex_direction: FlexDirection::Column,
        align_items: if right == Val::Auto { AlignItems::Center } else { AlignItems::End },
        row_gap: px(6),
        ..default()
    };
    commands.spawn((
        across(percent(24), Val::Auto),
        children![
            (Piece::Big, Text::default(), loud(64.0), TextColor(BONE)),
            (Piece::Under, Text::default(), small(22.0), TextColor(BONE)),
        ],
    ));
    commands.spawn((across(px(50), Val::Auto), children![(Piece::Line, Text::default(), small(15.0), TextColor(FAINT))]));
    // Over the menu.
    let node = Node { padding: UiRect::axes(px(20), px(12)), border: UiRect::right(px(4)), ..across(px(40), px(44)) };
    let words = (Piece::Waits, Text::default(), small(22.0), TextColor(BONE), TextLayout::justify(Justify::Right));
    let card = (Card, node, BackgroundColor(PLATE), BorderColor::all(ORANGE), Visibility::Hidden);
    commands.spawn((card, Cover, GlobalZIndex(60), children![words]));
}

/// What is said in the middle of the screen, and under that.
fn words(online: &Online, link: &Wire) -> (String, String) {
    let other = link.other().map_or("the other pilot", |other| other.name.as_str());
    let seconds = |ticks: u32| ticks.div_ceil(TICKS_PER_SECOND as u32);
    match link.stage() {
        Stage::Alone => default(),
        Stage::Loading => ("GET READY".into(), format!("{other} is still loading")),
        Stage::Over(why) => over(why, other),
        Stage::Playing => {
            let Some(duel) = link.fight().map(mech_net::Session::duel) else { return default() };
            let quiet = link.silence(online.now()).as_secs_f32();
            let left = duel.counts_down();
            if quiet > QUIET {
                ("NO WORD FROM THEM".into(), format!("Nothing has come from {other} for {quiet:.0} s"))
            } else if left > 0 {
                (seconds(left).to_string(), format!("Against {other}. First to {} wins", duel.rules.wins))
            } else if duel.world.tick < mech_net::COUNTDOWN + 45 {
                ("FIGHT".into(), String::new())
            } else if let Some((since, winner)) = duel.over {
                let seat = usize::from(!link.is_host());
                let who = match winner {
                    None => "NOBODY WINS".into(),
                    Some(winner) if winner == seat => "YOU WIN".into(),
                    Some(_) => format!("{} WINS", other.to_uppercase()),
                };
                (who, format!("The next match begins in {}", seconds(mech_net::REMATCH.saturating_sub(since))))
            } else {
                default()
            }
        }
    }
}

fn over(why: Why, other: &str) -> (String, String) {
    let (what, about) = match why {
        Why::OtherGame => ("OTHER VERSION", "The host has another version of the game. Both need the same one".into()),
        Why::Taken => ("TAKEN", "Somebody else is fighting there already".into()),
        Why::Left => ("OVER", format!("{other} has left")),
        Why::Lost => ("OVER", format!("Nothing comes from {other} any more")),
        Why::Apart => ("OVER", "The two games no longer agree on the fight. That is a mistake in the game".into()),
    };
    (what.into(), about)
}

/// What stands at the title.
fn at_the_title(online: &Online, link: Option<&Wire>) -> String {
    let ended = link.and_then(|link| match link.stage() {
        Stage::Over(why) => Some(over(why, "The other pilot").1),
        _ => None,
    });
    let says = match online.wanted.join {
        _ if online.through => format!("{}Press J to try again", ended.map(|why| format!("{why}\n")).unwrap_or_default()),
        None => format!("Waiting for somebody to join\nThey start the game with  --join {}", online.here),
        Some(at) => {
            let long = online.over == 0.0 && link.is_some_and(|link| link.stage() == Stage::Alone) && online.now().as_secs() > 20;
            let hint =
                if long { "\nNo answer so far. Is the game open there, and does the firewall let it through?" } else { "" };
            format!("Looking for the host at {at}{hint}")
        }
    };
    format!("ONLINE DUEL\n{says}")
}

fn tell(
    online: Res<Online>,
    sim: Res<Sim>,
    menu: Res<Menu>,
    editor: Res<Editor>,
    mut texts: Query<(&Piece, &mut Text)>,
    mut card: Single<&mut Visibility, With<Card>>,
    mut wait: Local<f32>,
    time: Res<Time<Real>>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 0.05;
    let link = online.link.as_ref();
    let fights = sim.fight() == Fight::Online;
    let (big, under) = link.filter(|_| fights).map(|link| words(&online, link)).unwrap_or_default();
    let waits = menu.is_at_home() && menu.page() != Some(Page::Keys) && !editor.is_open();
    card.set_if_neq(if waits { Visibility::Inherited } else { Visibility::Hidden });
    for (piece, mut text) in &mut texts {
        let said = match piece {
            Piece::Big => big.clone(),
            Piece::Under => under.clone(),
            Piece::Line => link.filter(|_| fights).and_then(line).unwrap_or_default(),
            Piece::Waits if waits => at_the_title(&online, link),
            Piece::Waits => String::new(),
        };
        if text.0 != said {
            text.0 = said;
        }
    }
}

/// How many matches each has won, and how long the way is.
fn line(link: &Wire) -> Option<String> {
    let won = link.fight()?.duel().won;
    let seat = usize::from(!link.is_host());
    let ping = link.ping().map_or(String::new(), |ping| format!("    {ping:.0} MS"));
    let matches = if won == [0; 2] { "ONLINE".into() } else { format!("MATCHES  {} : {}", won[seat], won[1 - seat]) };
    Some(format!("{matches}{ping}"))
}

/// Who the other one is, for the readouts.
pub fn against(online: Option<&Online>) -> Option<String> {
    online?.link.as_ref()?.other().map(|other| other.name.to_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Happened, step};
    use mech_net::Local as Pipe;

    /// A copy of the game without a window, that flies by itself at one end of a line.
    fn copy(line: Pipe, join: Option<SocketAddr>, design: &str) -> App {
        let design = Design::find(design).unwrap();
        let wanted = Wanted { join, ..default() };
        let options = Options { autotest: Some(60), online: Some(wanted.clone()), ..default() };
        let mut app = App::new();
        app.insert_resource(Designs::named(&[Some(design), None]))
            .insert_resource(Sim::new(default(), Fight::Duel, default(), &[default(); 2]))
            .insert_resource(Controls::new(true, false))
            .insert_resource(Look { wanted: crate::look::Style::Plain, shown: crate::look::Style::Plain })
            .init_resource::<Loading>()
            .init_resource::<Menu>()
            .init_resource::<Editor>()
            .init_resource::<Time<Real>>()
            .init_resource::<Time<Virtual>>()
            .add_message::<Happened>()
            .add_systems(Update, (meet, step).chain());
        app.world_mut().resource_mut::<Loading>().ready = true;
        let mut online = Online::new(wanted, &options, true);
        let designs = app.world().resource::<Designs>();
        let (me, rules) = offer(&online, designs, app.world().resource(), &options, app.world().resource());
        let side = join.map_or(Side::Host, Side::Guest);
        online.link = Some(Link::new(Box::new(line), side, me, rules, 1, 2));
        app.insert_resource(online).insert_resource(options);
        app
    }

    #[test]
    fn two_copies_have_one_fight_and_each_has_its_own_mech_first() {
        let [one, other] = Pipe::pair();
        let at = one.own;
        let mut copies = [copy(one, None, "seawall"), copy(other, Some(at), "cloudburst")];
        for _ in 0..900 {
            copies.iter_mut().for_each(App::update);
        }
        let sims = copies.each_ref().map(|copy| copy.world().resource::<Sim>());
        for (sim, own) in sims.iter().zip(["seawall", "cloudburst"]) {
            assert!(sim.fight() == Fight::Online && sim.ticks() > 800 && sim.bots.is_empty(), "{}", sim.ticks());
            assert_eq!(sim.player().loadout, Design::find(own).unwrap().loadout);
        }
        assert_eq!(sims[0].player().loadout, sims[1].world.mechs[1].loadout);
        let met = copies.each_ref().map(|copy| copy.world().resource::<Designs>().shown(1).name.clone());
        assert_eq!(met, ["Cloudburst", "Seawall"]);
        let results = copies.each_ref().map(|copy| copy.world().resource::<Online>().result().unwrap());
        assert!(results.iter().all(|result| result.starts_with("both copies agree")), "{results:?}");
        // One of them goes, and the other is told.
        let mut gone = copies[0].world_mut().resource_mut::<Online>();
        let now = gone.now();
        gone.link.as_mut().unwrap().leave(now);
        copies[1].update();
        assert!(copies[1].should_exit().is_some_and(|exit| exit.is_success()));
    }

    #[test]
    fn a_line_is_made_as_bad_as_it_was_asked_for() {
        let bad = Wanted { lag: 80, jitter: 10, loss: 3, ..default() }.bad();
        assert_eq!((bad.delay.as_millis(), bad.jitter.as_millis(), bad.loss), (40, 10, 3));
    }
}
