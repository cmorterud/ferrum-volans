//! What is bolted onto a finished mech for its looks alone: crests, fins, antennas, shoulder plates, skirt plates
//! and cables, and the cloak, which [`cloak`](crate::cloak) has. None of it is there as far as the fight goes.
//!
//! art/blender/bolt_ons.py makes the pieces, each round the place where it is fixed. Where that is on a mech is
//! found by looking for the surface of whatever part the mech has there, so they fit every one of them. A piece
//! becomes a part of the part it is fixed to: it takes no draw of its own, wears that part's paint, and is
//! scarred and broken off with it. Only what swings is drawn by itself.

use crate::coats::kinds;
use crate::joined;
use crate::shape::Shape;
use crate::swing::Swing;
use bevy::{
    mesh::{Indices, VertexAttributeValues},
    prelude::*,
};

kinds! {
    /// What is on top of the head.
    Crest {
        Bare = "none",
        /// One tall blade.
        Keel = "keel",
        /// Banded spines, like a lionfish has.
        Quills = "quills",
        /// Plates round the back of it.
        Hood = "hood",
    }
}

kinds! {
    Fins {
        Bare = "none",
        /// A long one on the side of each engine.
        Blades = "blades",
        /// Three short ones there.
        Strakes = "strakes",
        /// Low on the outside of the legs.
        Heels = "heels",
    }
}

kinds! {
    Antennas {
        Bare = "none",
        /// Two long rods that bend in the wind.
        Whips = "whips",
        /// A stout one with a dish.
        Mast = "mast",
        Both = "both",
    }
}

kinds! {
    /// More armor over the shoulders.
    Plates {
        Bare = "none",
        Slabs = "slabs",
        /// A shield as large as a hangar door, on the left alone.
        Door = "door",
        /// Hooked blades.
        Barbs = "barbs",
    }
}

kinds! {
    /// And over the hips.
    Skirts {
        Bare = "none",
        /// Plates that hang one from the other, in front and to the sides.
        Tassets = "tassets",
        /// Long ones behind the legs.
        Tails = "tails",
        Both = "both",
    }
}

kinds! {
    Cables {
        Bare = "none",
        /// Bundles from the chest to the back, under the arms.
        Loops = "loops",
        /// Thick hoses that were torn off something.
        Torn = "torn",
    }
}

kinds! {
    /// Heavy cloth that hangs from the shoulders, never behind the engines.
    Cloak {
        Bare = "none",
        /// Over the left arm.
        Half = "half",
        /// Over both.
        Full = "full",
        /// Two long tails from the backs of the shoulders.
        Tails = "tails",
    }
}

/// All that a mech wears.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Extras {
    pub crest: Crest,
    pub fins: Fins,
    pub antennas: Antennas,
    pub plates: Plates,
    pub skirts: Skirts,
    pub cables: Cables,
    pub cloak: Cloak,
    /// The color of the cloak as red, green and blue, if it isn't to go with the paint.
    pub cloth: Option<[u8; 3]>,
}

/// On which side of a mech something is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Side {
    Middle,
    Both,
    Left,
}

/// Something that hangs from a piece and moves by itself.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hangs {
    pub model: &'static str,
    /// What it is called on the mech, without its side. The first word says what is hit when it is.
    pub name: &'static str,
    /// Its joint, from where the piece is fixed.
    pub at: Vec3,
    pub swing: fn() -> Swing,
    /// And what hangs from that.
    pub next: Option<&'static Hangs>,
}

/// Where a piece goes. Places and ways are those on the right side.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mount {
    /// Its name in bolt_ons.glb.
    pub model: &'static str,
    /// What it is fixed to: the first of these that the mech has.
    hosts: &'static [&'static str],
    side: Side,
    /// From where to look for the surface, counted from that part's joint, and which way.
    from: Vec3,
    way: Vec3,
    /// How far it is pushed in, in meters.
    deep: f32,
    hangs: Option<Hangs>,
}

pub(crate) const fn mount(model: &'static str, hosts: &'static [&'static str], side: Side, from: Vec3, way: Vec3) -> Mount {
    Mount { model, hosts, side, from, way, deep: 0.0, hangs: None }
}

impl Mount {
    pub(crate) const fn pushed_in(self, deep: f32) -> Self {
        Self { deep, ..self }
    }
}

/// From how far off it is looked for.
const OFF: f32 = 6.0;
const HEAD: &[&str] = &["head"];
const TORSO: &[&str] = &["torso"];
const SHOULDER: &[&str] = &["shoulder"];
const ENGINE: &[&str] = &["engine"];
const SHINS: &[&str] = &["shin"];

const KEEL: Mount = mount("keel", HEAD, Side::Middle, Vec3::new(0.0, OFF, 0.0), Vec3::NEG_Y);
const QUILLS: Mount = Mount { model: "quills", ..KEEL };
const HOOD: Mount = Mount { model: "hood", from: Vec3::new(0.0, OFF, 0.35), ..KEEL };
const BLADES: Mount = mount("blades", ENGINE, Side::Both, Vec3::new(OFF, 0.4, 0.2), Vec3::NEG_X);
const STRAKES: Mount = Mount { model: "strakes", ..BLADES };
const HEELS: [Mount; 3] = [
    mount("heels", SHINS, Side::Both, Vec3::new(OFF, -1.7, 0.2), Vec3::NEG_X),
    mount("heels", &["shin_front"], Side::Both, Vec3::new(OFF, -1.4, 0.0), Vec3::NEG_X),
    mount("heels", &["shin_rear"], Side::Both, Vec3::new(OFF, -1.4, 0.0), Vec3::NEG_X),
];
const WHIP: Mount = Mount {
    hangs: Some(Hangs { model: "rod", name: "torso_rod", at: Vec3::new(0.0, 0.65, 0.0), swing: Swing::rod, next: None }),
    ..mount("whip", TORSO, Side::Both, Vec3::new(0.72, 4.7 + OFF, 1.75), Vec3::NEG_Y)
};
const MAST: Mount = mount("mast", TORSO, Side::Left, Vec3::new(0.62, 4.7 + OFF, 1.5), Vec3::NEG_Y);
const SLABS: Mount = Mount { deep: 0.2, ..mount("slabs", SHOULDER, Side::Both, Vec3::new(3.5 + OFF, 0.2, 0.0), Vec3::NEG_X) };
const DOOR: Mount = Mount { model: "door", side: Side::Left, ..SLABS };
const BARBS: Mount = Mount { model: "barbs", from: Vec3::new(3.5 + OFF, 0.55, 0.0), deep: 0.0, ..SLABS };
const FRONT: Mount = mount("tasset_front", &["skirt_front"], Side::Both, Vec3::new(0.3, -0.75, -OFF), Vec3::Z);
const HIPS: Mount = mount("tasset_side", &["skirt_side"], Side::Both, Vec3::new(OFF, -0.75, 0.0), Vec3::NEG_X);
const TAILS: Mount = mount("tails", &["skirt_rear"], Side::Both, Vec3::new(0.25, -0.7, OFF), Vec3::NEG_Z);
const LOOP: Mount = Mount {
    hangs: Some(Hangs { model: "hoses", name: "torso_hoses", at: Vec3::new(0.12, -0.2, 0.0), swing: Swing::loops, next: None }),
    ..mount("loop", TORSO, Side::Both, Vec3::new(OFF, 1.9, 0.55), Vec3::NEG_X)
};
const PLUG: Hangs = Hangs { model: "plug", name: "torso_plug", at: Vec3::new(0.0, -2.0, 0.0), swing: Swing::hose, next: None };
const TORN: Mount = Mount {
    hangs: Some(Hangs {
        model: "hose",
        name: "torso_hose",
        at: Vec3::new(0.0, -0.3, 0.15),
        swing: Swing::hose,
        next: Some(&PLUG),
    }),
    ..mount("tail", TORSO, Side::Both, Vec3::new(0.34, 2.2, OFF), Vec3::NEG_Z)
};

/// A piece that has found its place, in the space of the part it is on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fixed {
    pub model: &'static str,
    pub at: Vec3,
    pub turn: Quat,
    /// It is on the left, and so the other way round.
    pub mirrored: bool,
    pub hangs: Option<Hangs>,
}

impl Extras {
    /// The color of the cloak on a mech with this accent.
    pub(crate) fn cloth_color(&self, accent: Vec3) -> Vec3 {
        let picked = self.cloth.map(|[r, g, b]| LinearRgba::from(Srgba::rgb_u8(r, g, b)).to_vec3());
        // Cloth is never as bright as paint.
        picked.unwrap_or(accent) * 0.75
    }

    fn mounts(&self) -> Vec<Mount> {
        let mut all = Vec::new();
        all.extend(match self.crest {
            Crest::Bare => None,
            Crest::Keel => Some(KEEL),
            Crest::Quills => Some(QUILLS),
            Crest::Hood => Some(HOOD),
        });
        match self.fins {
            Fins::Bare => {}
            Fins::Blades => all.push(BLADES),
            Fins::Strakes => all.push(STRAKES),
            Fins::Heels => all.extend(HEELS),
        }
        match self.antennas {
            Antennas::Bare => {}
            Antennas::Whips => all.push(WHIP),
            Antennas::Mast => all.push(MAST),
            // The mast takes the place of one of them.
            Antennas::Both => all.extend([MAST, Mount { side: Side::Middle, ..WHIP }]),
        }
        all.extend(match self.plates {
            Plates::Bare => None,
            Plates::Slabs => Some(SLABS),
            Plates::Door => Some(DOOR),
            Plates::Barbs => Some(BARBS),
        });
        match self.skirts {
            Skirts::Bare => {}
            Skirts::Tassets => all.extend([FRONT, HIPS]),
            Skirts::Tails => all.push(TAILS),
            Skirts::Both => all.extend([FRONT, HIPS, TAILS]),
        }
        all.extend(match self.cables {
            Cables::Bare => None,
            Cables::Loops => Some(LOOP),
            Cables::Torn => Some(TORN),
        });
        all
    }

    /// Everything that is fixed to the part of this name, which has this shape. `has` says which others there are.
    pub(crate) fn on(&self, part: &str, shape: &Shape, has: impl Fn(&str) -> bool) -> Vec<Fixed> {
        let left = part.ends_with("_L");
        let mut all = Vec::new();
        for mount in self.mounts() {
            // Of a part in the middle, both sides are the same one.
            let sides: &[(bool, &str)] = match mount.side {
                Side::Middle => &[(false, "_R")],
                Side::Both => &[(false, "_R"), (true, "_L")],
                Side::Left => &[(true, "_L")],
            };
            for (mirrored, end) in sides {
                let named = |host: &str| [host.to_string(), format!("{host}{end}")].into_iter().find(|name| has(name));
                if mount.hosts.iter().find_map(|host| named(host)).is_none_or(|host| host != part) {
                    continue;
                }
                debug_assert!(!part.contains('_') || left == *mirrored || !part.ends_with(['R', 'L']));
                let Some(at) = surface(shape, &mount, *mirrored) else {
                    // The four legs have no plates in front, and so on. Then there is one piece less.
                    warn!("there is nothing on {part} for {} to be fixed to", mount.model);
                    continue;
                };
                all.push(Fixed { model: mount.model, at, turn: Quat::IDENTITY, mirrored: *mirrored, hangs: mount.hangs });
            }
        }
        all
    }
}

/// `at` on the side it is on.
pub(crate) fn sided(at: Vec3, mirrored: bool) -> Vec3 {
    if mirrored { at * Vec3::new(-1.0, 1.0, 1.0) } else { at }
}

/// The place where a line from the mount meets the part, or one close by if that goes past it.
pub(crate) fn surface(shape: &Shape, mount: &Mount, mirrored: bool) -> Option<Vec3> {
    let (from, way) = (sided(mount.from, mirrored), sided(mount.way, mirrored));
    let (one, other) = (way.any_orthonormal_vector(), way.cross(way.any_orthonormal_vector()));
    let near = [(0.0, 0.0), (0.4, 0.0), (-0.4, 0.0), (0.0, 0.4), (0.0, -0.4), (0.8, 0.0), (-0.8, 0.0), (0.0, 0.8), (0.0, -0.8)];
    near.into_iter().find_map(|(a, b)| {
        let touch = shape.first_touch(from + one * a + other * b, way, OFF * 2.5, 0.0)?;
        // It sits on the line that was asked for, however deep.
        Some(from + way * (touch.far + mount.deep))
    })
}

/// A piece's mesh as it goes into the part it is fixed to, whose joint is at `joint` on the whole mech.
pub(crate) fn placed(mesh: &Mesh, piece: &Fixed, joint: Vec3) -> Mesh {
    let mut mesh = mesh.clone();
    let side = |v: [f32; 3]| sided(Vec3::from(v), piece.mirrored);
    if let Some(VertexAttributeValues::Float32x3(all)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
        all.iter_mut().for_each(|v| *v = (piece.turn * side(*v) + piece.at).to_array());
    }
    if let Some(VertexAttributeValues::Float32x3(all)) = mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL) {
        all.iter_mut().for_each(|v| *v = (piece.turn * side(*v)).to_array());
    }
    if let Some(VertexAttributeValues::Float32x4(all)) = mesh.attribute_mut(Mesh::ATTRIBUTE_TANGENT) {
        for v in all {
            let along = piece.turn * side([v[0], v[1], v[2]]);
            *v = along.extend(if piece.mirrored { -v[3] } else { v[3] }).to_array();
        }
    }
    // In a mirror, what was turned toward one is turned away.
    if piece.mirrored {
        match mesh.indices_mut() {
            Some(Indices::U16(all)) => all.as_chunks_mut::<3>().0.iter_mut().for_each(|t| t.swap(1, 2)),
            Some(Indices::U32(all)) => all.as_chunks_mut::<3>().0.iter_mut().for_each(|t| t.swap(1, 2)),
            None => {}
        }
    }
    joined::forget_place(&mut mesh);
    joined::place_on_mech(&mut mesh, joint);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(half: Vec3) -> Shape {
        let mesh = Mesh::from(Cuboid::from_size(half * 2.0));
        Shape::new(std::iter::once(&mesh))
    }

    #[test]
    fn a_pair_is_fixed_to_both_sides_and_the_door_to_the_left() {
        let shoulder = block(Vec3::new(3.0, 1.0, 1.0));
        let has = |name: &str| ["shoulder_R", "shoulder_L", "head"].contains(&name);
        let slabs = Extras { plates: Plates::Slabs, ..default() };
        for (part, x) in [("shoulder_R", 3.0), ("shoulder_L", -3.0)] {
            let on = slabs.on(part, &shoulder, has);
            assert_eq!((on.len(), on[0].mirrored), (1, x < 0.0));
            // Pushed in a little.
            assert!((on[0].at.x - x * 2.8 / 3.0).abs() < 0.001, "{}", on[0].at);
        }
        let door = Extras { plates: Plates::Door, crest: Crest::Keel, ..default() };
        assert!(door.on("shoulder_R", &shoulder, has).is_empty());
        assert_eq!(door.on("shoulder_L", &shoulder, has).len(), 1);
        assert_eq!(door.on("head", &block(Vec3::ONE), has)[0].at, Vec3::Y);
    }

    #[test]
    fn whatever_stands_on_the_torso_is_there_twice() {
        let on = Extras { antennas: Antennas::Whips, ..default() }.on("torso", &block(Vec3::splat(4.0)), |name| name == "torso");
        assert_eq!(on.len(), 2);
        assert_eq!(on[0].at * Vec3::new(-1.0, 1.0, 1.0), on[1].at);
        assert!(Extras::default().on("torso", &block(Vec3::ONE), |_| true).is_empty());
    }

    #[test]
    fn a_mirrored_piece_still_faces_out() {
        let mesh = Mesh::from(Cuboid::from_length(1.0)).translated_by(Vec3::X * 2.0);
        let piece = Fixed { model: "", at: Vec3::Y, turn: Quat::IDENTITY, mirrored: true, hangs: None };
        let mirrored = placed(&mesh, &piece, Vec3::ZERO);
        let Some(VertexAttributeValues::Float32x3(at)) = mirrored.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!() };
        let Some(VertexAttributeValues::Float32x3(out)) = mirrored.attribute(Mesh::ATTRIBUTE_NORMAL) else { panic!() };
        let corners: Vec<_> = mirrored.indices().unwrap().iter().collect();
        for t in corners.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(at[i]));
            assert!((b - a).cross(c - a).dot(Vec3::from(out[t[0]])) > 0.0);
            assert!(a.x < -1.0);
        }
    }
}
