//! Films scenes for the trailer (`scripts/film/trailer.sh`). `REEL=FILE` names a plan: who flies, where the camera is, and
//! which ticks are filmed. Each stretch goes straight into ffmpeg. Without `REEL` nothing here does anything.

use crate::camera::{self, ChaseCamera};
use crate::controls::Controls;
use crate::loading::Loading;
use crate::offscreen::Offscreen;
use crate::scene::Sky;
use crate::sim::{Shown, Sim, vec3};
use crate::{Draw, Options};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::time::TimeUpdateStrategy;
use mech_sim::{Bot, Buttons, Fp, Input, Vec3Fp};
use std::collections::{BTreeMap, HashMap};
use std::f32::consts::TAU;
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

#[derive(Clone, Debug)]
enum Frame {
    World,
    /// A unit, with offsets along the world's axes, its body's, its aim's or its way's.
    Unit(char, usize),
    /// Where a unit was at a tick.
    Was(char, usize, u32),
    /// At the first of two (`l`) or halfway (`m`), looking to the second.
    Pair(char, usize, usize),
}

#[derive(Clone, Debug)]
struct Point {
    frame: Frame,
    off: Vec3,
}

#[derive(Clone, Debug)]
struct Key {
    t: f32,
    eye: Point,
    at: Point,
    lens: f32,
    shake: f32,
    roll: f32,
}

#[derive(Clone, Debug)]
struct Cam {
    from: u32,
    to: u32,
    soft: f32,
    turn: f32,
    linear: bool,
    keys: Vec<Key>,
}

#[derive(Clone, Debug)]
struct Film {
    name: String,
    from: u32,
    to: u32,
}

/// From a tick on, for one mech.
#[derive(Clone, Debug)]
struct Step {
    t: u32,
    who: usize,
    /// "bot", or keys that are held.
    what: String,
    right: i8,
    forward: i8,
    /// A unit to aim at, or a direction in degrees, and how far off that is.
    aim: String,
    up: f32,
}

#[derive(Clone, Debug)]
struct Put {
    t: u32,
    who: usize,
    at: Option<Vec3>,
    speed: Option<Vec3>,
    yaw: Option<f32>,
    armor: Option<f32>,
    /// Kept there until this tick.
    until: u32,
}

#[derive(Default, Debug)]
pub struct Reel {
    cams: Vec<Cam>,
    films: Vec<Film>,
    steps: Vec<Step>,
    puts: Vec<Put>,
    slow: Vec<(u32, u32, f32)>,
    /// Mechs whose armor and energy never run out, up to a tick.
    full: Vec<usize>,
    hud: bool,
    every: u32,
    seed: u32,
}

fn point(text: &str) -> Point {
    let (frame, off) = text.trim().split_once(':').unwrap_or_else(|| panic!("a point is FRAME:x,y,z, not {text}"));
    let off: Vec<f32> = off.split(',').map(|n| n.trim().parse().unwrap_or_else(|_| panic!("numbers in {text}"))).collect();
    let kind = frame.chars().next().unwrap();
    let rest = &frame[1..];
    let frame = match kind {
        'w' => Frame::World,
        'l' | 'm' => {
            let (a, b) = rest.split_once('-').expect("two units");
            Frame::Pair(kind, a.parse().unwrap(), b.parse().unwrap())
        }
        _ => match rest.split_once('@') {
            Some((who, tick)) => Frame::Was(kind, who.parse().unwrap(), tick.parse().unwrap()),
            None => Frame::Unit(kind, rest.parse().unwrap()),
        },
    };
    Point { frame, off: Vec3::new(off[0], off[1], off[2]) }
}

fn read(text: &str) -> Reel {
    let table: toml::Table = text.parse().expect("a plan in TOML");
    let list = |name: &str| table.get(name).and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let num = |v: &toml::Value| v.as_float().or(v.as_integer().map(|n| n as f64)).unwrap_or(0.0) as f32;
    let get = |v: &toml::Value, name: &str, or: f32| v.get(name).map_or(or, num);
    let three = |v: &toml::Value| {
        let n: Vec<f32> = v.as_array().unwrap().iter().map(num).collect();
        Vec3::new(n[0], n[1], n[2])
    };
    let cams = list("cam")
        .iter()
        .map(|cam| {
            let keys: Vec<Key> = cam["keys"]
                .as_array()
                .unwrap()
                .iter()
                .map(|key| {
                    let parts: Vec<&str> = key.as_str().unwrap().split('|').map(str::trim).collect();
                    let n = |i: usize, or: f32| parts.get(i).and_then(|p| p.parse().ok()).unwrap_or(or);
                    Key {
                        t: n(0, 0.0),
                        eye: point(parts[1]),
                        at: point(parts[2]),
                        lens: n(3, 45.0),
                        shake: n(4, 0.0),
                        roll: n(5, 0.0),
                    }
                })
                .collect();
            let from = get(cam, "from", keys[0].t) as u32;
            let to = get(cam, "to", keys[keys.len() - 1].t) as u32;
            let linear = cam.get("linear").and_then(|v| v.as_bool()).unwrap_or(false);
            Cam { from, to, soft: get(cam, "soft", 0.0), turn: get(cam, "turn", 0.0), linear, keys }
        })
        .collect();
    let films = list("film")
        .iter()
        .map(|film| Film {
            name: film["name"].as_str().unwrap().into(),
            from: get(film, "from", 0.0) as u32,
            to: get(film, "to", 0.0) as u32,
        })
        .collect();
    let steps = list("step")
        .iter()
        .map(|step| Step {
            t: get(step, "t", 0.0) as u32,
            who: get(step, "who", 0.0) as usize,
            what: step.get("do").and_then(|v| v.as_str()).unwrap_or("").into(),
            right: get(step, "right", 0.0) as i8,
            forward: get(step, "forward", 0.0) as i8,
            aim: step.get("aim").and_then(|v| v.as_str()).unwrap_or("").into(),
            up: get(step, "up", 0.0),
        })
        .collect();
    let puts = list("put")
        .iter()
        .map(|put| Put {
            t: get(put, "t", 1.0) as u32,
            who: get(put, "who", 0.0) as usize,
            at: put.get("at").map(three),
            speed: put.get("speed").map(three),
            yaw: put.get("yaw").map(num),
            armor: put.get("armor").map(num),
            until: get(put, "until", get(put, "t", 1.0)) as u32,
        })
        .collect();
    let slow = list("slow").iter().map(|s| (get(s, "from", 0.0) as u32, get(s, "to", 0.0) as u32, get(s, "by", 0.5))).collect();
    let full = list("full").iter().map(|v| num(v) as usize).collect();
    let top = |name: &str, or: i64| table.get(name).and_then(|v| v.as_integer()).unwrap_or(or);
    let every = std::env::var("REEL_EVERY").ok().and_then(|n| n.parse().ok()).unwrap_or(top("every", 1) as u32);
    Reel { cams, films, steps, puts, slow, full, hud: top("hud", 0) > 0, every, seed: top("seed", 900) as u32 }
}

pub fn plan() -> Option<&'static Reel> {
    static PLAN: OnceLock<Option<Reel>> = OnceLock::new();
    PLAN.get_or_init(|| {
        let file = std::env::var("REEL").ok()?;
        Some(read(&std::fs::read_to_string(&file).unwrap_or_else(|why| panic!("{file}: {why}"))))
    })
    .as_ref()
}

impl Reel {
    fn film(&self, tick: u32) -> Option<&Film> {
        self.films.iter().find(|film| (film.from..film.to).contains(&tick))
    }

    /// The next tick from this one on that is filmed.
    pub fn next(&self, from: u32) -> Option<u32> {
        self.films
            .iter()
            .filter(|film| film.to > from)
            .map(|film| film.from + (from.max(film.from) - film.from).next_multiple_of(self.every))
            .min()
    }

    pub fn is_slow(&self) -> bool {
        !self.slow.is_empty()
    }

    fn pace(&self, tick: u32) -> f32 {
        self.slow.iter().find(|(from, to, _)| (*from..*to).contains(&tick)).map_or(1.0, |slow| slow.2)
    }
}

fn buttons(text: &str) -> Buttons {
    text.split_whitespace().fold(Buttons::default(), |held, key| {
        held.with(match key {
            "jump" => Buttons::JUMP,
            "dash" => Buttons::QUICK_BOOST,
            "boost" => Buttons::BOOST,
            "hover" => Buttons::HOVER,
            "burn" => Buttons::AFTERBURNER,
            "right" => Buttons::RIGHT_HAND,
            "left" => Buttons::LEFT_HAND,
            "back" => Buttons::SHOULDERS,
            "blade" => Buttons::BLADE,
            "core" => Buttons::CORE,
            "gates" => Buttons::GATES,
            "reprisal" => Buttons::REPRISAL,
            "none" => Buttons::default(),
            _ => panic!("no such key: {key}"),
        })
    })
}

fn fp(v: Vec3) -> Vec3Fp {
    Vec3Fp { x: Fp::from_num(v.x), y: Fp::from_num(v.y), z: Fp::from_num(v.z) }
}

fn turns(way: Vec3) -> (f32, f32) {
    ((-way.x).atan2(-way.z), way.y.atan2(way.xz().length()))
}

static BOTS: Mutex<Option<HashMap<usize, Bot>>> = Mutex::new(None);

/// Before each tick.
pub fn inputs(sim: &mut Sim, controls: &mut Controls, inputs: &mut [Input]) {
    let Some(reel) = plan() else { return };
    let tick = sim.world.tick;
    for who in &reel.full {
        let tuning = sim.world.tuning_of(*who);
        let mech = &mut sim.world.mechs[*who];
        (mech.armor, mech.energy, mech.heat) = (tuning.armor_max, tuning.energy_max, Fp::ZERO);
        mech.impact = Fp::default();
    }
    for put in reel.puts.iter().filter(|put| (put.t..=put.until).contains(&tick)) {
        let full = sim.world.mechs.len();
        if put.who >= full {
            let Some(troop) = sim.world.battle.as_mut().and_then(|battle| battle.troops.get_mut(put.who - full)) else {
                continue;
            };
            if let Some(at) = put.at {
                troop.position = fp(at);
            }
            if let Some(yaw) = put.yaw {
                troop.yaw = (yaw / 360.0 * 65_536.0) as i32 as u16;
            }
            if let Some(armor) = put.armor {
                troop.armor = Fp::from_num(armor);
            }
            continue;
        }
        let mech = &mut sim.world.mechs[put.who];
        if let Some(at) = put.at {
            mech.position = fp(at);
            mech.velocity = Vec3Fp::ZERO;
        }
        if let Some(speed) = put.speed {
            mech.velocity = fp(speed);
        }
        if let Some(yaw) = put.yaw {
            let yaw = (yaw / 360.0 * 65_536.0) as i32 as u16;
            (mech.body_yaw, mech.aim_yaw) = (yaw, yaw);
        }
        if let Some(armor) = put.armor {
            mech.armor = Fp::from_num(armor);
        }
    }
    for who in 0..inputs.len() {
        let Some(step) = reel.steps.iter().filter(|step| step.who == who && step.t <= tick).max_by_key(|step| step.t) else {
            continue;
        };
        if step.what == "own" {
            continue;
        }
        if step.what.starts_with("bot") {
            let mut bots = BOTS.lock().unwrap();
            let yaw = sim.world.mechs[who].aim_yaw;
            let eager = if step.what == "bot blade" { 100 } else { 0 };
            let bot = bots
                .get_or_insert_default()
                .entry(who + usize::from(eager > 0) * 100)
                .or_insert_with(|| Bot::new(reel.seed + who as u32, yaw).with_blade(eager));
            inputs[who] = bot.think(&sim.world, who);
        } else {
            let me = vec3(sim.world.mechs[who].position) + Vec3::Y * 9.0;
            let (yaw, pitch) = if let Some(unit) = step.aim.strip_prefix('u') {
                let to = sim.world.unit(unit.parse().unwrap());
                turns(vec3(to.position) + Vec3::Y * (9.0 + step.up) - me)
            } else if let Some(at) = step.aim.strip_prefix("w:") {
                let n: Vec<f32> = at.split(',').map(|n| n.trim().parse().unwrap()).collect();
                turns(Vec3::new(n[0], n[1], n[2]) - me)
            } else if step.aim.is_empty() {
                let mech = &sim.world.mechs[who];
                (f32::from(mech.aim_yaw) / 65_536.0 * TAU, f32::from(mech.aim_pitch) / 65_536.0 * TAU)
            } else {
                let mut n = step.aim.split(',').map(|n| n.trim().parse::<f32>().unwrap().to_radians());
                (n.next().unwrap(), n.next().unwrap_or(0.0))
            };
            let turn = |radians: f32| (radians / TAU * 65_536.0).round() as i32;
            inputs[who] = Input {
                move_right: step.right,
                move_forward: step.forward,
                yaw: turn(yaw) as u16,
                pitch: turn(pitch) as i16,
                buttons: buttons(&step.what),
            };
        }
        if who == 0 {
            controls.flown(inputs[0]);
        }
    }
}

#[derive(Resource, Default)]
struct Shoot {
    was: HashMap<(usize, u32), (Vec3, f32)>,
    /// The camera of the frame before, for easing, and which one that was.
    last: Option<(u32, Vec3, Vec3)>,
    yaws: HashMap<usize, f32>,
    files: BTreeMap<String, Child>,
    frames: u32,
    after: u32,
    clock: f32,
}

pub fn plugin(app: &mut App) {
    if plan().is_none() {
        return;
    }
    app.init_resource::<Shoot>()
        .add_systems(Update, (recall, look).chain().after(Draw::Camera).before(Draw::Effects))
        .add_systems(PreUpdate, pace)
        .add_systems(PostUpdate, film)
        .add_systems(Last, wrap)
        .add_systems(PostUpdate, clean.before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate));
}

fn pace(loading: Res<Loading>, sim: Res<Sim>, mut time: ResMut<TimeUpdateStrategy>) {
    let reel = plan().unwrap();
    if loading.ready && reel.is_slow() {
        let pace = reel.pace(sim.world.tick);
        *time = if pace < 1.0 {
            TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(f64::from(pace) / 60.0))
        } else {
            TimeUpdateStrategy::FixedTimesteps(1)
        };
    }
}

fn clean(mut all: Query<&mut Visibility, (With<Node>, Without<ChildOf>, Without<crate::resolution::Backdrop>)>) {
    if !plan().unwrap().hud {
        all.iter_mut().for_each(|mut shown| *shown = Visibility::Hidden);
    }
}

/// Notes where everybody is, for cameras that stay where somebody was, and for whoever plans the next one.
fn recall(sim: Res<Sim>, shown: Res<Shown>, mut shoot: ResMut<Shoot>, mut told: Local<u32>) {
    let tick = sim.world.tick;
    for cam in &plan().unwrap().cams {
        for key in &cam.keys {
            for point in [&key.eye, &key.at] {
                if let Frame::Was(_, who, at) = point.frame
                    && at == tick
                    && let Some(unit) = shown.0.get(who)
                {
                    shoot.was.insert((who, at), (unit.position, unit.body_yaw));
                }
            }
        }
    }
    if std::env::var_os("REEL_LOG").is_some() && tick >= *told {
        *told = tick + 20;
        let at = |v: Vec3| format!("{:.0},{:.0},{:.0}", v.x, v.y, v.z);
        let mechs: Vec<_> = (0..sim.world.mechs.len())
            .map(|i| {
                let (mech, s) = (&sim.world.mechs[i], &shown.0[i]);
                let armor: f32 = mech.armor.to_num();
                format!("m{i} {} v{} y{:.0} a{armor:.0}", at(s.position), at(s.velocity), s.body_yaw.to_degrees())
            })
            .collect();
        let goal = sim.world.mission.as_ref().map(|m| format!("{:?}", m.outcome)).unwrap_or_default();
        println!("REEL {tick} {} {goal} cam:{}", mechs.join(" ; "), sim.stage.now().unwrap_or("-"));
    }
    let mut kinds: BTreeMap<String, u32> = BTreeMap::new();
    if std::env::var_os("REEL_EVENTS").is_some() {
        for event in &sim.world.events {
            let text = format!("{:?}", event.kind);
            let name = text.split([' ', '{', '(']).next().unwrap_or("").to_string();
            *kinds.entry(format!("{}:{name}", event.mech)).or_default() += 1;
        }
        if !kinds.is_empty() {
            println!("EV {tick} {}", kinds.iter().map(|(k, n)| format!("{k}x{n}")).collect::<Vec<_>>().join(" "));
        }
    }
}

fn look(
    time: Res<Time>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    fixed: Res<Time<Fixed>>,
    chase: Res<camera::Chase>,
    mut shoot: ResMut<Shoot>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    let shoot = &mut *shoot;
    shoot.clock += time.delta_secs();
    let tick = sim.world.tick;
    let Some(cam) = plan().unwrap().cams.iter().find(|cam| (cam.from..cam.to).contains(&tick)) else {
        shoot.last = None;
        return;
    };
    let fresh = shoot.last.is_none_or(|last| last.0 != cam.from);
    let ease = |seconds: f32| if fresh || seconds <= 0.0 { 1.0 } else { 1.0 - (-time.delta_secs() / seconds).exp() };
    let now = tick as f32 + fixed.overstep_fraction();
    if fresh {
        shoot.yaws.clear();
    }
    let yaws = &mut shoot.yaws;
    let was = &shoot.was;
    let mut place = |point: &Point| -> Vec3 {
        let unit = |who: usize| shown.0.get(who).copied().unwrap_or_default();
        let turned = |yaw: f32| Quat::from_rotation_y(yaw) * point.off;
        match point.frame {
            Frame::World => point.off,
            Frame::Was(kind, who, at) => {
                let (position, yaw) = was.get(&(who, at)).copied().unwrap_or((unit(who).position, unit(who).body_yaw));
                position + if kind == 'g' { turned(yaw) } else { point.off }
            }
            Frame::Unit(kind, who) => {
                let own = unit(who);
                let yaw = match kind {
                    'p' => return own.position + point.off,
                    'b' => own.body_yaw,
                    'a' => f32::from(sim.world.mechs[who].aim_yaw) / 65_536.0 * TAU,
                    'v' => turns(own.velocity).0,
                    _ => panic!("no such frame: {kind}"),
                };
                let kept = yaws.entry(who * 8 + (kind as usize % 8)).or_insert(yaw);
                let off = (yaw - *kept + TAU * 1.5).rem_euclid(TAU) - TAU / 2.0;
                *kept += off * ease(cam.turn).min(1.0);
                own.position + turned(*kept)
            }
            Frame::Pair(kind, a, b) => {
                let (from, to) = (unit(a).position, unit(b).position);
                let from = if kind == 'm' { from.midpoint(to) } else { from };
                from + turned(turns(to - from).0)
            }
        }
    };
    let next = cam.keys.iter().position(|key| key.t > now).unwrap_or(cam.keys.len());
    let (a, b) = (&cam.keys[next.saturating_sub(1)], &cam.keys[next.min(cam.keys.len() - 1)]);
    let part = if b.t > a.t { ((now - a.t) / (b.t - a.t)).clamp(0.0, 1.0) } else { 0.0 };
    let part = if cam.linear { part } else { part * part * (3.0 - 2.0 * part) };
    let mut eye = place(&a.eye).lerp(place(&b.eye), part);
    let mut at = place(&a.at).lerp(place(&b.at), part);
    let mix = |a: f32, b: f32| a + (b - a) * part;
    if let Some((_, last_eye, last_at)) = shoot.last.filter(|_| !fresh) {
        eye = last_eye.lerp(eye, ease(cam.soft));
        at = last_at.lerp(at, ease(cam.soft));
    }
    shoot.last = Some((cam.from, eye, at));
    let clock = shoot.clock;
    // A hand that holds it, and whatever goes off.
    let shake = mix(a.shake, b.shake);
    let sway = |a: f32, b: f32, c: f32| (clock * a).sin() * 0.5 + (clock * b + c).sin() * 0.3 + (clock * c).sin() * 0.2;
    let hand = Vec3::new(sway(1.1, 2.3, 0.7), sway(0.9, 1.9, 2.9), sway(0.6, 1.3, 1.7)) * 0.012 * shake;
    let wave = |a: f32, b: f32| (clock * a).sin() * 0.6 + (clock * b).sin() * 0.4;
    let knock = chase.trauma().powi(2) * 0.03 * shake.min(1.0);
    let turn = hand + Vec3::new(wave(61.0, 97.0), wave(73.0, 113.0), wave(53.0, 89.0)) * knock;
    let mut turned = Transform::from_translation(eye).looking_at(at, Vec3::Y).rotation;
    turned *= Quat::from_rotation_z(mix(a.roll, b.roll).to_radians());
    turned *= Quat::from_euler(EulerRot::YXZ, turn.x, turn.y, turn.z);
    let (mut transform, mut projection) = camera.into_inner();
    *transform = Transform { translation: eye, rotation: turned, ..default() };
    if let Projection::Perspective(perspective) = &mut *projection {
        perspective.fov = mix(a.lens, b.lens).to_radians();
    }
    sky.translation = eye;
}

fn film(
    mut commands: Commands,
    loading: Res<Loading>,
    options: Res<Options>,
    sim: Res<Sim>,
    offscreen: Option<Res<Offscreen>>,
    mut shoot: ResMut<Shoot>,
    mut next: Local<u32>,
) {
    let (Some(folder), Some(offscreen)) = (&options.shots, offscreen) else { return };
    if !loading.ready {
        return;
    }
    let reel = plan().unwrap();
    let tick = sim.world.tick;
    if tick >= options.from {
        shoot.frames += 1;
    }
    let Some(film) = reel.film(tick) else { return };
    let slow = reel.is_slow();
    if !slow && (tick < *next || !(tick - film.from).is_multiple_of(reel.every)) {
        return;
    }
    *next = tick + 1;
    if !shoot.files.contains_key(&film.name) {
        let size = format!("{}x{}", offscreen.size.x, offscreen.size.y);
        let args = std::env::var("REEL_CODEC").unwrap_or("-c:v libx264 -preset veryfast -crf 16 -pix_fmt yuv420p".into());
        let rate = std::env::var("REEL_RATE").unwrap_or("60".into());
        let file = folder.join(format!("{}.mp4", film.name));
        println!("REEL film {} starts at tick {tick}, frame {} of the sound", film.name, shoot.frames - 1);
        let child = Command::new(std::env::var("REEL_FFMPEG").unwrap_or("ffmpeg".into()))
            .args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &size, "-r", &rate, "-i", "-"])
            .args(args.split_whitespace())
            .arg(file)
            .stdin(Stdio::piped())
            .spawn()
            .expect("ffmpeg");
        shoot.files.insert(film.name.clone(), child);
    }
    let name = film.name.clone();
    commands.spawn(Screenshot::image(offscreen.image.clone())).observe(
        move |shot: On<ScreenshotCaptured>, mut shoot: ResMut<Shoot>| {
            let data = shot.image.data.as_ref().expect("a picture");
            let child = shoot.files.get_mut(&name).expect("it was opened");
            child.stdin.as_mut().unwrap().write_all(data).expect("ffmpeg takes it");
        },
    );
}

/// Once the last of it is filmed, has every film written to its end, and ends the program.
fn wrap(world: &mut World) {
    let last = plan().unwrap().films.iter().map(|film| film.to).max().unwrap_or(0);
    let tick = world.resource::<Sim>().world.tick;
    if last == 0 || tick < last {
        return;
    }
    let mut shoot = world.resource_mut::<Shoot>();
    // Pictures take some frames to come back from the card.
    shoot.after += 1;
    if shoot.after != 12 {
        return;
    }
    world.write_message(AppExit::Success);
    if let Some(mut shoot) = world.get_resource_mut::<Shoot>() {
        for (_, mut child) in std::mem::take(&mut shoot.files) {
            drop(child.stdin.take());
            let _ = child.wait();
        }
    }
}
