//! A cloak of heavy torn cloth that hangs from the shoulders. It lags behind when the mech dodges, streams
//! behind it at speed, is blown about by the engines, and burns away as the fight goes on.
//!
//! The cloth is a net of points with threads between them, moved once a frame. It is
//! kept off the engines and their flames, so that it never hides those. The holes and the ragged hem are cut in
//! cloth.wesl. Here every point only knows how much life it has left.

use crate::{
    extras::{self, Fixed},
    fx::Dice,
    mech::Mech,
    shape::Shape,
    swing::Moves,
};
use bevy::{
    asset::{AssetEventSystems, RenderAssetUsages},
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    math::{Affine3A, Vec3A},
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

pub type ClothMaterial = ExtendedMaterial<StandardMaterial, Cloth>;

/// Matches `Cloth` in cloth.wesl.
#[derive(ShaderType, Reflect, Debug, Clone, Copy)]
pub struct ClothSettings {
    color: Vec4,
    /// The border along its sides.
    trim: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Cloth {
    #[uniform(50)]
    settings: ClothSettings,
}

impl MaterialExtension for Cloth {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/cloth.wesl".into()
    }
    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/cloth.wesl".into()
    }
}

pub(crate) fn material(color: Vec3, trim: Vec3) -> ClothMaterial {
    ExtendedMaterial {
        base: StandardMaterial {
            perceptual_roughness: 0.92,
            reflectance: 0.2,
            alpha_mode: AlphaMode::Mask(0.5),
            double_sided: true,
            cull_mode: None,
            emissive_exposure_weight: 0.0,
            ..default()
        },
        extension: Cloth { settings: ClothSettings { color: color.extend(1.0), trim: trim.extend(1.0) } },
    }
}

/// Points across the cloth and down it. It is drawn with twice as many.
const ACROSS: usize = 13;
const DOWN: usize = 15;
const FINE_ACROSS: usize = ACROSS * 2 - 1;
const FINE_DOWN: usize = DOWN * 2 - 1;
/// How often the threads are pulled tight in each step.
const PULLS: usize = 7;
/// How far it stays off whatever it lies on, in meters.
const CLEAR: f32 = 0.16;

/// How one sheet of it is cut, and where it is fixed to a shoulder.
pub(crate) struct Cut {
    left: bool,
    /// In the space of the shoulder, from front to back.
    pins: Vec<Vec3>,
    /// The way out from the shoulder at each.
    outs: Vec<Vec3>,
    /// Its length, how much wider than the shoulder it is, and how much wider still at the hem.
    drop: f32,
    full: f32,
    flare: f32,
    /// How far up the hem is torn, as a share of its length.
    ragged: f32,
}

impl Cut {
    /// A sheet of this style for one shoulder, which has this shape. Nothing if none hangs there.
    pub(crate) fn of(style: extras::Cloak, left: bool, shoulder: &Shape) -> Option<Self> {
        // From how far in front to how far behind, in degrees from straight out to the side.
        let (from, to, drop, full, flare, ragged) = match style {
            extras::Cloak::Bare => return None,
            extras::Cloak::Half if !left => return None,
            extras::Cloak::Half | extras::Cloak::Full => (-62.0, 97.0, 8.6, 1.3, 0.35, 0.2),
            extras::Cloak::Tails => (44.0, 97.0, 10.4, 1.45, 0.25, 0.34),
        };
        let (low, high) = shoulder.bounds()?;
        let middle = Vec3::new((low.x + high.x) / 2.0, low.y.lerp(high.y, 0.56), (low.z + high.z) / 2.0);
        const LOOKS: usize = 49;
        let looks = (0..LOOKS).filter_map(|i| {
            let angle = f32::to_radians(from + (to - from) * i as f32 / (LOOKS - 1) as f32);
            let out = extras::sided(Vec3::new(angle.cos(), 0.0, angle.sin()), left);
            shoulder.first_touch(middle + out * 9.0, -out, 9.0, 0.0).map(|touch| touch.at)
        });
        let mut round: Vec<Vec3> = looks.collect();
        // Stretched over whatever stands out, so it doesn't dip into every gap.
        let hollow = |a: Vec3, b: Vec3, c: Vec3| {
            let turns = (b - a).xz().perp_dot((c - b).xz());
            if left { turns > -1e-4 } else { turns < 1e-4 }
        };
        while let Some(i) = (1..round.len().saturating_sub(1)).find(|&i| hollow(round[i - 1], round[i], round[i + 1])) {
            round.remove(i);
        }
        if round.len() < 2 {
            return None;
        }
        let long: f32 = round.windows(2).map(|two| two[0].distance(two[1])).sum();
        let mut pins = Vec::new();
        let mut outs = Vec::new();
        for i in 0..ACROSS {
            let mut rest = long * i as f32 / (ACROSS - 1) as f32;
            let mut k = 0;
            while k + 2 < round.len() && rest > round[k].distance(round[k + 1]) {
                rest -= round[k].distance(round[k + 1]);
                k += 1;
            }
            let (a, b) = (round[k], round[k + 1]);
            let along = (b - a).normalize_or(Vec3::Z);
            let out = Vec3::Y.cross(along) * if left { -1.0 } else { 1.0 };
            // Between two clasps it sags.
            let sag = (i as f32 / 3.0 * std::f32::consts::PI).sin().abs() * 0.24;
            pins.push(a + along * rest + out * (CLEAR + 0.08) - Vec3::Y * sag);
            outs.push(out);
        }
        Some(Self { left, pins, outs, drop, full, flare, ragged })
    }

    /// What holds it, every third point along the top.
    pub(crate) fn clasps(&self) -> impl Iterator<Item = Fixed> {
        self.pins.iter().zip(&self.outs).step_by(3).map(|(at, out)| Fixed {
            model: "clasp",
            at: *at + Vec3::Y * 0.02,
            // Mirrored first, and then turned the rest of the way.
            turn: Quat::from_rotation_arc(extras::sided(Vec3::X, self.left), *out),
            mirrored: self.left,
            hangs: None,
        })
    }
}

/// A box that the cloth can't go through. All places are counted from where the mech is.
#[derive(Clone)]
pub(crate) struct Solid {
    /// From the box to the mech. Its middle is at the origin there.
    pub place: Affine3A,
    pub half: Vec3,
    pub left: bool,
}

/// What an engine blows out.
#[derive(Clone)]
pub(crate) struct Wash {
    pub mouth: Vec3,
    pub way: Vec3,
    pub wide: f32,
    pub thrust: f32,
    pub left: bool,
}

/// Everything about the mech that matters to the cloth.
#[derive(Clone)]
pub(crate) struct Around {
    /// The right shoulder and the left, as they are drawn.
    pub shoulders: [Affine3A; 2],
    pub solids: Vec<Solid>,
    pub washes: [Wash; 2],
    /// To the mech's right.
    pub right: Vec3,
    pub moves: Moves,
    /// How far it is asked to stream out to the sides, 0 to 1.
    pub spread: f32,
    pub damage: f32,
}

#[derive(Clone)]
struct Sheet {
    left: bool,
    pins: Vec<Vec3>,
    /// Its shoulder isn't anywhere yet. Until then the places are counted from that.
    new: bool,
    at: Vec<Vec3>,
    speed: Vec<Vec3>,
    /// How long the threads are: down, and across in each row.
    down: f32,
    across: [f32; DOWN],
    /// How much of the fight each point can take before it is gone, and how much it glows.
    life: Vec<f32>,
    ember: Vec<f32>,
    /// What each could take when it was new.
    whole: Vec<f32>,
}

/// A mech's cloak.
#[derive(Clone)]
pub struct Drape {
    pub entity: Entity,
    mesh: Handle<Mesh>,
    sheets: Vec<Sheet>,
    /// How much of it is gone, 0 to 1, and whether that is growing.
    burnt: f32,
}

fn index(row: usize, column: usize) -> usize {
    row * ACROSS + column
}

impl Sheet {
    fn new(cut: &Cut, dice: &mut Dice) -> Self {
        let long: f32 = cut.pins.windows(2).map(|two| two[0].distance(two[1])).sum();
        let down = cut.drop / (DOWN - 1) as f32;
        let share = |row: usize| row as f32 / (DOWN - 1) as f32;
        let across = std::array::from_fn(|row| long * cut.full * (1.0 + cut.flare * share(row)) / (ACROSS - 1) as f32);
        let mut at = Vec::new();
        for row in 0..DOWN {
            for (pin, out) in cut.pins.iter().zip(&cut.outs) {
                at.push(*pin + *out * share(row) * cut.flare * 1.5 - Vec3::Y * down * row as f32);
            }
        }
        let mut sheet = Self {
            left: cut.left,
            pins: cut.pins.clone(),
            new: false,
            speed: vec![Vec3::ZERO; at.len()],
            life: vec![1.0; at.len()],
            whole: Vec::new(),
            ember: vec![0.0; at.len()],
            at,
            down,
            across,
        };
        sheet.tear(cut.ragged, dice);
        sheet.whole = sheet.life.clone();
        sheet
    }

    /// As it comes out of the locker: long worn, with a torn hem and a few holes.
    fn tear(&mut self, ragged: f32, dice: &mut Dice) {
        let mut bite = 0.0;
        for column in 0..ACROSS {
            // Long tongues of it and deep tears take turns, but no two alike.
            let deep = if column % 3 == 1 { 0.7 } else { 0.0 } + dice.unit() * 0.6;
            bite = f32::midpoint(bite, deep);
            for row in 0..DOWN {
                let far = row as f32 / (DOWN - 1) as f32;
                self.life[index(row, column)] = 1.0 - far * 0.86 - bite * ragged * far * far * 1.6;
            }
        }
        for _ in 0..4 {
            let hole = Vec2::new(dice.range(1.0, ACROSS as f32 - 2.0), dice.range(DOWN as f32 * 0.35, DOWN as f32 * 0.85));
            self.weaken(|row, column| 0.5 * (-Vec2::new(column, row).distance_squared(hole) / 0.55).exp());
        }
    }

    fn weaken(&mut self, by: impl Fn(f32, f32) -> f32) {
        for row in 1..DOWN {
            for column in 0..ACROSS {
                self.life[index(row, column)] -= by(row as f32, column as f32);
            }
        }
    }

    /// The way out of the cloth at a point, as long as it is wide there.
    fn facing(&self, row: usize, column: usize) -> Vec3 {
        let (up, low) = (row.saturating_sub(1), (row + 1).min(DOWN - 1));
        let (fore, aft) = (column.saturating_sub(1), (column + 1).min(ACROSS - 1));
        let along = self.at[index(row, aft)] - self.at[index(row, fore)];
        along.cross(self.at[index(up, column)] - self.at[index(low, column)]).normalize_or_zero()
    }

    fn step(&mut self, around: &Around, dt: f32) {
        let host = around.shoulders[usize::from(self.left)];
        let moves = &around.moves;
        let out = around.right * if self.left { -1.0 } else { 1.0 };
        let shift = host.transform_point3(self.pins[0]) - self.at[0];
        if shift.length_squared() > 9.0 {
            // It was put somewhere else, and takes the cloth along.
            self.at.iter_mut().for_each(|at| *at += shift);
        }
        for (at, pin) in self.at.iter_mut().zip(&self.pins) {
            *at = host.transform_point3(*pin);
        }

        let pace = moves.going.length();
        let drag = -(moves.change * 0.55).clamp_length_max(75.0);
        let spread = (out * 46.0 + Vec3::Y * 26.0) * around.spread;
        let before = self.at.clone();
        let mut pushed = Vec::with_capacity(before.len());
        for row in 1..DOWN {
            for column in 0..ACROSS {
                let (at, speed) = (before[index(row, column)], self.speed[index(row, column)]);
                // Waves run down it, the faster the stronger, over a breath of wind that is always there.
                let wave = moves.time * (3.0 + pace * 0.11) - (row as f32) * 0.75 + column as f32 * 0.4;
                let gust = Vec3::new((moves.time * 0.9).sin(), 0.0, (moves.time * 0.63 + 2.0).cos()) * 3.0;
                let wind = gust - moves.going - speed;
                let facing = self.facing(row, column);
                let square = wind.dot(facing) + wave.sin() * (1.2 + pace * 0.3);
                let mut push = facing * square * square.abs() * 0.024 + wind * 0.21;
                for wash in &around.washes {
                    let off = at - wash.mouth;
                    let along = off.dot(wash.way);
                    let away = (off - wash.way * along).length() - wash.wide;
                    let near = (1.0 - away / 3.6).clamp(0.0, 1.0) * (1.0 - (along - 6.0).abs() / 13.0).clamp(0.0, 1.0);
                    if near * wash.thrust <= 0.0 {
                        continue;
                    }
                    let shudder = (moves.time * 31.0 + row as f32 * 1.9 + column as f32 * 0.8).sin();
                    push += (wash.way * 85.0 + facing * shudder * 60.0) * near * wash.thrust;
                }
                pushed.push(push.clamp_length_max(150.0) + drag + spread - Vec3::Y * moves.fall);
            }
        }
        for ((at, speed), push) in self.at.iter_mut().zip(&mut self.speed).skip(ACROSS).zip(pushed) {
            *speed = (*speed + push * dt) * (-0.7 * dt).exp();
            *at += speed.clamp_length_max(90.0) * dt;
        }

        for pull in 0..PULLS {
            self.tighten(pull % 2 == 0);
            if pull % 3 == 0 {
                self.keep_out(around, out);
            }
        }
        for ((speed, at), before) in self.speed.iter_mut().zip(&self.at).zip(&before) {
            *speed = (*at - *before) / dt;
        }
    }

    /// Moves two points toward each other if they are further apart than their thread is long, and with less force
    /// apart if they are closer than `least` of that.
    fn thread(&mut self, a: usize, b: usize, long: f32, tight: f32, least: f32, stiff: f32) {
        let off = self.at[b] - self.at[a];
        let (far, short) = (off.length_squared(), long * least);
        // Most are neither. The root is only taken for those that are.
        let (near, share) = if far > long * long {
            (long, tight)
        } else if far < short * short {
            (short, stiff)
        } else {
            return;
        };
        let far = far.sqrt().max(1e-4);
        let share = (far - near) * share;
        let held = a < ACROSS;
        let by = off / far * share * if held { 1.0 } else { 0.5 };
        if !held {
            self.at[a] += by;
        }
        self.at[b] -= by;
    }

    fn tighten(&mut self, folds: bool) {
        for row in 1..DOWN {
            let across = self.across[row];
            let slant = across.hypot(self.down);
            for column in 0..ACROSS {
                let here = index(row, column);
                self.thread(here - ACROSS, here, self.down, 1.0, 0.85, 0.3);
                if column > 0 {
                    self.thread(here - 1, here, across, 1.0, 0.8, 0.3);
                    self.thread(here - ACROSS - 1, here, slant, 0.6, 0.0, 0.0);
                    self.thread(here - ACROSS, here - 1, slant, 0.6, 0.0, 0.0);
                }
                // It is too thick to be folded sharply.
                if folds && row > 1 {
                    self.thread(here - ACROSS * 2, here, self.down * 2.0, 0.0, 0.9, 0.38);
                }
                if folds && column > 1 {
                    self.thread(here - 2, here, across * 2.0, 0.0, 0.76, 0.38);
                }
                // Nothing hangs lower than its own length.
                let top = self.at[column];
                self.at[here] = top + (self.at[here] - top).clamp_length_max(self.down * row as f32 * 1.02);
            }
        }
    }

    /// Lifts it off the body, and off the engines and what they blow out.
    fn keep_out(&mut self, around: &Around, out: Vec3) {
        for solid in around.solids.iter().filter(|solid| solid.left == self.left) {
            let (back, reach) = (solid.place.inverse(), solid.half + CLEAR);
            let (middle, round) = (Vec3::from(solid.place.translation), reach.length());
            let inward = back.transform_vector3(-out);
            for at in &mut self.at[ACROSS..] {
                if at.distance_squared(middle) > round * round {
                    continue;
                }
                let inside = back.transform_point3(*at);
                let room = reach - inside.abs();
                if room.min_element() <= 0.0 {
                    continue;
                }
                // Out of the nearest side, but never toward the middle of the mech.
                let mut best = (f32::MAX, Vec3::ZERO);
                for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                    let way = axis * inside.dot(axis).signum();
                    let (way, deep) = if way.dot(inward) > 0.45 {
                        (-way, reach.dot(axis) + inside.dot(axis).abs())
                    } else {
                        (way, room.dot(axis))
                    };
                    if deep < best.0 {
                        best = (deep, way);
                    }
                }
                *at = solid.place.transform_point3(inside + best.1 * best.0);
            }
        }
        for wash in around.washes.iter().filter(|wash| wash.left == self.left) {
            let clear = wash.wide * 1.55;
            for at in &mut self.at[ACROSS..] {
                let along = (*at - wash.mouth).dot(wash.way).clamp(-9.0, 16.0);
                let middle = wash.mouth + wash.way * along;
                let off = *at - middle;
                if off.length_squared() < clear * clear {
                    let way = off.normalize_or(out);
                    // Always to the side that it hangs on.
                    let way = if way.dot(out) < 0.35 { (way + out * (0.6 - way.dot(out))).normalize_or(out) } else { way };
                    *at = middle + way * clear;
                }
            }
        }
    }
}

impl Drape {
    /// One that has hung on a mech in this stance for a while. That takes long to work out, so it is done before
    /// there is anything to draw.
    pub(crate) fn new(cuts: &[Cut], still: &Around) -> Self {
        let mut dice = Dice(41);
        let mut sheets: Vec<_> = cuts.iter().map(|cut| Sheet::new(cut, &mut dice)).collect();
        for sheet in &mut sheets {
            (0..90).for_each(|_| sheet.step(still, 1.0 / 60.0));
            sheet.speed.fill(Vec3::ZERO);
            let back = still.shoulders[usize::from(sheet.left)].inverse();
            sheet.at.iter_mut().for_each(|at| *at = back.transform_point3(*at));
            sheet.new = true;
        }
        Self { entity: Entity::PLACEHOLDER, mesh: Handle::default(), sheets, burnt: WORN }
    }

    /// Says what it is drawn as.
    pub(crate) fn make_of(&mut self, entity: Entity, mesh: Handle<Mesh>) {
        (self.entity, self.mesh) = (entity, mesh);
    }

    /// A mesh for it, with nothing in it yet.
    pub(crate) fn empty(&self) -> Mesh {
        mesh(self.sheets.len())
    }

    pub(crate) fn step(&mut self, around: &Around, dt: f32) {
        for sheet in self.sheets.iter_mut().filter(|sheet| sheet.new) {
            let shoulder = around.shoulders[usize::from(sheet.left)];
            sheet.at.iter_mut().for_each(|at| *at = shoulder.transform_point3(*at));
            sheet.new = false;
        }
        // What is left of a wreck's cloak is a few scraps on the clasps.
        let want = WORN + around.damage * 1.3;
        if around.damage <= 0.0 {
            // A new machine has a new one.
            self.burnt = WORN;
            for sheet in &mut self.sheets {
                sheet.life.copy_from_slice(&sheet.whole);
                sheet.ember.fill(0.0);
            }
        }
        let grows = want > self.burnt + 0.002;
        self.burnt = (self.burnt + dt * 0.09).min(want).max(self.burnt);
        for sheet in &mut self.sheets {
            for (ember, life) in sheet.ember.iter_mut().zip(&sheet.life) {
                // It only burns where it ends.
                let lit = grows && (life - self.burnt).abs() < 0.2;
                *ember = if lit { (*ember + dt * 3.0).min(1.0) } else { *ember * (-0.45 * dt).exp() };
            }
            sheet.step(around, dt);
        }
    }

    /// Each sheet by itself as it hangs now, to be cut: whether it is the left one, what it looks like, the box round it
    /// and the middle of where it is held. Counted from where the mech is.
    pub(crate) fn sheets(&self) -> impl Iterator<Item = (bool, Mesh, (Vec3, Vec3), Vec3)> {
        self.sheets.iter().filter(|sheet| !sheet.new).map(|sheet| {
            let mut mesh = mesh(1);
            Self { sheets: vec![sheet.clone()], mesh: Handle::default(), ..*self }.fill(&mut mesh);
            let bounds = sheet.at.iter().fold((Vec3::MAX, Vec3::MIN), |(low, high), at| (low.min(*at), high.max(*at)));
            (sheet.left, mesh, bounds, sheet.at[ACROSS / 2])
        })
    }

    /// Goes on from how another one hangs.
    pub(crate) fn take_over(&mut self, other: &Self) {
        for sheet in &mut self.sheets {
            if let Some(same) = other.sheets.iter().find(|same| same.left == sheet.left && same.down == sheet.down) {
                (sheet.at, sheet.speed) = (same.at.clone(), same.speed.clone());
                (sheet.life, sheet.ember) = (same.life.clone(), same.ember.clone());
                sheet.new = same.new;
            }
        }
        self.burnt = other.burnt;
    }

    /// Something hot struck close to this place, counted from where the mech is.
    pub(crate) fn scorch(&mut self, at: Vec3, reach: f32) {
        for sheet in &mut self.sheets {
            for i in ACROSS..sheet.at.len() {
                let near = (1.0 - sheet.at[i].distance(at) / reach).max(0.0);
                sheet.life[i] -= near * 0.4;
                if near > 0.0 {
                    sheet.ember[i] = 1.0;
                }
            }
        }
    }

    /// A place where it burns right now, if a throw of the dice finds one, counted from where the mech is.
    pub(crate) fn burning(&self, dice: &mut Dice) -> Option<Vec3> {
        let sheet = self.sheets.get((dice.unit() * self.sheets.len() as f32) as usize)?;
        let i = ACROSS + (dice.unit() * (sheet.at.len() - ACROSS - 1) as f32) as usize;
        let edge = (sheet.life[i] - self.burnt).abs() < 0.09;
        (edge && sheet.ember[i] > 0.3).then(|| sheet.at[i])
    }

    /// Puts it into the mesh that is drawn.
    fn fill(&self, mesh: &mut Mesh) {
        let count = self.sheets.len() * FINE_ACROSS * FINE_DOWN;
        let (mut at, mut out) = (Vec::with_capacity(count), Vec::with_capacity(count));
        let (mut uv, mut colors) = (Vec::with_capacity(count), Vec::with_capacity(count));
        for sheet in &self.sheets {
            let first = at.len();
            for row in 0..FINE_DOWN {
                for column in 0..FINE_ACROSS {
                    let place = between(row, column, |i| sheet.at[i]);
                    at.push(place);
                    let Vec3 { x: life, y: ember, .. } = between(row, column, |i| Vec3::new(sheet.life[i], sheet.ember[i], 0.0));
                    let wide = sheet.across[row / 2];
                    let side = column.min(FINE_ACROSS - 1 - column) as f32 * wide / 2.0;
                    let u = column as f32 * wide / 2.0 + if sheet.left { 40.0 } else { 0.0 };
                    uv.push([u, row as f32 * sheet.down / 2.0]);
                    colors.push([life - self.burnt, ember.clamp(0.0, 1.0), side, 1.0]);
                }
            }
            for row in 0..FINE_DOWN {
                for column in 0..FINE_ACROSS {
                    let spot = |row: usize, column: usize| at[first + row * FINE_ACROSS + column];
                    let along = spot(row, (column + 1).min(FINE_ACROSS - 1)) - spot(row, column.saturating_sub(1));
                    let up = spot(row.saturating_sub(1), column) - spot((row + 1).min(FINE_DOWN - 1), column);
                    let facing = along.cross(up).normalize_or(Vec3::Y);
                    out.push((if sheet.left { -facing } else { facing }).to_array());
                }
            }
        }
        let at: Vec<[f32; 3]> = at.into_iter().map(|at: Vec3| at.to_array()).collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, at);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, out);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, VertexAttributeValues::Float32x4(colors));
    }
}

/// How much of a new one is torn off already.
const WORN: f32 = 0.09;

/// A value on the fine net from those on the coarse one, on a smooth curve through them.
fn between(row: usize, column: usize, value: impl Fn(usize) -> Vec3) -> Vec3 {
    let line = |row: usize| {
        let c = column / 2;
        if column.is_multiple_of(2) {
            return value(index(row, c));
        }
        let (a, d) = (c.saturating_sub(1), (c + 2).min(ACROSS - 1));
        (value(index(row, c)) + value(index(row, c + 1))) * 0.5625 - (value(index(row, a)) + value(index(row, d))) * 0.0625
    };
    let r = row / 2;
    if row.is_multiple_of(2) {
        return line(r);
    }
    (line(r) + line(r + 1)) * 0.5625 - (line(r.saturating_sub(1)) + line((r + 2).min(DOWN - 1))) * 0.0625
}

/// An empty mesh for so many sheets. Its triangles never change.
pub(crate) fn mesh(sheets: usize) -> Mesh {
    let mut index = Vec::new();
    for sheet in 0..sheets {
        let first = sheet * FINE_ACROSS * FINE_DOWN;
        for row in 0..FINE_DOWN - 1 {
            for column in 0..FINE_ACROSS - 1 {
                let a = (first + row * FINE_ACROSS + column) as u32;
                let (b, c) = (a + 1, a + FINE_ACROSS as u32);
                index.extend([a, c, b, b, c, c + 1]);
            }
        }
    }
    let corners = sheets * FINE_ACROSS * FINE_DOWN;
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0_f32; 3]; corners])
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0_f32, 1.0, 0.0]; corners])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0_f32; 2]; corners])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0_f32; 4]; corners])
        .with_inserted_indices(Indices::U32(index))
}

/// What the entity that a cloak is drawn as needs besides its mesh and material. It is never further from the mech
/// than this, so there is no need to find out anew in each frame where it ends.
pub(crate) fn bounds() -> impl Bundle {
    (NoAutoAabb, Aabb { center: Vec3A::ZERO, half_extents: Vec3A::splat(24.0) })
}

/// Moves every cloak on, and shows it as it hangs then.
fn draw(mut mechs: Query<&mut Mech, Changed<Mech>>, mut meshes: ResMut<Assets<Mesh>>) {
    // Nothing else is moved by this.
    mechs.par_iter_mut().for_each(|mut mech| mech.bypass_change_detection().drape());
    for cloak in mechs.iter().filter_map(|mech| mech.cloak.as_ref()) {
        if let Some(mut mesh) = meshes.get_mut(&cloak.mesh) {
            cloak.fill(&mut mesh);
        }
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<ClothMaterial>::default()).add_systems(PostUpdate, draw.before(AssetEventSystems));
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::slice;

    /// A mech reduced to one shoulder, an arm and an engine.
    fn around(going: Vec3, change: Vec3, thrust: f32, time: f32) -> Around {
        let arm = Affine3A::from_translation(Vec3::new(-5.0, 9.0, -0.5));
        let wash = |left: bool| Wash {
            mouth: Vec3::new(if left { -2.15 } else { 2.15 }, 8.0, 3.0),
            way: Vec3::NEG_Y,
            wide: 1.2,
            thrust,
            left,
        };
        Around {
            shoulders: [Vec3::new(4.3, 13.0, 0.0), Vec3::new(-4.3, 13.0, 0.0)].map(Affine3A::from_translation),
            solids: vec![Solid { place: arm, half: Vec3::new(0.9, 3.0, 0.9), left: true }],
            washes: [wash(false), wash(true)],
            right: Vec3::X,
            moves: Moves { going, change, fall: 24.0, time },
            spread: 0.0,
            damage: 0.1,
        }
    }

    pub(crate) fn hung(style: extras::Cloak) -> Drape {
        let shoulder = Mesh::from(Cuboid::new(3.6, 3.0, 3.8));
        let shape = Shape::new(std::iter::once(&shoulder));
        let cuts: Vec<_> = [false, true].into_iter().filter_map(|left| Cut::of(style, left, &shape)).collect();
        Drape::new(&cuts, &around(Vec3::ZERO, Vec3::ZERO, 0.0, 0.0))
    }

    fn after(cloak: &mut Drape, seconds: f32, going: Vec3, change: Vec3, thrust: f32) {
        for step in 0..(seconds * 60.0) as u32 {
            cloak.step(&around(going, change, thrust, step as f32 / 60.0), 1.0 / 60.0);
        }
    }

    fn hem(cloak: &Drape) -> Vec3 {
        let hems = cloak.sheets.iter().flat_map(|sheet| &sheet.at[(DOWN - 1) * ACROSS..]);
        hems.copied().sum::<Vec3>() / (cloak.sheets.len() * ACROSS) as f32
    }

    #[test]
    fn each_style_hangs_where_it_says() {
        assert!(hung(extras::Cloak::Bare).sheets.is_empty());
        assert_eq!(hung(extras::Cloak::Half).sheets.iter().map(|sheet| sheet.left).collect::<Vec<_>>(), [true]);
        for style in [extras::Cloak::Full, extras::Cloak::Tails] {
            assert_eq!(hung(style).sheets.len(), 2);
        }
        // The clasps are on the outside of the shoulder.
        let shoulder = Mesh::from(Cuboid::new(3.6, 3.0, 3.8));
        let cut = Cut::of(extras::Cloak::Half, true, &Shape::new(std::iter::once(&shoulder))).unwrap();
        assert_eq!(cut.clasps().count(), 5);
        assert!(cut.pins.iter().all(|pin| pin.x < -1.8 || pin.z > 1.9 || pin.z < -1.9), "{:?}", cut.pins);
    }

    #[test]
    fn a_blade_cuts_it_too() {
        let mut cloak = hung(extras::Cloak::Full);
        after(&mut cloak, 0.5, Vec3::ZERO, Vec3::ZERO, 0.0);
        let sheets: Vec<_> = cloak.sheets().collect();
        assert_eq!(sheets.iter().map(|(left, ..)| *left).collect::<Vec<_>>(), [false, true]);
        for (_, sheet, (low, high), held) in &sheets {
            assert!(held.y > high.y - 1.0 && high.y - low.y > 5.0, "{low} {high} {held}");
            let plane = slice::Plane::new((*low + *high) / 2.0, Vec3::new(0.3, 1.0, 0.0));
            let [upper, lower] = slice::halve(&[(sheet, false)], &plane, true).expect("it hangs down on both sides");
            // Nothing of it is lost, and it has no inside.
            assert!(upper.face.is_none() && lower.face.is_none() && upper.bounds.1.y > lower.bounds.1.y);
            let left = slice::triangles(&upper.models[0].1) + slice::triangles(&lower.models[0].1);
            assert!(left >= slice::triangles(sheet), "{left}");
        }
    }

    #[test]
    fn it_hangs_still_and_no_longer_than_it_is() {
        let mut cloak = hung(extras::Cloak::Half);
        after(&mut cloak, 6.0, Vec3::ZERO, Vec3::ZERO, 0.0);
        let low = hem(&cloak);
        assert!((4.0..6.6).contains(&low.y), "{low}");
        let fastest = cloak.sheets[0].speed.iter().map(|speed| speed.length()).fold(0.0, f32::max);
        assert!(fastest < 4.0, "{fastest}");
        for at in &cloak.sheets[0].at {
            // Not through the arm.
            assert!((at.x + 5.0).abs() > 0.75 || at.z.abs() > 1.2 || at.y > 12.0, "{at}");
        }
    }

    #[test]
    fn it_streams_behind_and_lags_in_a_dodge() {
        let mut cloak = hung(extras::Cloak::Full);
        after(&mut cloak, 2.0, Vec3::ZERO, Vec3::ZERO, 0.0);
        let still = hem(&cloak);
        after(&mut cloak, 2.0, Vec3::NEG_Z * 200.0, Vec3::ZERO, 1.0);
        let fast = hem(&cloak);
        assert!(fast.z > still.z + 4.0 && fast.y > still.y + 2.0, "{still} {fast}");
        let mut cloak = hung(extras::Cloak::Half);
        after(&mut cloak, 2.0, Vec3::ZERO, Vec3::ZERO, 0.0);
        let still = hem(&cloak);
        after(&mut cloak, 0.25, Vec3::X * 100.0, Vec3::X * 600.0, 0.0);
        assert!(hem(&cloak).x < still.x - 0.7, "{still} {}", hem(&cloak));
    }

    #[test]
    fn it_never_hides_an_engine() {
        let mut cloak = hung(extras::Cloak::Tails);
        for going in [Vec3::ZERO, Vec3::NEG_Z * 90.0, Vec3::new(90.0, 0.0, -60.0), Vec3::new(-90.0, 40.0, 0.0)] {
            after(&mut cloak, 1.5, going, Vec3::ZERO, 1.0);
            for at in cloak.sheets.iter().flat_map(|sheet| &sheet.at[ACROSS..]) {
                assert!(at.is_finite());
                let off = (at.xz() - Vec2::new(2.15 * at.x.signum(), 3.0)).length();
                assert!(off > 1.6 || at.y > 17.0, "{at} is in the flame");
            }
        }
    }

    #[test]
    fn it_burns_away_and_a_new_machine_has_a_new_one() {
        let mut cloak = hung(extras::Cloak::Half);
        let left = |cloak: &Drape| cloak.sheets[0].life.iter().filter(|life| **life > cloak.burnt).count();
        let whole = left(&cloak);
        let mut now = around(Vec3::ZERO, Vec3::ZERO, 0.0, 0.0);
        now.damage = 0.5;
        let mut dice = Dice(5);
        (0..120).for_each(|_| cloak.step(&now, 1.0 / 60.0));
        assert!((0..200).any(|_| cloak.burning(&mut dice).is_some()));
        (0..900).for_each(|_| cloak.step(&now, 1.0 / 60.0));
        assert!(left(&cloak) < whole / 2 && left(&cloak) >= ACROSS, "{} of {whole}", left(&cloak));
        assert!((0..200).all(|_| cloak.burning(&mut dice).is_none()));
        now.damage = 0.0;
        cloak.step(&now, 1.0 / 60.0);
        assert_eq!(left(&cloak), whole);
        cloak.scorch(cloak.sheets[0].at[100], 2.0);
        assert!(left(&cloak) < whole);
    }

    #[test]
    fn it_hangs_from_wherever_the_shoulders_are_when_it_is_first_seen() {
        let still = around(Vec3::ZERO, Vec3::ZERO, 0.0, 0.0);
        let turned = Affine3A::from_rotation_translation(Quat::from_rotation_y(2.0), Vec3::new(3.0, 1.0, 0.0));
        let mut there = still.clone();
        there.shoulders = still.shoulders.map(|shoulder| turned * shoulder);
        there.solids.clear();
        there.right = turned.transform_vector3(Vec3::X);
        for wash in &mut there.washes {
            wash.mouth = turned.transform_point3(wash.mouth);
        }
        let mut cloaks = [&still, &there].map(|around| {
            let mut cloak = hung(extras::Cloak::Full);
            cloak.step(around, 1.0 / 60.0);
            cloak
        });
        let [here, there] = cloaks.each_mut().map(|cloak| hem(cloak));
        assert!(turned.transform_point3(here).distance(there) < 0.3, "{here} {there}");
    }

    /// The fight's clock stands still until everything is ready to be drawn.
    #[test]
    fn it_outlasts_a_clock_that_stands_still() {
        let mut mech = Mech::new(Vec::new());
        mech.cloak = Some(hung(extras::Cloak::Full));
        for dt in [0.0, 0.0, 1.0 / 60.0, 0.0, 1.0 / 60.0, 3.0] {
            mech.step(dt);
            mech.drape();
            let cloak = mech.cloak.as_ref().unwrap();
            assert!(cloak.sheets.iter().flat_map(|sheet| &sheet.at).all(|at| at.is_finite()), "after {dt}");
        }
    }

    #[test]
    fn it_can_be_spread_wide() {
        let mut cloak = hung(extras::Cloak::Full);
        let out = |cloak: &Drape| cloak.sheets.iter().map(|sheet| sheet.at[index(DOWN - 1, 6)].x.abs()).fold(f32::MAX, f32::min);
        let wide = |cloak: &mut Drape, spread: f32| {
            let mut now = around(Vec3::ZERO, Vec3::ZERO, 0.2, 0.0);
            now.spread = spread;
            for step in 0..180 {
                now.moves.time = step as f32 / 60.0;
                cloak.step(&now, 1.0 / 60.0);
            }
        };
        wide(&mut cloak, 0.0);
        let hanging = out(&cloak);
        wide(&mut cloak, 1.0);
        assert!(out(&cloak) > hanging + 3.0, "{hanging} and {}", out(&cloak));
    }

    #[test]
    fn uneven_frames_do_not_tear_it_apart() {
        let mut cloak = hung(extras::Cloak::Full);
        for (step, dt) in [1.0 / 60.0, 1.0 / 144.0, 1.0 / 40.0, 1.0 / 500.0].into_iter().cycle().take(600).enumerate() {
            let turn = Quat::from_rotation_y(step as f32 * 0.09);
            let mut now = around(Vec3::NEG_Z * 250.0, Vec3::X * 900.0, 1.4, step as f32 / 60.0);
            now.shoulders = now.shoulders.map(|at| Affine3A::from_quat(turn) * at);
            now.right = turn * Vec3::X;
            cloak.step(&now, dt);
        }
        for sheet in &cloak.sheets {
            for column in 0..ACROSS {
                let far = sheet.at[index(DOWN - 1, column)].distance(sheet.at[column]);
                assert!(far < sheet.down * DOWN as f32 * 1.6, "{far}");
            }
        }
    }

    /// `cargo test -p mech-art cloak -- --ignored --nocapture` says how long the largest cloak takes, in microseconds.
    #[test]
    #[ignore = "it only measures"]
    #[allow(clippy::disallowed_types)]
    fn how_long_it_takes() {
        let mut cloak = hung(extras::Cloak::Full);
        after(&mut cloak, 1.0, Vec3::NEG_Z * 90.0, Vec3::ZERO, 0.8);
        let mut drawn = mesh(cloak.sheets.len());
        let mut took = [0.0; 2];
        for step in 0..20_000 {
            let now = around(Vec3::NEG_Z * 90.0, Vec3::ZERO, 0.8, step as f32 / 60.0);
            let start = std::time::Instant::now();
            cloak.step(&now, 1.0 / 60.0);
            took[0] += start.elapsed().as_secs_f64() * 50.0;
            let start = std::time::Instant::now();
            cloak.fill(&mut drawn);
            took[1] += start.elapsed().as_secs_f64() * 50.0;
        }
        println!("a step of the cloth: {:.0}, its mesh: {:.0}", took[0], took[1]);
    }
}
