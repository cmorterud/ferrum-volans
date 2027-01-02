//! A fight with somebody at another copy of the game: a duel against them, or a battle with them on the same side. One of them hosts
//! and the other joins, on the pages of the menu or with `--host` and `--join ADDRESS`.
//!
//! [`Menu::calls`] is who the player wants to meet. Here they are looked for, and [`Online::told`] is what the pages say about
//! that. Whoever sits in front of them can't look into the network, so anything that is known of why nobody comes is said.
//!
//! `mech-net` has the fight and sees to it that both copies have the same one. Here it is given a clock, what is pressed and
//! somewhere to be seen: [`Sim::world`] is the fight from this side, with the player in the first mech as always, so
//! everything that draws or tells of a fight does so without knowing where the other pilot sits.

use crate::commit::Plan;
use crate::controls::{Controls, start_or_pause};
use crate::design::{Design, Designs, hired_for_two};
use crate::editor::Editor;
use crate::hud::{loud, small};
use crate::letters::{BONE, FAINT};
use crate::loading::Loading;
use crate::look::Look;
use crate::menu::{Call, Menu, Page};
use crate::report;
use crate::sim::{Fight, PLAYER, Role, Sim, vec3};
use crate::{Draw, Options};
use bevy::app::{RunFixedMainLoop, RunFixedMainLoopSystems};
use bevy::clipboard::Clipboard;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use mech_net::{
    Bad, Bout, Line, Link, Made, PORT, Pilot, Rules, Side, Stage, Together, Trouble, Udp, Why, Worse, fingerprint, name_of,
};
use mech_sim::math::ticks;
use mech_sim::{Bot, Buttons, Level, Slot, TICKS_PER_SECOND};
use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::thread::JoinHandle;
use std::time::Duration;
use web_time::Instant;

/// How readily a bot at the controls draws its blade, from 0 for never to 100.
const EAGER: u8 = 40;
/// Seconds without an answer after which it says what could be wrong.
const LONG: Duration = Duration::from_secs(5);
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
    /// Who is looked for from the start.
    pub fn call(&self) -> Call {
        self.join.map_or(Call::Host, |at| Call::Guest(at.to_string()))
    }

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
    /// How large a battle for two is.
    size: (u8, u8),
    link: Option<Wire>,
    /// Who is looked for, and since when.
    calls: Option<Call>,
    since: Duration,
    /// The network is being asked where that is, which can take seconds.
    asks: Option<JoinHandle<Option<SocketAddr>>>,
    /// Why the last one is over, or never began.
    note: Option<Vec<String>>,
    /// See [`fingerprint`]. It takes a moment, so only once somebody wants it.
    print: Option<u64>,
    began: Instant,
    /// The fight has been put up for the two who met.
    up: bool,
    /// It only waits for this pilot to come back from another window.
    away: bool,
    /// Seconds since it ended.
    over: f32,
    bot: Option<Bot>,
    level: Level,
    /// Where to find this copy, the best first, and whom each of these is for.
    here: Vec<(String, &'static str)>,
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

/// What the pages of the menu show of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Told {
    pub addresses: Vec<(String, &'static str)>,
    /// Which build this is.
    pub build: String,
    /// How it stands, and then what to do about it.
    pub says: Vec<String>,
    /// That is something to do something about.
    pub alarm: bool,
}

pub fn plugin(app: &mut App) {
    let options = app.world().resource::<Options>();
    let (asked, scripted) = (options.online.is_some(), options.scripted());
    // A page in a browser can't be reached by another one like this.
    if !asked && (scripted || cfg!(target_arch = "wasm32")) {
        return;
    }
    let wanted = options.online.clone().unwrap_or_default();
    let flown = wanted.flown || asked && scripted;
    let online = Online::new(wanted, options, flown);
    if flown {
        app.world_mut().resource_mut::<Controls>().watched = true;
    }
    app.insert_resource(online)
        .add_systems(Startup, build)
        .add_systems(RunFixedMainLoop, meet.before(start_or_pause).in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop))
        .add_systems(Update, copy)
        .add_systems(Update, (tell, note).in_set(Draw::Hud))
        .add_systems(Last, leave);
}

/// This machine's own address on the way to another one. Nothing is sent for that.
fn on_the_way_to(other: Ipv4Addr) -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((other, 9)).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(own) if !own.is_unspecified() && !own.is_loopback() => Some(own),
        _ => None,
    }
}

/// Where others find this machine: first in a private network, if it is in one that can be told, and then where it is itself.
fn addresses(port: u16) -> Vec<(String, &'static str)> {
    // Kept for examples, so that nobody is there. The way to it is the way to the internet.
    let own = on_the_way_to(Ipv4Addr::new(192, 0, 2, 1));
    // Tailscale's own address in every one of its networks.
    let private = on_the_way_to(Ipv4Addr::new(100, 100, 100, 100));
    let known = in_order(own, private);
    let port = if port == PORT { String::new() } else { format!(":{port}") };
    known.into_iter().map(|(at, whose)| (format!("{at}{port}"), whose)).collect()
}

fn in_order(own: Option<Ipv4Addr>, private: Option<Ipv4Addr>) -> Vec<(Ipv4Addr, &'static str)> {
    // The addresses that Tailscale gives out: 100.64.0.0 and the four million after it.
    let is_tailscale = |at: &Ipv4Addr| at.octets()[0] == 100 && at.octets()[1] & 0xC0 == 64;
    let private = private.filter(|at| is_tailscale(at) && own != Some(*at)).map(|at| (at, "from anywhere, over Tailscale"));
    let own = own.map(|at| {
        let near = at.is_private() || at.is_link_local() || is_tailscale(&at);
        (at, if near { "in the same house" } else { "from anywhere, if nothing is in the way" })
    });
    private.into_iter().chain(own).collect()
}

/// Which build this is: `.github/workflows/builds.yml` says so. One that was made by hand doesn't know.
fn made() -> Made {
    let commit = option_env!("FERRUM_COMMIT").and_then(|commit| u32::from_str_radix(commit.get(..7)?, 16).ok());
    let at = option_env!("FERRUM_WRITTEN").and_then(|at| at.parse().ok());
    match (at, commit) {
        (Some(at), Some(commit)) => Made { at, commit },
        _ => Made::default(),
    }
}

/// The same for people.
fn build_of(made: Made) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    if !made.is_known() {
        return "a build without a date".into();
    }
    let (year, month, day) = report::date(made.at.into());
    format!("the build of {day} {} {year} ({:07x})", MONTHS[month as usize - 1], made.commit)
}

/// Who of the two has to do something about it that they don't have the same build.
fn who_is_behind(own: Made, theirs: Made) -> String {
    let (yours, other) = (build_of(own), build_of(theirs));
    match () {
        () if !own.is_known() || !theirs.is_known() || own.at == theirs.at => {
            format!("You have {yours}, and they have {other}. Both of you need the same one, so get the newest on both sides.")
        }
        () if own.at < theirs.at => {
            format!("Yours is older. You have {yours}, and they have {other}. Get theirs, and try again.")
        }
        () => format!("Theirs is older. They have {other}, and you have {yours}. Pass yours on to them, and try again."),
    }
}

/// What the other one reads of the player.
pub fn called(menu: &Menu, designs: &Designs) -> String {
    let own = designs.own();
    let typed = Some(menu.pilot.clone()).filter(|name| !name.trim().is_empty());
    let written = || own.marks.name.clone().filter(|name| !name.trim().is_empty());
    name_of(&typed.or_else(written).unwrap_or_else(|| own.name.clone()))
}

impl Online {
    pub fn new(wanted: Wanted, options: &Options, flown: bool) -> Self {
        // The pictures of the menu are the same wherever they are made.
        let here = if options.tour.is_some() {
            in_order(Some(Ipv4Addr::new(192, 168, 1, 20)), Some(Ipv4Addr::new(100, 101, 102, 103)))
                .into_iter()
                .map(|(at, whose)| (at.to_string(), whose))
                .collect()
        } else {
            Vec::new()
        };
        let (level, usual) = (options.level.unwrap_or(Level::Normal), Together::default());
        let size = if let Fight::Battle { full, light } = options.fight { Some((full, light)) } else { None };
        let size = size.filter(|(full, light)| Together { full: *full, light: *light, ..usual }.is_possible());
        let battle = size.map(|(full, light)| Together { full, light, level, ..usual });
        Self {
            rules: Rules { place: options.arena, strikes: options.strikes(), battle, ..default() },
            size: size.unwrap_or((usual.full, usual.light)),
            link: None,
            calls: None,
            since: Duration::ZERO,
            asks: None,
            note: None,
            print: None,
            began: Instant::now(),
            up: false,
            away: false,
            over: 0.0,
            bot: flown.then(|| Bot::new(if wanted.join.is_some() { 31 } else { 17 }, 0).with_blade(EAGER)),
            level,
            here,
            tick: 0,
            counts: default(),
            wanted,
        }
    }

    fn now(&self) -> Duration {
        self.began.elapsed()
    }

    /// What there is to say to whoever waits for the other one, or looks for them.
    pub fn told(&self) -> Told {
        let (says, alarm) = self.says();
        Told { addresses: self.here.clone(), build: build_of(made()), says, alarm }
    }

    fn says(&self) -> (Vec<String>, bool) {
        let note = || self.note.clone().unwrap_or_default();
        let (Some(call), Some(link)) = (&self.calls, &self.link) else {
            return match &self.calls {
                Some(Call::Guest(at)) => (vec![format!("Asking the network where {at} is")], false),
                _ => (note(), true),
            };
        };
        let two = |what: String, about: &str| vec![what, about.into()];
        match call {
            Call::Host => match link.turned_away() {
                Some((_, theirs)) => {
                    let what = "Somebody knocked who has another version of the game".into();
                    (two(what, &who_is_behind(made(), theirs)), true)
                }
                None if self.note.is_some() => {
                    (note().into_iter().chain(["Waiting for somebody again.".into()]).collect(), false)
                }
                None => (two("Nobody is here yet".into(), "It begins by itself as soon as they are."), false),
            },
            Call::Guest(at) => match link.line().trouble(self.now()) {
                Some(Trouble::NobodyWaits) => {
                    let about = "Has your friend picked Host, and does their game say that it waits? This one keeps trying.";
                    (two("That computer is there, but no game waits on it".into(), about), true)
                }
                Some(Trouble::NoWay) => {
                    let about = if cfg!(target_os = "macos") {
                        "Are both of you in the same network? If your Mac asked about the local network, it has to be allowed: System \
                         Settings, Privacy & Security, Local Network."
                    } else {
                        "Are both of you in the same network, and is Tailscale on, if that is what you use?"
                    };
                    (two(format!("This computer has no way to {at}"), about), true)
                }
                None if self.now().saturating_sub(self.since) > LONG => {
                    let about = "Is the address right, and does your friend's game say that it waits? Over the internet you both need \
                                 Tailscale, or their router has to pass UDP port 41150 on. A firewall can be in the way too.";
                    (two(format!("No answer from {at} so far"), about), true)
                }
                None => (vec![format!("Looking for your friend at {at}")], false),
            },
        }
    }

    /// Where that is. Nothing as long as the network is still being asked.
    fn find(&mut self, typed: &str) -> Option<Result<SocketAddr, Vec<String>>> {
        // Four numbers are there at once. A name can take seconds, in which the game would stand still.
        let found = if typed.chars().all(|letter| letter.is_ascii_digit() || ".:".contains(letter)) {
            mech_net::address(typed).ok()
        } else {
            let name = typed.to_owned();
            let asks = self.asks.get_or_insert_with(|| std::thread::spawn(move || mech_net::address(&name).ok()));
            if !asks.is_finished() {
                return None;
            }
            self.asks.take()?.join().ok().flatten()
        };
        Some(found.ok_or_else(|| {
            let how = "It is four numbers with dots between them, such as 100.101.102.103, or the name of a computer.";
            vec![format!("There is nobody at \u{201c}{typed}\u{201d}"), how.into()]
        }))
    }

    /// A way to whoever is looked for.
    fn line(&mut self, call: &Call) -> Option<Result<(Side, Udp), Vec<String>>> {
        let to = match call {
            Call::Host => None,
            Call::Guest(typed) => match self.find(typed)? {
                Ok(at) => Some(at),
                Err(why) => return Some(Err(why)),
            },
        };
        let line = to.map_or_else(|| Udp::at(self.wanted.port), Udp::towards);
        let side = to.map_or(Side::Host, Side::Guest);
        Some(line.map(|line| (side, line)).map_err(|why| {
            warn!("no way to the network: {why}");
            let port = self.wanted.port;
            if why.kind() == ErrorKind::AddrInUse {
                let what = "Something on this computer waits there already".into();
                vec![
                    what,
                    format!("Is the game open twice? Close the other one, or whatever has UDP port {port}, and host again."),
                ]
            } else {
                vec![
                    "This computer doesn't let the game into the network".into(),
                    format!("It says: {why}. That was at UDP port {port}."),
                ]
            }
        }))
    }

    /// Nobody is looked for any more, and this is why.
    fn give_up(&mut self, why: Vec<String>, menu: &mut Menu, scripted: bool) {
        if scripted {
            eprintln!("{}", why.join(". "));
            std::process::exit(2);
        }
        (self.note, self.link, self.calls, menu.calls) = (Some(why), None, None, None);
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
        let all: Vec<Vec3> = shown.jumped.iter().map(|jumped| vec3(*jumped)).collect();
        let jumped = all.get(1).copied().unwrap_or_default();
        counts.ticks += 1;
        counts.again += shown.again;
        counts.most = counts.most.max(shown.again);
        counts.jumps += u32::from(jumped.length() > 0.5);
        counts.far = counts.far.max(jumped.length());
        let Some(fight) = link.fight() else { return };
        let begins = shown.world.tick < self.tick || self.tick == 0;
        self.tick = shown.world.tick;
        sim.follow(shown.world, fight.bout().tick, fight.theirs(), &all, fight.bout().minds());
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
    let name = online.wanted.name.as_deref().map_or_else(|| called(menu, designs), name_of);
    let pilot = Pilot { name, mech: own.loadout, design: name_of(&own.name) };
    if options.scripted() {
        return (pilot, online.rules);
    }
    let picked = if options.arena_named { options.arena } else { menu.picked().0 };
    let fight = if menu.together { Fight::TOGETHER } else { Fight::Online };
    let place = if fight.fits(picked) { picked } else { default() };
    let (full, light) = online.size;
    let battle = menu.together.then_some(Together { full, light, goals: menu.goals, level: menu.level });
    (pilot, Rules { place, strikes: sim.own_tuning().strikes(), battle, ..online.rules })
}

/// Hears what the other copy says, puts the fight up once there is somebody, and goes back to the title when it is over.
pub fn meet(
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
    mut exit: MessageWriter<AppExit>,
) {
    let online = &mut *online;
    let menu = menu.bypass_change_detection();
    let now = online.now();
    let scripted = options.scripted();
    let home = if scripted { !online.up } else { menu.is_at_home() && !editor.is_open() };
    let there = sim.fight().is_online();
    let calls = if scripted { Some(online.wanted.call()) } else { menu.calls.clone() };
    if calls != online.calls && !online.up {
        // Somebody changed their mind.
        if let Some(mut link) = online.link.take() {
            link.leave(now);
        }
        if calls.is_some() {
            (online.note, online.since) = (None, now);
            if options.tour.is_none() {
                online.here = addresses(online.wanted.port);
            }
        }
        (online.asks, online.calls) = (None, calls);
    }
    if home && !scripted && !matches!(menu.page(), Some(Page::Host | Page::Join)) {
        // They have read it.
        online.note = None;
    }
    if online.link.is_none()
        && home
        && let Some(call) = online.calls.clone()
    {
        match online.line(&call) {
            None => return,
            Some(Err(why)) => return online.give_up(why, menu, scripted),
            Some(Ok((side, line))) => {
                let (me, rules) = offer(online, &designs, menu, &options, &sim);
                let hired = hired_for_two();
                let print = *online.print.get_or_insert_with(|| fingerprint(&hired));
                let line: Box<dyn Line + Send + Sync> =
                    Box::new(Worse::new(line, online.wanted.bad(), u64::from(std::process::id())));
                online.link = Some(Link::new(line, side, me, rules, print, online.wanted.delay).built(made()).with_hired(hired));
                (online.up, online.over, online.tick, online.counts, online.since) = (false, 0.0, 0, default(), now);
            }
        }
    }
    if home && online.link.as_ref().is_some_and(|link| link.stage() == Stage::Alone) {
        // Whatever may have been picked since.
        let (me, rules) = offer(online, &designs, menu, &options, &sim);
        online.link.as_mut().expect("it is there").offer(me, rules);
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
            let (rules, hired) = (link.rules(), hired_for_two());
            let world = Bout::new(rules, mechs, &hired).world;
            let world = if seat == 0 { world } else { world.mirrored() };
            info!("met {}, who flies {}, in the {}", other.name, other.design, link.rules().place.name());
            // Against the player, or next to them.
            let role = if rules.battle.is_some() { Role { side: 0, place: 1 } } else { Role { side: 1, place: 0 } };
            designs.met = Some((role, Design::of_somebody(&other.design, other.mech)));
            if scripted {
                *sim = Sim::online(world, sim.own_tuning());
            } else {
                menu.meet(world);
            }
            online.up = true;
        }
        Stage::Loading if there => {
            // Whoever waited has most likely gone to do something else. It begins when they are back.
            let here = controls.watched || window.as_ref().is_none_or(|window| window.focused);
            online.away = !here;
            if here && loading.ready && look.shown == look.wanted && (scripted || menu.is_away()) {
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
            let other = link.other().map_or("The other pilot", |other| other.name.as_str());
            let ((what, about), hosts) = (over(why, other, link.theirs()), link.is_host());
            if online.over == 0.0 {
                info!("over: {why:?}. {}", online.summary());
                time.set_relative_speed(1.0);
            }
            online.over += real.delta_secs().max(0.001);
            if scripted {
                exit.write(AppExit::Success);
            } else if !online.up && hosts {
                // They were gone before it began. Somebody else may come, or they again.
                (online.note, online.link) = (Some(vec![about]), None);
            } else if !online.up {
                online.give_up(vec![capital(&what), about], menu, false);
            } else if online.over > PARTS && there && menu.is_out() {
                online.note = Some(vec![about]);
                menu.leave_to_meet_again();
            }
        }
        _ => {}
    }
    // Back at the title, whoever wanted that.
    if online.up && !scripted && !there && menu.is_at_home() {
        time.set_relative_speed(1.0);
        designs.met = None;
        if let Some(mut link) = online.link.take() {
            link.leave(now);
        }
        online.up = false;
        if menu.calls.is_none() {
            online.calls = None;
        }
    }
}

/// Puts the address where it can be pasted from.
fn copy(online: Res<Online>, clipboard: Option<ResMut<Clipboard>>, mut menu: ResMut<Menu>) {
    let menu = menu.bypass_change_detection();
    if !std::mem::take(&mut menu.copies) {
        return;
    }
    let Some((address, _)) = online.here.first() else {
        menu.said = "This computer is in no network".into();
        return;
    };
    let copied = clipboard.is_some_and(|mut clipboard| clipboard.set_text(address.as_str()).is_ok());
    menu.said = if copied { format!("Copied {address}") } else { "That didn't work. It has to be typed".into() };
}

/// “Other version” for what stands on the screen in large letters.
fn capital(what: &str) -> String {
    let (first, rest) = what.split_at(1.min(what.len()));
    first.to_owned() + &rest.to_lowercase()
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
    /// What was won and how good the line is, at the top.
    Line,
}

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
}

/// What is said in the middle of the screen, and under that.
fn words(online: &Online, link: &Wire) -> (String, String) {
    let other = link.other().map_or("the other pilot", |other| other.name.as_str());
    let seconds = |ticks: u32| ticks.div_ceil(TICKS_PER_SECOND as u32);
    match link.stage() {
        Stage::Alone => default(),
        Stage::Loading if online.away => ("GET READY".into(), "Click here, and it begins".into()),
        Stage::Loading => ("GET READY".into(), format!("{other} isn't ready yet")),
        Stage::Over(why) => over(why, other, link.theirs()),
        Stage::Playing => {
            let Some(bout) = link.fight().map(mech_net::Session::bout) else { return default() };
            let quiet = link.silence(online.now()).as_secs_f32();
            let left = bout.counts_down();
            if quiet > QUIET {
                ("NO WORD FROM THEM".into(), format!("Nothing has come from {other} for {quiet:.0} s"))
            } else if left > 0 {
                let about = match bout.rules.battle {
                    Some(_) => format!("With {other}, against all of them"),
                    None => format!("Against {other}. First to {} wins", bout.rules.wins),
                };
                (seconds(left).to_string(), about)
            } else if bout.world.tick < mech_net::COUNTDOWN + 45 {
                ("FIGHT".into(), String::new())
            } else if bout.rules.battle.is_some() {
                // How that ended is said where every battle says it: see [`next_battle`].
                default()
            } else if let Some((since, winner)) = bout.over {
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

fn over(why: Why, other: &str, theirs: Option<Made>) -> (String, String) {
    let (own, theirs) = (made(), theirs.unwrap_or_default());
    let (what, about) = match why {
        Why::OtherGame => ("OTHER VERSION", who_is_behind(own, theirs)),
        Why::Taken => {
            ("TAKEN", "Somebody is in a fight there already. If that was you a moment ago, try again in ten seconds.".into())
        }
        Why::Left => ("OVER", format!("{other} has left.")),
        Why::Lost => ("OVER", format!("Nothing comes from {other} any more.")),
        // The fight that is compared before it begins doesn't show every difference.
        Why::Apart if own != theirs => {
            ("OVER", format!("The two games no longer agree on the fight. {}", who_is_behind(own, theirs)))
        }
        Why::Apart => ("OVER", "The two games no longer agree on the fight. That is a mistake in the game.".into()),
    };
    (what.into(), about)
}

fn tell(
    online: Res<Online>,
    sim: Res<Sim>,
    plan: Option<Res<Plan>>,
    mut texts: Query<(&Piece, &mut Text, &mut Node)>,
    mut wait: Local<f32>,
    time: Res<Time<Real>>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 0.05;
    let link = online.link.as_ref();
    let fights = sim.fight().is_online();
    let (big, under) = link.filter(|_| fights).map(|link| words(&online, link)).unwrap_or_default();
    // Under the strength of both sides, where there is any.
    let clear = px(if sim.world.battle.is_some() { 32 } else { 0 });
    for (piece, mut text, mut node) in &mut texts {
        if *piece == Piece::Line && node.margin.top != clear {
            node.margin.top = clear;
        }
        let said = match piece {
            Piece::Big => big.clone(),
            Piece::Under => under.clone(),
            // What a move could end with stands in the same place.
            Piece::Line if plan.as_ref().is_some_and(|plan| plan.asks()) => default(),
            Piece::Line => link.filter(|_| fights).and_then(line).unwrap_or_default(),
        };
        if text.0 != said {
            text.0 = said;
        }
    }
}

/// How many matches each has won, or how many battles both have, and how long the way is.
fn line(link: &Wire) -> Option<String> {
    let bout = link.fight()?.bout();
    let (won, seat) = (bout.won, usize::from(!link.is_host()));
    let ping = link.ping().map_or(String::new(), |ping| format!("    {ping:.0} MS"));
    let matches = match bout.rules.battle {
        _ if won == [0; 2] => "ONLINE".into(),
        Some(_) => format!("BATTLES WON  {}    LOST  {}", won[0], won[1]),
        None => format!("MATCHES  {} : {}", won[seat], won[1 - seat]),
    };
    Some(format!("{matches}{ping}"))
}

/// Under how a battle for two ended: when the next one begins.
pub fn next_battle(online: Option<&Online>) -> Option<String> {
    let (since, _) = online?.link.as_ref()?.fight()?.bout().over?;
    let left = mech_net::REMATCH.saturating_sub(since).div_ceil(TICKS_PER_SECOND as u32);
    Some(format!("The next battle begins in {left}"))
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
    fn copy(line: Pipe, join: Option<SocketAddr>, design: &str, battle: Option<Together>) -> App {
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
        online.rules.battle = battle;
        let designs = app.world().resource::<Designs>();
        let (me, rules) = offer(&online, designs, app.world().resource(), &options, app.world().resource());
        let side = join.map_or(Side::Host, Side::Guest);
        online.link = Some(Link::new(Box::new(line), side, me, rules, 1, 2));
        online.calls = Some(online.wanted.call());
        app.insert_resource(online).insert_resource(options);
        app
    }

    #[test]
    fn two_copies_have_one_fight_and_each_has_its_own_mech_first() {
        let [one, other] = Pipe::pair();
        let at = one.own;
        let mut copies = [copy(one, None, "seawall", None), copy(other, Some(at), "cloudburst", None)];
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
    fn two_copies_have_one_battle_and_the_friend_is_the_second_in_both() {
        let [one, other] = Pipe::pair();
        let at = one.own;
        let battle = Some(Together { full: 2, light: 6, ..default() });
        let mut copies = [copy(one, None, "seawall", battle), copy(other, Some(at), "cloudburst", None)];
        for _ in 0..900 {
            copies.iter_mut().for_each(App::update);
        }
        let sims = copies.each_ref().map(|copy| copy.world().resource::<Sim>());
        for (sim, own) in sims.iter().zip(["seawall", "cloudburst"]) {
            assert!(sim.fight() == Fight::Together { full: 2, light: 6 } && sim.ticks() > 800, "{}", sim.ticks());
            assert_eq!(sim.player().loadout, Design::find(own).unwrap().loadout);
            assert_eq!([0, 1, 2, 3].map(|mech| sim.team(mech) == crate::sim::Team::Foe), [false, false, true, true]);
        }
        assert_eq!(sims[0].player().loadout, sims[1].world.mechs[1].loadout);
        assert_eq!(sims[0].world.mechs[2].loadout, sims[1].world.mechs[2].loadout);
        let results = copies.each_ref().map(|copy| copy.world().resource::<Online>().result().unwrap());
        assert!(results.iter().all(|result| result.starts_with("both copies agree")), "{results:?}");
    }

    impl Online {
        /// For tests elsewhere: as if this copy played another way than others.
        pub fn be_another_version(&mut self) {
            self.print = Some(1);
        }
    }

    #[test]
    fn whoever_is_behind_is_told_so() {
        let [older, newer] = [(1_798_500_000, 0x1A2_7F5D), (1_798_644_749, 0x00F_00F0)].map(|(at, commit)| Made { at, commit });
        assert_eq!(build_of(older), "the build of 28 December 2026 (1a27f5d)");
        assert!(build_of(newer).ends_with("(00f00f0)"));
        assert!(
            who_is_behind(older, newer).starts_with("Yours is older")
                && who_is_behind(newer, older).starts_with("Theirs is older")
        );
        // Two merges in the same second, or a build that somebody made themselves.
        assert!(who_is_behind(older, Made::default()).contains("Both of you need the same one"));
    }

    #[test]
    fn the_address_that_reaches_furthest_comes_first() {
        let [house, tailscale, other] = [[192, 168, 1, 20], [100, 101, 102, 103], [10, 8, 0, 2]].map(Ipv4Addr::from);
        let order = |own, private| in_order(own, private).into_iter().map(|(at, _)| at).collect::<Vec<_>>();
        assert_eq!(order(Some(house), Some(tailscale)), [tailscale, house]);
        // Without Tailscale the way to its address is the way to anywhere.
        assert_eq!(order(Some(house), Some(house)), [house]);
        assert_eq!(order(Some(house), Some(other)), [house]);
        assert!(order(None, None).is_empty());
    }

    #[test]
    fn a_line_is_made_as_bad_as_it_was_asked_for() {
        let bad = Wanted { lag: 80, jitter: 10, loss: 3, ..default() }.bad();
        assert_eq!((bad.delay.as_millis(), bad.jitter.as_millis(), bad.loss), (40, 10, 3));
    }
}
