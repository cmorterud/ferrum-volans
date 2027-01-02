//! The chase camera. It looks exactly where the player looks, with no delay, but its place lags
//! behind: the mech pulls away under power and the camera hauls after it.

use crate::Draw;
use crate::beacon;
use crate::commit::Plan;
use crate::controls::Controls;
use crate::entrance;
use crate::freefall;
use crate::grab;
use crate::halyard;
use crate::liftoff;
use crate::menu;
use crate::mission;
use crate::outrush;
use crate::plunge;
use crate::rip;
use crate::roam;
use crate::scene::Sky;
use crate::sim::{Happened, PLAYER, Shown, Sim, vec3};
use crate::view_tuning::ViewTuning;
use crate::wrecks::{self, Wreck};
use crate::{blizzard, candlemas, ostinato, rearguard, ruins, stakes, topple, umbra, undersea};
use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::render::settings::Backends;
use mech_art::places::gravamen::Descent;
use mech_sim::{Blow, EventKind, Pour, PropKind, Slot, Weapon};

/// Kept clear around the camera, so that a wall is never cut open.
const CLEAR: f32 = 1.5;
/// Its height above the feet when it is right up against the mech.
const CLOSE_UP: f32 = 15.0;
/// And when something hangs right over the mech, which happens only where there is no ground.
const UNDER: f32 = 6.0;
/// How many distances are tried, from full to closest.
const STEPS: u32 = 16;
/// The most the camera shakes, in radians, at full strength.
const SHAKE: f32 = 0.045;
/// How much of the furthest the mech may pull away to the side.
const SIDEWAYS: f32 = 0.6;
/// How fast it notices that the mech keeps its speed, per second.
const NOTICES: f32 = 1.1;
/// How much of the way that a mech gliding backward would come closer is left out.
const NO_CLOSER: f32 = 0.8;
/// The push to one side, in m/s2, that tips the view all the way.
const TIPS: f32 = 900.0;
/// How fast that swings, in radians a second, and how much of each swing the next one keeps back.
const SWING: f32 = 7.0;
const SETTLES: f32 = 0.5;
/// How far to the right it goes while a beam burns, which is the side the gun is on.
const ASIDE: f32 = 6.5;
/// The same with a coil on the mech's back, which hides more: to the right, and up.
const PAST_COIL: Vec2 = Vec2::new(15.0, 5.0);
/// The same for beams as wide as a house: Seawall's, and Groundswell's.
const PAST_WIDE: Vec2 = Vec2::new(15.0, 7.0);
const PAST_SWELL: Vec2 = Vec2::new(25.0, 13.0);
/// `CLOSE_UP` with a coil, so that the camera goes over it and not into it.
const OVER_COIL: f32 = 27.0;
/// The same under a dome, which is as high, and how much further up the camera is behind one.
const OVER_DOME: f32 = 28.0;
const DOME: f32 = 6.0;
/// How much further off than usual it is when the mech hangs head down under what its blade is in.
const OFF_A_WALL: f32 = 6.0;
/// `CLOSE_UP` wherever nothing hangs low over the mech: whoever has their back to a wall looks out over their own head,
/// and not out of their own shoulders.
const OVER_HEAD: f32 = 27.0;
/// How far around the mech and how far up from its feet it takes up room itself, where the camera would come to be as it looks
/// up from close by.
const BODY: Vec2 = Vec2::new(10.0, 24.0);
/// How fast a kick from the player's own gun swings back, in radians a second, and how much each swing loses.
const KICK_SWING: f32 = 15.0;
const KICK_SETTLES: f32 = 0.42;
/// Radians the view tips up for each metre it is thrown back.
const KICK_TIPS: f32 = 0.0045;
/// How much closer behind two that hold on to each other, how far above their feet, and how far to the side, to see past the
/// one to the other and to what they are about to hit. And how much of its lag and how many degrees of the view that takes.
const GRAPPLE_BACK: f32 = 0.35;
const GRAPPLE_UP: f32 = 13.0;
const GRAPPLE_SIDE: f32 = 15.0;
const GRAPPLE_LAG: f32 = 0.8;
const GRAPPLE_FOV: f32 = 12.0;
/// Meters that it goes back and up while a move is being decided on.
const LIFTS: Vec2 = Vec2::new(30.0, 20.0);

#[derive(Component)]
pub struct ChaseCamera;

#[derive(Resource, Default)]
pub struct Chase {
    /// How far the mech has pulled away from where the camera thinks it is.
    lag: Vec3,
    /// Which way it is up from the mech: away from the wall that a blade is dragged through.
    off: Vec3,
    /// How far it has been pulled away for a while, which the camera starts to make up for.
    held: Vec3,
    last: Vec3,
    /// How much of its full distance back it is, which drops when a wall is in the way.
    share: f32,
    fov: f32,
    roll: f32,
    /// How far a dash has tipped it, from -1 to 1 and a little past that, and how fast that changes.
    swing: f32,
    swing_speed: f32,
    /// How much of a glide it is in, from 0 to 1.
    glide: f32,
    /// The mech's velocity in the frame before.
    going: Vec3,
    /// How much of the surge of a full launch is felt, from 0 to 1.
    surge: f32,
    /// 0 to 1. The shake is its square, so small knocks barely show.
    trauma: f32,
    /// A dip on landing, and its speed.
    dip: f32,
    dip_speed: f32,
    /// How far a gun has thrown it back, in metres, and how fast that changes.
    kick: f32,
    kick_speed: f32,
    /// Degrees that the view is wider for a moment, with the blast of a gun.
    punch: f32,
    /// How much of the way over the mech's head it goes when it is close, 0 to 1.
    over: f32,
    /// How far it has come down since there is something right over the mech.
    under: f32,
    /// How much closer it is because the player holds somebody, or is held, 0 to 1.
    grapple: f32,
    /// How far it has moved to the side to see past the mech, 0 to 1.
    aside: f32,
}

impl Chase {
    pub fn trauma(&self) -> f32 {
        self.trauma
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Chase>().add_systems(Startup, spawn).add_systems(
        Update,
        follow.in_set(Draw::Camera).run_if(
            not(menu::on_stage)
                .and_then(not(roam::flying))
                .and_then(not(entrance::watching))
                .and_then(not(mission::outside))
                .and_then(not(outrush::closing)),
        ),
    );
}

fn spawn(mut commands: Commands, card: Res<RenderAdapterInfo>) {
    let mut camera = commands.spawn((
        ChaseCamera,
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection { near: 0.5, far: 20_000.0, ..default() }),
        Bloom::NATURAL,
    ));
    if draws_depth_first(&card) {
        camera.insert(DepthPrepass);
    }
}

/// Drawing depth first spares most cards the work on what turns out to be hidden. Apple's work that out by themselves,
/// and would only do more.
pub fn draws_depth_first(card: &RenderAdapterInfo) -> bool {
    !Backends::from(card.backend).contains(Backends::METAL)
}

pub fn follow(
    time: Res<Time>,
    view: Res<ViewTuning>,
    controls: Res<Controls>,
    sim: Res<Sim>,
    all_shown: Res<Shown>,
    (descent, plan): (Res<Descent>, Res<Plan>),
    mut happened: MessageReader<Happened>,
    mut chase: ResMut<Chase>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    let chase = &mut *chase;
    let seconds = time.delta_secs();
    let (mech, shown) = (sim.player(), all_shown.player());
    let tuning = sim.world.tuning_of(PLAYER);
    let ease = |rate: f32| 1.0 - (-rate * seconds).exp();

    for Happened(event) in happened.read() {
        // Whoever broke it, something coming apart close by is felt, and a tank from further off.
        if let EventKind::PropBroken { prop, at, .. } = event.kind {
            let tank = sim.world.arena.props()[prop].kind == PropKind::Tank;
            let (reach, most) = if tank { (160.0, 1.0) } else { (26.0, 0.35) };
            chase.trauma += most * (1.0 - vec3(at).distance(shown.position) / reach).max(0.0).sqrt();
        }
        // So is a blow with the greatsword that has missed, and the case as it bursts.
        if let EventKind::Reaped { .. } | EventKind::SealsBroke = event.kind
            && event.mech != PLAYER
        {
            let far = all_shown.0[event.mech].position.distance(shown.position);
            chase.trauma += 0.6 * (1.0 - far / 70.0).max(0.0).sqrt();
        }
        // A blade is felt at both of its ends.
        if let EventKind::Hit { weapon: Weapon::Blade, by: PLAYER, .. } | EventKind::Clash { with: PLAYER, .. } = event.kind {
            chase.trauma += 0.6;
        }
        if let EventKind::Blocked { by: PLAYER, .. } | EventKind::GuardBroken { by: PLAYER } = event.kind {
            chase.trauma += 0.4;
        }
        if let EventKind::Parried { by: PLAYER, .. } = event.kind {
            chase.trauma += 0.7;
        }
        if let EventKind::BrokeAway { section } = event.kind {
            let away = vec3(sim.world.sections()[section].at).distance(shown.position);
            chase.trauma += 0.9 * (1.0 - away / 1_600.0).max(0.0).sqrt();
        }
        chase.trauma += candlemas::shakes(&sim.world, &event.kind, shown.position);
        chase.trauma += match event.kind {
            EventKind::WallBroke => 1.0,
            EventKind::DoorsClose { place } => {
                if place + 1 == mech_sim::GAPS.len() {
                    1.0
                } else {
                    0.35
                }
            }
            EventKind::TornOff { .. } => 0.4,
            EventKind::TowerFalls => 0.6,
            EventKind::TowerStrikes { .. } => 1.2,
            _ => 0.0,
        };
        chase.trauma += grab::shakes(event);
        chase.trauma += beacon::shakes(&sim.world, event, shown.position);
        chase.trauma += freefall::shakes(&event.kind, shown.position);
        chase.trauma += halyard::shakes(&sim.world, &event.kind, shown.position);
        chase.trauma += ruins::shakes(&sim.world, &event.kind, shown.position);
        chase.trauma += topple::shakes(&sim.world, &event.kind, shown.position);
        chase.trauma += blizzard::shakes(&sim.world, &event.kind, shown.position);
        chase.trauma += undersea::shakes(&sim.world, &event.kind, shown.position);
        chase.trauma += stakes::shakes(&sim.world, &event.kind, shown.position);
        chase.trauma += ostinato::shakes(&sim.world, &event.kind, shown.position);
        chase.trauma += rearguard::shakes(&event.kind, shown.position);
        chase.trauma += umbra::shakes(&sim.world, &event.kind, shown.position);
        match event.kind {
            // The player's own shots tell, from further off the less.
            EventKind::Hit { weapon, damage, by: PLAYER, .. } if !steady(weapon) => {
                let away = vec3(sim.world.unit(event.mech).position).distance(shown.position);
                chase.trauma += 0.4 * (damage.to_num::<f32>() / 320.0).min(1.0) * (1.0 - away / 500.0).max(0.25);
            }
            // Whatever goes off close by is felt, but many at once no more than the nearest.
            EventKind::Burst { weapon, at, .. } => {
                let (reach, most) = blast_felt(weapon);
                let near = 1.0 - vec3(at).distance(shown.position) / reach;
                chase.trauma = chase.trauma.max(most * near.max(0.0).sqrt());
            }
            _ => {}
        }
        if event.mech != PLAYER {
            continue;
        }
        if let EventKind::Launched { weapon, .. } = event.kind {
            let (back, wide) = kick_of(weapon);
            chase.kick_speed += back;
            chase.punch = chase.punch.max(wide);
        }
        match event.kind {
            EventKind::BladeLit => chase.trauma += 0.45,
            EventKind::BladeSwung { .. } => chase.trauma += 0.3,
            EventKind::Clash { .. } => chase.trauma += 0.6,
            EventKind::Blocked { .. } => chase.trauma += 0.45,
            EventKind::Parried { .. } => chase.trauma += 0.85,
            EventKind::ShotParried { .. } => chase.trauma += 0.1,
            EventKind::GuardBroken { .. } => chase.trauma += 0.8,
            EventKind::Landed { speed } => {
                let hard = speed.to_num::<f32>() / 95.0;
                chase.trauma += hard * hard * 0.6;
                chase.dip_speed -= hard * 32.0;
            }
            EventKind::QuickBoost { .. } => chase.trauma += 0.35,
            EventKind::Vaulted => chase.trauma += 0.3,
            EventKind::Reversed { .. } => chase.trauma += 0.3,
            EventKind::Afterburner { charge } => chase.trauma += 0.6 + 0.4 * charge.to_num::<f32>(),
            EventKind::WellTimed | EventKind::Shoved => chase.trauma += 0.4,
            EventKind::BurnsAstern => chase.trauma += 0.8,
            EventKind::HitWall { .. } => chase.trauma += 0.9,
            EventKind::Engulfed => chase.trauma += 1.0,
            EventKind::Launched { weapon: Weapon::Cannon, .. } => chase.trauma += 0.4,
            EventKind::Launched { weapon: Weapon::Missile, .. } => chase.trauma += 0.05,
            EventKind::Launched { weapon: Weapon::Rotary, .. } => chase.trauma += 0.08,
            // Of each of its slugs.
            EventKind::Launched { weapon: Weapon::Scatter, .. } => chase.trauma += 0.05,
            EventKind::Launched { weapon: Weapon::Rocket, .. } => chase.trauma += 0.06,
            EventKind::Launched { weapon: Weapon::Cluster, .. } => chase.trauma += 0.4,
            EventKind::Leapt { .. } => chase.trauma += 0.45,
            EventKind::Hammered { .. } => chase.trauma += 1.0,
            EventKind::Reaped { .. } => chase.trauma += 0.8,
            EventKind::SealsBroke => chase.trauma += 0.7,
            EventKind::Lobbed { .. } => chase.trauma += 0.2,
            EventKind::Launched { weapon: Weapon::Shell, .. } => chase.trauma += 0.6,
            EventKind::Launched { weapon: Weapon::Slug, .. } => chase.trauma += 0.22,
            EventKind::BeamFired => {
                chase.trauma += 0.9;
                if sim.world.mechs[PLAYER].loadout.weapon(Slot::RightHand) == Weapon::Swell {
                    chase.kick_speed += 104.0;
                    chase.punch = chase.punch.max(7.5);
                }
            }
            EventKind::TwinFired { .. } => chase.trauma += 0.35,
            EventKind::Launched { weapon: Weapon::Ward, .. } => chase.trauma += 0.8,
            EventKind::Swallowed { .. } => chase.trauma += 0.08,
            EventKind::Stopped { .. } => chase.trauma += 0.3,
            EventKind::ShieldBroken { .. } => chase.trauma += 0.6,
            EventKind::Released { .. } => chase.trauma += 0.06,
            EventKind::Shield { shut: true } => chase.trauma += 0.12,
            EventKind::Gates { open } => chase.trauma += if open { 0.3 } else { 0.2 },
            EventKind::Flares => chase.trauma += 0.22,
            EventKind::Core { .. } => chase.trauma += 0.7,
            EventKind::Pierced { .. } => chase.trauma += 1.0,
            EventKind::Needled { sharp, .. } => {
                chase.trauma += if sharp { 0.6 } else { 0.35 };
                chase.kick_speed += if sharp { 46.0 } else { 24.0 };
                chase.punch = chase.punch.max(if sharp { 3.0 } else { 1.5 });
            }
            EventKind::Braced => chase.trauma += 0.16,
            EventKind::Brimming => chase.trauma += 0.2,
            EventKind::Arced { .. } => chase.trauma += 0.3,
            // Five times a second, from each of the cables.
            EventKind::Stung { foe, .. } => chase.trauma += if foe { 0.09 } else { 0.05 },
            EventKind::Hit { weapon: Weapon::Fan, .. } => chase.trauma += 0.06,
            // Twelve a second.
            EventKind::Hit { weapon: Weapon::Beam | Weapon::Coil | Weapon::Twin | Weapon::Swell, .. } => chase.trauma += 0.09,
            EventKind::Hit { damage, .. } => chase.trauma += 0.2 + damage.to_num::<f32>() / 500.0,
            // A shot that goes by is felt, the nearer the more.
            EventKind::NearMiss { close, .. } => chase.trauma += 0.08 + 0.2 * close.to_num::<f32>(),
            EventKind::Reprisal => chase.trauma += 0.5,
            EventKind::Committed { .. } => chase.trauma += 0.7,
            EventKind::Launched { weapon: Weapon::Spear, .. } => chase.trauma += 0.07,
            EventKind::Slammed { .. } => chase.trauma += 1.0,
            EventKind::Rammed { other, .. } => chase.trauma += if sim.world.is_mech(other) { 1.0 } else { 0.4 },
            EventKind::Staggered => chase.trauma += 0.6,
            EventKind::Struck { .. } | EventKind::Crushed { .. } | EventKind::Backwash { .. } => chase.trauma += 1.0,
            EventKind::Destroyed { .. } | EventKind::GreatShotFired => chase.trauma += 1.0,
            _ => {}
        }
    }

    // A beam shakes whoever holds it for as long as it burns, and before that harder and harder.
    if let Some(full) = sim.world.charge(PLAYER).map(|full| full.to_num::<f32>()) {
        chase.trauma = chase.trauma.max(if sim.world.mechs[PLAYER].burns() { 0.42 } else { 0.24 * full });
    }
    if sim.world.beams.iter().any(|beam| usize::from(beam.owner) == PLAYER) {
        chase.trauma = chase.trauma.max(0.22);
    }

    if let Some(shot) = sim.world.mission.as_ref().map(|mission| mission.shot) {
        let full = shot.charge.to_num::<f32>();
        chase.trauma = chase.trauma.max(if shot.burning > 0 { 0.55 } else { 0.4 * full * full });
    }

    // So do the engines of a rocket, for as long as they burn.
    chase.trauma = chase.trauma.max(liftoff::shakes(&sim.world)).max(freefall::rumbles(&sim.world));
    // Engines at full power right in front of it, and air that is as hard as a road at this speed.
    chase.trauma = chase.trauma.max(0.26 * sim.world.burns_astern(PLAYER).to_num::<f32>()).max(0.3 * descent.burn().powi(2));

    // The ground goes by under somebody's back.
    chase.trauma = chase.trauma.max(grab::rumbles(&sim.world)).max(rip::rumbles(&sim.world));

    // The lag a thing following at this rate settles to, worked out exactly, so that it is the
    // same at any frame rate and doesn't quiver when frames vary.
    let surge = mech.surge(&tuning).to_num::<f32>();
    chase.surge += (surge - chase.surge) * ease(if surge > chase.surge { 14.0 } else { 2.5 });
    let most_lag = view.camera_most_lag * (1.0 + view.surge_lag / 100.0 * chase.surge);
    let moved = shown.position - chase.last;
    chase.last = shown.position;
    if moved.length() > 60.0 {
        // It was put somewhere else, not moved.
        (chase.lag, chase.held) = (Vec3::ZERO, Vec3::ZERO);
    } else if seconds > 0.0 {
        // Half of it up and down: a mech that falls out of the picture can't be landed.
        let rise = if sim.in_space() { 0.75 } else { 0.45 };
        let settles = moved * Vec3::new(1.0, rise, 1.0) / seconds / view.camera_follow;
        chase.lag = settles + (chase.lag - settles) * (-view.camera_follow * seconds).exp();
        chase.held += (reined_in(chase.lag, most_lag) - chase.held) * ease(NOTICES);
    }
    // So a launch or a dodge leaves the camera behind, and then it hauls itself back to its usual distance.
    let mut behind = reined_in(chase.lag, most_lag) - chase.held * view.camera_catch_up;

    // Wider with speed: up to boost speed, then on up to the afterburner's.
    let speed = shown.velocity.length();
    let (boost, burn) = (tuning.boost_speed.to_num::<f32>(), tuning.burn_speed.to_num::<f32>());
    let charge = if mech.charging { mech.charge.to_num::<f32>() } else { 0.0 };
    let astern = sim.world.burns_astern(PLAYER).to_num::<f32>();
    let beyond = ((speed - boost) / (burn * 0.85 - boost).max(1.0)).clamp(0.0, 1.0).max(0.6 * astern);
    // Over a rifle that is held steady it looks closer, a little.
    let rifle = matches!(mech.loadout.weapon(Slot::RightHand), Weapon::Rifle | Weapon::Rail);
    let sharpens = if rifle { mech.steadied(&sim.world.rig(PLAYER)).to_num::<f32>() } else { 0.0 };
    let wide = view.fov + view.fov_boost * (speed / boost).min(1.0) + view.fov_burn * beyond - view.fov_charge * charge
        + view.surge_fov * surge
        - RIFLE_ZOOM * sharpens;
    if chase.fov == 0.0 {
        chase.fov = wide;
        chase.share = 1.0;
    }
    chase.fov += (wide - chase.fov) * ease(if wide > chase.fov { 9.0 } else { 3.5 });

    let look = Quat::from_euler(EulerRot::YXZ, controls.yaw, controls.pitch, 0.0);
    // Less of it to the side, where the mech would soon be out of the picture.
    let aside = look * Vec3::X * behind.dot(look * Vec3::X);
    behind += reined_in(aside, view.camera_most_lag * SIDEWAYS) - aside;
    // A mech that glides backward would drift right into it.
    chase.glide += (f32::from(u8::from(mech.gliding)) - chase.glide) * ease(5.0);
    let toward = look * Vec3::Z * behind.dot(look * Vec3::Z).max(0.0);
    behind -= toward * chase.glide * NO_CLOSER;
    let sideways = (shown.velocity.dot(look * Vec3::X) / boost.max(1.0)).clamp(-1.5, 1.5);
    chase.roll += (-sideways * view.camera_roll.to_radians() - chase.roll) * ease(5.0);

    // A dash that throws the mech about tips the view over into the push, and it swings back level.
    // What the middle of the view is on stays there.
    let pushed = (shown.velocity - chase.going) / seconds.max(0.001);
    chase.going = shown.velocity;
    let push = if mech.dash_ticks > 0 { (pushed.dot(look * Vec3::X) / TIPS).clamp(-1.0, 1.0) } else { 0.0 };
    let step = seconds.min(0.03);
    chase.swing_speed += ((push - chase.swing) * SWING * SWING - chase.swing_speed * 2.0 * SETTLES * SWING) * step;
    chase.swing += chase.swing_speed * step;

    // A burn, a held dash and a full charge rumble for as long as they last.
    let rumble = if mech.grab.holds().is_some() {
        0.45
    } else if mech.burn_ticks > 0 || mech.grab.busy() {
        0.36 + 0.2 * surge
    } else if mech.dash_ticks > 0 {
        0.24
    } else {
        charge * charge * 0.42
    };
    // So does a vent close by, and first it warns.
    let vents = sim.world.arena.vents.iter().enumerate().map(|(index, vent)| {
        let away = Vec2::new(vent.at.x.to_num(), vent.at.z.to_num()).distance(shown.position.xz());
        sim.force(index).sqrt() * 0.55 * (1.0 - away / 130.0).max(0.0)
    });
    // And the hole in a hull, from further off.
    let breach = sim.world.arena.breach.iter().map(|breach| {
        let away = Vec2::new(breach.at.x.to_num(), breach.at.z.to_num()).distance(shown.position.xz());
        let force = match breach.blow(sim.world.tick) {
            Blow::Quiet => 0.0,
            Blow::Rumbles(part) => 0.45 * part.to_num::<f32>(),
            Blow::Erupts(_) => 1.0,
        };
        force * 0.5 * (1.0 - away / breach.reach.to_num::<f32>()).max(0.0).sqrt()
    });
    let rumble = vents.chain(breach).fold(rumble, f32::max);
    // And the forge's ladle, for as long as it pours.
    let pours = !sim.world.arena.melts.is_empty() && matches!(Pour::at(sim.world.tick), Pour::Falls(_));
    let rumble = if pours { rumble.max(0.42 * (1.0 - shown.position.length() / 330.0).max(0.0)) } else { rumble };
    // And the surge, as it gathers and as its ring goes by.
    let surge = sim.surge(0.0);
    let passes = surge.runs.map_or(0.0, |ring| 0.5 * (1.0 - (ring - shown.position.xz().length()).abs() / 60.0).max(0.0));
    let rumble = rumble.max(passes).max(surge.gathers * 0.3 * (1.0 - shown.position.xz().length() / 700.0).max(0.2));
    // And a ship that falls, more and more the lower it is.
    let height = sim
        .world
        .mission
        .as_ref()
        .filter(|mission| mission.outcome.is_none())
        .and_then(|mission| mission.fall)
        .map(|fall| fall.height().to_num::<f32>());
    let rumble = rumble.max(height.map_or(0.0, |height| 0.27 * ((170.0 - height) / 150.0).clamp(0.0, 1.0)));
    // And air that rushes out through a wall.
    let rumble = rumble.max(outrush::shakes(&sim.world, shown.position)).max(plunge::shakes(&sim.world));
    chase.trauma = (chase.trauma - 1.5 * seconds).clamp(rumble, 1.0);
    let pull = -chase.dip * 130.0 - chase.dip_speed * 16.0;
    chase.dip_speed += pull * seconds.min(0.03);
    chase.dip = (chase.dip + chase.dip_speed * seconds.min(0.03)).clamp(-6.0, 2.0);

    chase.kick_speed -= (chase.kick * KICK_SWING * KICK_SWING + chase.kick_speed * 2.0 * KICK_SETTLES * KICK_SWING) * step;
    chase.kick = (chase.kick + chase.kick_speed * step).clamp(-3.0, 5.0);
    chase.punch *= (-9.0 * seconds).exp();
    let kick = chase.kick * view.gun_kick;

    // The mech's own back would hide its beam.
    let holds = sim.world.holds_great_cannon();
    let coil = !holds && Slot::MOUNTS.iter().any(|slot| mech.loadout.weapon(*slot) == Weapon::Coil);
    let aside = match (coil, mech.beam.is_some()) {
        // The great shot is as wide as a street.
        _ if sim.world.mission.as_ref().is_some_and(|mission| mission.shot.braces()) => 2.6,
        (_, false) => 0.0,
        // Only half the way while it is wound, which can take as long as the pilot likes.
        (true, true) if !mech.burns() && !mech.burns_soon() => 0.5,
        _ => 1.0,
    };
    // From further aside, or all that its pilot sees of a beam as wide as a house is a ball of light.
    let great = mech.loadout.weapon(Slot::RightHand) == Weapon::Swell;
    let wide = great || sim.world.swath_of(PLAYER, Slot::RightHand.mount()).is_some();
    chase.aside += (aside - chase.aside) * ease(if aside > chase.aside { 5.0 } else { 2.0 });

    // Closer in it also comes down to the mech's shoulders, or the mech would drop out of the picture.
    let floor = sim.world.arena.floor.to_num::<f32>();
    let dome = mech.loadout.get(Slot::Torso).id == "canopy";
    // Not under something low.
    if chase.off == Vec3::ZERO {
        chase.off = Vec3::Y;
    }
    let head = shown.position + chase.off * OVER_HEAD;
    let wrecks = wrecks::about(&sim.world, shown.position, 90.0);
    let chest = shown.position + Vec3::Y * 11.0;
    let over = !blocked(&sim, &wrecks, chest, head);
    chase.over += (f32::from(u8::from(over)) - chase.over) * ease(8.0);
    let (close_up, past) = match (coil, dome) {
        _ if great => (OVER_COIL + 4.0 * chase.aside, PAST_SWELL),
        _ if wide => (OVER_COIL, PAST_WIDE),
        (true, _) => (OVER_COIL, PAST_COIL),
        (_, true) => (OVER_DOME, Vec2::X * ASIDE),
        _ => (CLOSE_UP + (OVER_HEAD - CLOSE_UP) * chase.over, Vec2::X * ASIDE),
    };
    let grapples = mech.grab.holds().is_some() || mech.grab.held_by().is_some();
    chase.grapple += (f32::from(u8::from(grapples)) - chase.grapple) * ease(if grapples { 9.0 } else { 3.0 });
    let grapple = chase.grapple;
    behind *= 1.0 - GRAPPLE_LAG * grapple;
    let camera_up = view.camera_up + if dome { DOME } else { 0.0 };
    let camera_up = camera_up + (GRAPPLE_UP - camera_up) * grapple;
    let camera_back = view.camera_back * (1.0 - GRAPPLE_BACK * grapple);
    let camera_back = camera_back
        + if great {
            22.0
        } else if wide {
            10.0
        } else {
            0.0
        } * chase.aside;
    let camera_side = view.camera_side + GRAPPLE_SIDE * grapple;
    // Whoever flies close under something would have the camera in it, or right in their neck.
    let wall = halyard::out_of_the_wall(&sim.world, PLAYER);
    chase.off = chase.off.lerp(wall.unwrap_or(Vec3::Y), ease(if wall.is_some() { 7.0 } else { 4.0 }));
    let off = chase.off;
    // As high over its middle as it is over its feet otherwise, and out of the fire.
    let camera_up = camera_up + OFF_A_WALL * (1.0 - off.y).max(0.0) / 2.0;
    let hangs = sim.in_space() && blocked(&sim, &wrecks, chest, shown.position + off * (camera_up + CLEAR));
    chase.under += (f32::from(u8::from(hangs)) - chase.under) * ease(if hangs { 14.0 } else { 3.0 });
    let lower = |up: f32| up + (UNDER - up).min(0.0) * chase.under;
    let (close_up, camera_up) = (lower(close_up), lower(camera_up));
    let past = past * chase.aside;
    let over = chase.over;
    let place = |share: f32| {
        let up = close_up + (camera_up - close_up) * share;
        let mut at = shown.position - behind * share
            + off * (up + chase.dip)
            + look * Vec3::new(camera_side + past.x, past.y, camera_back + kick) * share;
        // Up and back, to look down on a move that is being decided on.
        at += (Vec3::Y * LIFTS.y + look * Vec3::Z * LIFTS.x) * plan.lifts() * share;
        at += off * out_of_the_body(at - shown.position, off) * over;
        at.y = at.y.max(floor + CLEAR);
        at
    };
    // The furthest back that still sees the mech. It moves there quickly but not in one frame,
    // unless that would leave it inside a wall.
    let in_sight = |share: &f32| !blocked(&sim, &wrecks, chest, place(*share));
    let seen = (1..=STEPS).rev().map(|step| step as f32 / STEPS as f32).find(in_sight).unwrap_or(1.0 / STEPS as f32);
    chase.share += (seen - chase.share) * ease(if seen < chase.share { 20.0 } else { 5.0 });
    if inside(&sim, &wrecks, place(chase.share)) {
        chase.share = seen;
    }
    let at = place(chase.share);

    let clock = time.elapsed_secs();
    let strength = chase.trauma * chase.trauma * SHAKE * view.shake;
    let wave = |a: f32, b: f32| (clock * a).sin() * 0.6 + (clock * b).sin() * 0.4;
    let shake =
        Quat::from_euler(EulerRot::YXZ, wave(61.0, 97.0) * strength, wave(73.0, 113.0) * strength, wave(53.0, 89.0) * strength);

    let (mut transform, mut projection) = camera.into_inner();
    transform.translation = at;
    let tipped = Quat::from_rotation_x(kick * KICK_TIPS);
    transform.rotation = look * tipped * Quat::from_rotation_z(chase.roll - chase.swing * view.dash_swing.to_radians()) * shake;
    if let Projection::Perspective(perspective) = &mut *projection {
        perspective.fov = (chase.fov - GRAPPLE_FOV * grapple + chase.punch * view.gun_kick).to_radians();
    }
    sky.translation = at;
}

/// How many degrees narrower the view is over a rifle that is held steady.
const RIFLE_ZOOM: f32 = 13.0;

/// Whether a weapon burns on and on, instead of striking. The camera has its own way to feel those.
fn steady(weapon: Weapon) -> bool {
    matches!(weapon, Weapon::Beam | Weapon::Coil | Weapon::Swell | Weapon::Twin | Weapon::Fan | Weapon::Sting | Weapon::Blade)
}

/// How hard a gun throws the camera back, in m/s, and how many degrees wider the view is for a moment. For each of
/// its shots.
fn kick_of(weapon: Weapon) -> (f32, f32) {
    match weapon {
        Weapon::Shell => (74.0, 5.0),
        Weapon::Cluster => (58.0, 4.0),
        Weapon::Harpoon => (40.0, 2.5),
        Weapon::Slug => (30.0, 1.8),
        // Fourteen at once.
        Weapon::Scatter => (4.6, 4.0),
        Weapon::Rotary => (9.0, 0.5),
        Weapon::Plasma => (52.0, 3.5),
        Weapon::Rocket => (4.0, 0.4),
        Weapon::Missile => (2.5, 0.3),
        _ => (0.0, 0.0),
    }
}

/// How far off a shot is felt as it goes off on something, in metres, and how much it shakes right beside it.
fn blast_felt(weapon: Weapon) -> (f32, f32) {
    match weapon {
        Weapon::Mortar => (130.0, 0.75),
        Weapon::Rifle => (40.0, 0.25),
        Weapon::Shell | Weapon::Cluster | Weapon::Rail => (90.0, 0.6),
        Weapon::Missile | Weapon::Rocket | Weapon::Bomblet => (48.0, 0.38),
        Weapon::Plasma => (80.0, 0.5),
        Weapon::Rotary | Weapon::Scatter => (20.0, 0.25),
        Weapon::Slug => (36.0, 0.3),
        _ => (1.0, 0.0),
    }
}

/// The same way, but never as far as `most`, and ever harder to pull the closer it gets.
fn reined_in(lag: Vec3, most: f32) -> Vec3 {
    lag / (1.0 + (lag.length() / most.max(0.001)).powi(2)).sqrt()
}

/// How much further up a camera has to be that is this far from the mech's feet, so as not to be in the mech: over a dome, so
/// that it never jumps.
fn out_of_the_body(from: Vec3, up: Vec3) -> f32 {
    let height = from.dot(up);
    let aside = (from - up * height).length() / BODY.x;
    let top = BODY.y * (1.0 - aside * aside).max(0.0).sqrt();
    // From under its feet it may look up at the mech.
    (top - height).max(0.0) * (1.0 + height / UNDER).clamp(0.0, 1.0)
}

/// Every block, grown by the room kept around the camera.
fn walls(sim: &Sim) -> impl Iterator<Item = (Vec3, Vec3)> {
    // Not what is thin enough to pass in front of it for a moment, a strut among that, however long it is.
    let thick = sim.world.solids().filter(|solid| {
        let [wide, deep, tall] = [solid.max.x - solid.min.x, solid.max.z - solid.min.z, solid.max.y - solid.min.y];
        wide.max(deep) > 5 && (tall > 5 || wide.min(deep) > 5)
    });
    thick.map(|solid| (vec3(solid.min) - CLEAR, vec3(solid.max) + CLEAR))
}

fn blocked(sim: &Sim, wrecks: &[Wreck], from: Vec3, to: Vec3) -> bool {
    let meets = |(from, way): (Vec3, Vec3), min: Vec3, max: Vec3| enters(from, way, min, max).is_some();
    let wreck = |wreck: &Wreck| {
        let line = wreck.own(from, to - from);
        wreck.blocks().iter().any(|(min, max)| meets(line, *min - CLEAR, *max + CLEAR))
    };
    walls(sim).any(|(min, max)| meets((from, to - from), min, max)) || wrecks.iter().any(wreck)
}

/// Whether a camera that stands at `eye` sees `middle`, for one that is to stay near `at`.
pub fn clear_view(sim: &Sim, middle: Vec3, at: Vec3, eye: Vec3) -> bool {
    let wrecks = wrecks::about(&sim.world, at, 90.0);
    !blocked(sim, &wrecks, middle, eye) && !inside(sim, &wrecks, eye)
}

/// How much of the way from `from` to `to` a camera can go before a wall is in its way.
pub fn free_way(sim: &Sim, from: Vec3, to: Vec3) -> f32 {
    walls(sim).filter_map(|(min, max)| enters(from, to - from, min, max)).fold(1.0, f32::min)
}

fn inside(sim: &Sim, wrecks: &[Wreck], at: Vec3) -> bool {
    let within = |at: Vec3, min: Vec3, max: Vec3| at.cmpgt(min).all() && at.cmplt(max).all();
    let wreck = |wreck: &Wreck| {
        let (at, _) = wreck.own(at, Vec3::ZERO);
        wreck.blocks().iter().any(|(min, max)| within(at, *min - CLEAR, *max + CLEAR))
    };
    walls(sim).any(|(min, max)| within(at, min, max)) || wrecks.iter().any(wreck)
}

/// Where a line from `from` along `way` enters a box, as a share of `way`. Nothing if it misses
/// or starts inside.
fn enters(from: Vec3, way: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let (mut first, mut last) = (f32::NEG_INFINITY, f32::INFINITY);
    for axis in 0..3 {
        if way[axis].abs() < 1e-6 {
            if from[axis] < min[axis] || from[axis] > max[axis] {
                return None;
            }
            continue;
        }
        let (a, b) = ((min[axis] - from[axis]) / way[axis], (max[axis] - from[axis]) / way[axis]);
        first = first.max(a.min(b));
        last = last.min(a.max(b));
    }
    (first <= last && (0.0..=1.0).contains(&first)).then_some(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mech_never_pulls_further_away_than_it_may() {
        let lag = |speed: f32| reined_in(Vec3::X * speed, 48.0).length();
        assert!((lag(4.0) - 4.0).abs() < 0.1, "a little lag is left as it is");
        assert!(lag(30.0) < lag(80.0) && lag(10_000.0) <= 48.0);
        assert_eq!(reined_in(Vec3::X * 9.0, 0.0).length().round(), 0.0, "none at all when none is allowed");
    }

    #[test]
    fn whoever_looks_up_from_close_by_is_over_the_mech_and_not_in_it() {
        assert_eq!(out_of_the_body(Vec3::new(0.0, 10.0, 0.0), Vec3::Y), 14.0);
        assert_eq!(out_of_the_body(Vec3::new(11.0, 10.0, 0.0), Vec3::Y), 0.0);
        assert_eq!(out_of_the_body(Vec3::new(0.0, 27.0, 0.0), Vec3::Y), 0.0);
        assert_eq!(out_of_the_body(Vec3::new(0.0, -7.0, 0.0), Vec3::Y), 0.0);
        // Hardly anything right at the edge of it.
        assert!(out_of_the_body(Vec3::new(0.0, 0.5, 9.99), Vec3::Y) < 1.0);
    }

    #[test]
    fn a_line_finds_the_near_face_of_a_box() {
        let (min, max) = (Vec3::new(-1.0, -1.0, 4.0), Vec3::new(1.0, 1.0, 6.0));
        assert_eq!(enters(Vec3::ZERO, Vec3::Z * 8.0, min, max), Some(0.5));
        assert_eq!(enters(Vec3::ZERO, Vec3::Z * 3.0, min, max), None, "too short");
        assert_eq!(enters(Vec3::ZERO, Vec3::NEG_Z * 8.0, min, max), None, "wrong way");
        assert_eq!(enters(Vec3::X * 2.0, Vec3::Z * 8.0, min, max), None, "to one side");
        assert_eq!(enters(Vec3::Z * 5.0, Vec3::Z * 8.0, min, max), None, "from inside");
    }
}
