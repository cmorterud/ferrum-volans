//! What is written on one mech: its number, its name, an emblem and a mark for every fight it won.
//!
//! All of a mech's markings read one picture, decals.png. A mech with markings of its own gets a copy of that with
//! some of its cells painted anew, from the emblems, digits and letters in marks.png, which art/blender/marks.py
//! draws. The cells are where art/blender/textures.py has them.

use crate::coats::kinds;
use crate::shape::Shape;
use crate::sky::add_mips;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::convert::Infallible;
use std::sync::Arc;

kinds! {
    /// The pictures a mech can wear, in the order of marks.py. All of them were drawn for this game.
    Emblem {
        Lionfish = "lionfish",
        Anvil = "anvil",
        Comet = "comet",
        Eclipse = "eclipse",
        Hare = "hare",
        Spade = "spade",
        Bolt = "bolt",
        Wrenches = "wrenches",
        Lighthouse = "lighthouse",
        Breaker = "breaker",
        Beetle = "beetle",
        Hourglass = "hourglass",
        Owl = "owl",
        Compass = "compass",
        Serpent = "serpent",
        Summit = "summit",
        Lantern = "lantern",
        Fluke = "fluke",
        Antlers = "antlers",
        Moth = "moth",
        /// Bare paint.
        Blank = "none",
    }
}

kinds! {
    /// Where the emblem goes. On the chest it takes the place of the number there.
    Spot {
        Shoulders = "shoulders",
        Chest = "chest",
        Both = "both",
    }
}

impl Emblem {
    /// Its place in the picture that [`crate::models::Models::emblems`] gives.
    pub fn icon(self) -> Rect {
        let index = self as usize;
        let corner = Vec2::new((index % 5) as f32, (index / 5) as f32) * ICON as f32;
        Rect::from_corners(corner, corner + ICON as f32)
    }
}

/// How wide a small picture of an emblem is.
const ICON: usize = 96;

/// The most letters a name has.
pub const LONGEST: usize = 16;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    /// Two digits. Without one it is the 07 that all of them leave the factory with.
    pub number: Option<u8>,
    pub name: Option<String>,
    pub emblem: Option<Emblem>,
    pub spot: Spot,
    /// The color of all that is written, as the screen has it.
    pub ink: Option<[u8; 3]>,
    pub wins: u32,
}

impl Marks {
    /// What a name looks like once it is painted on: no letters that there is no stencil for, and not too long.
    pub fn stenciled(name: &str) -> String {
        let known = name.to_uppercase();
        let known = known.chars().filter(|c| *c == ' ' || LETTERS.contains(*c));
        known.skip_while(|c| *c == ' ').take(LONGEST).collect()
    }

    pub(crate) fn on_chest(&self) -> bool {
        self.spot != Spot::Shoulders && self.emblem != Some(Emblem::Blank)
    }
}

/// The side of decals.png, and an eighth of it, in which its cells are measured.
const SIDE: usize = 1024;
const E: usize = SIDE / 8;
/// Left, top, width and height.
type Cell = [usize; 4];
const NUMBER: Cell = [0, 0, 4 * E, 3 * E];
const NAME: Cell = [4 * E, 0, 4 * E, E];
const BADGE: Cell = [0, 3 * E, 3 * E, 3 * E];
const CODE: Cell = [4 * E, 3 * E, 2 * E, E];
/// These two are for roofs, so no mech has anything that reads them otherwise.
const CHEST: Cell = [4 * E, 4 * E, 4 * E, 3 * E];
const TALLY: Cell = [0, 7 * E, 4 * E, E];

/// The same for marks.png.
const SHEET: usize = 2048;
const EMBLEM: usize = 384;
const DIGIT: Cell = [0, 1536, 204, 300];
const LETTER: Cell = [0, 1840, 97, 104];
const IN_A_ROW: usize = 21;
const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-.'&/+";
/// How much of its cell a capital letter takes up.
const TALL: f32 = 0.86;

const PALE: [u8; 3] = [225, 218, 200];
const DARK: [u8; 3] = [26, 27, 31];
const AMBER: [u8; 3] = [236, 160, 28];
/// Every so many wins become one star.
const STAR: u32 = 10;
/// More than this and the arm is full.
const FULL: u32 = 100;

/// The two pictures, as dots.
struct Sheets {
    plain: Vec<u8>,
    /// How the first one is read.
    sampler: ImageSampler,
    sheet: Vec<u8>,
}

pub(crate) struct Stencils {
    sheets: Arc<Sheets>,
    /// Pictures that were put together, so that a mech built again and again while somebody looks for a color
    /// doesn't make a new one each time.
    made: Vec<(Marks, Handle<Image>)>,
}

impl Stencils {
    /// From decals.png and marks.png.
    pub fn new(plain: &Image, sheet: &Image) -> Option<Self> {
        let dots = |image: &Image, side: usize| image.data.as_ref()?.get(..side * side * 4).map(<[u8]>::to_vec);
        let sheets = Sheets { plain: dots(plain, SIDE)?, sheet: dots(sheet, SHEET)?, sampler: plain.sampler.clone() };
        Some(Self { sheets: Arc::new(sheets), made: Vec::new() })
    }

    /// The picture for these, or none if they are the ones every mech comes with.
    pub fn picture(&mut self, marks: &Marks, assets: &AssetServer) -> Option<Handle<Image>> {
        self.picture_by(marks, |sheets| assets.add(sheets.image(marks)))
    }

    /// The same, but painted beside the game, which takes a few frames.
    pub fn picture_later(&mut self, marks: &Marks, assets: &AssetServer) -> Option<Handle<Image>> {
        let wanted = marks.clone();
        self.picture_by(marks, |sheets| {
            let sheets = sheets.clone();
            assets.add_async(async move { Ok::<_, Infallible>(sheets.image(&wanted)) })
        })
    }

    fn picture_by(&mut self, marks: &Marks, make: impl FnOnce(&Arc<Sheets>) -> Handle<Image>) -> Option<Handle<Image>> {
        const KEPT: usize = 8;
        if *marks == Marks::default() {
            return None;
        }
        // The one that wasn't asked for the longest is the first to go.
        if let Some(at) = self.made.iter().position(|(known, _)| known == marks) {
            let known = self.made.remove(at);
            self.made.push(known);
            return self.made.last().map(|(_, made)| made.clone());
        }
        let made = make(&self.sheets);
        if self.made.len() >= KEPT {
            self.made.remove(0);
        }
        self.made.push((marks.clone(), made.clone()));
        Some(made)
    }

    /// All the emblems, small, five in a row, with an empty row for no emblem.
    pub fn icons(&self) -> Image {
        self.sheets.icons()
    }
}

impl Sheets {
    fn image(&self, marks: &Marks) -> Image {
        let size = Extent3d { width: SIDE as u32, height: SIDE as u32, depth_or_array_layers: 1 };
        let mut image = Image::new(
            size,
            TextureDimension::D2,
            self.paint(marks),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.sampler = self.sampler.clone();
        add_mips(&mut image);
        image
    }

    fn icons(&self) -> Image {
        const SMALLER: usize = EMBLEM / ICON;
        let (w, h) = (5 * ICON, 5 * ICON);
        let mut dots = Vec::with_capacity(w * h * 4);
        for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
            let mut sum = [0_u32; 4];
            for (i, j) in (0..SMALLER).flat_map(|j| (0..SMALLER).map(move |i| (i, j))) {
                let at = ((y * SMALLER + j) * SHEET + x * SMALLER + i) * 4;
                let solid = if y < 4 * ICON { u32::from(self.sheet[at + 3]) } else { 0 };
                (0..3).for_each(|c| sum[c] += u32::from(self.sheet[at + c]) * solid);
                sum[3] += solid;
            }
            let [r, g, b, solid] = sum;
            dots.extend([r, g, b].map(|c| (c / solid.max(1)) as u8));
            dots.push((solid / (SMALLER * SMALLER) as u32) as u8);
        }
        let size = Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 };
        let format = TextureFormat::Rgba8UnormSrgb;
        Image::new(size, TextureDimension::D2, dots, format, RenderAssetUsages::RENDER_WORLD)
    }

    fn paint(&self, marks: &Marks) -> Vec<u8> {
        let mut page = Page { dots: self.plain.clone(), sheet: &self.sheet, ink: marks.ink.unwrap_or(PALE) };
        if marks.ink.is_some() {
            page.ink_all();
        }
        if let Some(number) = marks.number {
            page.clear(NUMBER);
            let [_, _, w, h] = NUMBER.map(|n| n as f32);
            let (wide, tall) = (194.0, 285.0);
            for (index, digit) in [number / 10 % 10, number % 10].into_iter().enumerate() {
                let from = [usize::from(digit) * DIGIT[2], DIGIT[1], DIGIT[2], DIGIT[3]];
                let left = w / 2.0 + (index as f32 - 1.0) * (wide + 6.0) + 3.0;
                page.stamp(from, [left, (h - tall) / 2.0, wide, tall]);
            }
            page.write(CODE, &format!("FV-{number:02}/A"));
        }
        if let Some(name) = &marks.name {
            page.write(NAME, name);
            page.plate(NAME);
        }
        let emblem = marks.emblem.unwrap_or_default();
        if marks.on_chest() {
            page.patch(CHEST, emblem);
        }
        if marks.spot == Spot::Chest {
            page.clear(BADGE);
        } else if marks.emblem.is_some() {
            page.emblem(BADGE, emblem);
        }
        if marks.wins > 0 {
            page.tally(marks.wins);
            page.rim(TALLY, 4.0);
        }
        page.dots
    }
}

/// A copy of decals.png that is being painted on.
struct Page<'a> {
    dots: Vec<u8>,
    sheet: &'a [u8],
    ink: [u8; 3],
}

impl Page<'_> {
    fn dot(&mut self, x: usize, y: usize) -> &mut [u8] {
        let at = (y * SIDE + x) * 4;
        &mut self.dots[at..at + 4]
    }

    fn clear(&mut self, [left, top, w, h]: Cell) {
        for y in top..top + h {
            self.dots[(y * SIDE + left) * 4..(y * SIDE + left + w) * 4].fill(255);
            (left..left + w).for_each(|x| self.dot(x, y)[3] = 0);
        }
    }

    /// Everything written in the usual pale paint gets the picked color.
    fn ink_all(&mut self) {
        let ink = self.ink;
        for dot in self.dots.as_chunks_mut::<4>().0 {
            if dot.iter().zip(PALE).all(|(is, pale)| is.abs_diff(pale) < 4) {
                dot[..3].copy_from_slice(&ink);
            }
        }
    }

    /// Paints a piece of the sheet into this place, larger or smaller.
    fn stamp(&mut self, [from_x, from_y, from_w, from_h]: Cell, [left, top, w, h]: [f32; 4]) {
        /// Looks for each dot, each way.
        const LOOKS: usize = 3;
        let (columns, rows) =
            (left.max(0.0) as usize..(left + w).ceil() as usize, top.max(0.0) as usize..(top + h).ceil() as usize);
        for (x, y) in rows.flat_map(|y| columns.clone().map(move |x| (x, y))) {
            let (mut color, mut solid) = (Vec3::ZERO, 0.0);
            for look in 0..LOOKS * LOOKS {
                let within = |at: usize, look: usize| at as f32 + (look as f32 + 0.5) / LOOKS as f32;
                let u = (within(x, look % LOOKS) - left) / w * from_w as f32;
                let v = (within(y, look / LOOKS) - top) / h * from_h as f32;
                if u < 0.0 || v < 0.0 || u >= from_w as f32 || v >= from_h as f32 {
                    continue;
                }
                let at = ((from_y + v as usize) * SHEET + from_x + u as usize) * 4;
                let seen = &self.sheet[at..at + 4];
                let there = f32::from(seen[3]) / 255.0;
                color += Vec3::from_array([0, 1, 2].map(|c| f32::from(seen[c]))) * there;
                solid += there;
            }
            if solid > 0.0 {
                let color = color / solid;
                // Only white is for the picked color, so what is mixed with it at an edge counts little.
                let ink = Vec3::from_array(self.ink.map(f32::from));
                let color = color.lerp(ink, (color.min_element() / 255.0).powi(3));
                let solid = solid / (LOOKS * LOOKS) as f32;
                // Over whatever is there already.
                let dot = self.dot(x, y);
                let [r, g, b, below] = [0, 1, 2, 3].map(|c| f32::from(dot[c]));
                let below = below / 255.0 * (1.0 - solid);
                let color = (color * solid + Vec3::new(r, g, b) * below) / (solid + below);
                dot.copy_from_slice(&color.extend((solid + below) * 255.0).to_array().map(|c| c.round() as u8));
            }
        }
    }

    /// An emblem on a dark round patch, because the chest of a mech may be as pale as the emblem.
    fn patch(&mut self, cell: Cell, emblem: Emblem) {
        const RING: std::ops::Range<f32> = 0.9..0.95;
        const FILLS: f32 = 0.68;
        self.clear(cell);
        let [left, top, w, h] = cell;
        let middle = Vec2::new(left as f32 + w as f32 / 2.0, top as f32 + h as f32 / 2.0);
        let radius = h as f32 / 2.0 - 2.0;
        for (x, y) in (top..top + h).flat_map(|y| (left..left + w).map(move |x| (x, y))) {
            let out = (Vec2::new(x as f32, y as f32) + 0.5).distance(middle);
            let solid = (radius - out).clamp(0.0, 1.0);
            let [r, g, b] = if RING.contains(&(out / radius)) { self.ink } else { DARK };
            self.dot(x, y).copy_from_slice(&[r, g, b, (solid * 255.0) as u8]);
        }
        self.stamp_emblem(cell, emblem, FILLS);
    }

    fn emblem(&mut self, cell: Cell, emblem: Emblem) {
        self.clear(cell);
        self.stamp_emblem(cell, emblem, 1.0);
    }

    /// In the middle of a cell, as high as this share of it.
    fn stamp_emblem(&mut self, cell: Cell, emblem: Emblem, fills: f32) {
        if emblem != Emblem::Blank {
            let index = emblem as usize;
            let side = cell[3] as f32 * fills;
            let left = cell[0] as f32 + (cell[2] as f32 - side) / 2.0;
            let top = cell[1] as f32 + (cell[3] as f32 - side) / 2.0;
            self.stamp([index % 5 * EMBLEM, index / 5 * EMBLEM, EMBLEM, EMBLEM], [left, top, side, side]);
        }
    }

    /// Puts a dark plate behind the line in a cell.
    fn plate(&mut self, [left, top, w, h]: Cell) {
        const ROOM: usize = 14;
        let inked: Vec<_> =
            (top..top + h).flat_map(|y| (left..left + w).map(move |x| (x, y))).filter(|(x, y)| self.dot(*x, *y)[3] > 0).collect();
        let Some(first) = inked.iter().copied().reduce(|a, b| (a.0.min(b.0), a.1.min(b.1))) else { return };
        let last = inked.iter().copied().fold((0, 0), |a, b| (a.0.max(b.0), a.1.max(b.1)));
        let (from_x, to_x) = (first.0.saturating_sub(ROOM).max(left + 1), (last.0 + ROOM).min(left + w - 2));
        let (from_y, to_y) = (first.1.saturating_sub(ROOM).max(top + 1), (last.1 + ROOM).min(top + h - 2));
        for (x, y) in (from_y..=to_y).flat_map(|y| (from_x..=to_x).map(move |x| (x, y))) {
            let dot = self.dot(x, y);
            let own = f32::from(dot[3]) / 255.0;
            for (c, dark) in DARK.into_iter().enumerate() {
                dot[c] = (f32::from(dot[c]) * own + f32::from(dark) * (1.0 - own)).round() as u8;
            }
            dot[3] = 255;
        }
    }

    /// A dark edge round what is in a cell, which stands out from pale armor as well as from dark.
    fn rim(&mut self, [left, top, w, h]: Cell, wide: f32) {
        let around: Vec<IVec2> = (0..24)
            .map(|i| Vec2::from_angle(i as f32 * std::f32::consts::TAU / 12.0) * if i < 12 { wide } else { wide / 2.0 })
            .map(|away| away.round().as_ivec2())
            .collect();
        let solid: Vec<u8> =
            (top..top + h).flat_map(|y| (left..left + w).map(move |x| (x, y))).map(|(x, y)| self.dot(x, y)[3]).collect();
        let at = |x: i32, y: i32| {
            let inside = (0..w as i32).contains(&x) && (0..h as i32).contains(&y);
            if inside { solid[y as usize * w + x as usize] } else { 0 }
        };
        for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
            let own = f32::from(solid[y * w + x]) / 255.0;
            let edge = around.iter().map(|away| at(x as i32 + away.x, y as i32 + away.y)).max().unwrap_or(0);
            let all = own.max(f32::from(edge) / 255.0);
            if all > own {
                let dot = self.dot(left + x, top + y);
                for (c, dark) in DARK.into_iter().enumerate() {
                    dot[c] = ((f32::from(dot[c]) * own + f32::from(dark) * (all - own)) / all).round() as u8;
                }
                dot[3] = (all * 255.0).round() as u8;
            }
        }
    }

    /// The columns of a letter's cell that have any of it in them.
    fn ink_of(&self, index: usize) -> Cell {
        let (left, top) = (index % IN_A_ROW * LETTER[2], LETTER[1] + index / IN_A_ROW * LETTER[3]);
        let inked = |x: &usize| (top..top + LETTER[3]).any(|y| self.sheet[(y * SHEET + x) * 4 + 3] > 60);
        let first = (left..left + LETTER[2]).find(inked).unwrap_or(left);
        let last = (left..left + LETTER[2]).rfind(inked).unwrap_or(left);
        [first, top, last + 1 - first, LETTER[3]]
    }

    /// Writes a line into a cell, in place of what was there, as large as it fits.
    fn write(&mut self, cell: Cell, text: &str) {
        self.clear(cell);
        let (apart, space) = (0.1 * LETTER[3] as f32, 0.36 * LETTER[3] as f32);
        let letters: Vec<_> = text.chars().map(|c| LETTERS.find(c).map(|index| self.ink_of(index))).collect();
        let wide = |letter: &Option<Cell>| letter.map_or(space, |[_, _, w, _]| w as f32) + apart;
        let whole = letters.iter().map(wide).sum::<f32>() - apart;
        let [left, top, w, h] = cell.map(|n| n as f32);
        let scale = (w * 0.9 / whole.max(1.0)).min(h * 0.52 / (LETTER[3] as f32 * TALL));
        let (mut at, high) = (left + (w - whole * scale) / 2.0, LETTER[3] as f32 * scale);
        for letter in &letters {
            if let Some(from) = letter {
                self.stamp(*from, [at, top + (h - high) / 2.0, from[2] as f32 * scale, high]);
            }
            at += wide(letter) * scale;
        }
    }

    /// A chevron for every win, and a star for every ten.
    fn tally(&mut self, wins: u32) {
        const IN_A_ROW: usize = 10;
        let wins = wins.min(FULL);
        self.clear(TALLY);
        let stars = (wins / STAR) as usize;
        let count = stars + (wins % STAR) as usize;
        let size = Vec2::new(TALLY[2] as f32 / IN_A_ROW as f32, TALLY[3] as f32 / 2.0);
        // One row stays in the middle.
        let down = if count > IN_A_ROW { 0.0 } else { size.y / 2.0 };
        for index in 0..count {
            let middle = Vec2::new(TALLY[0] as f32, TALLY[1] as f32 + down)
                + size * (Vec2::new((index % IN_A_ROW) as f32, (index / IN_A_ROW) as f32) + 0.5);
            let ink = if index < stars { AMBER } else { self.ink };
            let shape = if index < stars { star } else { chevron };
            let (first, last) = ((middle - size / 2.0).as_uvec2(), (middle + size / 2.0).as_uvec2());
            for (x, y) in (first.y..last.y).flat_map(|y| (first.x..last.x).map(move |x| (x, y))) {
                let looks = (0..9).filter(|look| {
                    let at = Vec2::new(x as f32, y as f32) + (Vec2::new((look % 3) as f32, (look / 3) as f32) + 0.5) / 3.0;
                    shape((at - middle) / 26.0 * Vec2::new(1.0, -1.0))
                });
                let solid = looks.count() * 255 / 9;
                if solid > 0 {
                    self.dot(x as usize, y as usize).copy_from_slice(&[ink[0], ink[1], ink[2], solid as u8]);
                }
            }
        }
    }
}

/// Whether a place is in a star, one from its middle to a tip.
fn star(at: Vec2) -> bool {
    use std::f32::consts::{PI, TAU};
    // Turned so that it is always between a tip, straight up, and the notch next to it.
    let a = (at.x.atan2(at.y).rem_euclid(TAU / 5.0) - PI / 5.0).abs();
    let (tip, notch) = (Vec2::Y, Vec2::from_angle(PI / 2.0 - PI / 5.0) * 0.42);
    let at = Vec2::from_angle(PI / 2.0 - (PI / 5.0 - a)) * at.length();
    (notch - tip).perp_dot(at - tip) <= 0.0
}

/// One that points up.
fn chevron(at: Vec2) -> bool {
    let high = at.y + at.x.abs() * 0.75;
    at.x.abs() < 0.72 && (-0.25..0.62).contains(&high)
}

/// The markings of a torso, made ready for these: larger where a name was picked, and with the place for an
/// emblem where the small number is. None if they are fine as they are.
pub(crate) fn chest(markings: &Mesh, marks: &Marks) -> Option<Mesh> {
    /// Both take more room to be told from afar than what is there.
    const EMBLEM_LARGER: f32 = 1.75;
    const NAME_LARGER: f32 = 1.6;
    let (emblem, name) = (marks.on_chest(), marks.name.is_some());
    if !emblem && !name {
        return None;
    }
    let mut mesh = markings.clone();
    let Some(VertexAttributeValues::Float32x2(places)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0) else { return None };
    let within = |corners: &[[f32; 2]; 4], cell: Cell| {
        let [left, top, w, h] = cell.map(|n| n as f32 / SIDE as f32);
        let (across, down) = (left - 0.001..left + w + 0.001, top - 0.001..top + h + 0.001);
        corners.iter().all(|[u, v]| across.contains(u) && down.contains(v))
    };
    let mut larger = Vec::new();
    // Every marking is four corners.
    for (index, corners) in places.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        if emblem && within(corners, NUMBER) {
            for [u, v] in corners {
                (*u, *v) = (*u + CHEST[0] as f32 / SIDE as f32, *v + CHEST[1] as f32 / SIDE as f32);
            }
            larger.push((index, EMBLEM_LARGER));
        } else if name && within(corners, NAME) {
            larger.push((index, NAME_LARGER));
        }
    }
    let Some(VertexAttributeValues::Float32x3(corners)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) else { return None };
    for (index, larger) in larger {
        let corners = &mut corners.as_chunks_mut::<4>().0[index];
        let middle = corners.iter().map(|at| Vec3::from(*at)).sum::<Vec3>() / 4.0;
        corners.iter_mut().for_each(|at| *at = (middle + (Vec3::from(*at) - middle) * larger).to_array());
    }
    Some(mesh)
}

/// Markings with those moved out that `over` would cover, onto that. Nothing if it covers none.
pub(crate) fn onto(markings: &Mesh, over: &Shape) -> Option<Mesh> {
    /// How far off a cover can be, and how far markings stay over what they are on, in meters.
    const REACH: f32 = 2.0;
    const CLEAR: f32 = 0.02;
    let mut mesh = markings.clone();
    let Some(VertexAttributeValues::Float32x3(outs)) = markings.attribute(Mesh::ATTRIBUTE_NORMAL) else { return None };
    let Some(VertexAttributeValues::Float32x3(corners)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) else { return None };
    let mut moved = Vec::new();
    // Every marking is four corners.
    for (index, corners) in corners.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let out = Vec3::from(outs[index * 4]).normalize_or(Vec3::X);
        let all = corners.map(Vec3::from);
        let middle = all.iter().sum::<Vec3>() / 4.0;
        let covered = |at: Vec3| over.first_touch(at + out * REACH, -out, REACH, 0.0).map(|touch| REACH - touch.far);
        // Flat on the highest of what is under it.
        let lift = all.into_iter().chain([middle]).filter_map(covered).reduce(f32::max);
        if let Some(lift) = lift.filter(|_| covered(middle).is_some()) {
            corners.iter_mut().zip(all).for_each(|(corner, at)| *corner = (at + out * (lift + CLEAR)).to_array());
            moved.push(index);
        }
    }
    if let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR) {
        // They go when the plate does.
        let of = |index: &usize| index * 4..index * 4 + 4;
        moved.iter().flat_map(of).for_each(|corner| colors[corner][3] = colors[corner][3].min(0.5));
    }
    (!moved.is_empty()).then_some(mesh)
}

/// A marking that the model of a part doesn't have, laid over the plates that are there.
pub(crate) struct Added {
    cell: Cell,
    middle: Vec3,
    /// Out of the plates, and what is up in the picture.
    out: Vec3,
    up: Vec3,
    wide: f32,
}

impl Added {
    /// What these marks need on the piece with this model, if anything.
    pub fn to(model: &str, marks: &Marks) -> Option<Self> {
        let side = if model.ends_with("_L") { Vec3::NEG_X } else { Vec3::X };
        let on_shoulders = marks.emblem.is_some_and(|emblem| emblem != Emblem::Blank) && marks.spot != Spot::Chest;
        let named = marks.name.as_ref().is_some_and(|name| !name.is_empty());
        let added = |cell, middle: [f32; 3], out, up, wide| Some(Self { cell, middle: middle.into(), out, up, wide });
        match model {
            "stonemason/forearm_R" if marks.wins > 0 => added(TALLY, [0.0, -2.1, -0.05], side, Vec3::Y, 1.5),
            "pugilist/forearm_R" if marks.wins > 0 => added(TALLY, [0.0, -1.5, 0.0], side, Vec3::NEG_Z, 1.7),
            // From the elbow to the hand, so that it is upright when the arm is raised.
            _ if model.ends_with("forearm_R") && marks.wins > 0 => added(TALLY, [0.0, -1.32, 0.0], side, Vec3::NEG_Z, 2.3),
            // Its shield would hide what is on the shoulder, and looks a little to the side itself.
            "stonemason/shield_R" | "stonemason/shield_L" if on_shoulders => {
                added(BADGE, [1.95 * side.x, -2.7, 0.0], Vec3::new(0.39 * side.x, 0.0, -0.92).normalize(), Vec3::Y, 1.7)
            }
            // On the collar, because its scales move.
            "crucible/torso" if named => added(NAME, [0.5, 4.75, 0.0], Vec3::NEG_Z, Vec3::Y, 0.85),
            _ => None,
        }
    }

    /// It bends with what it lies on, and has everything that the corners of the other markings have.
    pub fn mesh(&self, on: &Shape, like: &Mesh) -> Option<Mesh> {
        const BENDS: usize = 12;
        const ROWS: usize = 8;
        const FAR: f32 = 20.0;
        let right = self.up.cross(self.out);
        let size = Vec2::new(self.wide, self.wide * self.cell[3] as f32 / self.cell[2] as f32);
        let [u, v, w, h] = self.cell.map(|n| n as f32 / SIDE as f32);
        let (mut places, mut ways, mut pictured) = (Vec::new(), Vec::new(), Vec::new());
        for column in 0..=BENDS {
            let across = column as f32 / BENDS as f32;
            for row in 0..=ROWS {
                let down = row as f32 / ROWS as f32;
                let flat = self.middle + right * size.x * (across - 0.5) + self.up * size.y * (0.5 - down);
                let touch = on.first_touch(flat + self.out * FAR, -self.out, FAR * 2.0, 0.0)?;
                places.push((touch.at + self.out * 0.015).to_array());
                ways.push(touch.out);
                pictured.push([u + w * across, v + h * down]);
            }
        }
        let count = places.len();
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        for (attribute, values) in like.attributes() {
            let values = match values {
                _ if attribute.id == Mesh::ATTRIBUTE_POSITION.id => VertexAttributeValues::Float32x3(places.clone()),
                _ if attribute.id == Mesh::ATTRIBUTE_NORMAL.id => {
                    VertexAttributeValues::Float32x3(ways.iter().map(|way| way.to_array()).collect())
                }
                _ if attribute.id == Mesh::ATTRIBUTE_TANGENT.id => {
                    VertexAttributeValues::Float32x4(vec![right.extend(1.0).to_array(); count])
                }
                _ if attribute.id == Mesh::ATTRIBUTE_UV_0.id => VertexAttributeValues::Float32x2(pictured.clone()),
                VertexAttributeValues::Float32x2(all) => VertexAttributeValues::Float32x2(vec![*all.first()?; count]),
                VertexAttributeValues::Float32x4(all) => VertexAttributeValues::Float32x4(vec![*all.first()?; count]),
                VertexAttributeValues::Unorm8x4(all) => VertexAttributeValues::Unorm8x4(vec![*all.first()?; count]),
                VertexAttributeValues::Unorm16x4(all) => VertexAttributeValues::Unorm16x4(vec![*all.first()?; count]),
                _ => return None,
            };
            mesh.insert_attribute(*attribute, values);
        }
        // Column by column, from the top down.
        let next = ROWS as u16 + 1;
        let squares = (0..BENDS as u16).flat_map(|column| (0..ROWS as u16).map(move |row| column * next + row));
        let faces = squares.flat_map(|at| [at, at + 1, at + next + 1, at, at + next + 1, at + next]);
        let index = match like.indices()? {
            Indices::U16(_) => Indices::U16(faces.collect()),
            Indices::U32(_) => Indices::U32(faces.map(u32::from).collect()),
        };
        Some(mesh.with_inserted_indices(index))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::image::{CompressedImageFormats, ImageType};

    fn picture(name: &str) -> Image {
        let file = std::fs::read(format!("{}/../mech-assets/assets/textures/{name}.png", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let (kind, usage) = (ImageType::Extension("png"), RenderAssetUsages::default());
        Image::from_buffer(&file, kind, CompressedImageFormats::NONE, true, ImageSampler::Default, usage).unwrap()
    }

    fn stencils() -> Stencils {
        Stencils::new(&picture("decals"), &picture("marks")).expect("the sizes above")
    }

    /// The share of a cell that something is painted on.
    fn painted(page: &[u8], [left, top, w, h]: Cell) -> f32 {
        let dots = (top..top + h).flat_map(|y| (left..left + w).map(move |x| (y * SIDE + x) * 4 + 3));
        dots.filter(|at| page[*at] > 127).count() as f32 / (w * h) as f32
    }

    #[test]
    fn every_emblem_and_letter_is_on_the_sheet() {
        let stencils = stencils();
        for emblem in Emblem::ALL {
            let marks = Marks { emblem: Some(*emblem), ..default() };
            let share = painted(&stencils.sheets.paint(&marks), BADGE);
            assert_eq!(share > 0.12, *emblem != Emblem::Blank, "{emblem:?} covers {share}");
        }
        for letter in LETTERS.chars() {
            let page = stencils.sheets.paint(&Marks { name: Some(letter.into()), ..default() });
            assert!(painted(&page, NAME) > 0.002, "{letter}");
        }
    }

    #[test]
    fn only_what_was_picked_changes() {
        let stencils = stencils();
        let plain = &stencils.sheets.plain;
        assert_eq!(stencils.sheets.paint(&Marks::default()), *plain);
        let page = stencils.sheets.paint(&Marks { number: Some(42), wins: 23, ..default() });
        let differs = |[left, top, w, h]: Cell| {
            (top..top + h).any(|y| {
                let row = (y * SIDE + left) * 4..(y * SIDE + left + w) * 4;
                page[row.clone()] != plain[row]
            })
        };
        assert_eq!([NUMBER, CODE, TALLY, NAME, BADGE, CHEST].map(differs), [true, true, true, false, false, false]);
        // On the chest only, the shoulders are left bare.
        let page = stencils.sheets.paint(&Marks { spot: Spot::Chest, ..default() });
        assert_eq!(painted(&page, BADGE), 0.0);
        assert!(painted(&page, CHEST) > 0.1);
    }

    #[test]
    fn a_long_name_fits() {
        let stencils = stencils();
        let page = stencils.sheets.paint(&Marks { name: Some("W".repeat(LONGEST)), ..default() });
        let (left, right) = ([NAME[0], NAME[1], 4, NAME[3]], [NAME[0] + NAME[2] - 4, NAME[1], 4, NAME[3]]);
        assert_eq!((painted(&page, left), painted(&page, right)), (0.0, 0.0));
        assert_eq!(Marks::stenciled(" héron é 7, the_last of them all"), "HRON  7 THELAST ");
    }

    #[test]
    fn what_is_added_lies_on_the_plates() {
        let plate = Mesh::from(Cuboid::new(2.0, 6.0, 4.0)).with_generated_tangents().unwrap();
        let won = Marks { wins: 3, ..default() };
        assert!(Added::to("forearm_R", &Marks::default()).is_none() && Added::to("forearm_L", &won).is_none());
        let added = Added::to("forearm_R", &won).unwrap();
        let mesh = added.mesh(&Shape::new([&plate].into_iter()), &plate).unwrap();
        let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(VertexAttributeValues::as_float3).unwrap();
        assert!(places.iter().all(|[x, ..]| (x - 1.015).abs() < 1e-4));
        // It reads from the elbow to the hand, and faces out.
        assert!(places[0][1] > places[places.len() - 1][1]);
        let Some(Indices::U32(corners)) = mesh.indices() else { panic!() };
        let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(places[corners[i] as usize]));
        assert!((b - a).cross(c - a).x > 0.0);
    }

    #[test]
    fn a_patch_is_dark_with_the_emblem_on_it() {
        let stencils = stencils();
        let page = stencils.sheets.paint(&Marks { emblem: Some(Emblem::Owl), spot: Spot::Chest, ..default() });
        let dot = |x: usize, y: usize| &page[((CHEST[1] + y) * SIDE + CHEST[0] + x) * 4..][..4];
        assert_eq!((dot(4, 4)[3], dot(256, 24)), (0, &[DARK[0], DARK[1], DARK[2], 255][..]));
        assert!(painted(&page, CHEST) > 0.5);
    }

    #[test]
    fn a_star_has_its_tips_and_its_notches() {
        assert!(star(Vec2::ZERO) && star(Vec2::Y * 0.95) && !star(Vec2::NEG_Y * 0.5) && star(Vec2::NEG_Y * 0.38));
        assert!(chevron(Vec2::Y * 0.5) && !chevron(Vec2::NEG_Y * 0.5));
    }

    /// What a mech gets in the middle of a fight has to be what it would have been built with.
    #[test]
    fn a_picture_painted_later_is_the_same() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Image>();
        let assets = app.world().resource::<AssetServer>().clone();
        let marks = Marks { number: Some(42), wins: 4, ..default() };
        let mut stencils = stencils();
        let wanted = stencils.sheets.image(&marks);
        let made = stencils.picture_later(&marks, &assets).unwrap();
        assert_eq!(stencils.picture(&marks, &assets), Some(made.clone()), "nobody paints it twice");
        for _ in 0..1000 {
            app.update();
            if let Some(image) = app.world().resource::<Assets<Image>>().get(&made) {
                assert!(image.data == wanted.data);
                assert_eq!(image.texture_descriptor.mip_level_count, wanted.texture_descriptor.mip_level_count);
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("it never came");
    }
}
