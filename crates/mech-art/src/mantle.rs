//! What a place lays on things, and what becomes of it: snow on a glacier, ash in a foundry, sand in a desert, water where there is
//! a sea. It gathers on the armor of mechs, is thrown off by hits and launches, blows away at speed and melts beside
//! engines, which leaves the plates wet. On the ground, whatever goes off or blows clears it away, and it comes back slowly.
//!
//! This keeps how much there is where and sends that to the graphics card, where mantle.wesl draws it. Nothing is laid on top of
//! anything: each surface asks what is on it, so this adds no meshes and no layers. The picture it goes in keeps its place for
//! good, and only the squares of it that have changed are sent.
//!
//! What a place lays is in [`Mantle::of`]. Whoever moves the mechs says what happens to them.

use std::sync::Mutex;

use crate::{fx::Dice, mech::Mech, places::Place};
use bevy::{
    asset::RenderAssetUsages,
    platform::collections::HashMap,
    prelude::*,
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderSystems,
        render_asset::RenderAssets,
        render_resource::{
            Extent3d, Origin3d, TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect, TextureDimension, TextureFormat,
        },
        renderer::RenderQueue,
        texture::GpuImage,
    },
};

/// How many dots the map is wide and deep, and how many rows there are above it for the list. mantle.wesl has the second.
const WIDE: usize = 2048;
const HEAD: usize = 8;
/// A square of the map that is sent and looked after as one.
const SQUARE: usize = 32;
const SQUARES: usize = WIDE / SQUARE;
/// Parts of mechs that can each carry their own, as in scars.rs. The first stands for whatever has no number.
const PARTS: usize = 256;
/// The numbers that say what the place lays.
const TOLD: usize = 12;
/// The rows below those that a place can use as it likes.
const MORE: usize = 3;
/// How many squares may fill up again in one frame, so that no frame has to do all of them.
const FILLS: usize = 12;

/// No more than this far is cleared at once, in meters. The blast under a great rocket would go over half the map, and the frame
/// in which it did so was twice as long.
const WIDEST: f32 = 45.0;

/// What a place lays on things.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lays {
    /// The color and the roughness of what settles.
    pub color: Vec3,
    pub rough: f32,
    /// How thick it looks on armor.
    pub thick: f32,
    /// How much settles on a mech that stands still, from 0 to 1, how much of that is there as a fight begins, and how much more
    /// comes in each second.
    pub most: f32,
    pub at_first: f32,
    pub gathers: f32,
    /// How much of it stays on at full speed, as a share.
    pub clings: f32,
    /// Whether heat turns it to water.
    pub melts: bool,
    /// How much frost grows on metal that is cold and still, from 0 to 1.
    pub frost: f32,
    /// How wet everything is just from being there.
    pub damp: f32,
    /// How much lies on a deck. Ice has its own snow, and water nothing.
    pub ground: f32,
    /// Seconds until what was cleared on the ground is covered again. 0 if nothing is ever cleared there.
    pub returns: f32,
    /// How many sparks come down on everything all the time, for each part and second.
    pub embers: f32,
    /// What light mechs and everything else without a list of its own carry all the time.
    pub dusting: f32,
    /// All of it is under water. Then every surface asks for what goes on in that, which is in undersea.wesl.
    pub drowned: bool,
}

impl Lays {
    const NOTHING: Self = Self {
        color: Vec3::ONE,
        rough: 0.9,
        thick: 0.05,
        most: 0.0,
        at_first: 0.0,
        gathers: 0.0,
        clings: 0.3,
        melts: false,
        frost: 0.0,
        damp: 0.0,
        ground: 0.0,
        returns: 0.0,
        embers: 0.0,
        dusting: 0.0,
        drowned: false,
    };

    pub const SNOW: Self = Self {
        color: Vec3::new(0.76, 0.83, 0.92),
        rough: 0.88,
        thick: 0.16,
        most: 0.95,
        at_first: 0.9,
        gathers: 0.085,
        clings: 0.42,
        melts: true,
        frost: 0.55,
        returns: 150.0,
        dusting: 0.5,
        ..Self::NOTHING
    };

    pub const ASH: Self = Self {
        color: Vec3::new(0.15, 0.145, 0.142),
        rough: 0.97,
        thick: 0.06,
        most: 0.78,
        at_first: 0.68,
        gathers: 0.02,
        clings: 0.35,
        ground: 0.42,
        returns: 200.0,
        embers: 0.09,
        dusting: 0.4,
        ..Self::NOTHING
    };

    pub const SAND: Self = Self {
        color: Vec3::new(0.4, 0.235, 0.125),
        rough: 0.97,
        thick: 0.045,
        most: 0.6,
        at_first: 0.42,
        gathers: 0.01,
        clings: 0.4,
        ground: 0.5,
        returns: 240.0,
        dusting: 0.38,
        ..Self::NOTHING
    };

    /// The open sea, or a flooded plain: nothing settles, but everything gets wet.
    /// On the floor of a sea. What lives in it glows where it was stirred, which is what heat says there.
    pub const SILT: Self = Self {
        color: Vec3::new(0.2, 0.2, 0.165),
        rough: 0.95,
        thick: 0.5,
        most: 0.3,
        at_first: 0.16,
        gathers: 0.006,
        clings: 0.15,
        melts: false,
        ground: 1.0,
        returns: 62.0,
        dusting: 0.3,
        drowned: true,
        ..Self::NOTHING
    };
    /// A little of what breaks on the rocks is on everybody.
    pub const SPRAY: Self = Self { damp: 0.16, ..Self::NOTHING };

    /// In the middle of clouds.
    pub const MIST: Self = Self { damp: 0.55, ..Self::NOTHING };

    /// The color of it while it hangs in the air, if there is any of it.
    pub fn in_the_air(&self) -> Option<Vec3> {
        (self.most > 0.0).then(|| (self.color + 0.11).min(Vec3::new(0.84, 0.91, 1.0)))
    }

    /// Whether there is a map of the ground.
    fn has_a_map(&self) -> bool {
        self.returns > 0.0
    }
}

/// What a part of a mech carries, each from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Carries {
    /// What has settled on it.
    pub lies: f32,
    pub wet: f32,
    pub frost: f32,
    /// Sparks that came down on it and still glow.
    pub glows: f32,
}

impl Carries {
    fn packed(self) -> [u8; 4] {
        [self.lies, self.wet, self.frost, self.glows].map(|share| (share.clamp(0.0, 1.0) * 255.0).round() as u8)
    }
}

/// A part of a mech as far as this is concerned: see [`Mech::skins`].
pub struct Skin {
    /// Its number, by which its scars go, too.
    pub part: u32,
    /// Its middle and the middle of its upper side, in the world, and about how large it is.
    pub at: Vec3,
    pub top: Vec3,
    pub size: f32,
    /// How hot it is by itself, from 0 to 1.
    pub heat: f32,
    /// Stowed, lost or burned away.
    pub away: bool,
}

/// Something that came off a mech, for whoever shows it in the air.
#[derive(Clone, Copy, Debug)]
pub struct Shed {
    pub at: Vec3,
    /// How large the part is that it came from, and how much of it there was.
    pub size: f32,
    pub much: f32,
    /// How fast the mech goes, and what else pushed it off: nothing for what only fell.
    pub carried: Vec3,
    pub way: Vec3,
    /// It went up in steam.
    pub steam: bool,
}

/// What happens to a mech in one step.
#[derive(Clone, Copy, Debug, Default)]
pub struct Weathers {
    pub seconds: f32,
    /// How fast it goes.
    pub speed: f32,
    /// How much its engines put out, from 0 to 1 and more, and where: the mouths of both.
    pub thrust: f32,
    pub mouths: [Vec3; 2],
    /// Its blade, from hilt to tip, if that is lit.
    pub blade: Option<(Vec3, Vec3)>,
    /// How much water comes up at it from below, or whatever else lies there, from 0 to 1, and how high up over its feet.
    pub spray: f32,
    pub reaches: f32,
    pub feet: f32,
}

/// The map of the ground: what was cleared, how wet it is, how hot, and what was thrown up on it, a byte each.
struct Map {
    dots: Vec<[u8; 4]>,
    /// The squares with anything on them, and when each was last looked after.
    marked: HashMap<usize, f32>,
    /// The squares that the graphics card hasn't seen yet.
    changed: Vec<bool>,
    /// Where it begins, and how many dots there are to a meter.
    from: Vec2,
    finely: f32,
    /// Which square fills up next.
    next: usize,
}

#[derive(Resource)]
pub struct Mantle {
    lays: Lays,
    parts: Vec<Carries>,
    /// Which of them has been on a mech before.
    known: Vec<bool>,
    map: Map,
    now: f32,
    list_changed: bool,
    /// How much of it there is, from 1 to 0. All that lies anywhere goes when this does.
    pub stays: f32,
    shed: Vec<Shed>,
    dice: Dice,
    image: Handle<Image>,
    /// What else a place has to say to its surfaces: see [`Mantle::tell`]. And which of it the graphics card hasn't seen.
    more: [Vec<Vec4>; MORE],
    more_changed: [bool; MORE],
}

impl FromWorld for Mantle {
    fn from_world(world: &mut World) -> Self {
        let size = Extent3d { width: WIDE as u32, height: (WIDE + HEAD) as u32, depth_or_array_layers: 1 };
        let image =
            Image::new_fill(size, TextureDimension::D2, &[0; 4], TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
        Self::with(world.resource_mut::<Assets<Image>>().add(image))
    }
}

/// What the graphics card is to put into the picture: a corner, how many dots wide and high, and the dots.
type Square = ([usize; 2], [usize; 2], Vec<u8>);

/// What is on its way there.
#[derive(Resource, Default)]
struct Sent(Option<AssetId<Image>>, Vec<Square>);

impl Mantle {
    fn with(image: Handle<Image>) -> Self {
        Self {
            lays: Lays::NOTHING,
            parts: vec![Carries::default(); PARTS],
            known: vec![false; PARTS],
            map: Map {
                dots: vec![[0; 4]; WIDE * WIDE],
                marked: HashMap::default(),
                changed: vec![false; SQUARES * SQUARES],
                from: Vec2::splat(-(WIDE as f32) / 2.0),
                finely: 1.0,
                next: 0,
            },
            now: 0.0,
            list_changed: true,
            stays: 1.0,
            shed: Vec::new(),
            dice: Dice(41),
            image,
            more: default(),
            more_changed: [false; MORE],
        }
    }

    /// What a place lays on things, if anything.
    pub fn of(place: Place) -> Lays {
        match place {
            Place::Glacier => Lays::SNOW,
            // No air, so nothing falls: what lies there is frost from the vents.
            Place::Shipfall => Lays { most: 0.5, at_first: 0.42, gathers: 0.01, frost: 0.9, clings: 0.6, ..Lays::SNOW },
            Place::Cantonment => Lays { at_first: 0.3, most: 0.5, returns: 0.0, ..Lays::SNOW },
            // Whoever starts there lies under it, and the storm soon covers every track again.
            Place::Hearthside => Lays { at_first: 1.0, dusting: 0.8, returns: 70.0, ..Lays::SNOW },
            Place::Forge => Lays::ASH,
            Place::Spaceport => Lays::SAND,
            Place::Tether | Place::Moorings | Place::Cape => Lays::SPRAY,
            Place::Refinery => Lays::MIST,
            // Silt, which any jet blows off.
            Place::Keelrest => Lays::SILT,
            _ => Lays::NOTHING,
        }
    }

    /// Writes numbers into one of the rows that are left for what only one place has. Every surface that has this picture can read
    /// them, so none of them has to be told by itself. What is the same as before isn't sent again.
    pub fn tell(&mut self, row: usize, numbers: &[Vec4]) {
        debug_assert!(numbers.len() * 4 <= WIDE, "a row has room for no more");
        if self.more[row] != numbers {
            self.more[row] = numbers.to_vec();
            self.more_changed[row] = true;
        }
    }

    /// The picture that all of it is in. A ground with a shader of its own reads it with `swept_in` from mantle.wesl.
    pub fn image(&self) -> Handle<Image> {
        self.image.clone()
    }

    /// What `swept_in` wants to know: where the map begins in the world, how many dots there are to a meter, and how many in all.
    pub fn frame(&self) -> Vec4 {
        self.map.from.extend(self.map.finely).extend(WIDE as f32)
    }

    pub fn lays(&self) -> &Lays {
        &self.lays
    }

    /// Begins anew in a place that goes this far from its middle.
    pub fn go_to(&mut self, lays: Lays, half: f32) {
        self.lays = lays;
        self.more_changed = [true; MORE];
        // Never finer than a dot for each half a meter: a foot is wider than that.
        self.map.finely = (WIDE as f32 / (half * 2.0 + 8.0)).min(2.0);
        self.map.from = Vec2::splat(-(WIDE as f32) / 2.0 / self.map.finely);
        self.again();
    }

    /// Everything lies as it did at first.
    pub fn again(&mut self) {
        self.parts.fill(Carries::default());
        self.known.fill(false);
        self.stays = 1.0;
        self.shed.clear();
        self.list_changed = true;
        for square in std::mem::take(&mut self.map.marked).into_keys() {
            self.map.wipe(square);
        }
    }

    /// Lays this much on all of a mech, from 0 to 1, whatever it had before.
    pub fn bury(&mut self, mech: &Mech, lies: f32) {
        for skin in mech.skins().filter(|skin| skin.part != 0) {
            let part = skin.part as usize;
            (self.parts[part].lies, self.known[part]) = (lies, true);
        }
        self.list_changed = true;
    }

    /// Clears the ground round a place. `much` is from 0 to 1, and so is `heat`, which leaves it wet. What was there lies round
    /// the edge. Nothing happens over the ground or where there is no map.
    pub fn clear(&mut self, at: Vec3, reach: f32, much: f32, heat: f32) {
        if !self.lays.has_a_map() || at.y.abs() > 2.5 {
            return;
        }
        let ragged = self.dice.unit() * 40.0;
        self.map.clear(at.xz(), reach.min(WIDEST), much, if self.lays.melts { heat } else { 0.0 }, heat, ragged, self.now);
    }

    /// Something pushes at whatever lies on a mech near a place: at most `much` of it goes, from 0 to 1, less toward `reach`.
    pub fn knock(&mut self, mech: &Mech, at: Vec3, reach: f32, much: f32, hot: bool) {
        for skin in mech.skins().filter(|skin| skin.part != 0 && !skin.away) {
            let off = skin.at - at;
            let near = 1.0 - ((off.length() - skin.size * 0.5).max(0.0) / reach).min(1.0);
            self.throw_off(
                &skin,
                mech.going,
                much * near.sqrt(),
                off.normalize_or(Vec3::Y) * (10.0 + 34.0 * near * much),
                hot && near > 0.3,
            );
        }
    }

    /// The whole mech is shaken, and what lies on it flies off `way`.
    pub fn shake(&mut self, mech: &Mech, way: Vec3, much: f32) {
        for skin in mech.skins().filter(|skin| skin.part != 0 && !skin.away) {
            let share = much * self.dice.range(0.55, 1.35);
            self.throw_off(&skin, mech.going, share, way, false);
        }
    }

    fn throw_off(&mut self, skin: &Skin, carried: Vec3, share: f32, way: Vec3, hot: bool) {
        let on = &mut self.parts[skin.part as usize];
        let gone = on.lies * share.clamp(0.0, 1.0);
        on.lies -= gone;
        on.frost *= 1.0 - 0.8 * share.clamp(0.0, 1.0);
        if hot && self.lays.melts {
            on.wet = (on.wet + gone).min(1.0);
        }
        if gone > 0.03 {
            self.shed.push(Shed { at: skin.top, carried, size: skin.size, much: gone, way, steam: false });
        } else if on.wet > 0.25 && share > 0.2 {
            self.shed.push(Shed { at: skin.top, carried, size: skin.size, much: 0.0, way, steam: false });
        }
    }

    /// Water comes over a mech, up to this high over `from`.
    pub fn douse(&mut self, mech: &Mech, from: f32, reaches: f32, much: f32) {
        for skin in mech.skins().filter(|skin| skin.part != 0) {
            let low = 1.0 - ((skin.at.y - from) / reaches.max(0.1)).clamp(0.0, 1.0);
            let on = &mut self.parts[skin.part as usize];
            on.wet = (on.wet + 1.6 * much.max(0.0) * low).min(1.0);
        }
    }

    /// Sparks rain on a mech. In snow and water they go out before anybody sees them.
    pub fn sear(&mut self, mech: &Mech, much: f32) {
        if self.lays.melts || self.lays.damp > 0.0 {
            return;
        }
        for skin in mech.skins().filter(|skin| skin.part != 0) {
            let on = &mut self.parts[skin.part as usize];
            on.glows = (on.glows + much * self.dice.range(0.3, 1.0)).min(1.0);
        }
    }

    /// One frame of what wind, heat and water do to a mech.
    pub fn weather(&mut self, mech: &Mech, w: &Weathers) {
        let lays = self.lays;
        if lays == Lays::NOTHING {
            return;
        }
        let blown = ((w.speed - 35.0) / 190.0).clamp(0.0, 1.0);
        // This much holds on to it in that wind.
        let holds = lays.most.max(lays.at_first) * (1.0 - (1.0 - lays.clings) * blown);
        let (damp, carried) = (lays.damp, mech.going);
        for skin in mech.skins().filter(|skin| skin.part != 0) {
            let part = skin.part as usize;
            if !std::mem::replace(&mut self.known[part], true) {
                let share = self.dice.range(0.75, 1.15);
                self.parts[part] = Carries { lies: lays.at_first * share, wet: damp, frost: lays.frost * 0.6, glows: 0.0 };
            }
            let on = &mut self.parts[part];
            if skin.away {
                // It comes back clean.
                *on = Carries { wet: damp, ..default() };
                continue;
            }
            // The closer to a flame, the hotter.
            let to_mouth = w.mouths.iter().map(|mouth| mouth.distance(skin.at)).fold(f32::MAX, f32::min);
            let from_engines = (w.thrust.min(1.5) - 0.3).max(0.0) * (1.0 - (to_mouth - skin.size * 0.3).max(0.0) / 3.6).max(0.0);
            let from_blade = w.blade.map_or(0.0, |(hilt, tip)| {
                let share = ((skin.at - hilt).dot(tip - hilt) / (tip - hilt).length_squared().max(0.01)).clamp(0.0, 1.0);
                (1.0 - (skin.at.distance(hilt.lerp(tip, share)) - skin.size * 0.4).max(0.0) / 6.5).max(0.0)
            });
            let heat = from_engines.max(from_blade).max(skin.heat * 0.9);

            if on.lies > holds {
                let gone = (on.lies - holds) * (1.0 - (-2.6 * blown * w.seconds).exp());
                on.lies -= gone;
                // Now and then a piece of what the wind takes is large enough to see.
                if self.dice.unit() < gone * 22.0 {
                    self.shed.push(Shed { at: skin.top, carried, size: skin.size, much: 0.09, way: Vec3::ZERO, steam: false });
                }
            } else {
                on.lies = (on.lies + lays.gathers * self.stays * (1.0 - heat) * w.seconds).min(holds);
            }
            if lays.melts {
                let melts = (on.lies + on.frost).min((heat * 0.75 + (1.0 - self.stays) * 0.35) * w.seconds);
                if melts > 0.0 {
                    let of_frost = melts.min(on.frost);
                    on.frost -= of_frost;
                    on.lies = (on.lies - (melts - of_frost)).max(0.0);
                    on.wet = (on.wet + melts * 1.9).min(1.0);
                    if self.dice.unit() < melts * 2.4 {
                        self.shed.push(Shed { at: skin.top, carried, size: skin.size, much: 0.3, way: Vec3::ZERO, steam: true });
                    }
                }
            }
            // What comes up from below reaches the legs first.
            let low = 1.0 - ((skin.at.y - w.feet) / w.reaches.max(0.1)).clamp(0.0, 1.0);
            if lays.most > 0.0 {
                on.lies = (on.lies + w.spray * low * 0.35 * (1.0 - heat) * self.stays * w.seconds).min(1.0).max(on.lies);
            } else {
                on.wet = (on.wet + w.spray * low * 2.4 * w.seconds).min(1.0);
            }
            let was = on.wet;
            let dries = (0.045 + 0.1 * blown + 0.55 * heat) * w.seconds;
            on.wet = if on.wet > damp { (on.wet - dries).max(damp * (1.0 - heat)) } else { damp * (1.0 - heat * 0.8) };
            // What runs off in the cold freezes where it is.
            if lays.frost > 0.0 {
                let grows = (was - on.wet).max(0.0) * (1.0 - heat) * 0.7 + 0.012 * w.seconds * (1.0 - blown) * self.stays;
                on.frost = (on.frost + grows).min(lays.frost.max(on.frost));
            }
            on.glows = (on.glows - 0.3 * w.seconds).max(0.0);
            if lays.embers > 0.0 && self.dice.unit() < lays.embers * w.seconds {
                on.glows = on.glows.max(self.dice.range(0.35, 0.8));
            }
        }
        self.list_changed = true;
    }

    /// How wet a mech is on the whole, for what drips from it: a few places on it, and how wet each is.
    pub fn drips(&self, mech: &Mech) -> Vec<(Vec3, f32)> {
        let on = |skin: Skin| {
            let wet = self.parts[skin.part as usize].wet - self.lays.damp;
            (wet > 0.25).then_some((skin.at - Vec3::Y * skin.size * 0.35, wet))
        };
        mech.skins().filter(|skin| skin.part != 0 && !skin.away).filter_map(on).collect()
    }

    /// What has come off since this was last asked.
    pub fn take_shed(&mut self) -> Vec<Shed> {
        std::mem::take(&mut self.shed)
    }

    /// What a part carries, for tests and for whoever wants to know.
    pub fn on(&self, part: u32) -> Carries {
        self.parts[part as usize]
    }

    fn told(&self) -> [f32; TOLD] {
        let Lays { color, rough, thick, ground, drowned, .. } = self.lays;
        let drowned = if drowned { 1.0 } else { 0.0 };
        let frame = self.frame();
        [color.x, color.y, color.z, rough, thick, ground * self.stays, drowned, 0.0, frame.x, frame.y, frame.z, frame.w]
    }

    /// The list as the picture has it: a row of numbers, and one of parts.
    fn list(&self) -> Vec<u8> {
        let mut rows = vec![0; PARTS * 2 * 4];
        for (to, number) in rows.as_chunks_mut::<4>().0.iter_mut().zip(self.told()) {
            *to = number.to_le_bytes();
        }
        let dusting =
            Carries { lies: self.lays.dusting * self.stays, wet: self.lays.damp, frost: self.lays.frost * 0.5, glows: 0.0 };
        for (part, to) in rows[PARTS * 4..].as_chunks_mut::<4>().0.iter_mut().enumerate() {
            *to = if part == 0 { dusting } else { self.parts[part] }.packed();
        }
        rows
    }

    /// All that the graphics card hasn't seen yet.
    fn changes(&mut self) -> Vec<Square> {
        let mut all = Vec::new();
        if std::mem::take(&mut self.list_changed) {
            all.push(([0, 0], [PARTS, 2], self.list()));
        }
        for row in 0..MORE {
            if std::mem::take(&mut self.more_changed[row]) && !self.more[row].is_empty() {
                let dots = self.more[row].iter().flat_map(|four| four.to_array()).flat_map(f32::to_le_bytes).collect();
                all.push(([0, 2 + row], [self.more[row].len() * 4, 1], dots));
            }
        }
        for square in 0..self.map.changed.len() {
            if std::mem::take(&mut self.map.changed[square]) {
                let (x, y) = Map::corner(square);
                let mut dots = Vec::with_capacity(SQUARE * SQUARE * 4);
                for row in y..y + SQUARE {
                    dots.extend_from_slice(self.map.dots[row * WIDE + x..][..SQUARE].as_flattened());
                }
                all.push(([x, y + HEAD], [SQUARE, SQUARE], dots));
            }
        }
        all
    }
}

impl Map {
    fn corner(square: usize) -> (usize, usize) {
        (square % SQUARES * SQUARE, square / SQUARES * SQUARE)
    }

    fn wipe(&mut self, square: usize) {
        let (x, y) = Self::corner(square);
        for row in y..y + SQUARE {
            self.dots[row * WIDE + x..][..SQUARE].fill([0; 4]);
        }
        self.changed[square] = true;
    }

    fn clear(&mut self, at: Vec2, reach: f32, much: f32, wet: f32, hot: f32, ragged: f32, now: f32) {
        // What was there lies round it, this much further out.
        const RIM: f32 = 1.45;
        let middle = (at - self.from) * self.finely - 0.5;
        let far = reach * self.finely;
        let (least, most) = (middle - far * RIM - 1.0, middle + far * RIM + 1.0);
        let end = WIDE as f32 - 1.0;
        if most.cmplt(Vec2::ZERO).any() || least.cmpgt(Vec2::splat(end)).any() {
            return;
        }
        let (least, most) = (least.clamp(Vec2::ZERO, Vec2::splat(end)), most.clamp(Vec2::ZERO, Vec2::splat(end)));
        let (from, to) = (least.as_uvec2(), most.as_uvec2());
        let mut changes = false;
        let (third, seventh) = (Vec2::from_angle(ragged), Vec2::from_angle(ragged * 2.3));
        // Further out than this nothing happens.
        let outside = (far * 1.22).max(0.5) * 1.4;
        for y in from.y..=to.y {
            for x in from.x..=to.x {
                let off = Vec2::new(x as f32, y as f32) - middle;
                let length = off.length();
                if length > outside {
                    continue;
                }
                // Longer and shorter by turns all the way round: the sines of three and of seven times the angle. As there may be
                // thousands of dots in a frame, they are made by multiplying, which turns a direction by another.
                let way = off / length.max(0.001);
                let thrice = way.rotate(way).rotate(way);
                let uneven = 1.0 + 0.13 * thrice.rotate(third).y + 0.09 * thrice.rotate(thrice).rotate(way).rotate(seventh).y;
                let share = length / (far * uneven).max(0.5);
                let dot = &mut self.dots[y as usize * WIDE + x as usize];
                let before = *dot;
                let level = |from: f32, to: f32| {
                    let t = ((from - share) / (from - to)).clamp(0.0, 1.0);
                    t * t * (3.0 - 2.0 * t)
                };
                let byte = |share: f32| (share.clamp(0.0, 1.0) * 255.0) as u8;
                let inside = level(1.08, 0.72);
                dot[0] = dot[0].max(byte(much * inside));
                dot[1] = dot[1].max(byte(wet * level(0.95, 0.45)));
                dot[2] = dot[2].max(byte(hot * level(0.7, 0.1)));
                let rim = (1.0 - ((share - 1.14) / 0.24).abs()).max(0.0);
                let was = f32::from(dot[3]) / 255.0 * (1.0 - much * inside);
                dot[3] = byte(was.max(rim * much * 0.9 * (1.0 - f32::from(dot[0]) / 255.0)));
                changes |= *dot != before;
            }
        }
        if !changes {
            return;
        }
        for y in from.y as usize / SQUARE..=to.y as usize / SQUARE {
            for x in from.x as usize / SQUARE..=to.x as usize / SQUARE {
                let square = y * SQUARES + x;
                self.changed[square] = true;
                self.marked.entry(square).or_insert(now);
            }
        }
    }

    /// Covers up what was cleared, a few squares at a time. `returns` is how many seconds all of it takes.
    fn fill_up(&mut self, now: f32, returns: f32) {
        if self.marked.is_empty() {
            return;
        }
        // One step of a byte, and what dries and cools faster goes more than one.
        let step = returns / 255.0;
        let mut all: Vec<usize> = self.marked.keys().copied().collect();
        all.sort_unstable();
        let start = all.partition_point(|square| *square < self.next);
        all.rotate_left(start);
        for square in all.into_iter().take(FILLS) {
            self.next = square + 1;
            let last = self.marked.get_mut(&square).expect("it is one of them");
            let steps = ((now - *last) / step).floor();
            if steps < 1.0 {
                continue;
            }
            *last += steps * step;
            let goes = [1.0, 2.5, 20.0, 1.0].map(|times| (steps * times).min(255.0) as u8);
            let (x, y) = Self::corner(square);
            let mut left = false;
            for row in y..y + SQUARE {
                for dot in &mut self.dots[row * WIDE + x..][..SQUARE] {
                    for (share, goes) in dot.iter_mut().zip(goes) {
                        *share = share.saturating_sub(goes);
                        left |= *share > 0;
                    }
                }
            }
            self.changed[square] = true;
            if !left {
                self.marked.remove(&square);
            }
        }
    }
}

/// Lets the ground be covered again.
fn settle(time: Res<Time>, mut mantle: ResMut<Mantle>) {
    let mantle = mantle.bypass_change_detection();
    mantle.now += time.delta_secs();
    if mantle.lays.has_a_map() {
        mantle.map.fill_up(mantle.now, mantle.lays.returns);
    }
}

/// What has changed leaves for the other world, and waits there until the picture exists. That one may only look at this one, so
/// a lock lets it take all of it without a copy.
#[derive(Resource, Default)]
struct Leaves(Mutex<Vec<Square>>);

fn hand_over(mut mantle: ResMut<Mantle>, mut leaves: ResMut<Leaves>) {
    let changes = mantle.bypass_change_detection().changes();
    leaves.0.get_mut().expect("nobody fails with it in hand").extend(changes);
}

fn take_over(mantle: Extract<Res<Mantle>>, leaves: Extract<Res<Leaves>>, mut sent: ResMut<Sent>) {
    sent.0 = Some(mantle.image.id());
    sent.1.append(&mut leaves.0.lock().expect("nobody fails with it in hand"));
}

fn send(mut sent: ResMut<Sent>, images: Res<RenderAssets<GpuImage>>, queue: Res<RenderQueue>) {
    let Some(image) = sent.0.and_then(|image| images.get(image)) else { return };
    for ([x, y], [wide, high], dots) in std::mem::take(&mut sent.1) {
        let to = TexelCopyTextureInfo {
            texture: &image.texture,
            mip_level: 0,
            origin: Origin3d { x: x as u32, y: y as u32, z: 0 },
            aspect: TextureAspect::All,
        };
        let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(wide as u32 * 4), rows_per_image: Some(high as u32) };
        let size = Extent3d { width: wide as u32, height: high as u32, depth_or_array_layers: 1 };
        queue.write_texture(to, &dots, layout, size);
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Mantle>().init_resource::<Leaves>().add_systems(PostUpdate, (settle, hand_over).chain());
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .init_resource::<Sent>()
            .add_systems(ExtractSchedule, take_over)
            .add_systems(Render, send.in_set(RenderSystems::PrepareResources));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snowed_in() -> Mantle {
        let mut mantle = Mantle::with(Handle::default());
        mantle.go_to(Lays::SNOW, 1_000.0);
        mantle.changes();
        mantle
    }

    fn cleared(mantle: &Mantle, at: Vec2) -> [u8; 4] {
        let dot = ((at - mantle.map.from) * mantle.map.finely).as_uvec2();
        mantle.map.dots[dot.y as usize * WIDE + dot.x as usize]
    }

    #[test]
    fn a_blast_clears_the_ground_and_heaps_what_was_there_round_it() {
        let mut mantle = snowed_in();
        mantle.clear(Vec3::new(40.0, 0.0, -300.0), 10.0, 1.0, 0.8);
        let [gone, wet, hot, piled] = cleared(&mantle, Vec2::new(40.0, -300.0));
        assert!(gone > 240 && wet > 190 && hot > 190 && piled == 0, "{gone} {wet} {hot} {piled}");
        let rim = (0..40).map(|way| cleared(&mantle, Vec2::new(40.0, -300.0) + Vec2::from_angle(way as f32) * 11.4)[3]).max();
        assert!(rim > Some(120), "{rim:?}");
        assert_eq!(cleared(&mantle, Vec2::new(40.0, -280.0)), [0; 4]);
    }

    #[test]
    fn only_what_changed_is_sent_and_the_edge_of_the_map_is_no_trouble() {
        let mut mantle = snowed_in();
        assert!(mantle.changes().is_empty());
        mantle.clear(Vec3::new(3.0, 0.0, 3.0), 5.0, 1.0, 0.0);
        let sent = mantle.changes().len();
        assert!((1..=4).contains(&sent), "{sent}");
        for at in [1_003.9, 1_010.0, 5_000.0, -1_004.0] {
            mantle.clear(Vec3::new(at, 0.0, -at), 12.0, 1.0, 1.0);
        }
        // High over the ground nothing is cleared.
        mantle.changes();
        mantle.clear(Vec3::new(0.0, 30.0, 0.0), 12.0, 1.0, 1.0);
        assert!(mantle.changes().is_empty());
    }

    #[test]
    fn what_was_cleared_is_covered_again_in_time_and_then_forgotten() {
        let mut mantle = snowed_in();
        mantle.clear(Vec3::ZERO, 8.0, 1.0, 1.0);
        for _ in 0..(Lays::SNOW.returns * 0.5) as u32 {
            mantle.now += 1.0;
            mantle.map.fill_up(mantle.now, mantle.lays.returns);
        }
        let half = cleared(&mantle, Vec2::ZERO)[0];
        assert!((110..150).contains(&half), "{half}");
        for _ in 0..(Lays::SNOW.returns * 0.6) as u32 {
            mantle.now += 1.0;
            mantle.map.fill_up(mantle.now, mantle.lays.returns);
        }
        assert!(mantle.map.marked.is_empty());
        assert_eq!(cleared(&mantle, Vec2::ZERO), [0; 4]);
    }

    #[test]
    fn the_shader_and_this_agree_on_where_things_are() {
        let shader = include_str!("../../mech-paints/assets/shaders/mantle.wesl");
        assert!(shader.contains(&format!("const HEAD: i32 = {HEAD};")));
        assert!(shader.contains("const PARTS: i32 = 1;"));
        // The frame of the map is the third group of four numbers there.
        assert!(shader.contains("let frame = told(slot, 2);"));
        assert_eq!(snowed_in().told()[8..], snowed_in().frame().to_array());
    }
}
