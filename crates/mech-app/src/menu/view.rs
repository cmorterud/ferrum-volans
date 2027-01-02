//! What there is to see behind the menu: the player's mech up close, or the whole of a place from
//! high up. The camera flies from one to the other. While a place is still being put up, a picture
//! of it stands in, taken from where the camera is going to be.

use super::{Menu, Page};
use crate::Draw;
use crate::camera::ChaseCamera;
use crate::campaign;
use crate::editor::{self, Stage};
use crate::scene::Sky;
use crate::sim::{Fight, Sim, vec3};
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use mech_sim::{MissionKind, Place};

/// How a place is shown in the menu. The places themselves are in `mech-sim/src/places` and
/// `mech-art/src/places`.
pub struct Showing {
    pub name: &'static str,
    pub about: &'static str,
    /// Where all of it is seen from, and what is in the middle of the view.
    pub from: Vec3,
    pub to: Vec3,
    /// That view as a picture, and a small one for its card. `--tour` takes them.
    picture: &'static [u8],
    card: &'static [u8],
}

pub fn showing(place: Place) -> Showing {
    match place {
        Place::Colony => Showing {
            name: "Colony",
            about: "Streets, rooftops and a bridge on the outside of a space colony, with Earth beside it.",
            from: Vec3::new(-150.0, 120.0, 640.0),
            to: Vec3::new(60.0, 60.0, 0.0),
            picture: include_bytes!("../../assets/places/colony.jpg"),
            card: include_bytes!("../../assets/places/colony-card.jpg"),
        },
        Place::Hearthside => Showing {
            name: "Hearthside",
            about: "A city snowed in to the first floor, in a storm that never stops, and the bunker that drinks its heat.",
            from: Vec3::new(-34.0, 46.0, 640.0),
            to: Vec3::new(0.0, 42.0, 300.0),
            picture: include_bytes!("../../assets/places/hearthside.jpg"),
            card: include_bytes!("../../assets/places/hearthside-card.jpg"),
        },
        Place::Keelrest => Showing {
            name: "Keelrest",
            about: "A harbour for submarines on the floor of a sea, with its lamps still lit, and the last of its boats, which nobody called home.",
            from: Vec3::new(-96.0, 34.0, -250.0),
            to: Vec3::new(60.0, 60.0, -560.0),
            picture: include_bytes!("../../assets/places/keelrest.jpg"),
            card: include_bytes!("../../assets/places/keelrest-card.jpg"),
        },
        Place::Refinery => Showing {
            name: "Refinery",
            about: "Decks on stilts over the storms of a giant planet. Whoever falls into the clouds is struck by lightning and thrown back up.",
            from: Vec3::new(-640.0, 330.0, 880.0),
            to: Vec3::new(60.0, 170.0, 0.0),
            picture: include_bytes!("../../assets/places/refinery.jpg"),
            card: include_bytes!("../../assets/places/refinery-card.jpg"),
        },
        Place::FrozenSea => Showing {
            name: "Frozen sea",
            about: "Open ice, a few great waves that froze as they broke, and a black hole pulling a star apart. Made for duels.",
            from: Vec3::new(-150.0, 74.0, 700.0),
            to: Vec3::new(-60.0, 150.0, 0.0),
            picture: include_bytes!("../../assets/places/frozen-sea.jpg"),
            card: include_bytes!("../../assets/places/frozen-sea-card.jpg"),
        },
        Place::Shipfall => Showing {
            name: "Shipfall",
            about: "A warship 1.4 km long that broke its back on an ice moon. Steam vents throw up any mech that stands in them.",
            from: Vec3::new(560.0, 280.0, 760.0),
            to: Vec3::new(180.0, 110.0, 0.0),
            picture: include_bytes!("../../assets/places/shipfall.jpg"),
            card: include_bytes!("../../assets/places/shipfall-card.jpg"),
        },
        Place::Headlong => Showing {
            name: "Headlong",
            about: "The back of a starship at full speed, with the stars racing by. Cargo tracks carry a mech along the hull.",
            from: Vec3::new(-330.0, 210.0, 900.0),
            to: Vec3::new(60.0, 60.0, 0.0),
            picture: include_bytes!("../../assets/places/headlong.jpg"),
            card: include_bytes!("../../assets/places/headlong-card.jpg"),
        },
        Place::Drum => Showing {
            name: "Drum city",
            about: "A city inside a turning colony, with land overhead. When the hole in the hull opens, it drags in whatever flies.",
            from: Vec3::new(-100.0, 230.0, 700.0),
            to: Vec3::new(120.0, 370.0, -200.0),
            picture: include_bytes!("../../assets/places/drum.jpg"),
            card: include_bytes!("../../assets/places/drum-card.jpg"),
        },
        Place::Glacier => Showing {
            name: "Glacier",
            about: "Crevasses 56 m deep under an endless dusk, and thin ice over many of them. Keep moving, or it gives way.",
            from: Vec3::new(240.0, 140.0, 610.0),
            to: Vec3::new(-105.0, 88.0, -90.0),
            picture: include_bytes!("../../assets/places/glacier.jpg"),
            card: include_bytes!("../../assets/places/glacier-card.jpg"),
        },
        Place::Forge => Showing {
            name: "Star Forge",
            about: "A foundry beside a red star. Molten channels burn any mech that stands in them, and each pour sends a wave of fire down them.",
            from: Vec3::new(-250.0, 250.0, 780.0),
            to: Vec3::new(30.0, 90.0, 0.0),
            picture: include_bytes!("../../assets/places/forge.jpg"),
            card: include_bytes!("../../assets/places/forge-card.jpg"),
        },
        Place::Tether => Showing {
            name: "The Tether",
            about: "A flooded plain under a cable to orbit. When the foot of it lights up, get off the water: a surge runs out over it.",
            from: Vec3::new(300.0, 96.0, 800.0),
            to: Vec3::new(30.0, 120.0, 0.0),
            picture: include_bytes!("../../assets/places/tether.jpg"),
            card: include_bytes!("../../assets/places/tether-card.jpg"),
        },
        Place::Drift => Showing {
            name: "The Drift",
            about: "What is left of a fleet and its harbour, adrift over a green planet. There is no ground: everybody floats, and flying costs nothing.",
            from: Vec3::new(-330.0, 560.0, 860.0),
            to: Vec3::new(20.0, 330.0, 0.0),
            picture: include_bytes!("../../assets/places/drift.jpg"),
            card: include_bytes!("../../assets/places/drift-card.jpg"),
        },
        Place::Cape => Showing {
            name: "The Cape",
            about: "A fortress in a bay between cliffs, under a storm.",
            from: Vec3::new(-560.0, 96.0, -4_180.0),
            to: Vec3::new(20.0, 250.0, -5_800.0),
            picture: include_bytes!("../../assets/places/cape.jpg"),
            card: include_bytes!("../../assets/places/cape-card.jpg"),
        },
        Place::Gravamen => Showing {
            name: "The Gravamen",
            about: "A fortress ship nine kilometres long, on its way down to Earth.",
            from: Vec3::new(-2_750.0, 2_500.0, 6_900.0),
            to: Vec3::new(-150.0, 1_000.0, 900.0),
            picture: include_bytes!("../../assets/places/gravamen.jpg"),
            card: include_bytes!("../../assets/places/gravamen-card.jpg"),
        },
        Place::Candlemas => Showing {
            name: "The Candlemas",
            about: "The halls of a great ship, on fire from the stern to the bow.",
            from: Vec3::new(54.0, 30.0, -448.0),
            to: Vec3::new(-14.0, 74.0, -840.0),
            picture: include_bytes!("../../assets/places/candlemas.jpg"),
            card: include_bytes!("../../assets/places/candlemas-card.jpg"),
        },
        Place::Bulkhead => Showing {
            name: "The Bulkhead",
            about: "The end of a colony, with its wall torn open.",
            from: Vec3::new(-150.0, 120.0, -90.0),
            to: Vec3::new(20.0, 235.0, -800.0),
            picture: include_bytes!("../../assets/places/bulkhead.jpg"),
            card: include_bytes!("../../assets/places/bulkhead-card.jpg"),
        },
        Place::Spaceport => Showing {
            name: "The Bellwether",
            about: "A rocket more than a kilometre tall, on its pad in the desert before sunrise.",
            from: Vec3::new(882.0, 84.0, 1_222.0),
            to: Vec3::new(130.0, 440.0, 0.0),
            picture: include_bytes!("../../assets/places/spaceport.jpg"),
            card: include_bytes!("../../assets/places/spaceport-card.jpg"),
        },
        Place::Outskirts => Showing {
            name: "The Outskirts",
            about: "The edge of a city at dawn, and a fortress as tall as its towers that walks in over the houses.",
            from: Vec3::new(-232.0, 62.0, 610.0),
            to: Vec3::new(-225.0, 268.0, -760.0),
            picture: include_bytes!("../../assets/places/outskirts.jpg"),
            card: include_bytes!("../../assets/places/outskirts-card.jpg"),
        },
        Place::Halyard => Showing {
            name: "The Halyard",
            about: "One arm of a space station, almost four kilometres of it, over the night side of a planet.",
            from: Vec3::new(-1_500.0, 2_300.0, 3_600.0),
            to: Vec3::new(-60.0, 1_470.0, 300.0),
            picture: include_bytes!("../../assets/places/halyard.jpg"),
            card: include_bytes!("../../assets/places/halyard-card.jpg"),
        },
        Place::Umbra => Showing {
            name: "The Gnomon",
            about: "A dead fleet on the night side of a planet, and the cannon that killed it.",
            from: Vec3::new(-620.0, 1_330.0, 3_900.0),
            to: Vec3::new(60.0, 860.0, -700.0),
            picture: include_bytes!("../../assets/places/umbra.jpg"),
            card: include_bytes!("../../assets/places/umbra-card.jpg"),
        },
        Place::Cantonment => Showing {
            name: "The Cantonment",
            about: "A garrison on a plain in winter, asleep an hour before sunrise, and a carrier on its pad.",
            from: Vec3::new(330.0, 120.0, 430.0),
            to: Vec3::new(-40.0, 40.0, -420.0),
            picture: include_bytes!("../../assets/places/cantonment.jpg"),
            card: include_bytes!("../../assets/places/cantonment-card.jpg"),
        },
        Place::Karman => Showing {
            name: "The edge of space",
            about: "The wreckage of a fortress, falling into the air over the night side of a planet.",
            from: Vec3::new(860.0, 1_262.0, 510.0),
            to: Vec3::new(0.0, 1_165.0, 90.0),
            picture: include_bytes!("../../assets/places/karman.jpg"),
            card: include_bytes!("../../assets/places/karman-card.jpg"),
        },
        Place::Moorings => Showing {
            name: "The Moorings",
            about: "The foot of the cable to orbit, on the last evening that anybody holds it.",
            from: Vec3::new(-150.0, 20.0, 460.0),
            to: Vec3::new(-34.0, 236.0, 0.0),
            picture: include_bytes!("../../assets/places/moorings.jpg"),
            card: include_bytes!("../../assets/places/moorings-card.jpg"),
        },
    }
}

/// Every place there is a picture of: those to pick, in the same order, and then those that only missions go to.
pub const SHOWN: [Place; Place::ALL.len() + Place::OF_MISSIONS.len()] = {
    let mut all = [Place::Cape; Place::ALL.len() + Place::OF_MISSIONS.len()];
    let mut at = 0;
    while at < all.len() {
        all[at] = if at < Place::ALL.len() { Place::ALL[at] } else { Place::OF_MISSIONS[at - Place::ALL.len()] };
        at += 1;
    }
    all
};

/// What a mission is called, and what it is.
pub struct Briefing {
    pub name: &'static str,
    pub about: &'static str,
}

/// The same for whatever is on the campaign's page.
///
/// # Panics
/// If it is a fight whose place is to be picked.
pub fn briefing(fight: Fight) -> Briefing {
    match fight {
        Fight::Mission(kind) => mission(kind),
        Fight::Hunt(ace) => {
            let hunt = campaign::hunt(ace).expect("only those that are on the page are hunted");
            Briefing { name: hunt.name, about: hunt.about }
        }
        _ => unreachable!("not a part of the campaign"),
    }
}

fn mission(kind: MissionKind) -> Briefing {
    match kind {
        MissionKind::Freefall => Briefing {
            name: "Freefall",
            about: "Hundreds of shells fall from orbit on a base that is still asleep, and you are in one of them. Steer it through the flak and break out of it as late as you dare. Then wreck what is parked there before it wakes, and keep the carrier on the ground.",
        },
        MissionKind::Landfall => Briefing {
            name: "Landfall",
            about: "Eleven kilometres of open sea, flat out on the afterburner, and a fortress that sees you coming. Read the lines before they burn. Then put it in the dark, quarter by quarter, and bring its lighthouse down across it.",
        },
        MissionKind::Perigee => Briefing {
            name: "Perigee",
            about: "A fortress nine kilometres long is falling to Earth. Fly in between its two great engines and hit each one when its fire stops. Then the ship comes apart, and the only way out is through it. Get ahead of what is left, take the great cannon that waits there, and burn backwards in front of it while that charges. Let go when the sight is on its heart.",
        },
        MissionKind::Flashover => Briefing {
            name: "Flashover",
            about: "Marrow is on a ship that burns from the stern to the bow, and won't leave it without you. Nothing but blades, hall after hall, while the roof comes down. When a hall goes, get out of it before the fire does.",
        },
        MissionKind::Blowout => Briefing {
            name: "Blowout",
            about: "It is a quiet evening in a colony, until its wall breaks open and all of its air wants out. Cut the cables of the machine in the hole, face whoever sent it, and ride a falling tower into what holds the doors. Then get back in before they shut. Look up the wind: what it tears off comes past you.",
        },
        MissionKind::Liftoff => Briefing {
            name: "Liftoff",
            about: "The Bellwether has to get to orbit, and an army has come to keep it on the ground. Hold the pad until it lifts off. It leaves without you, so catch it on your afterburner, and fight on its decks all the way up while the boosters fall away under you. Then break the ship that blocks the way.",
        },
        MissionKind::Aftershock => Briefing {
            name: "Aftershock",
            about: "The Ostinato marches on a city, on six legs as long as skyscrapers are tall. Break three of them, and hide behind the towers when its main gun looks for you. Climb it while it tries to shake you off, throw Old Patience off the hatch, and drop in through the top. Put out its furnace, and get far away.",
        },
        MissionKind::Rearguard => Briefing {
            name: "Rearguard",
            about: "The last lifts are going up the cable, and an army comes over the water to cut it. Run at them with everybody who is left. Jump when the water lights up, blow up their crawlers with their own masts, bring towers down on their guns. Hold until everybody is up there. Then get on.",
        },
        MissionKind::Breakaway => Briefing {
            name: "Breakaway",
            about: "Anneke Twice holds a space station, and you have a blade. Get close to the lit line on its arm, and the hull pulls the blade in and you along: down its back, along its side, under its belly. Anneke flies ahead of you and strikes, so be ready to parry. Cut the four supports of the neck, and all of the arm breaks away with both of you on it. End it there, before the last of it goes.",
        },
        MissionKind::Umbra => Briefing {
            name: "Umbra",
            about: "A cannon more than a kilometre long keeps watch over the fleet it killed, and it still fires. Hide behind what is left of a ship, let the light go by, and run for the next one, because no wreck takes that twice. Then fly down its barrel, sit down at it, and see to it that it fires once more.",
        },
        MissionKind::Whiteout => Briefing {
            name: "Whiteout",
            about: "Hearthside is freezing, because a bunker that nobody switched off drinks its heat and makes a storm of it. Walk up the one warm street, past whatever sleeps under the snow. Bring the snow on the roofs down on those who get up. Then it is you and the shield, and only three shots count: one in the right place, one at the right moment, and one straight back into its light.",
        },
        MissionKind::Slackwater => Briefing {
            name: "Slackwater",
            about: "A thousand metres down, a submarine that nobody called home still hunts over its own harbour. Sink to the bottom and follow the lamps, between mines that hang over the road. When it calls out, stand behind a rock. No gun gets through its hull, but its own mines do: let one go as it passes over. Then its lamps go out.",
        },
        MissionKind::LastLight => Briefing {
            name: "Last Light",
            about: "Volans waits where the air begins, and the two of you fall into it. Hit hard while the needles are out: that is when Volans stands open. The further down, the more it burns, until it takes the guns off you both. Then there is only the blade.",
        },
    }
}

/// The picture's shape. The camera's lens is measured from top to bottom, so it fits any screen by its height.
pub const SHAPE: f32 = 16.0 / 9.0;

/// Degrees from top to bottom, for a whole place and for the mech.
const WIDE: f32 = 46.0;
const CLOSE: f32 = 34.0;
/// Where the mech is seen from, and what is in the middle of the view, from its feet. It stands to
/// the right, clear of the words.
const HERO: [Vec3; 2] = [Vec3::new(-9.0, 3.4, 33.0), Vec3::new(-6.6, 9.6, 0.0)];
/// Which way it faces, in radians from the way it starts a fight.
const FACING: f32 = 3.62;
/// Seconds the camera takes from one view to the other.
const FLIGHT: f32 = 1.5;
/// How far the camera drifts to and fro meanwhile, in radians, and how long that takes.
const DRIFT: [f32; 2] = [0.05, 26.0];

#[derive(Resource)]
pub struct Pictures {
    /// In the order of [`SHOWN`].
    pub places: Vec<[Handle<Image>; 2]>,
}

/// Where the camera is on its way: 0 is at the mech, and 1 is up above the place.
#[derive(Resource, Default)]
struct Flight {
    share: f32,
    /// Seconds the wide view has been drifting. It starts from where the picture was taken.
    adrift: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Flight>()
        .add_systems(First, set.run_if(super::on_stage.and_then(not(editor::open))))
        .add_systems(Update, look.in_set(Draw::Camera).run_if(super::on_stage.and_then(not(editor::open))));
}

pub fn develop(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut read = |bytes: &[u8]| {
        let kind = ImageType::Extension("jpg");
        let image = Image::from_buffer(bytes, kind, CompressedImageFormats::NONE, true, ImageSampler::linear(), default());
        images.add(image.expect("a test reads every picture"))
    };
    let places = SHOWN.map(showing).map(|shown| [read(shown.picture), read(shown.card)]);
    commands.insert_resource(Pictures { places: places.into() });
}

/// The mech stands where a fight starts, turned to whoever looks at the menu.
fn set(sim: Res<Sim>, mut stage: ResMut<Stage>) {
    let (at, yaw) = sim.world.arena.spawns[0];
    stage.at = vec3(at);
    stage.turn = Quat::from_rotation_y(f32::from(yaw) / 65_536.0 * std::f32::consts::TAU + FACING);
}

/// The view of a whole place, so long after it was first looked at.
fn wide(place: Place, adrift: f32) -> Transform {
    let Showing { from, to, .. } = showing(place);
    drifting(from, to, adrift)
}

fn drifting(from: Vec3, to: Vec3, adrift: f32) -> Transform {
    let turn = DRIFT[0] * (adrift / DRIFT[1] * std::f32::consts::TAU).sin();
    Transform::from_translation(to + Quat::from_rotation_y(turn) * (from - to)).looking_at(to, Vec3::Y)
}

fn look(
    time: Res<Time<Real>>,
    menu: Res<Menu>,
    sim: Res<Sim>,
    stage: Res<Stage>,
    mut flight: ResMut<Flight>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    let seconds = time.delta_secs().min(0.1);
    let up = matches!(
        menu.page(),
        Some(Page::FreePlay | Page::Places | Page::Options | Page::Mission | Page::Run | Page::RunOn | Page::Offers(_))
    );
    if up && !menu.is_live() {
        // Behind the picture nobody sees it move.
        *flight = Flight { share: 1.0, adrift: 0.0 };
    } else {
        let way = if up { 1.0 } else { -1.0 };
        flight.share = (flight.share + way * seconds / FLIGHT).clamp(0.0, 1.0);
        flight.adrift = if flight.share > 0.0 { flight.adrift + seconds } else { 0.0 };
    }
    let hero = HERO.map(|part| stage.at + part);
    let (near, far) = (drifting(hero[0], hero[1], time.elapsed_secs()), wide(sim.place(), flight.adrift));
    let share = flight.share * flight.share * (3.0 - 2.0 * flight.share);
    let (mut place, mut projection) = camera.into_inner();
    // Up first and then away, as something that lifts off.
    let rise = 1.0 - (1.0 - share) * (1.0 - share);
    let flat = near.translation.lerp(far.translation, share * share);
    place.translation = flat.with_y(near.translation.y + (far.translation.y - near.translation.y) * rise);
    place.rotation = near.rotation.slerp(far.rotation, share);
    if let Projection::Perspective(lens) = &mut *projection {
        lens.fov = (CLOSE + (WIDE - CLOSE) * share).to_radians();
    }
    sky.translation = place.translation;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_has_its_pictures_and_a_clear_view() {
        for place in SHOWN {
            let shown = showing(place);
            for (bytes, wide) in [(shown.picture, 1600), (shown.card, 480)] {
                let kind = ImageType::Extension("jpg");
                let image =
                    Image::from_buffer(bytes, kind, CompressedImageFormats::NONE, true, ImageSampler::linear(), default());
                assert_eq!(image.unwrap().size(), UVec2::new(wide, wide * 9 / 16), "{}", shown.name);
            }
            // The camera never ends up inside something, wherever it drifts.
            let arena = place.arena();
            for moment in 0..52 {
                let at = super::wide(place, moment as f32 * 0.5).translation;
                for solid in arena.solids.iter().chain(arena.props().iter().map(|prop| &prop.solid)) {
                    let nearest = at.clamp(vec3(solid.min), vec3(solid.max));
                    assert!(nearest.distance(at) > 10.0, "{}: something stands in front of the camera", shown.name);
                }
                for wreck in crate::wrecks::near(&arena, at, 10.0) {
                    let (at, _) = wreck.own(at, Vec3::ZERO);
                    let clear = wreck.blocks().iter().all(|(min, max)| at.clamp(*min, *max).distance(at) > 10.0);
                    assert!(clear, "{}: a wreck floats in front of the camera", shown.name);
                }
            }
        }
    }
}
