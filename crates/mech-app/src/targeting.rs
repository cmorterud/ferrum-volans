//! What a pilot has to see to fight: the lock, where the enemy is, what is coming and from where,
//! and whether a shot told.

use crate::Draw;
use crate::camera::ChaseCamera;
use crate::controls::Controls;
use crate::hud::{loud, small};
use crate::sim::{Happened, PLAYER, Shown, Sim, vec3};
use crate::words::{self, Words};
use bevy::prelude::*;
use mech_sim::EventKind;
use std::f32::consts::{FRAC_PI_4, PI};

/// Missiles shown round the middle at once.
const WARNINGS: usize = 24;
/// How far from the middle they are shown, in pixels.
const RING: f32 = 150.0;
/// Arrows to heavy shots from out of view, and how far from the middle they are, in pixels.
const ARROWS: usize = 4;
const ARROW_RING: f32 = 196.0;
/// The lock marker's size once the lock is made, in pixels.
const BOX: f32 = 62.0;
/// How much smaller the corners are with the blade out round somebody who is only worth a quick cut.
const SMALL: f32 = 0.62;

/// How fast the corners close on whoever a lunge would get to, and open again once it wouldn't, as shares of the way a second.
const SNAPS: f32 = 10.0;
const OPENS: f32 = 14.0;

/// How far from the middle the strokes round it start, in pixels.
const STRAY_FROM: f32 = 12.0;

/// The side of the square that marks where shots meet it.
const MEETING: f32 = 17.0;

/// How far down the word is that says what to do now, in percent, and the room around its middle that is kept clear for it.
const WARNS_AT: f32 = 63.0;
const WARNS_ROOM: Vec2 = Vec2::new(170.0, 30.0);

/// How wide the words are that say that the guns don't reach that far up or down.
const STEEP_WIDE: f32 = 420.0;

const AMBER: Color = Color::srgb(1.0, 0.72, 0.25);
const RED: Color = Color::srgb(1.0, 0.16, 0.08);
const PALE: Color = Color::srgba(0.94, 0.915, 0.86, 0.8);

#[derive(Component, Clone, Copy, PartialEq)]
enum Mark {
    /// Four corners round what is being locked, or with the blade out round whoever a lunge would get to.
    Lock,
    /// Under it: how much armor it has left, and how far off it is while the corners aren't there. After that the keys of the weapons
    /// tell by their light which of them reach.
    Range,
    TargetArmor,
    /// That the guns can't be pointed at it, or at what is in the middle of the view: over or under the mech too steeply.
    Steep,
    /// Where the player's shots would meet it, with a range finder.
    Meeting,
    /// Four strokes round the middle, as far out as a dash can throw a shot off it. Not there while the aim is steady.
    Stray(f32),
    /// Where the enemy is when it is out of view. Amber while one of its guns glows for the player, and red once that will hit.
    Bearing,
    /// One missile on its way, by the direction it comes from. Up is ahead.
    Missile(usize),
    /// Half of an arrow to somebody out of view who is firing something heavy at the player: which, and -1 or 1 for the
    /// left half or the right one.
    Heavy(usize, f32),
    Warning,
    /// Two strokes across the middle when a shot lands.
    Hit(f32),
    /// Red at the edges of the screen when hurt.
    Hurt,
}

#[derive(Resource, Default)]
struct Feedback {
    /// Seconds left to show each.
    hit: f32,
    killed: f32,
    /// 0 to 1.
    hurt: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Feedback>().add_systems(Startup, build).add_systems(
        Update,
        (listen, place_lock, place_stray, place_warnings, place_arrows, flash).chain().after(words::decide).in_set(Draw::Hud),
    );
}

/// Something `wide` by `high` in the middle of the screen, moved from there by its transform.
fn centred(wide: f32, high: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(50),
        top: percent(50),
        width: px(wide),
        height: px(high),
        margin: UiRect { left: px(-wide / 2.0), top: px(-high / 2.0), ..default() },
        ..default()
    }
}

fn build(mut commands: Commands) {
    commands
        .spawn((
            Mark::Lock,
            Node { position_type: PositionType::Absolute, width: px(BOX), height: px(BOX), ..default() },
            UiTransform::IDENTITY,
            Visibility::Hidden,
        ))
        .with_children(|lock| {
            for (left, top) in [(true, true), (false, true), (false, false), (true, false)] {
                let side = |on: bool| if on { px(3) } else { px(0) };
                let node = Node {
                    position_type: PositionType::Absolute,
                    left: if left { px(0) } else { auto() },
                    right: if left { auto() } else { px(0) },
                    top: if top { px(0) } else { auto() },
                    bottom: if top { auto() } else { px(0) },
                    width: percent(28),
                    height: percent(28),
                    border: UiRect { left: side(left), right: side(!left), top: side(top), bottom: side(!top) },
                    ..default()
                };
                lock.spawn((node, BorderColor::all(PALE)));
            }
        });
    let under = Node { position_type: PositionType::Absolute, width: px(120), ..default() };
    commands.spawn((
        Mark::Range,
        Text::default(),
        small(15.0),
        TextColor(PALE),
        TextLayout::justify(Justify::Center),
        under,
        Visibility::Hidden,
    ));
    let above = Node { position_type: PositionType::Absolute, width: px(STEEP_WIDE), ..default() };
    commands.spawn((
        Mark::Steep,
        Text::default(),
        small(17.0),
        TextColor(AMBER),
        TextLayout::justify(Justify::Center),
        above,
        Visibility::Hidden,
    ));
    let frame = Node { position_type: PositionType::Absolute, width: px(90), height: px(5), ..default() };
    commands.spawn((
        Mark::TargetArmor,
        frame,
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        Visibility::Hidden,
        children![(Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(AMBER))],
    ));
    let diamond = Node { position_type: PositionType::Absolute, width: px(MEETING), height: px(MEETING), ..default() };
    commands.spawn((
        Mark::Meeting,
        Node { border: UiRect::all(px(2.5)), ..diamond },
        BorderColor::all(Color::srgb(0.6, 1.0, 0.85)),
        UiTransform::from_rotation(Rot2::radians(FRAC_PI_4)),
        Visibility::Hidden,
    ));
    for turn in 0..4 {
        let turn = turn as f32 * PI / 2.0;
        let color = BackgroundColor(Color::NONE);
        commands.spawn((Mark::Stray(turn), centred(3.0, 15.0), color, UiTransform::IDENTITY, Visibility::Hidden));
    }
    commands.spawn((Mark::Bearing, centred(26.0, 9.0), BackgroundColor(PALE), UiTransform::IDENTITY, Visibility::Hidden));
    for index in 0..WARNINGS {
        let node = centred(4.0, 16.0);
        commands.spawn((Mark::Missile(index), node, BackgroundColor(AMBER), UiTransform::IDENTITY, Visibility::Hidden));
    }
    for index in 0..ARROWS {
        for half in [-1.0, 1.0] {
            let bar = (centred(8.0, 42.0), BackgroundColor(AMBER), UiTransform::IDENTITY, Visibility::Hidden);
            commands.spawn((Mark::Heavy(index, half), bar));
        }
    }
    let words = Node {
        position_type: PositionType::Absolute,
        top: percent(WARNS_AT),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    commands.spawn((words, children![(Mark::Warning, Text::default(), loud(33.0), TextColor(RED))]));
    for turn in [-FRAC_PI_4, FRAC_PI_4] {
        let transform = UiTransform::from_rotation(Rot2::radians(turn));
        commands.spawn((Mark::Hit(turn), centred(3.0, 34.0), BackgroundColor(Color::WHITE), transform, Visibility::Hidden));
    }
    let all = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    let clear = RED.with_alpha(0.0);
    let gradient = RadialGradient {
        shape: RadialGradientShape::FarthestCorner,
        stops: vec![ColorStop::new(clear, percent(72)), ColorStop::new(clear, percent(100))],
        ..default()
    };
    commands.spawn((Mark::Hurt, all, BackgroundGradient(vec![gradient.into()]), Visibility::Hidden));
}

fn listen(time: Res<Time>, mut happened: MessageReader<Happened>, sim: Res<Sim>, mut feedback: ResMut<Feedback>) {
    let seconds = time.delta_secs();
    feedback.hit = (feedback.hit - seconds).max(0.0);
    feedback.killed = (feedback.killed - seconds).max(0.0);
    feedback.hurt = (feedback.hurt - seconds * 2.2).max(0.0);
    let full: f32 = sim.world.tuning_of(PLAYER).armor_max.to_num();
    for Happened(event) in happened.read() {
        match event.kind {
            // Whoever is dragged along the ground loses a little ten times a second. The sparks tell that.
            EventKind::Blasted { damage, .. }
                if damage < 12 && sim.world.mechs.get(event.mech).is_some_and(|mech| mech.grab.busy()) => {}
            EventKind::Hit { damage, .. } | EventKind::Blasted { damage, .. } | EventKind::Shocked { damage }
                if event.mech == PLAYER =>
            {
                feedback.hurt = (feedback.hurt + 0.2 + damage.to_num::<f32>() / full * 5.0).min(1.0);
            }
            EventKind::Burned { .. } | EventKind::Singed { .. } if event.mech == PLAYER => feedback.hurt = feedback.hurt.max(0.7),
            EventKind::Hit { by: PLAYER, .. } | EventKind::Singed { by: PLAYER, .. } | EventKind::Blasted { by: PLAYER, .. } => {
                feedback.hit = 0.16
            }
            // Whoever cuts what feeds the guns puts out one after another, and has no need of a mark over the cut.
            EventKind::Destroyed { by: PLAYER }
                if event.mech >= sim.world.first_fixture()
                    && sim.world.rend().is_some_and(|rend| rend.drags[PLAYER].is_some()) => {}
            EventKind::Destroyed { by: PLAYER } | EventKind::Withdrew { by: PLAYER } => feedback.killed = 0.9,
            _ => {}
        }
    }
}

/// The enemy the player is dealing with: the one that a lunge would go into, the one being locked, or else the nearest.
fn enemy(sim: &Sim) -> Option<usize> {
    let me = sim.player();
    if let Some(target) = sim.world.lunge_connects(PLAYER).filter(|_| me.blade.lit()) {
        return Some(target);
    }
    // Whoever lies in wait is nowhere, until they are looked at.
    let known = sim.foes().filter(|(index, _)| !sim.world.lies_low(*index));
    let nearest = known.min_by_key(|(_, unit)| (unit.position - me.position).length_squared()).map(|(index, _)| index);
    me.lock_target.map(usize::from).or(nearest)
}

/// Where a place in the world is on the screen, in pixels, unless it is off it.
pub fn on_screen(camera: &Camera, view: &Transform, place: Vec3) -> Option<Vec2> {
    // The camera has no parent, and moved after its global transform was last worked out.
    let at = camera.world_to_viewport(&GlobalTransform::from(*view), place).ok()?;
    let size = camera.logical_viewport_size()?;
    (at.cmpgt(Vec2::ZERO).all() && at.cmplt(size).all()).then_some(at)
}

fn place_lock(
    time: Res<Time>,
    mut closed: Local<f32>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    controls: Res<Controls>,
    words: Res<Words>,
    camera: Single<(&Camera, &Transform), With<ChaseCamera>>,
    mut marks: Query<(
        &Mark,
        &mut Node,
        &mut Visibility,
        Option<&mut Text>,
        Option<&mut UiTransform>,
        Option<&mut BackgroundColor>,
        Option<&Children>,
    )>,
    mut corners: Query<&mut BorderColor>,
    mut fills: Query<&mut Node, Without<Mark>>,
) {
    let (camera, view) = camera.into_inner();
    let mech = sim.player();
    // Once a mission is over its words stand where these would be.
    let fights = mech.alive() && sim.world.mission.as_ref().is_none_or(|mission| mission.outcome.is_none());
    // And nobody aims at anything from inside a shell.
    let fights = fights && !sim.world.in_the_shell();
    let target = enemy(&sim).filter(|_| fights);
    let fooled = sim.world.fooled(PLAYER).map(vec3);
    let spot = target.and_then(|target| {
        let middle: f32 = sim.world.unit(target).size.middle.to_num();
        // On a false light, if that is what is taken for the target. A blade goes after the mech all the same.
        let lamp = fooled.filter(|_| mech.lock_target.map(usize::from) == Some(target) && !mech.blade.lit());
        on_screen(camera, view, lamp.unwrap_or(shown.0[target].position + Vec3::Y * middle) - Vec3::Y)
    });
    let lock: f32 = mech.lock.to_num();
    // A blade needs no lock. With one out the corners say that a lunge would go in, and until it would there is only how far off
    // the enemy is.
    let blade = mech.blade.open();
    let connects = mech.blade.lit() && sim.world.lunge_connects(PLAYER).is_some();
    // They snap in and open out again, so that they don't blink where it is close.
    let step = time.delta_secs() * if connects { SNAPS } else { -OPENS };
    *closed = if blade { (*closed + step).clamp(0.0, 1.0) } else { 0.0 };
    let cornered = if blade { *closed > 0.0 } else { mech.lock_target.is_some() };
    let (lock, locked) = if blade { (0.6 + 0.4 * *closed, true) } else { (lock, mech.locked) };
    // They beat in white round somebody whose strike was just parried: now is the time.
    let open = blade && target.and_then(|target| sim.world.mechs.get(target)).is_some_and(|other| other.blade.thrown());
    // So that what a click does is known before it: a quick cut that stops at them, or the whole lunge.
    let size = if blade && target.is_some_and(|target| sim.world.is_cut_lightly(target)) { SMALL } else { 1.0 };
    // Whoever holds somebody can't miss where they are.
    let apart = !mech.grab.busy();
    let steep = Some(words.steep.words).filter(|words| fights && !words.is_empty());
    let middle = camera.logical_viewport_size().map(|size| size / 2.0);
    // What to do now is read first, and nothing is drawn across it.
    let warned = Some(words.warning.words).filter(|words| !words.is_empty()).and(middle);
    let covers = |at: Vec2| {
        let gap = warned.map(|middle| at - Vec2::new(middle.x, middle.y * WARNS_AT / 50.0 + 20.0));
        gap.is_some_and(|gap| gap.abs().cmplt(WARNS_ROOM).all())
    };
    for (mark, mut node, mut visibility, text, transform, color, children) in &mut marks {
        let mut show = false;
        match mark {
            Mark::Lock => {
                if let (Some(at), Some(mut transform), true) = (spot, transform, cornered && apart) {
                    show = true;
                    (node.left, node.top) = (px(at.x - BOX / 2.0), px(at.y - BOX / 2.0));
                    // Closes in as the lock builds, then holds still. It opens again when the lock slips.
                    let beats = if open { 0.5 + 0.5 * (time.elapsed_secs() * 38.0).sin() } else { 0.0 };
                    transform.scale = Vec2::splat((2.6 - 1.6 * lock + 0.22 * beats) * size);
                    let turned = if locked { 0.0 } else { (1.0 - lock) * PI / 2.0 };
                    transform.rotation = Rot2::radians(turned);
                    let color = match (locked, controls.tracking) {
                        (false, _) => PALE,
                        (true, false) => AMBER,
                        (true, true) => RED,
                    };
                    let color = color.mix(&Color::WHITE, beats);
                    for corner in children.into_iter().flatten() {
                        if let Ok(mut border) = corners.get_mut(*corner) {
                            border.set_if_neq(BorderColor::all(color));
                        }
                    }
                }
            }
            Mark::Range | Mark::TargetArmor => {
                if let (Some(at), Some(target)) = (spot, target) {
                    show = *mark == Mark::TargetArmor || !cornered && apart;
                    let left = left_of(&sim, target);
                    let below = if *mark == Mark::Range { BOX / 2.0 + 12.0 } else { BOX / 2.0 + 5.0 };
                    let wide = if *mark == Mark::Range { 120.0 } else { 90.0 };
                    show &= !covers(at + Vec2::Y * below);
                    (node.left, node.top) = (px(at.x - wide / 2.0), px(at.y + below));
                    if let Some(mut text) = text {
                        let far = fooled.unwrap_or(shown.0[target].position).distance(shown.player().position);
                        // Every 5 m, so that it can be read and isn't laid out again each frame.
                        let words = format!("{:.0} m", (far / 5.0).round() * 5.0);
                        if text.0 != words {
                            text.0 = words;
                        }
                    }

                    for fill in children.into_iter().flatten() {
                        if let Ok(mut fill) = fills.get_mut(*fill) {
                            fill.width = percent(left * 100.0);
                        }
                    }
                }
            }
            Mark::Steep => {
                if let (Some(words), Some(at), Some(mut text)) = (steep, spot.filter(|_| mech.locked).or(middle), text) {
                    show = true;
                    (node.left, node.top) = (px(at.x - STEEP_WIDE / 2.0), px(at.y - BOX / 2.0 - 28.0));
                    if text.0 != words {
                        text.0 = words.into();
                    }
                }
            }
            Mark::Meeting => {
                let place = sim.world.meeting_point(PLAYER).filter(|_| fights);
                if let Some(at) = place.and_then(|place| on_screen(camera, view, vec3(place))) {
                    show = true;
                    (node.left, node.top) = (px(at.x - MEETING / 2.0), px(at.y - MEETING / 2.0));
                }
            }
            Mark::Bearing => {
                if let (None, Some(target), Some(mut transform)) = (spot, target, transform) {
                    show = true;
                    let way = shown.0[target].position - shown.player().position;
                    *transform = around(bearing(view, way), RING + 46.0);
                    if let Some(mut color) = color {
                        // In a battle the arrows tell this of everybody.
                        let heavy = if sim.world.depth(PLAYER).is_none() { sim.world.heavy_at(PLAYER) } else { Vec::new() };
                        let heavy = heavy.iter().find(|heavy| heavy.by == target);
                        let paint = heavy.map_or(PALE, |heavy| if heavy.flies { RED } else { AMBER });
                        color.set_if_neq(BackgroundColor(paint));
                    }
                }
            }
            _ => continue,
        }
        visibility.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Opens the strokes round the middle by as much as a dash has thrown the aim off.
fn place_stray(
    sim: Res<Sim>,
    camera: Single<(&Camera, &Projection), With<ChaseCamera>>,
    mut marks: Query<(&Mark, &mut UiTransform, &mut BackgroundColor, &mut Visibility)>,
) {
    let (camera, projection) = camera.into_inner();
    let mech = sim.player();
    let sway: f32 = mech.sway.to_num();
    let off = sway * sim.world.tuning_of(PLAYER).dash_spread.to_num::<f32>().to_radians();
    let high = camera.logical_viewport_size().map_or(0.0, |size| size.y);
    let Projection::Perspective(lens) = projection else { return };
    // Where a shot that strays all the way goes on the screen.
    let radius = STRAY_FROM + off.tan() / (lens.fov / 2.0).tan() * high / 2.0;
    for (mark, mut transform, mut color, mut visibility) in &mut marks {
        let Mark::Stray(turn) = *mark else { continue };
        let show = sway > 0.02 && mech.alive();
        visibility.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
        if show {
            *transform = around(turn, radius);
            // Past half of the way, the lock slips.
            color.0 = PALE.mix(&RED, ((sway - 0.35) / 0.3).clamp(0.0, 1.0)).with_alpha((sway * 6.0).min(0.9));
        }
    }
}

/// How much of its armor a unit has left, from 0 to 1.
fn left_of(sim: &Sim, unit: usize) -> f32 {
    if let Some(fixture) = unit.checked_sub(sim.world.first_fixture()).map(|index| &sim.world.fixtures()[index]) {
        return fixture.armor.to_num::<f32>() / fixture.kind.armor(&sim.world.tuning).to_num::<f32>().max(1.0);
    }
    let (left, full) = match unit.checked_sub(sim.world.mechs.len()) {
        Some(light) => (sim.light()[light].armor, sim.light()[light].kind.armor(&sim.world.tuning)),
        None => (sim.world.mechs[unit].armor, sim.world.tuning_of(unit).armor_max),
    };
    left.to_num::<f32>() / full.to_num::<f32>().max(1.0)
}

/// The angle from straight ahead to `way`, clockwise as seen from above.
fn bearing(view: &Transform, way: Vec3) -> f32 {
    let ahead = view.forward().xz().normalize_or(Vec2::NEG_Y);
    let right = Vec2::new(-ahead.y, ahead.x);
    way.xz().dot(right).atan2(way.xz().dot(ahead))
}

/// A place on a circle round the middle, turned to face it. 0 is the top, and more goes clockwise.
fn around(angle: f32, radius: f32) -> UiTransform {
    UiTransform {
        translation: Val2::px(angle.sin() * radius, -angle.cos() * radius),
        rotation: Rot2::radians(angle),
        ..UiTransform::IDENTITY
    }
}

fn place_warnings(
    sim: Res<Sim>,
    words: Res<Words>,
    view: Single<&Transform, With<ChaseCamera>>,
    mut marks: Query<(&Mark, &mut UiTransform, &mut BackgroundColor, &mut Visibility)>,
    mut texts: Query<(&Mark, &mut Text, &mut TextColor)>,
) {
    // Somebody who comes to grab the player is marked like a missile, and first.
    let grabs = sim.world.grab_threat(PLAYER);
    let coming: Vec<_> = grabs.into_iter().chain(sim.world.threats(PLAYER)).collect();
    for (mark, mut transform, mut color, mut visibility) in &mut marks {
        let Mark::Missile(index) = mark else { continue };
        let Some(threat) = coming.get(*index) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        // They close in on the middle as they come.
        let near = (1.0 - threat.seconds.to_num::<f32>() / 2.5).clamp(0.0, 1.0);
        *transform = around(bearing(*view, vec3(threat.way)), RING - 60.0 * near);
        transform.scale = Vec2::new(1.0 + 0.8 * near, 1.0 + near) * if grabs.is_some() && *index == 0 { 1.6 } else { 1.0 };
        color.0 = if threat.committed { RED } else { AMBER.with_alpha(0.45 + 0.5 * near) };
    }
    for (mark, mut text, mut color) in &mut texts {
        if *mark == Mark::Warning {
            if text.0 != words.warning.words {
                text.0 = words.warning.words.into();
            }
            color.set_if_neq(TextColor(if words.now { RED } else { AMBER }));
        }
    }
}

/// Points at whoever fires something heavy at the player from out of view: amber while it winds up, and red once it is in
/// the air and will hit. Only in a battle, since in a duel the lock already says where the enemy is.
fn place_arrows(
    sim: Res<Sim>,
    time: Res<Time>,
    camera: Single<(&Camera, &Transform), With<ChaseCamera>>,
    mut marks: Query<(&Mark, &mut UiTransform, &mut BackgroundColor, &mut Visibility)>,
) {
    let (camera, view) = *camera;
    let mut heavy = if sim.world.depth(PLAYER).is_some() { sim.world.heavy_at(PLAYER) } else { Vec::new() };
    heavy.retain(|heavy| on_screen(camera, view, vec3(sim.world.unit(heavy.by).middle())).is_none());
    // What is in the air is what counts now.
    heavy.sort_by_key(|heavy| !heavy.flies);
    for (mark, mut transform, mut color, mut visibility) in &mut marks {
        let Mark::Heavy(index, half) = *mark else { continue };
        let Some(heavy) = heavy.get(index) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        *transform = arrow(bearing(view, vec3(heavy.way)), half);
        let beat = 0.75 + 0.25 * (time.elapsed_secs() * 22.0).sin();
        color.0 = if heavy.flies { RED } else { AMBER.with_alpha(beat) };
    }
}

/// Where one half of an arrow goes that points out from the middle at this angle.
fn arrow(angle: f32, half: f32) -> UiTransform {
    /// How far each half leans, in radians, and how long it is, in pixels.
    const LEANS: f32 = 0.9;
    const LONG: f32 = 40.0;
    let out = Vec2::new(angle.sin(), -angle.cos());
    let across = Vec2::new(-out.y, out.x) * half;
    // Both begin at the tip.
    let middle = out * ARROW_RING + (across * LEANS.sin() - out * LEANS.cos()) * LONG / 2.0;
    UiTransform {
        translation: Val2::px(middle.x, middle.y),
        rotation: Rot2::radians(angle - half * LEANS),
        ..UiTransform::IDENTITY
    }
}

fn flash(
    feedback: Res<Feedback>,
    mut marks: Query<(
        &Mark,
        &mut Visibility,
        Option<&mut BackgroundColor>,
        Option<&mut UiTransform>,
        Option<&mut BackgroundGradient>,
    )>,
) {
    for (mark, mut visibility, color, transform, gradient) in &mut marks {
        let show = match mark {
            Mark::Hit(turn) => {
                let killed = feedback.killed > 0.0;
                if let (Some(mut color), Some(mut transform)) = (color, transform) {
                    color.0 = if killed { RED } else { Color::WHITE };
                    let size = if killed { 1.7 } else { 0.8 + feedback.hit * 3.0 };
                    *transform =
                        UiTransform { scale: Vec2::splat(size), rotation: Rot2::radians(*turn), ..UiTransform::IDENTITY };
                }
                killed || feedback.hit > 0.0
            }
            Mark::Hurt => {
                if let Some(mut gradient) = gradient
                    && feedback.hurt > 0.0
                    && let Some(Gradient::Radial(gradient)) = gradient.0.first_mut()
                {
                    gradient.stops[1].color = RED.with_alpha(0.17 * feedback.hurt);
                }
                feedback.hurt > 0.0
            }
            _ => continue,
        };
        visibility.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bearing_is_clockwise_from_where_the_camera_looks() {
        let view = Transform::default();
        for (way, want) in [(Vec3::NEG_Z, 0.0), (Vec3::X, PI / 2.0), (Vec3::NEG_X, -PI / 2.0), (Vec3::Y - Vec3::Z, 0.0)] {
            assert!((bearing(&view, way) - want).abs() < 1e-5, "{way}");
        }
        assert!((bearing(&view, Vec3::Z).abs() - PI).abs() < 1e-5);
        let turned = Transform::default().looking_to(Vec3::X, Vec3::Y);
        assert!(bearing(&turned, Vec3::X).abs() < 1e-5);
        assert!((bearing(&turned, Vec3::Z) - PI / 2.0).abs() < 1e-5);
    }
}
