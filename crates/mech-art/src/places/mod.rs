//! What each place to fight in looks like: its ground, its scenery, its sky and its light. Where
//! the solid blocks stand is up to the simulation, which hands them over as [`Block`]s.

pub mod black_hole;
pub mod bulkhead;
pub mod candlemas;
pub mod cantonment;
pub mod cape;
pub mod drift;
pub mod drum;
pub mod evening;
pub mod fireball;
mod firestorm;
pub mod forge;
pub mod frozen_sea;
pub mod gates;
pub mod glacier;
pub mod gravamen;
pub mod halyard;
pub mod headlong;
pub mod hearthside;
pub mod karman;
pub mod keelrest;
mod moorings;
pub mod outskirts;
pub mod reentry;
pub mod refinery;
pub mod shipfall;
pub mod spaceport;
mod swell;
pub mod tether;
pub mod umbra;

use crate::colony;
use crate::heavens::HeavensMaterial;
use crate::models::Workshop;
use crate::sky::{self, EarthMaterial, SkyImages};
use crate::surfaces::{FrostMaterial, Kind, Textures};
use bevy::{
    ecs::system::SystemParam,
    gltf::Gltf,
    light::{GeneratedEnvironmentMapLight, Skybox},
    mesh::MeshTag,
    prelude::*,
};
pub use mech_paints::steam::SteamMaterial;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    /// A stretch of a space colony's rim, with Earth beside it.
    #[default]
    Colony,
    /// A warship that broke its back on an ice moon under a ringed giant.
    Shipfall,
    /// The back of a starship at full speed.
    Headlong,
    /// A city inside a turning colony, with a hole torn in the hull under it.
    Drum,
    /// A refinery on stilts over the storms of a giant planet.
    Refinery,
    /// A glacier split by crevasses, in the dusk under an aurora.
    Glacier,
    /// A foundry on a platform beside a red star.
    Forge,
    /// A flooded plain at sunset, round the foot of a cable to orbit.
    Tether,
    /// An open sea that froze in a storm, under a black hole.
    FrozenSea,
    /// A field of wrecks in orbit, with no ground at all.
    Drift,
    /// A fortress on a coast, and the open sea in front of it.
    Cape,
    /// A fortress ship that is falling to Earth.
    Gravamen,
    /// The halls of a ship that burns.
    Candlemas,
    /// The end of the drum city, whose wall is broken open.
    Bulkhead,
    /// A rocket on its launch site in a desert, and all the way up from there.
    Spaceport,
    /// The outskirts of a city, and the fortress that walks through them.
    Outskirts,
    /// One arm of a space station, and the rest of that beyond its neck.
    Halyard,
    /// A dead fleet on the night side of a planet, and the cannon that killed it.
    Umbra,
    /// A garrison on a plain in winter, and all the way down to it from orbit.
    Cantonment,
    /// The edge of space over a planet at night, and the fire that two mechs make of its air.
    Karman,
    /// The tether, with a war that has come to the foot of its cable.
    Moorings,
    /// A city that is snowed in, and the bunker that drinks its heat.
    Hearthside,
    /// A harbour for submarines on the floor of a sea.
    Keelrest,
}

impl Place {
    /// Starts loading what only this place needs: its file of models, and its pictures.
    pub fn own(self, assets: &AssetServer) -> Own {
        if self == Self::Bulkhead {
            // Its city is the drum's.
            let city = Self::Drum.own(assets);
            let end = assets.load(format!("{}/models/bulkhead.glb", crate::ROOT));
            return Own { models: city.models.into_iter().chain([end]).collect(), ..city };
        }
        if self == Self::Moorings {
            let harbour = Self::Tether.own(assets);
            let war = assets.load(format!("{}/models/moorings.glb", crate::ROOT));
            return Own { models: harbour.models.into_iter().chain([war]).collect(), ..harbour };
        }
        if self == Self::Umbra {
            // Its wrecks are those of the Drift.
            let fleet = Self::Drift.own(assets);
            let cannon = assets.load(format!("{}/models/umbra.glb", crate::ROOT));
            return Own { models: fleet.models.into_iter().chain([cannon]).collect(), ..fleet };
        }
        if self == Self::Hearthside {
            // Its houses are those of the other cities.
            let files = ["outskirts.glb", "hearthside.glb"].map(|file| assets.load(format!("{}/models/{file}", crate::ROOT)));
            let pictures = hearthside::PICTURES.iter().map(|&(name, kind)| (name, kind.load(assets, name))).collect();
            return Own { models: files.into(), pictures };
        }
        // What of the fortress is taken apart has a file of its own.
        let more = (self == Self::Cape).then_some("keep.glb");
        let (models, pictures): (_, &[Picture]) = match self {
            Self::Colony => (None, &[]),
            Self::Shipfall => (Some("shipfall.glb"), &[]),
            Self::Headlong => (Some("headlong.glb"), &[]),
            Self::Drum => (Some("drum.glb"), &drum::PICTURES),
            Self::Refinery => (Some("refinery.glb"), &[("cloud_sky.jpg", Kind::Color), ("cloud_sea.png", Kind::Numbers)]),
            Self::Glacier => (None, &[]),
            Self::Forge => (Some("forge.glb"), &forge::PICTURES),
            Self::Tether => (Some("tether.glb"), &tether::PICTURES),
            Self::FrozenSea => (None, frozen_sea::PICTURES),
            Self::Drift => (Some("drift.glb"), &drift::PICTURES),
            Self::Cape => (Some("cape.glb"), &cape::PICTURES),
            Self::Gravamen => (Some("gravamen.glb"), &gravamen::PICTURES),
            Self::Candlemas => (Some("candlemas.glb"), &candlemas::PICTURES),
            Self::Bulkhead | Self::Umbra | Self::Moorings | Self::Hearthside => unreachable!("they have two files of models"),
            Self::Spaceport => (Some("spaceport.glb"), &spaceport::PICTURES),
            Self::Outskirts => (Some("outskirts.glb"), &outskirts::PICTURES),
            Self::Halyard => (Some("halyard.glb"), &halyard::PICTURES),
            Self::Cantonment => (Some("cantonment.glb"), &cantonment::PICTURES),
            Self::Keelrest => (Some("keelrest.glb"), &keelrest::PICTURES),
            // What is left of that ship.
            Self::Karman => (Some("gravamen.glb"), &karman::PICTURES),
        };
        Own {
            models: models.into_iter().chain(more).map(|file| assets.load(format!("{}/models/{file}", crate::ROOT))).collect(),
            pictures: pictures.iter().map(|&(name, kind)| (name, kind.load(assets, name))).collect(),
        }
    }

    /// Toward the sun.
    pub fn sun(self) -> Vec3 {
        match self {
            Self::Colony => sky::sun(),
            Self::Shipfall => shipfall::sun(),
            Self::Headlong => headlong::sun(),
            Self::Drum => drum::sun(),
            Self::Refinery => refinery::sun(),
            Self::Glacier => glacier::sun(),
            Self::Forge => forge::sun(),
            Self::Tether | Self::Moorings => tether::sun(),
            Self::FrozenSea => frozen_sea::sun(),
            Self::Drift => drift::sun(),
            Self::Cape => cape::sun(),
            Self::Gravamen => gravamen::sun(),
            Self::Candlemas => candlemas::sun(),
            Self::Bulkhead => drum::sun(),
            Self::Spaceport => spaceport::sun(),
            Self::Outskirts => outskirts::sun(),
            Self::Halyard => halyard::sun(),
            Self::Umbra => umbra::sun(),
            Self::Cantonment => cantonment::sun(),
            Self::Karman => karman::sun(),
            Self::Hearthside => hearthside::sun(),
            Self::Keelrest => keelrest::sun(),
        }
    }
}

/// A place's own material for one of the names in its models, if it has one. The colony's paints
/// are there as well, and are in `surfaces.rs`.
pub(crate) fn paint(name: &str, textures: &Textures) -> Option<StandardMaterial> {
    // Another place may have the same names in its models, and means the paints in `surfaces.rs`.
    if textures.has(&outskirts::PICTURES) {
        outskirts::paint(name, textures)
    } else if textures.has(&halyard::PICTURES) {
        // The wreckage in the last duel is that of the fortress ship, under the same night.
        halyard::paint(name, textures).or_else(|| gravamen::paint(name, textures))
    } else if textures.has(&hearthside::PICTURES) {
        // Before the next one, whose pictures it has as well.
        hearthside::paint(name, textures)
    } else if textures.has(&drum::PICTURES) {
        drum::paint(name, textures)
    } else if textures.has(&forge::PICTURES) {
        forge::paint(name, textures)
    } else if textures.has(&drift::PICTURES) {
        drift::paint(name, textures)
    } else if textures.has(&cape::PICTURES) {
        cape::paint(name, textures)
    } else if textures.has(&cantonment::PICTURES) {
        // Before the next one, whose pictures it has as well.
        cantonment::paint(name, textures)
    } else if textures.has(&spaceport::PICTURES) {
        // Before the next one, whose picture it has as well.
        spaceport::paint(name, textures)
    } else if textures.has(&gravamen::PICTURES) {
        gravamen::paint(name, textures)
    } else if textures.has(&candlemas::PICTURES) {
        candlemas::paint(name, textures)
    } else if textures.has(&tether::PICTURES) {
        moorings::paint(name, textures)
    } else if textures.has(&keelrest::PICTURES) {
        // After all others, some of which have that picture as well.
        keelrest::paint(name, textures)
    } else {
        headlong::paint(name, textures)
    }
}

/// The name of a picture in `assets/textures`, and what is in it.
pub type Picture = (&'static str, Kind);

/// What is loaded for one place alone.
#[derive(Default)]
pub struct Own {
    pub models: Vec<Handle<Gltf>>,
    /// Read them by name with [`Textures::own`].
    pub pictures: Vec<(&'static str, Handle<Image>)>,
}

/// All that the simulation has put in a place.
#[derive(Clone, Debug, Default)]
pub struct Arena {
    /// How far play goes from the middle.
    pub half: f32,
    pub blocks: Vec<Block>,
    pub vents: Vec<Vent>,
    pub lanes: Vec<Lane>,
    pub breach: Option<Breach>,
    /// How high the storm clouds reach, where there are any instead of a ground.
    pub storm: Option<f32>,
    pub melts: Vec<forge::Melt>,
    /// How high play goes.
    pub high: f32,
    /// The wrecks of open space. Those that float level have their blocks in `blocks` as well.
    pub hulks: Vec<drift::Hulk>,
    /// What a ship that breaks up is made of.
    pub sections: Vec<gravamen::Section>,
    /// The fires of its drives.
    pub plumes: Vec<gravamen::Plume>,
    /// The ship that burns, if this is one.
    pub ship: Option<candlemas::Ship>,
    /// Tops of buildings that come off.
    pub tops: Vec<Block>,
    /// The feet of what holds the machine in a wall's hole, and of what keeps the doors from closing.
    pub anchors: Vec<Vec3>,
    pub rams: Vec<Vec3>,
    /// The lines that a blade can cut along.
    pub seams: Vec<halyard::Seam>,
    /// The picture of what was swept off the ground, and where that is in it: see mantle.rs.
    pub swept: (Handle<Image>, Vec4),
}

/// Something solid that the simulation has put in the arena.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub min: Vec3,
    pub max: Vec3,
    pub ice: bool,
}

impl Block {
    pub fn size(&self) -> Vec3 {
        self.max - self.min
    }

    /// Where its model stands. The far half of an arena is the near half turned half way round.
    pub fn stand(&self) -> Transform {
        let foot = ((self.min + self.max) / 2.0).with_y(self.min.y);
        let far = if foot.z.abs() < 0.01 { foot.x < 0.0 } else { foot.z < 0.0 };
        Transform::from_translation(foot).with_rotation(Quat::from_rotation_y(if far { std::f32::consts::PI } else { 0.0 }))
    }
}

/// A crack that blows steam: where it is, how wide it is and how high the steam goes.
#[derive(Clone, Copy, Debug)]
pub struct Vent {
    pub at: Vec3,
    pub radius: f32,
    pub height: f32,
}

/// A strip of deck that carries a mech along: two of its corners, and how fast it goes to +z.
#[derive(Clone, Copy, Debug)]
pub struct Lane {
    pub min: Vec2,
    pub max: Vec2,
    pub flow: f32,
}

/// A hole in the ground that pulls in the air, and what is in it.
#[derive(Clone, Copy, Debug)]
pub struct Breach {
    pub at: Vec3,
    pub radius: f32,
}

/// A vent's column of steam. The game says how hard it blows.
#[derive(Component)]
pub struct Column {
    /// Its place in the list of vents.
    pub vent: usize,
    /// From 0 to 1.
    pub force: f32,
}

/// What a camera needs to see a place the way it is meant to look.
#[derive(Resource, Clone)]
pub struct Backdrop {
    /// Stars all round. Places with a sky of their own have none.
    pub stars: Option<Skybox>,
    pub light: GeneratedEnvironmentMapLight,
    /// How things fade with distance. Without air they don't.
    pub haze: Option<DistanceFog>,
}

impl Backdrop {
    /// Dresses a camera for the place.
    pub fn dress(&self, camera: &mut EntityCommands) {
        undress(camera);
        camera.insert(self.light.clone());
        if let Some(stars) = &self.stars {
            camera.insert(stars.clone());
        }
        if let Some(haze) = &self.haze {
            camera.insert(haze.clone());
        }
    }
}

/// Takes away all that [`Backdrop::dress`] may have given a camera.
pub fn undress(camera: &mut EntityCommands) {
    camera.remove::<(Skybox, GeneratedEnvironmentMapLight, bevy::light::EnvironmentMapLight, DistanceFog)>();
}

/// Everything that building a place takes.
#[derive(SystemParam)]
pub struct Scenery<'w> {
    pub workshop: Workshop<'w>,
    pub sky: Res<'w, SkyImages>,
    earth: ResMut<'w, Assets<EarthMaterial>>,
    heavens: ResMut<'w, Assets<HeavensMaterial>>,
    frost: ResMut<'w, Assets<FrostMaterial>>,
    steam: ResMut<'w, Assets<SteamMaterial>>,
    rush: ResMut<'w, Assets<headlong::RushMaterial>>,
    streaks: ResMut<'w, Assets<headlong::StreakMaterial>>,
    tracks: ResMut<'w, Assets<headlong::TrackMaterial>>,
    drums: ResMut<'w, Assets<drum::DrumMaterial>>,
    gales: ResMut<'w, Assets<drum::GaleMaterial>>,
    gusts: ResMut<'w, Assets<bulkhead::GustMaterial>>,
    clouds: ResMut<'w, Assets<refinery::CloudMaterial>>,
    dusk: ResMut<'w, Assets<glacier::DuskMaterial>>,
    star: ResMut<'w, Assets<forge::StarMaterial>>,
    heat: ResMut<'w, Assets<forge::HeatMaterial>>,
    tether: ResMut<'w, Assets<tether::TetherMaterial>>,
    hole: ResMut<'w, Assets<black_hole::HoleMaterial>>,
    sea: ResMut<'w, Assets<frozen_sea::SeaMaterial>>,
    orbit: ResMut<'w, Assets<drift::OrbitMaterial>>,
    cape: ResMut<'w, Assets<cape::CapeMaterial>>,
    descent: ResMut<'w, Assets<gravamen::DescentMaterial>>,
    night: ResMut<'w, Assets<halyard::NightMaterial>>,
    fall: ResMut<'w, Assets<karman::FallMaterial>>,
    rend: ResMut<'w, Assets<halyard::RendMaterial>>,
    dark: ResMut<'w, Assets<umbra::DarkMaterial>>,
    flood: ResMut<'w, Assets<umbra::FloodMaterial>>,
    ascent: ResMut<'w, Assets<spaceport::AscentMaterial>>,
    plunge: ResMut<'w, Assets<cantonment::PlungeMaterial>>,
    plasma: ResMut<'w, Assets<gravamen::PlasmaMaterial>>,
    fireball: ResMut<'w, Assets<fireball::FireballMaterial>>,
    scorches: ResMut<'w, Assets<reentry::ScorchMaterial>>,
    wakes: ResMut<'w, Assets<reentry::WakeMaterial>>,
    blaze: ResMut<'w, Assets<candlemas::BlazeMaterial>>,
    snow: ResMut<'w, Assets<hearthside::SnowMaterial>>,
    flurries: ResMut<'w, Assets<hearthside::FlurryMaterial>>,
    squall: ResMut<'w, Assets<hearthside::SquallMaterial>>,
    shields: ResMut<'w, Assets<hearthside::ShieldMaterial>>,
    seabed: ResMut<'w, Assets<keelrest::SeabedMaterial>>,
    motes: ResMut<'w, Assets<keelrest::MotesMaterial>>,
    shafts: ResMut<'w, Assets<keelrest::ShaftMaterial>>,
    fathoms: ResMut<'w, Assets<keelrest::FathomsMaterial>>,
    pens: ResMut<'w, Assets<keelrest::PensMaterial>>,
    pub images: ResMut<'w, Assets<Image>>,
}

impl Scenery<'_> {
    /// Builds a place under `parent`. Its [`Backdrop`] is a resource from then on.
    pub fn raise(&mut self, commands: &mut Commands, parent: Entity, place: Place, arena: &Arena) {
        let Arena { half, blocks, vents, lanes, storm, breach, melts, high, hulks, .. } = arena;
        let half = *half;
        let backdrop = match place {
            Place::Colony => {
                sky::spawn(commands, parent, &self.sky, &mut self.workshop.meshes, &mut self.earth);
                self.workshop.colony(commands, parent, colony::surroundings(half));
                self.workshop.arena(commands, parent, blocks.iter().map(|block| (block.min, block.max)));
                let (stars, light) = self.sky.camera();
                Backdrop { stars: Some(stars), light, haze: None }
            }
            Place::Shipfall => shipfall::raise(self, commands, parent, half, blocks, vents),
            Place::Headlong => headlong::raise(self, commands, parent, half, blocks, lanes),
            Place::Drum => drum::raise(self, commands, parent, blocks, breach.as_ref()),
            Place::Refinery => refinery::raise(self, commands, parent, half, blocks, storm.unwrap_or_default()),
            Place::Glacier => glacier::raise(self, commands, parent, arena),
            Place::Forge => forge::raise(self, commands, parent, half, blocks, melts),
            Place::Tether | Place::Moorings => tether::raise(self, commands, parent, half, blocks),
            Place::FrozenSea => frozen_sea::raise(self, commands, parent, arena),
            Place::Drift => drift::raise(self, commands, parent, half, *high, hulks),
            Place::Cape => cape::raise(self, commands, parent, blocks),
            Place::Gravamen => gravamen::raise(self, commands, parent, arena),
            Place::Candlemas => candlemas::raise(self, commands, parent, arena),
            Place::Bulkhead => bulkhead::raise(self, commands, parent, arena),
            Place::Spaceport => spaceport::raise(self, commands, parent, arena),
            Place::Outskirts => outskirts::raise(self, commands, parent, blocks),
            Place::Halyard => halyard::raise(self, commands, parent, arena),
            Place::Umbra => umbra::raise(self, commands, parent, hulks),
            Place::Cantonment => cantonment::raise(self, commands, parent, arena),
            Place::Karman => karman::raise(self, commands, parent, arena),
            Place::Hearthside => hearthside::raise(self, commands, parent, arena),
            Place::Keelrest => keelrest::raise(self, commands, parent, arena),
        };
        commands.insert_resource(backdrop);
    }
}

/// Turns the columns of steam to the camera and tells their shader how hard they blow.
pub fn blow(
    camera: Single<&Transform, crate::voyage::Main>,
    mut columns: Query<(&Column, &mut Transform, &mut MeshTag, &mut Visibility), Without<Camera3d>>,
) {
    for (column, mut place, mut tag, mut visibility) in &mut columns {
        visibility.set_if_neq(if column.force > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
        if column.force > 0.0 {
            let away = camera.translation - place.translation;
            place.rotation = Quat::from_rotation_y(away.x.atan2(away.z));
            tag.value = (column.force.min(1.0) * 1023.0) as u32;
        }
    }
}
