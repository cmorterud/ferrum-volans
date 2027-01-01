//! The mech's joints: how it stands, and how each part follows with its own weight.

use crate::aim::{self, Aims, Bow, Footing, Steady};
use crate::blade::{self, Held};
use crate::burnt::{self, Carried, Fire};
use crate::cloak::{Around, Cut, Drape, Solid, Wash};
use crate::four::{Footfall, Four, Ground, LEGS, Moment};
use crate::gate::{self, POSTERN};
use crate::greatsword::{self, APRON, BAND, Bout, CASE, Grasp, LEFT_GRIP, SADDLE, TRAIN};
use crate::holds::{self, CELL, COLLAR, Hold, RAIL, SPADE};
use crate::kit::{GREAT, HOOP, YOKE};
use crate::knives::{self, Brace, KNIFE};
use crate::lance::{self, Couch, LANCE, MAST};
use crate::mantle::Skin;
use crate::moving::{self, FLAP, HUB, SCALES, SHIELD, SPINE, VISOR, Worn};
use crate::puffers::Puffer;
use crate::raised::{self, BULWARK};
use crate::scars::{Scar, Scars};
use crate::shape::{Shape, Touch};
use crate::sleeves::{self, Belt, SALVO};
use crate::swing::{Moves, Swing};
use crate::two::{self, Stance, Two};
use bevy::{math::Affine3A, prelude::*};
use std::{f32::consts::TAU, sync::Arc};

/// How strongly each stance is asked for, and the state of the engines.
#[derive(Clone, Copy, Default, Debug)]
pub struct Drive {
    pub charge: f32,
    pub boost: f32,
    /// Boosting along the deck, feet down and one ahead of the other.
    pub skate: f32,
    pub walk: f32,
    /// How far through a pair of steps it is, in radians.
    pub stride: f32,
    pub launch: f32,
    pub hover: f32,
    pub brake: f32,
    /// Lying on its back in the air, or leaning far back on its feet, so that the engines blow ahead under it.
    pub recline: f32,
    pub land: f32,
    /// How near it is to coming down on its feet, from 0 to 1.
    pub alights: f32,
    pub aim: f32,
    /// At what, and with what.
    pub aims: Aims,
    /// How fast the rotary's barrels turn, 0 to 1.
    pub barrels: f32,
    /// How bright it is in the gun of each hand, right and left: 1 as it fires. Only guns with a light in them show it.
    pub loads: [f32; 2],
    /// 0 to 1, what the main engines put out. Above 1 is the afterburner.
    pub thrust: f32,
    /// How much hotter than usual the engines burn, 0 to 1.
    pub white: f32,
    pub heat: f32,
    pub damage: f32,
    /// How far the radiators are open.
    pub vanes: f32,
    /// How far the exhausts are open: -1 pinched to 1 wide.
    pub petals: f32,
    pub shake: f32,
    /// How far the body leans forward and to its right, in degrees, on top of the stance.
    pub lean: Vec2,
    /// How far up the pilot looks, in degrees. The head follows some of the way.
    pub look: f32,
    /// The way the main engines should blow, in the world. They swing as far toward it as they can.
    pub exhaust: Option<Vec3>,
    /// The way that everything it has should blow together, in the world, whether they can swing there or not. Its small
    /// thrusters make up for what they can't.
    pub push: Vec3,
    /// How much of all they have they blow ahead, to fly backward: they swing all the way round for that.
    pub astern: f32,
    /// The way a weapon in both hands points while it aims, in the world.
    pub great: Option<Vec3>,
    /// How far it has steadied a gun in both hands, or braced itself for it, from 0 to 1.
    pub steady: f32,
    /// How far that weapon's jaws are open and how brightly it glows, 0 to 1.
    pub open: f32,
    /// How far it has been pushed back, in metres.
    pub kick: f32,
    /// The way that something handed to it points, in the world: a cannon as long as it is tall, which is no part
    /// of it. Both hands go to that, and its own guns to its hips. Where to draw it is in [`Mech::finisher`].
    pub finisher: Option<Vec3>,
    /// How much of the coil on its back is wound, 0 to 1. Its chambers light up one after another.
    pub wound: f32,
    /// How far it has lost its footing, 0 to 1. Only four legs show it.
    pub stagger: f32,
    /// How far the gates in the torso are open, how fast the guns behind them turn, both 0 to 1, and how hard
    /// those kick.
    pub gates: f32,
    pub chest: f32,
    pub chest_kick: f32,
    /// How far the barrel of a gun in the right hand and in the left is pushed back, and the tubes on the
    /// shoulders are pushed down, 0 to 1.
    pub recoil: [f32; 2],
    pub tubes: f32,
    /// The same for the barrels of a gun that has three side by side, from left to right.
    pub bores: [f32; 3],
    /// How fast the drums on the shoulders turn, 0 to 1.
    pub drums: f32,
    /// How far the bolt of a rail gun has slid back, 0 to 1.
    pub bolt: f32,
    /// How fast the ring of a lightning gun turns, and how far the arms of a fan of beams are open, 0 to 1,
    /// both for the right hand and the left.
    pub rotors: [f32; 2],
    pub fans: [f32; 2],
    /// How far the leaves of a shield are apart, 0 to 1, for the right hand and the left.
    pub leaves: [f32; 2],
    /// How far its arms are out for somebody it is about to get hold of, how firmly it holds them, how far it has just thrown them, and how much it is
    /// thrown about itself, all 0 to 1.
    pub reaches: f32,
    pub grips: f32,
    pub hurls: f32,
    pub limp: f32,
    /// How hard it leans into somebody who launched at it as it did at them, 0 to 1.
    pub locks: f32,
    /// How far the hammers on the arms are drawn back, how much it is on its way at somebody with them, and how
    /// far they are thrown out, all 0 to 1.
    pub drawn: f32,
    pub leap: f32,
    pub struck: f32,
    /// How much of a storm there is in the cables, 0 to 1.
    pub storm: f32,
    /// How far the armor is open and what it held is gone, 0 to 1, what the arm with the blade does, and how fast
    /// the mech goes with it, 0 to 1.
    pub bare: f32,
    /// Its guns are gone for good: they burned off.
    pub unarmed: bool,
    pub swing: blade::Swing,
    pub fast: f32,
    /// The drones that belong in the racks: the lowest on the right, on the left, and so on up.
    pub drones: [Jet; 6],
    /// How far the spines on its back are open, 0 to 1, how far their ends lie back, in degrees, and how far those on
    /// the right and on the left are flicked up, in degrees.
    pub fins: f32,
    pub sweep: f32,
    pub flick: [f32; 2],
    /// How far they are loaded, when each of them is a gun: they light up one after another, 0 to 1.
    pub primed: f32,
    /// How far the halves of its shield are shut, its visor is down, the plates round its calves are open and the
    /// scales on its chest are lifted, all 0 to 1.
    pub shield: f32,
    pub visor: f32,
    pub flaps: f32,
    pub scales: f32,
    /// How firmly a vow is kept not to draw a sword, from 1 to 0 as it is drawn, what it does with that or its fists, and how
    /// brightly the blade glows, 0 to 1.
    pub vow: f32,
    pub bout: Bout,
    pub glow: f32,
    /// How far its standards are up, and how far it holds its lance up for an order, both 0 to 1.
    pub standards: f32,
    pub orders: f32,
    /// For a mech with a tank for each of its guns: how full the right one and the left one are, how far both guns are brought
    /// together for the one stream they join into, and how far their doors stand open after it, all 0 to 1.
    pub cells: [f32; 2],
    pub joined: f32,
    pub doors: f32,
    /// How much its shell of plates can still take, 0 to 1.
    pub shell: f32,
    /// How far the plates of a shell have come from its back to where they stand before it.
    pub plates: f32,
    /// How many of the missiles in its racks are gone, and how hot the barrels of guns that it wears over its arms have become,
    /// both 0 to 1.
    pub spent: f32,
    pub seared: f32,
    /// How far the shield on its left arm is up in front of it, 0 to 1.
    pub guard: f32,
    /// Where the lamp is that hangs over its shoulder, and the spear of its harpoon gun.
    pub lamp: Jet,
    pub spear: Jet,
}

/// Where a drone is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Jet {
    #[default]
    Home,
    /// In the air: its place, the way it is turned, and its size next to one in the rack.
    Away(Vec3, Quat, f32),
    /// Lost, and not yet replaced.
    Gone,
}

type Joint = (&'static str, [f32; 3]);

// Degrees: pitch (positive swings a limb forward), yaw, roll (positive moves the right side out).
// The left side mirrors yaw and roll, unless a joint is named with its side.
const STAND: &[Joint] = &[
    ("pelvis", [0.0, 9.0, 0.0]),
    ("torso", [-2.0, -7.0, 0.0]),
    ("head", [0.0, -4.0, 0.0]),
    ("thigh_R", [7.0, -16.0, 9.0]),
    ("shin_R", [-16.0, 0.0, 0.0]),
    ("foot_R", [9.0, 0.0, -9.0]),
    ("thigh_L", [21.0, 14.0, -10.0]),
    ("shin_L", [-25.0, 0.0, 0.0]),
    ("foot_L", [4.0, 0.0, 10.0]),
    ("upper_arm", [-14.0, 0.0, 13.0]),
    ("forearm", [58.0, 6.0, 0.0]),
    ("hand", [-40.0, 0.0, -10.0]),
    ("skirt_front", [12.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 13.0]),
    ("skirt_rear", [-6.0, 0.0, 0.0]),
    ("engine", [-20.0, 0.0, 9.0]),
];
const CHARGE: &[Joint] = &[
    ("pelvis", [-16.0, 0.0, 0.0]),
    ("torso", [-24.0, 0.0, 0.0]),
    ("head", [30.0, 0.0, 0.0]),
    ("thigh_R", [66.0, -14.0, 15.0]),
    ("shin_R", [-92.0, 0.0, 0.0]),
    ("foot_R", [40.0, 0.0, -14.0]),
    ("thigh_L", [34.0, 14.0, -15.0]),
    ("shin_L", [-84.0, 0.0, 0.0]),
    ("foot_L", [64.0, 0.0, 14.0]),
    ("toe_L", [-26.0, 0.0, 0.0]),
    ("shoulder", [-6.0, 0.0, 6.0]),
    ("upper_arm", [-44.0, 0.0, 30.0]),
    ("forearm", [70.0, 10.0, 0.0]),
    ("hand", [-10.0, 0.0, -20.0]),
    ("skirt_front", [58.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 26.0]),
    ("skirt_rear", [-24.0, 0.0, 0.0]),
    ("engine", [-26.0, 0.0, 17.0]),
];
const LAUNCH: &[Joint] = &[
    ("pelvis", [-52.0, 0.0, 0.0]),
    ("torso", [16.0, 0.0, 0.0]),
    ("head", [34.0, 0.0, 0.0]),
    ("thigh_R", [-20.0, 0.0, 5.0]),
    ("shin_R", [-8.0, 0.0, 0.0]),
    ("foot_R", [-48.0, 0.0, 0.0]),
    ("thigh_L", [6.0, 0.0, -5.0]),
    ("shin_L", [-26.0, 0.0, 0.0]),
    ("foot_L", [-44.0, 0.0, 0.0]),
    ("shoulder", [-8.0, 0.0, -4.0]),
    ("upper_arm", [-48.0, 0.0, 12.0]),
    ("forearm", [36.0, 0.0, 0.0]),
    ("hand", [44.0, 0.0, 0.0]),
    ("skirt_front", [-4.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 4.0]),
    ("skirt_rear", [6.0, 0.0, 0.0]),
    ("engine", [-26.0, 0.0, 7.0]),
];
/// What the right arm does instead before a launch and in one with a long gun, which is held clear of the knees and then
/// stretched out ahead.
const DRAWN_UP: &[Joint] =
    &[("upper_arm_R", [-6.0, 0.0, 34.0]), ("forearm_R", [74.0, 6.0, 0.0]), ("hand_R", [-36.0, 0.0, -26.0])];
const SPEARHEAD: &[Joint] =
    &[("upper_arm_R", [62.0, 0.0, 12.0]), ("forearm_R", [54.0, 0.0, 0.0]), ("hand_R", [-80.0, 0.0, -8.0])];
/// How much further up and out that arm is while it carries one.
const BESIDE: &[Joint] = &[("upper_arm", [14.0, 0.0, 15.0]), ("hand", [0.0, 0.0, -15.0])];
/// How the guns of a mech on four legs are carried: level, over the knees in front of it. And how much further its arms come up
/// for each degree that it bends.
const OVER_KNEES: &[Joint] = &[("upper_arm", [63.0, 0.0, 14.0]), ("forearm", [28.0, 6.0, 0.0]), ("hand", [0.0, 0.0, -10.0])];
const RISES: f32 = 1.6;
/// The most of `AIM` that such an arm takes on as it fires. That was made for two legs, and all of it lowers the guns into a knee.
const LOWERS: f32 = 0.3;
/// How far its muzzle hangs then, in degrees.
const DIPS: f32 = 3.0;
/// How far such a gun is bent out of the line of the forearm, from and to, in degrees. Any less and it would lie along it, any
/// more and its end would go into it.
const OUTSTRETCHED: (f32, f32) = (12.0, 88.0);
/// How far such a gun reaches back from the fist at most, in meters.
const BEHIND: f32 = 1.3;
const BOOST: &[Joint] = &[
    ("pelvis", [-30.0, 0.0, 0.0]),
    ("torso", [2.0, 0.0, 0.0]),
    ("head", [24.0, 0.0, 0.0]),
    ("thigh_R", [30.0, -6.0, 7.0]),
    ("shin_R", [-58.0, 0.0, 0.0]),
    ("foot_R", [-14.0, 0.0, 0.0]),
    ("thigh_L", [-6.0, 6.0, -8.0]),
    ("shin_L", [-30.0, 0.0, 0.0]),
    ("foot_L", [-34.0, 0.0, 0.0]),
    ("upper_arm", [-10.0, 0.0, 18.0]),
    ("forearm", [66.0, 8.0, 0.0]),
    ("hand", [-28.0, 0.0, -14.0]),
    ("skirt_front", [24.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 9.0]),
    ("skirt_rear", [0.0, 0.0, 0.0]),
    ("engine", [-42.0, 0.0, 9.0]),
];
const SKATE: &[Joint] = &[
    ("pelvis", [-20.0, 0.0, 0.0]),
    ("torso", [-4.0, 0.0, 0.0]),
    ("head", [20.0, 0.0, 0.0]),
    ("thigh_R", [64.0, -12.0, 11.0]),
    ("shin_R", [-70.0, 0.0, 0.0]),
    ("foot_R", [26.0, 0.0, -11.0]),
    ("thigh_L", [16.0, 12.0, -13.0]),
    ("shin_L", [-60.0, 0.0, 0.0]),
    ("foot_L", [64.0, 0.0, 13.0]),
    ("toe_L", [-22.0, 0.0, 0.0]),
    ("upper_arm", [-22.0, 0.0, 22.0]),
    ("forearm", [68.0, 8.0, 0.0]),
    ("hand", [-26.0, 0.0, -14.0]),
    ("skirt_front", [46.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 16.0]),
    ("skirt_rear", [-14.0, 0.0, 0.0]),
    ("engine", [-40.0, 0.0, 9.0]),
];
const HOVER: &[Joint] = &[
    ("pelvis", [4.0, 0.0, 0.0]),
    ("torso", [-6.0, 0.0, 0.0]),
    ("head", [2.0, 0.0, 0.0]),
    ("thigh_R", [26.0, -8.0, 9.0]),
    ("shin_R", [-50.0, 0.0, 0.0]),
    ("foot_R", [-22.0, 0.0, 0.0]),
    ("thigh_L", [2.0, 8.0, -10.0]),
    ("shin_L", [-26.0, 0.0, 0.0]),
    ("foot_L", [-30.0, 0.0, 0.0]),
    ("upper_arm", [10.0, 0.0, 20.0]),
    ("forearm", [52.0, 10.0, 0.0]),
    ("hand", [-60.0, 0.0, -14.0]),
    ("skirt_front", [22.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 16.0]),
    ("skirt_rear", [-10.0, 0.0, 0.0]),
    ("engine", [-12.0, 0.0, 20.0]),
];
const BRAKE: &[Joint] = &[
    ("pelvis", [28.0, 0.0, 0.0]),
    ("torso", [-20.0, 0.0, 0.0]),
    ("head", [-4.0, 0.0, 0.0]),
    ("thigh_R", [38.0, -8.0, 14.0]),
    ("shin_R", [-34.0, 0.0, 0.0]),
    ("foot_R", [10.0, 0.0, -8.0]),
    ("thigh_L", [14.0, 8.0, -14.0]),
    ("shin_L", [-46.0, 0.0, 0.0]),
    ("foot_L", [0.0, 0.0, 8.0]),
    ("upper_arm", [-20.0, 0.0, 42.0]),
    ("forearm", [48.0, 0.0, 0.0]),
    ("hand", [-20.0, 0.0, -20.0]),
    ("skirt_front", [40.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 24.0]),
    ("skirt_rear", [-20.0, 0.0, 0.0]),
    ("engine", [22.0, 0.0, 14.0]),
];
/// Thrown on its back, the legs up ahead out of the way of the jets.
const RECLINE: &[Joint] = &[
    ("pelvis", [44.0, 0.0, 0.0]),
    ("torso", [4.0, 0.0, 0.0]),
    ("head", [-36.0, 0.0, 0.0]),
    ("thigh_R", [20.0, -8.0, 9.0]),
    ("shin_R", [-34.0, 0.0, 0.0]),
    ("foot_R", [-16.0, 0.0, 0.0]),
    ("thigh_L", [6.0, 8.0, -10.0]),
    ("shin_L", [-20.0, 0.0, 0.0]),
    ("foot_L", [-22.0, 0.0, 0.0]),
    ("upper_arm", [-26.0, 0.0, 26.0]),
    ("forearm", [46.0, 8.0, 0.0]),
    ("hand", [-62.0, 0.0, -14.0]),
    ("skirt_front", [40.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 20.0]),
    ("skirt_rear", [-4.0, 0.0, 0.0]),
    ("engine", [6.0, 0.0, 16.0]),
];
/// The same on its feet, which skid along ahead of it.
const DIG: &[Joint] = &[
    ("pelvis", [30.0, 0.0, 0.0]),
    ("torso", [6.0, 0.0, 0.0]),
    ("head", [-26.0, 0.0, 0.0]),
    ("thigh_R", [30.0, -12.0, 13.0]),
    ("shin_R", [-56.0, 0.0, 0.0]),
    ("foot_R", [4.0, 0.0, -10.0]),
    ("thigh_L", [8.0, 12.0, -14.0]),
    ("shin_L", [-46.0, 0.0, 0.0]),
    ("foot_L", [14.0, 0.0, 12.0]),
    ("upper_arm", [-24.0, 0.0, 28.0]),
    ("forearm", [48.0, 8.0, 0.0]),
    ("hand", [-54.0, 0.0, -14.0]),
    ("skirt_front", [44.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 22.0]),
    ("skirt_rear", [-10.0, 0.0, 0.0]),
    ("engine", [10.0, 0.0, 16.0]),
];
const LAND: &[Joint] = &[
    ("pelvis", [-10.0, 0.0, 0.0]),
    ("torso", [-28.0, 6.0, 0.0]),
    ("head", [26.0, 0.0, 0.0]),
    ("thigh_R", [72.0, -22.0, 20.0]),
    ("shin_R", [-98.0, 0.0, 0.0]),
    ("foot_R", [34.0, 0.0, -16.0]),
    ("thigh_L", [48.0, 20.0, -20.0]),
    ("shin_L", [-94.0, 0.0, 0.0]),
    ("foot_L", [54.0, 0.0, 18.0]),
    ("toe_L", [-14.0, 0.0, 0.0]),
    ("shoulder", [0.0, 0.0, -7.0]),
    ("upper_arm", [-6.0, 0.0, 36.0]),
    ("forearm", [40.0, 0.0, 0.0]),
    ("hand", [-14.0, 0.0, -24.0]),
    ("skirt_front", [62.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 30.0]),
    ("skirt_rear", [-20.0, 0.0, 0.0]),
    ("engine", [-8.0, 0.0, 14.0]),
];
/// Coming down, just before it is there: both legs reach for the ground with their feet level.
const ALIGHT: &[Joint] = &[
    ("pelvis", [-5.0, 0.0, 0.0]),
    ("torso", [-3.0, 0.0, 0.0]),
    ("head", [4.0, 0.0, 0.0]),
    ("thigh_R", [27.0, -12.0, 13.0]),
    ("shin_R", [-30.0, 0.0, 0.0]),
    ("foot_R", [12.0, 0.0, -12.0]),
    ("thigh_L", [9.0, 12.0, -14.0]),
    ("shin_L", [-22.0, 0.0, 0.0]),
    ("foot_L", [18.0, 0.0, 13.0]),
    ("upper_arm", [-18.0, 0.0, 34.0]),
    ("forearm", [54.0, 4.0, 0.0]),
    ("hand", [-34.0, 0.0, -20.0]),
    ("skirt_front", [26.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 22.0]),
    ("skirt_rear", [-14.0, 0.0, 0.0]),
    ("engine", [-6.0, 0.0, 14.0]),
];
/// Laid over whatever else it is doing: both guns level and forward.
const AIM: &[Joint] =
    &[("upper_arm", [26.0, 0.0, 10.0]), ("forearm", [56.0, 6.0, 0.0]), ("hand", [-80.0, 0.0, -6.0]), ("torso", [-2.0, 0.0, 0.0])];

/// Two guns side by side in front of the chest, and all its weight behind them.
const JOINED: &[Joint] = &[
    ("torso", [-8.0, 0.0, 0.0]),
    ("head", [6.0, 0.0, 0.0]),
    ("shoulder", [6.0, 0.0, -4.0]),
    ("upper_arm", [38.0, 0.0, -10.0]),
    ("forearm", [52.0, 20.0, 0.0]),
    ("hand", [-88.0, 0.0, 0.0]),
];
/// The doors in the flanks of a gun, and how far they open, in radians.
const DOOR: &str = "door";
const DOORS_OPEN: f32 = 1.25;

/// One of six plates that float behind a back, or stand before their mech and hold up a shield.
const SCUTE: &str = "scute";

/// Laid over a launch: the arms wide open, and as wide as they are ahead.
const REACH: &[Joint] = &[
    ("torso", [20.0, 0.0, 0.0]),
    ("shoulder", [6.0, 0.0, 8.0]),
    ("upper_arm", [84.0, 0.0, 52.0]),
    ("forearm", [34.0, -14.0, 0.0]),
    ("hand", [-14.0, 0.0, 10.0]),
];
/// Both hands on somebody's chest, and all its weight behind them.
const GRIP: &[Joint] = &[
    ("torso", [2.0, 0.0, 0.0]),
    ("head", [44.0, 0.0, 0.0]),
    ("shoulder", [10.0, 0.0, -6.0]),
    ("upper_arm", [92.0, 0.0, 16.0]),
    ("forearm", [30.0, -16.0, 0.0]),
    ("hand", [-24.0, 0.0, 0.0]),
];
/// They have just left its hands.
const HURL: &[Joint] = &[
    ("pelvis", [-34.0, 0.0, 0.0]),
    ("torso", [-20.0, 0.0, 0.0]),
    ("head", [40.0, 0.0, 0.0]),
    ("shoulder", [12.0, 0.0, 0.0]),
    ("upper_arm", [128.0, 0.0, 22.0]),
    ("forearm", [8.0, 0.0, 0.0]),
    ("hand", [10.0, 0.0, 0.0]),
];
/// Up against somebody who won't give way either: low, one leg far back, and both arms into it.
const STRAIN: &[Joint] = &[
    ("pelvis", [-30.0, 0.0, 0.0]),
    ("torso", [-6.0, 0.0, 0.0]),
    ("head", [34.0, 0.0, 0.0]),
    ("thigh_R", [-26.0, -6.0, 10.0]),
    ("shin_R", [-18.0, 0.0, 0.0]),
    ("foot_R", [-10.0, 0.0, 0.0]),
    ("thigh_L", [56.0, 8.0, -12.0]),
    ("shin_L", [-62.0, 0.0, 0.0]),
    ("foot_L", [6.0, 0.0, 0.0]),
    ("shoulder", [12.0, 0.0, -4.0]),
    ("upper_arm", [104.0, 0.0, 12.0]),
    ("forearm", [26.0, -10.0, 0.0]),
    ("hand", [-20.0, 0.0, 0.0]),
    ("skirt_front", [26.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 20.0]),
    ("skirt_rear", [-24.0, 0.0, 0.0]),
    ("engine", [-6.0, 0.0, 12.0]),
];
/// Carried off backward: the limbs are left behind.
const LIMP: &[Joint] = &[
    ("pelvis", [18.0, 0.0, 0.0]),
    ("torso", [24.0, 6.0, 0.0]),
    ("head", [-22.0, 8.0, 0.0]),
    ("thigh_R", [58.0, -10.0, 16.0]),
    ("shin_R", [-30.0, 0.0, 0.0]),
    ("foot_R", [-24.0, 0.0, 0.0]),
    ("thigh_L", [34.0, 12.0, -20.0]),
    ("shin_L", [-52.0, 0.0, 0.0]),
    ("foot_L", [-30.0, 0.0, 0.0]),
    ("shoulder", [8.0, 0.0, 8.0]),
    ("upper_arm", [66.0, 0.0, 62.0]),
    ("forearm", [24.0, 0.0, 0.0]),
    ("hand", [-10.0, 0.0, 16.0]),
    ("skirt_front", [54.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 26.0]),
    ("skirt_rear", [-18.0, 0.0, 0.0]),
    ("engine", [-4.0, 0.0, 22.0]),
];

/// Of a mech with a hammer on each arm, on its feet: crouched, the fists up and the tail out behind it.
const CROUCH: &[Joint] = &[
    ("pelvis", [-14.0, 0.0, 0.0]),
    ("torso", [-16.0, 0.0, 0.0]),
    ("head", [30.0, 0.0, 0.0]),
    ("thigh_R", [50.0, -14.0, 11.0]),
    ("shin_R", [-62.0, 0.0, 0.0]),
    ("foot_R", [26.0, 0.0, -11.0]),
    ("thigh_L", [26.0, 14.0, -12.0]),
    ("shin_L", [-50.0, 0.0, 0.0]),
    ("foot_L", [38.0, 0.0, 12.0]),
    ("skirt_front", [30.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 16.0]),
    ("skirt_rear", [-6.0, 0.0, 0.0]),
    ("engine", [-10.0, 0.0, 9.0]),
];
/// Its fists, whatever the rest of it does, then while the hammers are drawn, and as they strike.
const GUARD: &[Joint] = &[("upper_arm", [14.0, 0.0, 13.0]), ("forearm", [88.0, 6.0, 0.0]), ("hand", [-40.0, 0.0, -10.0])];
// Drawn back beside the hips and not up to the shoulders, which is where such a fist would end up in them.
const COCKED: &[Joint] = &[("upper_arm", [-8.0, 0.0, 64.0]), ("forearm", [112.0, -26.0, 0.0]), ("hand", [-20.0, 0.0, 0.0])];
const STRUCK: &[Joint] = &[("upper_arm", [100.0, 0.0, 4.0]), ("forearm", [42.0, 4.0, 0.0]), ("hand", [-6.0, 0.0, 0.0])];
/// On its way there: laid out flat behind them.
const LEAP: &[Joint] = &[
    ("pelvis", [-44.0, 0.0, 0.0]),
    ("torso", [-8.0, 0.0, 0.0]),
    ("head", [44.0, 0.0, 0.0]),
    ("thigh_R", [22.0, 0.0, 6.0]),
    ("shin_R", [-52.0, 0.0, 0.0]),
    ("foot_R", [-34.0, 0.0, 0.0]),
    ("thigh_L", [-14.0, 0.0, -7.0]),
    ("shin_L", [-22.0, 0.0, 0.0]),
    ("foot_L", [-40.0, 0.0, 0.0]),
    ("skirt_front", [14.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 8.0]),
    ("engine", [-34.0, 0.0, 7.0]),
];
/// The head of such a hammer. It slides along the arm: this far back as it is drawn, and this far out, in metres.
const MAUL: &str = "maul";
const DRAWN: f32 = 1.15;
const THROWN: f32 = 2.7;
/// Where the stub gun over the fist ends, from the elbow. As in art/blender/thumbsplitter.py.
const STUB: Vec3 = Vec3::new(0.05, -4.55, -2.25);

/// Of a mech that never comes down on its feet: they hang under it. Its arms are held out from under the dome.
const HANG: &[Joint] = &[
    ("pelvis", [5.0, 0.0, 0.0]),
    ("torso", [-4.0, 0.0, 0.0]),
    ("head", [-3.0, 0.0, 0.0]),
    ("upper_arm", [12.0, 0.0, 26.0]),
    ("forearm", [30.0, 0.0, -14.0]),
    ("hand", [-14.0, 0.0, 6.0]),
    ("engine", [0.0, 0.0, 5.0]),
];
/// Its arms with a storm in the cables, and the one that throws a bolt.
const STORM: &[Joint] = &[("upper_arm", [26.0, 0.0, 66.0]), ("forearm", [34.0, 0.0, 10.0]), ("hand", [10.0, 0.0, 0.0])];
const THROW: &[Joint] = &[("upper_arm_L", [74.0, 0.0, -14.0]), ("forearm_L", [16.0, 0.0, 0.0]), ("hand_L", [4.0, 0.0, 0.0])];
/// Arms with nothing in their hands, and what they and the chest do as the spines on a back open for a volley: it
/// stands up straight, and its palms turn to whoever is in front of it.
const EMPTY: &[Joint] = &[("upper_arm", [-7.0, 0.0, 12.0]), ("forearm", [17.0, 0.0, 0.0]), ("hand", [-4.0, 0.0, -5.0])];
const PRESIDE: &[Joint] = &[
    ("torso", [7.0, 0.0, 0.0]),
    ("head", [-7.0, 0.0, 0.0]),
    ("upper_arm", [-14.0, 24.0, 27.0]),
    ("forearm", [26.0, 38.0, 8.0]),
    ("hand", [12.0, 30.0, 8.0]),
];
/// The piece that only legs like that have, and how high they hang over the ground and in the air, in metres.
const KEEL: &str = "keel";
/// What a lamp on a boom and the spear of a harpoon gun are called.
const LAMP: &str = "lamp";
const SPEAR: &str = "harpoon";
const HUNG: (f32, f32) = (2.7, 0.9);
/// What is round the fist of a mech that is all sword arm, and what its other arm fires from.
const CUP: &str = "guard";
const SPOUT: &str = "spout";
/// The middle of that, from the joint of the left hand, and its rim.
const MOUTH: Vec3 = Vec3::new(-0.95, -1.4, 0.0);
/// The dome, and how much narrower it is when it has closed.
const BELL: &str = "bell";
const CLOSES: f32 = 0.11;

/// Added to whatever else it is doing while the armor is open: everything stands off from the frame, and the
/// left arm makes up for the right one.
const BARED: &[Joint] = &[
    ("shoulder", [-6.0, 0.0, 12.0]),
    ("skirt_front", [12.0, 0.0, 0.0]),
    ("skirt_side", [0.0, 0.0, 18.0]),
    ("skirt_rear", [-22.0, 0.0, 0.0]),
    ("engine", [8.0, 0.0, 14.0]),
    ("upper_arm_L", [-26.0, 0.0, -14.0]),
    ("forearm_L", [16.0, 0.0, 0.0]),
    ("hand_L", [20.0, 0.0, 0.0]),
];

/// Where the fists hold a weapon for both hands, from its own middle: right, then left. As in
/// art/blender/great.py.
const GRIPS: [Vec3; 2] = [Vec3::new(1.55, -0.45, -0.35), Vec3::new(-1.5, -0.35, -3.1)];
/// How far the chest turns to bring the left shoulder forward for one, in degrees.
const TWIST: f32 = -28.0;
/// Where the middle of a cannon that was handed to it is, on the unposed model.
const FINISHER: Vec3 = Vec3::new(3.9, 9.4, -3.6);
/// The same for a cannon that rests on the shoulder. Only the right hand is on it.
const SHOULDER_GRIP: Vec3 = Vec3::new(0.5, -2.7, -4.6);
/// What such a cannon draws on, behind the back.
const COIL: &str = "coil";
/// The barrels of three guns in one cradle, which is bolted to the chest. No hand is on it.
const BORE: &str = "bore";
/// How many pieces of a coil light up in turn.
const LIGHTS: f32 = 8.0;
/// How much further back it all hangs where engines are in its way, and how far up from the waist those are.
const CLEAR: (f32, f32) = (2.9, 1.0);

/// Where the lift jets under four legs' hips blow, one ahead of the other. As in art/blender/trestle.py.
const BELLY: Vec3 = Vec3::new(0.0, 6.0, 1.0);

/// How much of its twist and its lean is left to a cut where such a gun is.
const CHESTED: f32 = 0.35;

/// The middle of a fist, from the wrist.
pub(crate) const FIST: Vec3 = Vec3::new(0.0, -0.7, -0.45);
/// The size of a piece that is inside the armor.
const TUCKED: f32 = 0.001;

/// How far the petals of the default engine are from its middle.
const RING: f32 = 1.1;

/// How far something is turned on its mount: about which axis, in the world, and how far, as one vector. It is thrown
/// round, goes a little too far and settles.
#[derive(Clone, Copy, Default)]
struct Gimbal {
    at: Vec3,
    speed: Vec3,
}

impl Gimbal {
    fn step(&mut self, to: Vec3, dt: f32) -> Quat {
        const QUICK: f32 = 25.0;
        const SETTLES: f32 = 0.58;
        self.speed += ((to - self.at) * QUICK * QUICK - self.speed * 2.0 * SETTLES * QUICK) * dt;
        self.at += self.speed * dt;
        Quat::from_scaled_axis(self.at)
    }
}

/// How far an engine can swing from where the stance has it, in radians: any way, out to its own side, in to the other
/// engine, and through the mech's own back.
const SWINGS: f32 = 0.8;
const OUT: f32 = 1.05;
const IN: f32 = 0.55;
const THROUGH: f32 = 0.5;

#[derive(Clone)]
struct Node {
    name: String,
    base: String,
    left: bool,
    parent: Option<usize>,
    rest: Vec3,
    angle: Vec3,
    speed: Vec3,
    /// For petals and radiators: the way out from the engine's middle.
    out: Option<Vec3>,
    /// For spines: how large their fan is.
    size: f32,
    /// How much thicker or thinner the piece alone is.
    bulk: Vec3,
    /// The same with its armor on.
    whole: Vec3,
    world: Affine3A,
    entity: Entity,
    shape: Arc<Shape>,
    /// The number of its list of scars, or 0.
    scars: u32,
    /// It moves by itself.
    swing: Option<Swing>,
    puffers: Vec<Puffer>,
    /// Which arm it hangs from, 0 the right one and 1 the left. Not the upper arm itself, of which a stump stays.
    arm: Option<usize>,
    /// Which leg it is on, 0 the right one and 1 the left, and which of the four joints of that it hangs from or is.
    leg: Option<[usize; 2]>,
    /// Which of the things that its mech holds it is a part of.
    held: Option<usize>,
    glows: bool,
}

/// A gun on an arm: the parts from the upper arm down to it, and the way it points and the end of its barrel in its own space.
#[derive(Clone, Debug)]
struct Barrel {
    chain: Vec<usize>,
    way: Vec3,
    end: Vec3,
}

#[derive(Component, Clone)]
pub struct Mech {
    nodes: Vec<Node>,
    /// What is in its hands or strapped to its arms, which is gone while its blade is out.
    carried: Vec<Carried>,
    pub drive: Drive,
    pub at: Vec3,
    pub turn: Quat,
    /// Whether the feet are on the deck, in which case the hips ride at whatever height that takes.
    pub grounded: bool,
    /// How fast it goes, for whatever hangs from it, and for four legs, which are put down one by one.
    pub going: Vec3,
    /// The same over what it stands on, which is all that two legs have to keep up with.
    pub over: Vec3,
    pub manner: Manner,
    /// What is under it. Only four legs ask.
    pub ground: Ground,
    /// In open space nothing hangs down.
    pub weightless: bool,
    pub cloak: Option<Drape>,
    /// The scales over its furnace, if it is made like that.
    pub(crate) scales: Option<Worn>,
    /// How far the cloak is asked to stream out to the sides, 0 to 1, over what the wind does.
    pub spread: f32,
    /// How fast it went one step ago, and when its cloak was moved last.
    went: Vec3,
    cloak_went: Vec3,
    /// How long ago that was, in seconds.
    waited: f32,
    pub flash: f32,
    /// Damage on top of the drive's, by the place that was hit.
    pub hurt: [f32; PLACES],
    /// Which arms are gone, right and left, with whatever was in the hand: see limbs.rs.
    lost: [bool; 2],
    spin: f32,
    time: f32,
    turned: f32,
    chest_turned: f32,
    drums_turned: f32,
    rotors_turned: [f32; 2],
    /// How firmly the feet are planted, 0 to 1. It takes a moment to change, so that nothing jumps.
    planted: f32,
    /// How far all of it was lifted for that in the last step, once every joint was where it should be.
    lifted: f32,
    /// How its weight moves, and where its feet are if it has two: which parts are the thigh, the shin, the foot and the toes of
    /// the right leg and the left one.
    two: Two,
    /// How fast the arm with the blade answers.
    hurry: f32,
    legs: Option<[[usize; 4]; 2]>,
    /// How the engines are swung from where the stance has them, right and left.
    swing: [Gimbal; 2],
    /// The arm with the blade.
    held: Held,
    /// How it is bent toward what it aims at, and each arm, right and left: how it takes aim, and what its gun is.
    bow: Bow,
    steady: [Steady; 2],
    barrels: [Option<Barrel>; 2],
    /// Its guns are too big for bent wrists.
    pub(crate) grips: bool,
    /// The gun in its right hand ends right behind the fist.
    outstretched: bool,
    /// Which part is a weapon that both hands hold.
    great: Option<usize>,
    /// How both hands hold that.
    carry: Hold,
    /// The way that points now.
    points: Quat,
    /// How far its hands are on their way to what was handed to it, from 0 to 1, and how that lies.
    armed: f32,
    finisher: Affine3A,
    /// Four legs, and which parts are the thigh, the shin and the foot of each.
    /// Its great weapon is a cannon on the shoulder, fed by a coil on the back.
    coiled: bool,
    /// Its great weapon is fixed to the chest.
    chested: bool,
    /// Its shield is a gate that its arms close before it, with that gun behind the seam.
    gated: bool,
    /// Its great weapon is a sword, how it is held, and how much further from the back it hangs than usual.
    swears: bool,
    grasp: Grasp,
    clear: f32,
    /// It has a long knife in each hand, and how it holds those out for a blow.
    knifed: bool,
    brace: Brace,
    /// It has a lance in its right hand, and how it holds that.
    lanced: bool,
    couch: Couch,
    /// It has a tank on each hip for the gun on that side.
    tanked: bool,
    /// It has a shell of plates that hold up a shield.
    shelled: bool,
    /// It has a hammer on each arm.
    hammers: bool,
    /// Its right arm is a sword, blade or no blade.
    sworded: bool,
    /// Its guns are worn over the forearms, and how many pieces there are in the belt of each. None for any other mech.
    links: usize,
    /// It has a shield on its left arm.
    shielded: bool,
    /// It hangs in the air and never stands, and how much it does so because there is ground right under it, 0 to 1.
    /// Its weapon is a storm in the cables round it.
    cabled: bool,
    /// Its weapon is a fan of spines on its back, and there is nothing in its hands.
    yoked: bool,
    floats: bool,
    low: f32,
    /// How often its dome has closed and opened.
    pulse: f32,
    four: Option<(Four, [[usize; 3]; 4])>,
}

/// A sheet of cloth as it hangs: see [`Mech::cloths`].
pub(crate) struct Hanging {
    pub parent: Option<usize>,
    /// Counted from `from`, as its bounds are.
    pub mesh: Mesh,
    pub bounds: (Vec3, Vec3),
    pub from: Vec3,
    /// Where it is held.
    pub at: Vec3,
}

/// A part of a mech as it stands: see [`Mech::joints`].
pub struct Jointed {
    pub entity: Entity,
    pub place: Transform,
    /// Which of the others it hangs from.
    pub parent: Option<usize>,
    /// Where the joint is.
    pub at: Vec3,
    /// The box round it, in its own space. Nothing for what is too thin to be hit.
    pub bounds: Option<(Vec3, Vec3)>,
}

/// The lower end of something that hangs down this far.
fn end_of(n: &Node, low: f32) -> Vec3 {
    n.world.transform_point3(Vec3::Y * low)
}

/// The parts of a model: name, parent, place relative to the parent, and entity.
pub struct Piece {
    pub name: String,
    pub parent: Option<String>,
    pub rest: Vec3,
    pub bulk: Vec3,
    pub entity: Entity,
    pub shape: Arc<Shape>,
    pub scars: u32,
    /// How it moves, if it does so by itself.
    pub swing: Option<Swing>,
    /// The small thrusters on it.
    pub puffers: Vec<Puffer>,
    /// There is a light in it that shows how far it has charged.
    pub glows: bool,
}

/// How much of the bend is taken out of a wrist that holds a big gun.
const STRAIGHT: f32 = 0.9;

fn look_up(pose: &[Joint], name: &str, base: &str, left: bool) -> Option<Vec3> {
    if let Some((_, a)) = pose.iter().find(|(n, _)| *n == name) {
        return Some(Vec3::from(*a));
    }
    let (_, a) = pose.iter().find(|(n, _)| *n == base)?;
    let a = Vec3::from(*a);
    Some(if left { Vec3::new(a.x, -a.y, -a.z) } else { a })
}

/// The legs and arms at one moment of a walk. `stride` is 0 as the right foot passes under it going
/// forward.
fn walking(base: &str, left: bool, stride: f32) -> Option<Vec3> {
    let (sin, cos) = (stride + if left { std::f32::consts::PI } else { 0.0 }).sin_cos();
    let out = if left { -1.0 } else { 1.0 };
    // Just after a foot has come down its knee gives under all that weight.
    let gives = (-(2.0 * stride - 0.8).cos()).max(0.0);
    let thigh = 12.0 + 23.0 * sin + 5.0 * gives;
    let shin = -(18.0 + 34.0 * cos.max(0.0) + 11.0 * gives);
    Some(match base {
        "pelvis" => Vec3::new(-5.0 - 2.0 * gives, 8.0 * stride.sin(), 4.0 * stride.cos()),
        "torso" => Vec3::new(-2.0 - 3.0 * gives, -14.0 * stride.sin(), -3.0 * stride.cos()),
        "head" => Vec3::new(2.0 + 4.0 * gives, 4.0 * stride.sin(), -stride.cos()),
        "thigh" => Vec3::new(thigh, -4.0 * out, 6.0 * out),
        "shin" => Vec3::new(shin, 0.0, 0.0),
        // Flat on the deck, and toes up a little as it swings through.
        "foot" => Vec3::new(5.0 - thigh - shin + 8.0 * cos.max(0.0), 0.0, -6.0 * out - 4.0 * stride.cos()),
        "upper_arm" => Vec3::new(-14.0 - 11.0 * sin, 0.0, 13.0 * out),
        _ => return None,
    })
}

fn quat(a: Vec3) -> Quat {
    Quat::from_euler(EulerRot::YXZ, a.y.to_radians(), a.x.to_radians(), a.z.to_radians())
}

/// How a piece of this name moves by itself, if it does. `rest` is where it hangs from what it hangs from.
fn hangs(name: &str, rest: Vec3, above: Vec3) -> Option<Swing> {
    match name {
        KEEL => Some(Swing::keel()),
        LAMP => Some(Swing::hose()),
        _ if name.starts_with("cable") || name.starts_with("whip") => Some(Swing::cable(rest, false)),
        _ if name.starts_with("sting") => Some(Swing::cable(above, true)),
        _ => None,
    }
}

impl Node {
    fn ends_a_cable(&self) -> bool {
        self.base.starts_with("sting") || self.base.starts_with("whip")
    }

    /// From the space its model was made in to the world, as it is drawn.
    fn drawn(&self) -> Affine3A {
        self.world * Affine3A::from_scale(self.bulk)
    }

    /// Whether this is a gun that ends right behind the fist.
    fn held_by_its_end(&self) -> bool {
        self.shape.bounds().is_some_and(|(_, high)| high.z < BEHIND)
    }

    /// Whether it only shows while the armor is open.
    fn tucked(&self) -> bool {
        blade::HIDDEN.iter().any(|hidden| self.base.starts_with(hidden))
    }

    /// Which drone this is, if it is one.
    fn seat(&self) -> Option<usize> {
        let high: usize = self.base.strip_prefix("drone").or_else(|| self.base.strip_prefix(SCUTE))?.parse().ok()?;
        Some(high * 2 + usize::from(self.left)).filter(|seat| *seat < 6)
    }

    /// Where it is, if it is something that leaves the mech.
    fn sent(&self, drive: &Drive) -> Option<Jet> {
        match self.base.as_str() {
            LAMP => Some(drive.lamp),
            SPEAR => Some(drive.spear),
            _ => self.seat().map(|seat| drive.drones[seat]),
        }
    }
}

impl Mech {
    pub fn new(mut pieces: Vec<Piece>) -> Self {
        // The fan turns in the middle of the engine, which needn't be where the engine swings.
        let axes = ["fan_R", "fan_L"].map(|fan| pieces.iter().find(|p| p.name == fan).map_or(Vec3::ZERO, |p| p.rest));
        let hubs = [("R", HUB), ("L", HUB)].map(|(side, hub)| {
            let hub = pieces.iter().find(|p| p.name.strip_suffix(side).and_then(|p| p.strip_suffix('_')) == Some(hub));
            hub.map(|hub| hub.rest)
        });
        // Parents first, so one pass settles every joint.
        let mut nodes: Vec<Node> = Vec::new();
        while !pieces.is_empty() {
            let before = pieces.len();
            let mut i = 0;
            while i < pieces.len() {
                let parent = match &pieces[i].parent {
                    None => Some(None),
                    Some(p) => nodes.iter().position(|n| n.name == *p).map(Some),
                };
                if let Some(parent) = parent {
                    let p = pieces.remove(i);
                    let left = p.name.ends_with("_L");
                    let base = p.name.trim_end_matches("_L").trim_end_matches("_R").to_string();
                    let out = (base.starts_with("petal") || base.starts_with("vane")).then(|| {
                        let axis = axes[usize::from(left)];
                        ((p.rest - axis) * Vec3::new(1.0, 0.0, 1.0)).normalize_or_zero()
                    });
                    // The plates round a calf open away from it.
                    let out = out.or(base.starts_with(FLAP).then(|| p.rest.with_y(0.0).normalize_or(Vec3::Z)));
                    // And the leaves of a collar away from the neck.
                    let out = out.or(base.starts_with(COLLAR).then(|| p.rest.with_y(0.0).normalize_or(Vec3::Z)));
                    let size = moving::which_spine(&base).zip(hubs[usize::from(left)]);
                    let size = size.map_or(1.0, |(i, hub)| moving::fan_size(i, p.rest - hub));
                    let above = parent.map_or(Vec3::ZERO, |above| nodes[above].rest);
                    let arm = parent.and_then(|above| match &nodes[above] {
                        upper if upper.base == "upper_arm" => Some(usize::from(upper.left)),
                        other => other.arm,
                    });
                    let own = LEG.iter().position(|joint| *joint == base).map(|joint| [usize::from(left), joint]);
                    let leg = own.or(parent.and_then(|above| nodes[above].leg));
                    nodes.push(Node {
                        base,
                        left,
                        parent,
                        rest: p.rest,
                        angle: Vec3::ZERO,
                        speed: Vec3::ZERO,
                        out,
                        size,
                        bulk: p.bulk,
                        whole: p.bulk,
                        world: Affine3A::IDENTITY,
                        entity: p.entity,
                        shape: p.shape,
                        scars: p.scars,
                        swing: p.swing.or_else(|| hangs(&p.name, p.rest, above)),
                        puffers: p.puffers,
                        arm,
                        leg,
                        held: None,
                        glows: p.glows,
                        name: p.name,
                    });
                } else {
                    i += 1;
                }
            }
            assert!(pieces.len() < before, "a part names a parent that is not there");
        }
        let coiled = nodes.iter().any(|n| n.base == COIL);
        let high_engines = nodes.iter().any(|n| n.base == "engine" && n.rest.y > CLEAR.1);
        let swears = nodes.iter().any(|n| n.base.starts_with(CASE));
        if coiled && high_engines {
            nodes.iter_mut().filter(|n| n.base == COIL || n.base == GREAT).for_each(|n| n.rest.z += CLEAR.0);
        }
        // They lift away from the side of the mech that they lie on.
        for n in nodes.iter_mut().filter(|n| knives::row(&n.base).is_some()) {
            n.out = Some(if n.left { Vec3::NEG_X } else { Vec3::X });
        }
        let chested = nodes.iter().any(|n| n.base.starts_with(BORE));
        // What is fixed to its back or its chest stays there.
        let great = !coiled && !chested && !swears;
        let carried = what_it_holds(&mut nodes, great);
        let mut m = Self {
            coiled,
            carried,
            chested,
            gated: nodes.iter().any(|n| n.base == POSTERN),
            swears,
            grasp: Grasp::default(),
            knifed: nodes.iter().any(|n| n.base == KNIFE),
            brace: Brace::default(),
            lanced: nodes.iter().any(|n| n.base == LANCE),
            couch: Couch::default(),
            clear: if swears && high_engines { 1.6 } else { 0.0 },
            tanked: nodes.iter().any(|n| n.base.starts_with(DOOR)),
            shelled: nodes.iter().any(|n| n.base.starts_with(SCUTE)),
            hammers: nodes.iter().any(|n| n.base == MAUL),
            sworded: nodes.iter().any(|n| n.base == CUP),
            shielded: nodes.iter().any(|n| n.base == BULWARK),
            links: nodes.iter().filter(|n| !n.left && sleeves::which_link(&n.base).is_some()).count(),
            cabled: nodes.iter().any(|n| n.base == HOOP),
            yoked: nodes.iter().any(|n| n.base == YOKE),
            floats: nodes.iter().any(|n| n.base == KEEL),
            low: 1.0,
            pulse: 0.0,
            four: four_legs(&nodes),
            two: Two::default(),
            hurry: 0.0,
            legs: two_legs(&nodes),
            bow: Bow::default(),
            steady: default(),
            barrels: [false, true].map(|left| barrel_of(&nodes, left)),
            grips: false,
            outstretched: nodes.iter().any(|n| !n.left && n.base == "gun" && n.held_by_its_end()),
            great: nodes.iter().position(|n| n.name == GREAT),
            carry: Hold::of(nodes.iter().map(|n| n.base.as_str()), nodes.iter().any(|n| n.name == COIL))
                .unwrap_or_else(over_posts),
            points: Quat::IDENTITY,
            armed: 0.0,
            finisher: Affine3A::IDENTITY,
            nodes,
            drive: Drive::default(),
            at: Vec3::ZERO,
            turn: Quat::IDENTITY,
            grounded: true,
            going: Vec3::ZERO,
            over: Vec3::ZERO,
            manner: Manner::default(),
            ground: Ground::default(),
            weightless: false,
            cloak: None,
            scales: None,
            spread: 0.0,
            went: Vec3::ZERO,
            cloak_went: Vec3::ZERO,
            waited: 0.0,
            flash: 0.0,
            hurt: [0.0; PLACES],
            lost: [false; 2],
            spin: 0.0,
            time: 0.0,
            turned: 0.0,
            chest_turned: 0.0,
            drums_turned: 0.0,
            rotors_turned: [0.0; 2],
            planted: 1.0,
            lifted: 0.0,
            held: Held::default(),
            swing: [Gimbal::default(); 2],
        };
        for _ in 0..240 {
            m.step(1.0 / 60.0);
        }
        m
    }

    /// Says what one of its parts is drawn as, and where its scars are kept.
    pub(crate) fn make_of(&mut self, part: &str, entity: Entity, scars: u32) {
        for node in self.nodes.iter_mut().filter(|node| node.name == part) {
            (node.entity, node.scars) = (entity, scars);
        }
    }

    /// A cloak that has hung from its shoulders for a while.
    pub(crate) fn hang_cloak(&self, cuts: &[Cut]) -> Drape {
        let still = Moves { going: Vec3::ZERO, change: Vec3::ZERO, fall: FALLS, time: self.time };
        Drape::new(cuts, &self.around(still))
    }

    /// Goes on from the stance and the state another body is in, so that one can take its place
    /// without a jump.
    pub fn take_over(&mut self, other: &Self) {
        for node in &mut self.nodes {
            if let Some(same) = other.nodes.iter().find(|same| same.name == node.name) {
                (node.angle, node.speed) = (same.angle, same.speed);
                if let (Some(swing), Some(same)) = (&mut node.swing, &same.swing) {
                    swing.take_over(same);
                }
            }
        }
        (self.drive, self.at, self.turn, self.grounded) = (other.drive, other.at, other.turn, other.grounded);
        (self.flash, self.hurt, self.spin, self.time) = (other.flash, other.hurt, other.spin, other.time);
        (self.points, self.low, self.pulse) = (other.points, other.low, other.pulse);
        (self.armed, self.finisher) = (other.armed, other.finisher);
        (self.weightless, self.went, self.cloak_went) = (other.weightless, other.went, other.cloak_went);
        if let (Some(cloak), Some(same)) = (&mut self.cloak, &other.cloak) {
            cloak.take_over(same);
        }
        if let (Some(scales), Some(same)) = (&mut self.scales, &other.scales) {
            scales.take_over(same);
        }
        (self.going, self.ground) = (other.going, other.ground.clone());
        match (&mut self.four, &other.four) {
            (Some((four, _)), Some((same, _))) => *four = same.clone(),
            (Some((four, _)), None) => four.start_anew(),
            _ => {}
        }
        (self.planted, self.swing, self.held) = (other.planted, other.swing, other.held);
        (self.two, self.over) = (other.two.clone(), other.over);
        (self.grasp, self.bow, self.steady) = (other.grasp, other.bow, other.steady);
        (self.brace, self.couch) = (other.brace, other.couch);
        (self.turned, self.chest_turned, self.drums_turned) = (other.turned, other.chest_turned, other.drums_turned);
        self.rotors_turned = other.rotors_turned;
    }

    fn want(&self, n: &Node) -> Vec3 {
        let d = &self.drive;
        if n.base.starts_with("petal") {
            return Vec3::new(d.petals * 17.0 + d.thrust.min(1.3) * 5.0, 0.0, 0.0);
        }
        if n.base.starts_with("vane") {
            // They open one after another, so the fan sweeps round the engine.
            let i = n.base.as_bytes()[4] - b'0';
            let open = (d.vanes * 1.5 - 0.25 * i as f32).clamp(0.0, 1.0);
            return Vec3::new(3.0 + 33.0 * open * open * (3.0 - 2.0 * open), 0.0, 0.0);
        }
        if let Some(i) = moving::which_spine(&n.base) {
            // The lowest go first and the uppermost last, so that they burst open upward, and they tremble in the wind.
            let late = 0.075 * i.min(6) as f32 - 0.45;
            let open = (d.fins * 1.45 + late * (1.0 - (2.0 * d.fins - 1.0).max(0.0))).clamp(0.0, 1.0);
            let wind = (self.time * 31.0 + i as f32 * 1.9).sin() * d.fins * (0.4 + 1.1 * d.launch);
            let flick = d.flick[usize::from(n.left)] + wind + (self.time * 0.8 - i as f32 * 0.5).sin() * 1.2;
            return Vec3::new(open * 100.0, d.sweep, flick);
        }
        if n.base == SHIELD {
            return Vec3::X * d.shield * 100.0;
        }
        if let Some(row) = knives::row(&n.base) {
            return Vec3::X * knives::lifted(row, d.scales);
        }
        if n.base == VISOR {
            return Vec3::X * moving::VISOR_UP * (1.0 - d.visor);
        }
        if n.base.starts_with(FLAP) {
            // The one behind goes first.
            let late = if n.base == "flap0" { 0.0 } else { 0.12 };
            return Vec3::X * moving::FLAPS_OPEN * ((d.flaps * (1.0 + late) - late).max(0.0));
        }
        if n.base.starts_with(RAIL) {
            return Vec3::X * holds::parted(d.open, d.steady);
        }
        if let Some(leaf) = n.base.strip_prefix(COLLAR) {
            let up = d.steady.max(if self.carry.alone.is_some() { d.open } else { 0.0 });
            return Vec3::NEG_X * holds::laid_back(leaf.parse().unwrap_or(0), up);
        }
        if n.base == SPADE {
            return Vec3::X * holds::dug_in(d.steady);
        }
        if n.base.starts_with("jaw") {
            // Away from the barrel, whichever side of it they are on.
            return Vec3::X * d.open * if self.coiled { 11.0 } else { 7.5 };
        }
        // These don't swing: `local` and `slid` move them.
        if [
            "gate", "bore", "barrel", "drum", "tubes", "bolt", "rotor", "fan", "leaf", "drone", "emitter", "gill", MAUL, HUB,
            SCALES, DOOR, SCUTE,
        ]
        .iter()
        .any(|part| n.base.starts_with(part))
        {
            return Vec3::ZERO;
        }
        if n.base.starts_with("tail") || n.base == "fluke" {
            return self.trails(n);
        }
        if self.floats && ["thigh", "shin", "foot", "toe", "skirt_front", "skirt_side"].contains(&n.base.as_str()) {
            return self.dangles(n);
        }
        let own = [(self.hammers, CROUCH), (self.floats, HANG)].into_iter().find(|(is, _)| *is);
        let stands = own.and_then(|(_, pose)| look_up(pose, &n.name, &n.base, n.left));
        let mut a = stands.or_else(|| look_up(STAND, &n.name, &n.base, n.left)).unwrap_or_default();
        // Hanging there is all it does when others stand, skate and land.
        let feet = if self.floats { 0.0 } else { 1.0 };
        for (pose, w) in [
            (HOVER, d.hover * feet),
            (SKATE, d.skate * feet),
            (BOOST, d.boost),
            (LAUNCH, d.launch),
            (BRAKE, d.brake),
            (if self.planted > 0.5 { DIG } else { RECLINE }, d.recline),
            (ALIGHT, d.alights * feet),
            (CHARGE, d.charge),
            (LAND, d.land * feet),
        ] {
            if w > 0.0 {
                let look = |pose: &[Joint]| look_up(pose, &n.name, &n.base, n.left);
                let ahead = match pose {
                    _ if !self.reaches_out() => None,
                    CHARGE => look(DRAWN_UP),
                    LAUNCH => look(SPEARHEAD),
                    _ => None,
                };
                let mut own = ahead.or_else(|| look(pose)).unwrap_or_default();
                if self.legs.is_some() && self.two.mirrored > 0.0 && pose == SKATE && LEG.contains(&n.base.as_str()) {
                    // Going to its left, the left leg is the first.
                    let joint = LEG.iter().position(|joint| *joint == n.base).unwrap_or_default();
                    let other = look_up(pose, PAIR[usize::from(!n.left)][joint], &n.base, !n.left).unwrap_or_default();
                    own = own.lerp(other * Vec3::new(1.0, -1.0, -1.0), self.two.mirrored);
                }
                a = a.lerp(own, w.min(1.0));
            }
        }
        if d.walk > 0.0
            && !self.floats
            && let Some(b) = walking(&n.base, n.left, self.four.as_ref().map_or(d.stride, |(four, _)| four.round * TAU))
        {
            // It walks as it stands.
            let bent = match n.base.as_str() {
                _ if !self.hammers => 0.0,
                "pelvis" | "torso" => -10.0,
                "thigh" => 20.0,
                "shin" => -34.0,
                "foot" => 24.0,
                _ => 0.0,
            };
            a = a.lerp(b + Vec3::X * bent, d.walk.min(1.0));
        }
        if self.hammers {
            a = self.behind_its_fists(n, a);
        }
        if self.cabled {
            let pose = |pose: &[Joint]| look_up(pose, &n.name, &n.base, n.left);
            a = pose(STORM).map_or(a, |storm| a.lerp(storm, d.storm));
            a = pose(THROW).map_or(a, |throw| a.lerp(throw, d.aim));
        }
        if self.yoked {
            let pose = |pose: &[Joint]| look_up(pose, &n.name, &n.base, n.left);
            a = pose(EMPTY).map_or(a, |down| a.lerp(down, 0.8 * (1.0 - d.bare)));
            a = pose(PRESIDE).map_or(a, |open| a.lerp(open, d.primed));
        }
        if self.swears || self.knifed || self.lanced {
            a = self.under_a_vow(n, a);
        }
        if self.four.is_some() {
            a = self.on_four_legs(n, a);
        }
        let stance = a;
        // The hips and chest share the lean. Planted legs stay where they are and let the hips move.
        let lean = Vec3::new(-d.lean.x, 0.0, -d.lean.y);
        match n.base.as_str() {
            "pelvis" => a += lean * 0.55,
            "torso" => a += lean * 0.45,
            "thigh" => a -= lean * 0.55 * self.planted,
            // An arm hangs straight down on the side that it lies over to, and out of the way of the legs that catch it as it stops.
            "upper_arm" => {
                let out = if n.left { -1.0 } else { 1.0 };
                a.z += out * ((-lean.z * out).max(0.0) * 0.8 + 9.0 * d.brake.max(d.charge).max(d.skate * 0.5));
            }
            "head" => a += Vec3::X * (d.look * 0.6).clamp(-14.0, 26.0) * (1.0 - d.aims.bends) - lean * 0.7,
            _ => {}
        }
        // Empty hands have nothing to aim.
        let raised = self.raised(n);
        if raised > 0.0
            && !self.swears
            && !self.knifed
            && !(self.lanced && n.base != "torso")
            && !self.hammers
            && !self.cabled
            && !self.yoked
            && !(self.chested && n.base != "torso")
            && let Some(b) = look_up(AIM, &n.name, &n.base, n.left)
        {
            let over_knees = self.four.is_some() && n.base != "torso";
            a = a.lerp(b, if over_knees { raised.min(LOWERS) } else { raised });
        }
        for (pose, w) in
            [(JOINED, d.joined), (REACH, d.reaches), (GRIP, d.grips), (HURL, d.hurls), (LIMP, d.limp), (STRAIN, d.locks)]
        {
            if w > 0.0
                && let Some(b) = look_up(pose, &n.name, &n.base, n.left)
            {
                a = a.lerp(b, w.min(1.0));
            }
        }
        a = self.bowed(n, a);
        let both = if self.great.is_some() && !self.coiled && !self.chested && !self.swears {
            // With the blade there is nothing left to turn for.
            1.0 - blade::stowed(d.bare)
        } else {
            self.armed
        };
        let twist = if self.armed > 0.0 { TWIST } else { self.carry.twist };
        match n.base.as_str() {
            "torso" => a.y += twist * both,
            // It lays its head to the sight.
            "head" => a += self.carry.sights * d.steady - Vec3::Y * twist * both,
            _ => {}
        }
        if d.bare > 0.0 || self.sworded {
            a += look_up(BARED, &n.name, &n.base, n.left).unwrap_or_default() * d.bare;
            let share = if self.sworded { 1.0 } else { d.bare };
            // A gun as long as a mech that is bolted to the chest goes where that goes: into the ground, and through its own legs.
            let free = if self.chested { CHESTED } else { 1.0 };
            let twist = d.swing.twist() * share * free;
            // It cuts from the hips, where those are free to turn.
            // On four legs less of it is there, and the chest has already made up for three quarters of what the hips turn.
            let (from_hips, made_up, bent) = match &self.four {
                Some(_) => (twist * self.hips_cut() * 0.45, 4.0, 0.05),
                None if self.legs.is_some() => (twist * self.hips_cut(), 1.0, 0.6),
                None => (0.0, 1.0, 0.6),
            };
            let (leans, strides) = d.swing.leans(self.manner.blade);
            let leans = leans * free;
            let ahead = if n.left { -strides } else { strides } * share * (1.0 - 0.6 * self.planted);
            match n.base.as_str() {
                "pelvis" => a += Vec3::new(-0.4 * leans * share, from_hips, 0.0),
                "torso" => a += Vec3::new(-bent * leans * share, twist - from_hips * made_up, 0.0),
                "head" => a += Vec3::new(0.7 * leans * share, -twist, 0.0),
                "thigh" => a.x += 24.0 * ahead,
                // The one behind trails, the one ahead is drawn up.
                "shin" => a.x -= 14.0 * ahead.abs(),
                _ => {}
            }
        }
        a = self.carried_on(n, stance, a);
        // It puts its chest out and its arms aside for the guns in there.
        match n.base.as_str() {
            "torso" => a.x += 5.0 * d.gates,
            "head" => a.x -= 5.0 * d.gates,
            "upper_arm" => a.z += if n.left { -9.0 } else { 9.0 } * d.gates,
            _ => {}
        }
        if d.guard > 0.0 && self.shielded {
            a = raised::behind_it(&n.name, a, d.guard);
        }
        if self.reaches_out() && !n.left {
            // It is carried out of the way of the knees and level, or its end would be in the ground whenever the mech bends. But it
            // tips down before it gets into the arm behind it.
            let gun = 1.0 - self.away();
            let carried = gun * (1.0 - self.raised(n));
            a += look_up(BESIDE, &n.name, &n.base, false).unwrap_or_default() * carried;
            if n.base == "hand" {
                let level = a.x.lerp(-self.bent_above(n) - DIPS, carried);
                a.x = a.x.lerp(level.clamp(-OUTSTRETCHED.1, -OUTSTRETCHED.0), gun);
            }
        }
        // In a gun that is worn over the arm the hand can only go along with that.
        if self.links > 0 && n.base == "hand" {
            a = sleeves::GRIPS.lerp(a, self.away());
        }
        // A shield nearly as tall as the mech hangs upright beside it until it is raised, however the arm is bent.
        if n.base == BULWARK && n.shape.bounds().is_some_and(|(low, high)| (high - low).max_element() > raised::TOWERS) {
            let arm = self.nodes.iter().filter(|n| n.left && ["shoulder", "upper_arm", "forearm"].contains(&n.base.as_str()));
            let bent: f32 = arm.map(|n| n.angle.x).sum();
            a.x += (raised::LEANS - bent * 0.85) * (1.0 - d.guard);
        }
        // It is never quite still: slow breathing, and a shudder when the engines strain.
        let t = self.time;
        let k = n.rest.x * 1.7 + n.rest.y;
        let idle = match n.base.as_str() {
            "torso" => Vec3::new((t * 1.3).sin() * 0.7, (t * 0.7).sin() * 0.8, 0.0),
            "head" => Vec3::new(0.0, (t * 0.45).sin() * 5.0, 0.0),
            "upper_arm" => Vec3::new((t * 1.3 + 0.6).sin() * 1.0, 0.0, 0.0),
            _ => Vec3::ZERO,
        };
        a + idle * (1.0 - d.boost)
            + self.wrestles(n)
            + Vec3::new((t * 83.0 + k * 5.0).sin(), (t * 71.0 + k * 3.0).sin(), (t * 97.0 + k).sin()) * d.shake
    }

    /// What somebody does who is held, and what two do who push against each other. Both take a second and more, and nobody holds
    /// still for that long.
    fn wrestles(&self, n: &Node) -> Vec3 {
        let d = &self.drive;
        let t = self.time;
        let side = if n.left { 1.0 } else { 0.0 };
        let mut a = Vec3::ZERO;
        if d.limp > 0.0 {
            // It kicks with one leg after the other and beats about with its arms, and all of that has its own time.
            let kicks = (t * 8.5 + side * 2.6).sin();
            let beats = (t * 6.7 + side * 1.9 + 0.7).sin();
            a += d.limp
                * match n.base.as_str() {
                    "torso" => Vec3::new((t * 6.7).sin() * 4.0, (t * 4.3).sin() * 7.0, (t * 5.1 + 1.0).sin() * 3.0),
                    "head" => Vec3::new((t * 6.7 - 0.8).sin() * 7.0, (t * 4.3 - 0.8).sin() * 9.0, 0.0),
                    "thigh" => Vec3::new(kicks * 13.0, 0.0, 0.0),
                    "shin" => Vec3::new((t * 8.5 + side * 2.6 - 1.1).sin() * 14.0 - 6.0, 0.0, 0.0),
                    "upper_arm" => Vec3::new(beats * 11.0, 0.0, (t * 5.3 + side * 2.2).sin() * 8.0),
                    "forearm" => Vec3::new((t * 6.7 + side * 1.9 - 0.4).sin() * 12.0, 0.0, 0.0),
                    _ => Vec3::ZERO,
                };
        }
        if d.locks > 0.0 {
            // Two who look at each other are half a turn apart, so one gains what the other has to give.
            let (_, yaw) = self.level_turn();
            let heaves = (t * 6.0 + yaw).sin();
            let digs = (t * 6.0 + yaw + if n.left { 0.6 } else { 2.4 }).sin();
            a += d.locks
                * match n.base.as_str() {
                    "pelvis" => Vec3::new(-heaves * 12.0, (t * 3.0 + yaw).sin() * 8.0, 0.0),
                    "torso" => Vec3::new(-heaves * 15.0, -(t * 3.0 + yaw).sin() * 14.0, (t * 3.0 + yaw).cos() * 3.0),
                    "head" => Vec3::new(heaves * 12.0, (t * 3.0 + yaw).sin() * 4.0, 0.0),
                    "upper_arm" => Vec3::X * heaves * 8.0,
                    "forearm" => Vec3::X * -heaves * 15.0,
                    "thigh" => Vec3::X * digs * 20.0,
                    "shin" => Vec3::X * -(digs + 1.0) * 15.0,
                    _ => Vec3::ZERO,
                };
        }
        a
    }

    /// What its own weight does to a stance: whatever hangs from the body or stands on it is left behind by every push and comes
    /// after it, the hips turn after the feet and the chest doesn't, and legs in the air trail behind. `stance` is without
    /// what leans or bends the body, which is as the chest sees it and not as the hips do.
    fn carried_on(&self, n: &Node, stance: Vec3, a: Vec3) -> Vec3 {
        let d = &self.drive;
        let two = &self.two;
        let push = self.turn.inverse() * two.push;
        let loose = (1.0 - d.limp.max(d.grips).max(d.locks)).clamp(0.0, 1.0);
        let of = |push: f32, much: f32, most: f32| {
            let much = push * much * loose * self.manner.heft;
            much / (1.0 + (much / most).abs())
        };
        let turning = two.turning.to_degrees();
        let turned = if self.legs.is_some() { two.hips() * self.stands() } else { 0.0 };
        match n.base.as_str() {
            "pelvis" if self.legs.is_some() => {
                let added = Quat::from_rotation_y(-turned.to_radians()) * (a - stance).with_y(0.0);
                Vec3::new(stance.x + added.x, a.y + turned, stance.z + added.z)
            }
            "torso" => a + Vec3::new(of(-push.z, 0.03, 8.0), -turned - of(turning, 0.02, 7.0), of(push.x, 0.03, 7.0)),
            // It looks where it turns before the rest of it gets there, and keeps its eyes level.
            "head" => a + Vec3::new(of(push.z, 0.02, 6.0), of(turning, 0.045, 16.0), of(-push.x, 0.02, 5.0)),
            "upper_arm" => a + Vec3::new(of(push.z, 0.05, 13.0) - of(push.y, 0.02, 7.0), 0.0, of(-push.x, 0.04, 10.0)),
            "forearm" => a + Vec3::X * (of(push.z, 0.03, 9.0) - of(push.y, 0.03, 9.0)),
            "skirt_front" | "skirt_side" | "skirt_rear" => {
                a + Vec3::new(of(push.z, 0.06, 14.0) - of(push.y, 0.02, 8.0), 0.0, of(-push.x, 0.05, 12.0))
            }
            "thigh" | "shin" if self.legs.is_some() => {
                let free = (1.0 - self.planted) * (1.0 - 0.7 * d.launch) * loose;
                let (_, yaw) = self.level_turn();
                let (thigh, shin) = two.trails(n.left, yaw, self.going);
                a + free * if n.base == "thigh" { Vec3::new(thigh.x, 0.0, thigh.y) } else { Vec3::X * shin }
            }
            _ => a,
        }
    }

    /// How far it stands upright, from 0 to 1, and the way that it looks, in radians.
    fn level_turn(&self) -> (f32, f32) {
        let ahead = self.turn * Vec3::NEG_Z;
        (smooth(0.9, 0.985, (self.turn * Vec3::Y).y), (-ahead.x).atan2(-ahead.z))
    }

    /// What its legs have to know about this step of time.
    fn moment(&self, dt: f32) -> two::Moment {
        let d = &self.drive;
        let (upright, yaw) = self.level_turn();
        two::Moment {
            at: self.at,
            yaw,
            over: self.over,
            going: self.going,
            planted: if self.floats { 0.0 } else { smooth(0.0, 1.0, self.planted) * self.stands() * upright },
            walk: d.walk.clamp(0.0, 1.0),
            skate: d.skate.clamp(0.0, 1.0),
            cut: (d.swing.twist() * d.bare + self.blow().0).to_radians() * self.hips_cut(),
            urge: self.shifts(),
            hips: self.manner.hips,
            heft: self.manner.heft,
            dt,
        }
    }

    /// How much its legs stand or hang by themselves, and are not thrown about or stretched out behind.
    fn stands(&self) -> f32 {
        let d = &self.drive;
        1.0 - d.launch.max(d.limp).max(d.leap).max(d.locks).clamp(0.0, 1.0)
    }

    /// How much of the turn of a cut comes out of the hips.
    fn hips_cut(&self) -> f32 {
        (0.4 * self.manner.blade).min(0.7)
    }

    /// How far a part of an arm is raised to shoot, or how much the rest of it helps.
    fn raised(&self, n: &Node) -> f32 {
        let d = &self.drive;
        match n.base.as_str() {
            "upper_arm" | "forearm" | "hand" if d.aims.hands[usize::from(n.left)].is_some() => d.aims.raised[usize::from(n.left)],
            _ => d.aim,
        }
        .clamp(0.0, 1.0)
    }

    /// Bends the stance `a` toward what it aims at. Planted legs stay where they are, and give at the knees.
    fn bowed(&self, n: &Node, a: Vec3) -> Vec3 {
        let bow = &self.bow;
        let turn = |a: Vec3, by: Vec2, most: f32| Vec3::new(aim::bent(a.x, by.x, most), a.y + by.y, a.z);
        match n.base.as_str() {
            "pelvis" => turn(a, bow.hips, 58.0),
            "torso" => turn(a, bow.chest, 42.0),
            "head" => a + bow.head.extend(0.0),
            "thigh" | "shin" | "foot" | "toe" if !self.floats => {
                // In the air they hang behind, half as far round as the hips.
                let back = self.planted.max(0.45);
                let a = if n.base == "thigh" { a - Vec3::X * bow.hips.x * back } else { a };
                a.lerp(look_up(LAND, &n.name, &n.base, n.left).unwrap_or_default(), bow.knees * self.planted)
            }
            // The plates in front make room for a chest that comes down.
            "skirt_front" => a - Vec3::X * 0.5 * bow.hips.x.min(0.0),
            _ => a,
        }
    }

    /// Works out how the body is to be bent now.
    fn bend(&self) -> Bow {
        let d = &self.drive;
        let Some(mark) = d.aims.mark.filter(|_| d.aims.bends > 0.0) else { return Bow::default() };
        let way = self.turn.inverse() * (mark - (self.at + self.turn * Vec3::Y * 11.0));
        let footing = if self.planted < 0.5 {
            Footing::Air
        } else if self.four.is_some() {
            Footing::Four
        } else {
            Footing::Ground
        };
        Bow::toward(way, footing, d.launch.max(d.charge).max(d.recline).clamp(0.0, 1.0)).scaled(d.aims.bends)
    }

    /// Its head is bowed as long as it keeps its vow, and every blow comes from the hips.
    fn under_a_vow(&self, n: &Node, a: Vec3) -> Vec3 {
        let d = &self.drive;
        let (twist, back, gives) = self.blow();
        let gives = gives * self.planted * (1.0 - d.launch);
        // The hips go along, and the leg on the side of the arm that strikes steps into it.
        let hips = if self.legs.is_some() { twist * self.hips_cut() } else { 0.0 };
        let steps = 0.22 * self.manner.blade * if n.left { -twist } else { twist };
        match n.base.as_str() {
            "pelvis" => a + Vec3::new(0.35 * back, hips, 0.0),
            "torso" => a + Vec3::new(0.65 * back, twist - hips, 0.0),
            // It looks at whoever this is for.
            "head" => a - Vec3::new(0.8 * back + 17.0 * d.vow, 0.85 * twist, 0.0),
            "thigh" | "shin" | "foot" | "toe" => {
                let a = if n.base == "thigh" { a - Vec3::X * 0.35 * back * self.planted } else { a };
                let low = a.lerp(look_up(LAND, &n.name, &n.base, n.left).unwrap_or_default(), gives);
                if n.base == "thigh" { low + Vec3::X * steps } else { low }
            }
            _ => a,
        }
    }

    /// How far its chest turns to its left for a blow with what is no blade, how far it leans back, both in degrees, and how far its
    /// legs give.
    fn blow(&self) -> (f32, f32, f32) {
        let d = &self.drive;
        if !(self.swears || self.knifed || self.lanced) {
            return (0.0, 0.0, 0.0);
        }
        let (twist, back, gives) = d.bout.body(if self.knifed || self.lanced { 0.0 } else { 1.0 - d.vow });
        let guns = 1.0 - d.bare;
        (twist * guns, back * guns, gives * guns)
    }

    /// Where the body goes over its feet, to the right, up and back and in meters, for what the arms do.
    fn shifts(&self) -> Vec3 {
        let d = &self.drive;
        let own = self.manner.blade;
        let (_, back, _) = self.blow();
        // Walking, it carries itself over from one foot to the other.
        let walk = if self.legs.is_some() { Vec3::X * -0.55 * d.walk * d.stride.cos() } else { Vec3::ZERO };
        // It is pushed back over its heels by a great gun, and goes after its fists.
        let kick = Vec3::Z * 0.45 * d.kick.min(1.6);
        let fists = if self.hammers {
            Vec3::new(0.0, -0.5 * d.struck, 0.5 * d.drawn * (1.0 - d.leap) - 1.3 * d.struck)
        } else {
            Vec3::ZERO
        };
        // Standing about, it shifts its weight from one leg to the other now and then, and breathes.
        let t = self.time;
        let stands = (1.0 - d.walk.max(d.skate).max(d.steady).max(d.launch)).clamp(0.0, 1.0);
        let shifting = smooth(-0.5, 0.5, (t * 0.62).sin()) - 0.5;
        let idles = Vec3::new(shifting * 0.55, (t * 1.3).sin() * 0.07, (t * 0.41).sin() * 0.12) * stands;
        (walk + kick + idles) * self.manner.heft
            + d.swing.shifts() * d.bare * own * if self.chested { CHESTED } else { 1.0 }
            + (Vec3::Z * (0.045 * back).clamp(-1.6, 1.0) + fists) * own
            // After whoever it has just thrown.
            + Vec3::new(0.0, -0.5, -1.5) * d.hurls
    }

    /// The long plates of a coat lie on the legs under them, whatever those do.
    fn lie_on_the_legs(&mut self) {
        let leg = |left: bool| self.nodes.iter().find(|n| n.base == "thigh" && n.left == left).map_or(0.0, |n| n.angle.x);
        let legs = [leg(false), leg(true)];
        if !self.nodes.iter().any(|n| n.base == APRON || n.base == TRAIN) {
            return;
        }
        for n in &mut self.nodes {
            let own = legs[usize::from(n.left)];
            n.angle.x = match n.base.as_str() {
                "skirt_front" => n.angle.x.max(own - 7.0),
                "skirt_rear" => n.angle.x.min(own + 9.0),
                APRON => n.angle.x.max(legs[0].max(legs[1]) - 12.0),
                TRAIN => n.angle.x.min(legs[0].min(legs[1]) + 12.0),
                _ => continue,
            };
        }
    }

    /// The arms of a mech with hammers on them are never at its sides, and it goes at things with all of its body.
    fn behind_its_fists(&self, n: &Node, a: Vec3) -> Vec3 {
        let d = &self.drive;
        let pose = |pose: &[Joint]| look_up(pose, &n.name, &n.base, n.left);
        if let (Some(guard), Some(cocked), Some(struck)) = (pose(GUARD), pose(COCKED), pose(STRUCK)) {
            // Flat out, they get a little of what the stance wants.
            let held = guard.lerp(a, 0.25 * d.launch.max(d.boost));
            return held.lerp(cocked, d.drawn).lerp(struck, d.struck);
        }
        let a = pose(LEAP).map_or(a, |leap| a.lerp(leap, d.leap));
        // It winds itself up from the ground, and throws all of its back after them.
        match n.base.as_str() {
            "torso" => a - Vec3::X * (10.0 * d.drawn * (1.0 - d.leap) + 14.0 * d.struck),
            "head" => a + Vec3::X * (14.0 * d.drawn * (1.0 - d.leap) + 14.0 * d.struck),
            // Down on its haunches, as far as it stands on them.
            "thigh" => a + Vec3::X * 20.0 * d.drawn * self.planted * (1.0 - d.leap),
            "shin" => a - Vec3::X * 38.0 * d.drawn * self.planted * (1.0 - d.leap),
            "foot" => a + Vec3::X * 18.0 * d.drawn * self.planted * (1.0 - d.leap),
            _ => a,
        }
    }

    /// Legs that never carry anything: they trail behind it, swim a little, and hang straight down as it goes up.
    fn dangles(&self, n: &Node) -> Vec3 {
        let going = self.turn.inverse() * self.going;
        let ahead = (-going.z / 95.0).clamp(-0.8, 1.5);
        let aside = (going.x / 95.0).clamp(-1.2, 1.2);
        let rise = (going.y / 60.0).clamp(-1.0, 1.0);
        let out = if n.left { -1.0 } else { 1.0 };
        // They kick as the dome closes, one a little after the other.
        let kick = self.closed(if n.left { 0.16 } else { 0.06 });
        let sway = (self.time * 0.8 + out * 0.7).sin();
        let bend = (1.0 - rise.max(0.0)) * (1.0 - 0.45 * ahead.clamp(0.0, 1.0));
        match n.base.as_str() {
            "thigh" => {
                let first = if n.left { 9.0 } else { 24.0 };
                Vec3::new(first * bend - 40.0 * ahead - 9.0 * kick + 3.0 * sway, 0.0, 6.0 * out - 16.0 * aside)
            }
            "shin" => Vec3::new((if n.left { -24.0 } else { -40.0 }) * bend + 14.0 * kick - 9.0 * ahead, 0.0, -7.0 * aside),
            "foot" => Vec3::new(-20.0 * bend - 10.0 + 12.0 * kick, 0.0, 0.0),
            "toe" => Vec3::X * (8.0 - 14.0 * kick),
            "skirt_front" => Vec3::new(14.0 - 26.0 * ahead + 5.0 * kick, 0.0, 5.0 * out),
            _ => Vec3::new(-20.0 * ahead, 0.0, (9.0 + 5.0 * kick) * out - 10.0 * aside),
        }
    }

    /// How far the dome is closed, from 0 to 1, or was this much of a beat ago: in quickly, and slowly out again.
    fn closed(&self, ago: f32) -> f32 {
        let beat = (self.pulse - ago).rem_euclid(1.0);
        let part = if beat < 0.28 { beat / 0.28 } else { (1.0 - beat) / 0.72 };
        part * part * (3.0 - 2.0 * part)
    }

    /// Where its root is: over the ground, if it doesn't stand on it.
    fn root(&self) -> Vec3 {
        if !self.floats {
            let off = if self.legs.is_some() { self.two.off() } else { Vec3::ZERO };
            return self.at + self.turn * off;
        }
        let bob = 0.3 * (self.time * 0.9).sin() + 0.45 * self.closed(0.2);
        self.at + Vec3::Y * (HUNG.1 + (HUNG.0 - HUNG.1) * self.low + bob)
    }

    /// The cables are flung out as they strike, and never twice the same way.
    fn fling(&mut self) {
        let (storm, time) = (self.drive.storm, self.time);
        for i in 0..self.nodes.len() {
            let lower = self.nodes[i].base.starts_with("sting");
            if !lower && !["cable", "whip"].iter().any(|upper| self.nodes[i].base.starts_with(upper)) {
                continue;
            }
            let hangs = if lower { self.nodes[i].parent.unwrap_or(i) } else { i };
            let out = self.nodes[hangs].rest.with_y(0.0).normalize_or_zero();
            let (phase, along) = (i as f32 * 2.4, out.cross(Vec3::Y));
            let whip = along * 0.55 * (time * 6.1 + phase).sin() + Vec3::Y * 0.35 * (time * 7.7 + phase * 1.7).sin();
            let far = if lower { 0.5 + 0.7 * (time * 5.3 + phase).sin() } else { 0.85 };
            if let Some(swing) = &mut self.nodes[i].swing {
                swing.flung = (out * far + whip) * storm;
            }
        }
    }

    /// Where the cables end.
    pub fn stings(&self) -> impl Iterator<Item = Vec3> {
        self.nodes.iter().filter(|n| n.ends_a_cable()).filter_map(|n| Some(end_of(n, n.shape.bounds()?.0.y)))
    }

    /// Where the cables are held, bend and end.
    pub fn cables(&self) -> impl Iterator<Item = [Vec3; 3]> {
        let ends = self.nodes.iter().filter(|n| n.ends_a_cable());
        ends.filter_map(|n| {
            let (bend, end) = (Vec3::from(n.world.translation), end_of(n, n.shape.bounds()?.0.y));
            // A short one is a single piece.
            let short = n.base.starts_with("whip");
            Some(if short {
                [bend, bend.midpoint(end), end]
            } else {
                [self.nodes[n.parent?].world.translation.into(), bend, end]
            })
        })
    }

    /// One of the cables strikes at a place. Which one is as good as chance, among those on that side. Says where it ends.
    pub fn lash(&mut self, to: Vec3, chance: f32) -> Option<Vec3> {
        let toward = |n: &Node| {
            let end = Vec3::from(n.world.translation);
            let way = (to - self.at).with_y(0.0).normalize_or_zero();
            let own = (end - self.at).with_y(0.0).normalize_or_zero();
            own.dot(way) + 0.7 * (chance * 91.0 + n.rest.x * 13.0 + n.rest.y * 7.0).sin()
        };
        let stings = self.nodes.iter().enumerate().filter(|(_, n)| n.ends_a_cable());
        let (one, _) = stings.map(|(i, n)| (i, toward(n))).max_by(|a, b| a.1.total_cmp(&b.1))?;
        let end = end_of(&self.nodes[one], self.nodes[one].shape.bounds()?.0.y);
        let way = (to - end).normalize_or(Vec3::NEG_Y);
        for i in [Some(one), self.nodes[one].parent].into_iter().flatten() {
            // What a short one hangs from doesn't swing.
            if let Some(swing) = &mut self.nodes[i].swing {
                swing.lash(way);
            }
        }
        Some(end)
    }

    /// Each piece of a tail stays behind as the one ahead of it turns, and more so toward the end.
    fn trails(&self, n: &Node) -> Vec3 {
        let step = n.base.strip_prefix("tail").and_then(|at| at.parse().ok()).unwrap_or(4.0_f32);
        let going = self.turn.inverse() * self.going;
        let fast = (going.length() / 90.0).min(1.0);
        // Standing it hangs in a curve and sways. At speed it streams out straight.
        let curl =
            [8.0, 0.0, 8.0, 0.0, 10.0][step as usize % 5] * (1.0 - fast) + self.drive.boost * 6.0 + self.drive.launch * 10.0;
        let sway = (self.time * 0.9 - step * 0.8).sin() * (3.0 + 3.0 * fast) + (self.time * 5.3 - step).sin() * 2.0 * fast;
        let aside = (going.x * 0.12).clamp(-13.0, 13.0);
        let rise = (going.y * 0.12).clamp(-11.0, 11.0);
        // Up like a scorpion's before it strikes, and down hard as it does.
        let raised = 9.0 * self.drive.drawn * (1.0 - self.drive.leap) - 12.0 * self.drive.struck;
        Vec3::new(curl - rise - raised, sway + aside, 0.0)
    }

    /// How far all that a part hangs from is bent down or up together, in degrees: turned back by as much, it is level.
    fn bent_above(&self, n: &Node) -> f32 {
        std::iter::successors(n.parent, |up| self.nodes[*up].parent).map(|up| self.nodes[up].angle.x).sum()
    }

    /// The stances were made for two legs. On four the hips stay closer to level and face ahead, and the
    /// chest makes up for it, so that head, arms and engines are as they were.
    fn on_four_legs(&self, n: &Node, a: Vec3) -> Vec3 {
        /// The share of a stance that the hips take.
        const SHARE: Vec3 = Vec3::new(0.42, 0.25, 0.5);
        match n.base.as_str() {
            "pelvis" => a * SHARE,
            "torso" => {
                let hips = self.nodes.iter().find(|n| n.base == "pelvis").map_or(Vec3::ZERO, |n| n.angle);
                a + hips * (Vec3::ONE / SHARE - Vec3::ONE)
            }
            "upper_arm" | "forearm" | "hand" => {
                let mut over = look_up(OVER_KNEES, &n.name, &n.base, n.left).unwrap_or_default();
                if n.base == "upper_arm" {
                    // The further it bends down between its knees, the higher its arms have to come.
                    let bent = |part: &str| self.nodes.iter().find(|n| n.base == part).map_or(0.0, |n| n.angle.x);
                    over.x += RISES * (-bent("pelvis") - bent("torso")).clamp(0.0, 40.0);
                } else if n.base == "hand" {
                    over.x = (-self.bent_above(n) - DIPS).clamp(-140.0, 0.0);
                }
                a.lerp(over, 1.0 - self.away())
            }
            _ => a,
        }
    }

    /// Moves every joint toward where it should be. Heavy parts answer slowly and overshoot a
    /// little, light ones follow at once, and loose plates swing last: that lag is the weight.
    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        self.turned = (self.turned + dt * 26.0 * self.drive.barrels) % std::f32::consts::TAU;
        self.chest_turned = (self.chest_turned + dt * 34.0 * self.drive.chest) % std::f32::consts::TAU;
        self.drums_turned = (self.drums_turned + dt * 9.0 * self.drive.drums) % std::f32::consts::TAU;
        for (turned, speed) in self.rotors_turned.iter_mut().zip(self.drive.rotors) {
            *turned = (*turned + dt * 30.0 * speed) % std::f32::consts::TAU;
        }
        self.flash = (self.flash - dt * 5.0).max(0.0);
        self.spin += dt * (2.0 + 70.0 * self.drive.thrust.max(self.drive.charge * 0.7).min(1.4));
        self.bow = self.bend();
        self.two.feel(&self.moment(dt));
        self.steady.iter_mut().for_each(|arm| arm.settle(dt));
        for i in 0..self.nodes.len() {
            let want = self.want(&self.nodes[i]);
            let n = &mut self.nodes[i];
            let (stiff, damp) = match n.base.as_str() {
                // A blow with the blade comes out of the chest.
                "torso" if (self.drive.bare > 0.5 || self.sworded) && self.drive.swing != blade::Swing::Low => (420.0, 0.8),
                "pelvis" | "torso" | "thigh" | "shin" | "foot"
                    if (self.swears || self.knifed || self.lanced) && self.drive.bout.is_struck() =>
                {
                    (420.0, 0.85)
                }
                // It throws itself back: a dash is over before it would get there otherwise.
                "pelvis" | "torso" if self.drive.recline > 0.6 => (330.0, 0.74),
                // Hands that shut on somebody, or throw them, and somebody who is thrown about.
                "torso" | "shoulder" | "upper_arm" | "forearm" | "hand" | "head"
                    if self.drive.grips.max(self.drive.hurls).max(self.drive.locks) > 0.2 =>
                {
                    (420.0, 0.8)
                }
                // Arms that go out for somebody have a quarter of a second for it.
                "torso" | "shoulder" | "upper_arm" | "forearm" | "hand" if self.drive.reaches > 0.1 && self.drive.limp < 0.2 => {
                    (230.0, 0.7)
                }
                "thigh" | "shin" | "upper_arm" | "forearm" if self.drive.limp > 0.2 => (150.0, 0.45),
                "pelvis" | "torso" => (62.0, 0.72),
                // Legs that walk have to keep up with the ground.
                "thigh" | "shin" | "foot" if self.drive.walk > 0.5 => (900.0, 0.9),
                "thigh" | "shin" => (105.0, 0.76),
                "foot" | "toe" => (170.0, 0.8),
                "engine" => (150.0, 0.6),
                "skirt_front" | "skirt_side" | "skirt_rear" => (60.0, 0.34),
                APRON | TRAIN => (30.0, 0.24),
                // They snap up, and lie down again at their leisure.
                _ if n.base.starts_with(COLLAR) => {
                    if want.x > n.angle.x {
                        (320.0, 0.55)
                    } else {
                        (26.0, 0.9)
                    }
                }
                // A hammer goes off all at once.
                "upper_arm" | "forearm" if self.drive.struck > 0.3 => (620.0, 0.8),
                "shoulder" | "upper_arm" => (70.0, 0.6),
                "tail0" | "tail1" | "tail2" | "tail3" | "fluke" => (46.0, 0.42),
                "head" => (110.0, 0.75),
                // Thrown out at once and a little too far, and back in their own time.
                _ if n.base.starts_with(SPINE) || n.base.starts_with(FLAP) => {
                    if want.x > n.angle.x + 4.0 {
                        (560.0, 0.55)
                    } else {
                        (70.0, 0.7)
                    }
                }
                SHIELD => (240.0, 0.68),
                VISOR => {
                    if want.x < n.angle.x {
                        (520.0, 0.6)
                    } else {
                        (260.0, 0.55)
                    }
                }
                _ if n.out.is_some() => (210.0, 0.5),
                _ => (95.0, 0.62),
            };
            let a = (want - n.angle) * stiff - n.speed * 2.0 * damp * f32::sqrt(stiff);
            n.speed += a * dt;
            n.angle += n.speed * dt;
        }
        self.lie_on_the_legs();
        if let Some(scales) = &mut self.scales {
            // Behind a shut shield there is only so much room.
            let shut = self.nodes.iter().find(|n| n.base == SHIELD).map_or(0.0, |n| n.angle.x / 100.0);
            scales.step(self.drive.scales * (1.0 - 0.5 * shut.clamp(0.0, 1.0)), dt);
        }
        self.low = (self.low + if self.grounded { dt / 0.35 } else { -dt / 0.5 }).clamp(0.0, 1.0);
        // It is not taken up before the blade is out of the way.
        let takes = self.drive.finisher.is_some() && self.drive.bare < 0.05;
        self.armed = (self.armed + if takes { dt / 0.7 } else { -dt / 0.5 }).clamp(0.0, 1.0);
        self.pulse += dt * (0.3 + 0.8 * self.drive.thrust.max(self.drive.storm).min(1.3));
        self.fling();
        let stands = self.grounded && !self.floats;
        let change = if stands { dt / 0.07 } else { -dt / 0.3 };
        self.planted = (self.planted + change).clamp(0.0, 1.0);
        let change = (self.going - self.went) / dt.max(1e-4);
        let fall = if self.weightless { 0.0 } else { FALLS };
        let moves = Moves { going: self.going, change, fall, time: self.time };
        self.went = self.going;
        self.settle(dt, &moves);
        self.waited += dt;
    }

    /// A gun in one hand goes off, or one that both hold: that arm is thrown up and back, and the chest turns after
    /// it. Around 1 is the kick of a great shell. The joints' own springs bring it all home again.
    pub fn recoil(&mut self, left: bool, hard: f32) {
        let side = if left { -1.0 } else { 1.0 };
        // Both arms hold on to a great weapon, and go where that goes.
        let alone = self.great.is_none() || self.coiled;
        let arm = &mut self.steady[usize::from(left)];
        arm.thrown = arm.thrown.max((hard * 3.0).min(1.0));
        self.two.shove(Vec3::Z * 5.0 * hard * self.manner.heft);
        for n in &mut self.nodes {
            let own = alone && n.left == left;
            n.speed += hard
                * match n.base.as_str() {
                    "torso" if alone => Vec3::new(72.0, -125.0 * side, 0.0),
                    "torso" => Vec3::new(110.0, -40.0 * side, 0.0),
                    "pelvis" => Vec3::new(30.0, -45.0 * side, 0.0),
                    // It keeps its eyes on the target.
                    "head" => Vec3::new(-60.0, 120.0 * side, 0.0),
                    "upper_arm" if own => Vec3::new(-210.0, 0.0, 60.0 * side),
                    "forearm" if own => Vec3::new(430.0, 0.0, 0.0),
                    "hand" if own => Vec3::new(90.0, 0.0, 0.0),
                    "shoulder" if n.left == left => Vec3::new(90.0, 0.0, 0.0),
                    "skirt_front" | "skirt_side" | "skirt_rear" => Vec3::new(70.0, 0.0, 40.0 * side),
                    _ => Vec3::ZERO,
                };
        }
    }

    /// Something strikes it, going `way` in the world: the body gives that way, and the head and the loose plates
    /// whip after it. Around 1 is a great shell.
    /// `at` is where it struck, from the middle of the mech.
    pub fn jolt(&mut self, way: Vec3, hard: f32, at: Vec3) {
        let hard = hard * self.manner.heft;
        let way = self.turn.inverse() * way * hard;
        // Struck off its middle it is turned round, too.
        let round = (self.turn.inverse() * at).cross(way).y.clamp(-4.0, 4.0);
        // Pushed back it tips back, and pushed to its right it tips over to the right.
        let tips = Vec3::new(way.z, 0.0, -way.x);
        self.two.shove(way.with_y(0.0) * 9.0);
        for n in &mut self.nodes {
            n.speed += match n.base.as_str() {
                "pelvis" => tips * 75.0,
                "torso" => tips * 230.0 + Vec3::Y * 75.0 * round,
                "head" => tips * -230.0,
                // What hangs is left behind.
                "upper_arm" => tips * 210.0,
                "forearm" => tips * 230.0,
                "skirt_front" | "skirt_side" | "skirt_rear" => tips * 150.0,
                _ => Vec3::ZERO,
            };
        }
    }

    /// Moves the cloak on by as much as the joints were since the last time. Once a frame is enough for it, however
    /// many steps those take.
    pub(crate) fn drape(&mut self) {
        /// It doesn't make up for more than this, in seconds, and goes no further than that in one step.
        const MOST: f32 = 0.05;
        const LONG: f32 = 0.025;
        let waited = std::mem::take(&mut self.waited);
        let went = std::mem::replace(&mut self.cloak_went, self.going);
        let Some(mut cloak) = self.cloak.take() else { return };
        if waited > 1e-4 {
            let change = (self.going - went) / waited;
            let fall = if self.weightless { 0.0 } else { FALLS };
            let around = self.around(Moves { going: self.going, change, fall, time: self.time });
            let steps = (waited.min(MOST) / LONG).ceil();
            (0..steps as u32).for_each(|_| cloak.step(&around, waited.min(MOST) / steps));
        }
        self.cloak = Some(cloak);
    }

    /// What there is round a cloak, with all places counted from where the mech is.
    fn around(&self, moves: Moves) -> Around {
        /// What the cloth lies on. A box round a part is larger than the part, so they are taken a bit smaller.
        const UNDER: [(&str, Vec3); 8] = [
            ("shoulder", Vec3::new(0.86, 0.8, 0.86)),
            ("upper_arm", Vec3::splat(0.9)),
            ("forearm", Vec3::new(0.86, 0.95, 0.86)),
            ("thigh", Vec3::new(0.86, 0.95, 0.86)),
            ("shin", Vec3::new(0.84, 0.95, 0.84)),
            ("skirt_side", Vec3::splat(0.95)),
            ("engine", Vec3::new(0.8, 0.9, 0.8)),
            ("gill", Vec3::splat(0.9)),
        ];
        let from_here = |place: Affine3A| Affine3A { translation: place.translation - bevy::math::Vec3A::from(self.at), ..place };
        let solid = |n: &Node| {
            let (_, share) = UNDER.iter().find(|(part, _)| n.base.starts_with(part)).filter(|_| !self.is_away(n))?;
            let (low, high) = n.shape.bounds()?;
            let place = from_here(n.drawn() * Affine3A::from_translation((low + high) / 2.0));
            Some(Solid { place, half: (high - low) / 2.0 * *share, left: n.left })
        };
        let shoulder = |left: bool| self.nodes.iter().find(|n| n.base == "shoulder" && n.left == left);
        let [right, left] = self.exhausts();
        let wash = |(mouth, way, wide): (Vec3, Vec3, f32), left: bool| Wash {
            mouth: mouth - self.at,
            way,
            wide,
            thrust: self.drive.thrust.min(1.6),
            left,
        };
        Around {
            shoulders: [false, true].map(|left| shoulder(left).map_or(Affine3A::IDENTITY, |n| from_here(n.drawn()))),
            solids: self.nodes.iter().filter_map(solid).collect(),
            washes: [wash(right, false), wash(left, true)],
            right: self.direction("torso", Vec3::X),
            moves,
            // Clear of the armor while that is open.
            spread: self.spread.max(self.drive.bare * 0.6),
            damage: self.drive.damage,
        }
    }

    /// Turns an engine from where the stance has it toward the way it should blow.
    fn aim_engine(&mut self, i: usize, dt: f32) {
        /// Beside the mech's back it can go all the way round, to fly backward.
        const ROUND: f32 = 2.0;
        let (world, left) = (self.nodes[i].world, self.nodes[i].left);
        let way = world.transform_vector3(Vec3::NEG_Y).normalize_or(Vec3::NEG_Y);
        let want = self.drive.exhaust.map_or(Vec3::ZERO, |to| {
            let side = if left { -1.0 } else { 1.0 };
            // Past the hips on either side, so that what they blow goes by the mech and not over its sights.
            let past = 0.6 * self.drive.astern + 0.22 * self.drive.recline;
            let to = (to + self.turn * Vec3::X * side * past).normalize_or(way);
            let chest = self.nodes[i].parent.map_or(self.turn, |p| self.nodes[p].world.to_scale_rotation_translation().1);
            // The way its end goes, as the chest sees it.
            let goes = chest.inverse() * (to - way * way.dot(to)).normalize_or_zero();
            let out = goes.x * side;
            let far = SWINGS.lerp(if out > 0.0 { OUT } else { IN }, out.abs());
            let far = far.lerp(THROUGH, (-goes.z).clamp(0.0, 1.0));
            Quat::from_rotation_arc(way, to).to_scaled_axis().clamp_length_max(far.lerp(ROUND, self.drive.astern))
        });
        let swung = self.swing[usize::from(left)].step(want, dt);
        self.nodes[i].world.matrix3 = bevy::math::Mat3A::from_quat(swung) * world.matrix3;
    }

    /// Turns an arm from where the joints have it, all of it about the shoulder, until the gun in its hand points at what it is to
    /// hit.
    fn aim_arm(&mut self, upper: usize, dt: f32) {
        let left = self.nodes[upper].left;
        let side = usize::from(left);
        let share = self.drive.aims.raised[side].clamp(0.0, 1.0) * (1.0 - self.away());
        let burn = self.drive.aims.burns[side].filter(|_| self.away() == 0.0);
        let Some(barrel) = &self.barrels[side] else { return };
        // How it lies now, and how it would without the kick that is still in it.
        let chest = self.nodes[upper].parent.map_or(Affine3A::IDENTITY, |up| self.nodes[up].world);
        let shoulder = self.nodes[upper].world.translation;
        let down = |turn: &dyn Fn(&Node) -> Quat| {
            barrel.chain.iter().fold(chest, |up, part| {
                let n = &self.nodes[*part];
                up * Affine3A::from_rotation_translation(turn(n), n.rest)
            })
        };
        let now = down(&|n| self.local(n));
        if let Some(burn) = burn {
            // A kick may throw the arm back, but the barrel stays on its beam.
            let way = now.transform_vector3(barrel.way).normalize_or(Vec3::NEG_Z);
            let end = now.transform_point3(barrel.end) - Vec3::from(shoulder);
            let mut turn = Quat::IDENTITY;
            for _ in 0..5 {
                turn = Quat::from_rotation_arc(way, burn.out_of(Vec3::from(shoulder) + Vec3::Y * self.lifted + turn * end));
            }
            self.steady[side].hold(self.turn.inverse() * turn * way);
            let world = &mut self.nodes[upper].world;
            world.matrix3 = bevy::math::Mat3A::from_quat(turn) * world.matrix3;
            return;
        }
        let Some(to) = self.drive.aims.hands[side] else { return };
        if share <= 0.0 {
            return self.steady[side].rest();
        }
        let thrown = smooth(0.0, 1.0, self.steady[side].thrown);
        let calm = if thrown > 0.0 { down(&|n| self.at_rest(n)) } else { now };
        let way = |gun: Affine3A| gun.transform_vector3(barrel.way).normalize_or(Vec3::NEG_Z);
        let end = |gun: Affine3A| gun.transform_point3(barrel.end) - Vec3::from(shoulder);
        let (way, end) = (way(now).lerp(way(calm), thrown).normalize_or(Vec3::NEG_Z), end(now).lerp(end(calm), thrown));
        let body = Quat::from_mat3a(&chest.matrix3);
        let want = aim::turn_to(to, shoulder.into(), end, way, body, if left { -1.0 } else { 1.0 }) * way;
        let want = self.turn * self.steady[side].follow(self.turn.inverse() * want, dt);
        let turn = Quat::IDENTITY.slerp(Quat::from_rotation_arc(way, want.normalize_or(way)), share);
        let world = &mut self.nodes[upper].world;
        world.matrix3 = bevy::math::Mat3A::from_quat(turn) * world.matrix3;
    }

    /// The way a joint is turned once its springs have come to rest.
    fn at_rest(&self, n: &Node) -> Quat {
        match n.base.as_str() {
            "upper_arm" | "forearm" => quat(self.want(n)),
            "hand" => self.wrist(self.want(n)),
            _ if self.is_gun(n) => {
                self.level(n.parent.map_or(Vec3::ZERO, |hand| self.want(&self.nodes[hand]))) * quat(self.want(n))
            }
            _ => self.local(n),
        }
    }

    /// Turns a gun that is bolted on toward `to`, as far as there is room.
    fn aim_bolted(&mut self, i: usize, to: Option<Vec3>, share: f32, most: f32) {
        let Some(to) = to.filter(|_| share > 0.0) else { return };
        let world = self.nodes[i].world;
        let way = world.transform_vector3(Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
        let turn = aim::nod(way, (to - Vec3::from(world.translation)).normalize_or(way), most * share.min(1.0));
        self.nodes[i].world.matrix3 = bevy::math::Mat3A::from_quat(turn) * world.matrix3;
    }

    fn settle(&mut self, dt: f32, moves: &Moves) {
        let root = Affine3A::from_rotation_translation(self.turn, self.root());
        // It draws up as it closes.
        let closed = CLOSES * self.closed(0.0);
        let bell = Vec3::new(1.03 - closed, 0.97 + closed, 1.03 - closed);
        let urge = self.shifts();
        let hips = self.four.as_mut().map(|(four, _)| {
            let (at, turn, going, grounded) = (self.at, self.turn, self.going, self.grounded);
            let now = Moment { at, turn, going, grounded, drive: &self.drive, ground: &self.ground, urge, dt: dt.max(1e-4) };
            four.step(&now);
            four.hips_at(&now)
        });
        for i in 0..self.nodes.len() {
            let up = self.nodes[i].parent.map_or(root, |p| self.nodes[p].world);
            let swung = self.nodes[i].swing.as_mut().map(|swing| swing.step(up.to_scale_rotation_translation().1, moves, dt));
            let n = &self.nodes[i];
            let r = swung.unwrap_or_else(|| self.local(n));
            self.nodes[i].world = match hips {
                Some(hips) if n.parent.is_none() => hips * Affine3A::from_quat(r),
                _ if n.base == BELL => up * Affine3A::from_scale_rotation_translation(bell, r, n.rest),
                _ if n.tucked() => up * Affine3A::from_scale_rotation_translation(Vec3::splat(TUCKED), r, n.rest),
                _ => up * Affine3A::from_rotation_translation(r, n.rest + self.slid(n)),
            };
            match self.nodes[i].base.as_str() {
                "engine" => self.aim_engine(i, dt),
                "upper_arm" => self.aim_arm(i, dt),
                "chestgun" => self.aim_bolted(i, self.drive.aims.chest, smooth(0.6, 1.0, self.drive.gates), 0.3),
                "rack" => self.aim_bolted(i, self.drive.aims.racks, self.drive.aims.racked, 0.6),
                _ => {}
            }
            if self.armed > 0.0 {
                self.hang_up(i);
            }
        }
        match self.great {
            Some(sword) if self.swears => self.bear(sword, dt),
            Some(great) => self.hold(great, dt),
            None => {}
        }
        if self.gated {
            self.close_the_gate();
        }
        if self.knifed {
            self.thrust_knives(dt);
        }
        if self.lanced {
            self.couch_the_lance(dt);
        }
        if self.drive.bare > 0.0 || self.sworded {
            let hand = self.nodes.iter().position(|n| n.name == "hand_R");
            let was = hand.map(|hand| self.nodes[hand].world);
            self.wield(dt);
            // Whatever is left in that hand goes along, so that it already points where the blade is going to.
            if let Some((hand, was)) = hand.zip(was).filter(|_| self.burnt() < 1.0) {
                let moved = self.nodes[hand].world * was.inverse();
                for n in self.nodes.iter_mut().filter(|n| n.held.is_some_and(|held| self.carried[held].by == hand)) {
                    n.world = moved * n.world;
                }
            }
        }
        if self.armed > 0.0 {
            self.take_up(dt);
        }
        if self.links > 0 {
            self.feed();
        }
        if let Some((four, legs)) = &self.four {
            let hips = self.nodes[self.nodes[legs[0][0]].parent.expect("a leg hangs from the hips")].world;
            for (parts, places) in legs.iter().zip(four.reach(hips)) {
                parts.iter().zip(places).for_each(|(part, place)| self.nodes[*part].world = place);
            }
        } else if self.planted == 0.0 {
            self.lifted = 0.0;
        } else {
            // The lowest corner of either sole sits on the deck.
            let mut low = f32::MAX;
            for n in &self.nodes {
                let corners: &[Vec3] = match n.base.as_str() {
                    "foot" => &[
                        Vec3::new(0.7, -1.15, 1.9),
                        Vec3::new(-0.7, -1.15, 1.9),
                        Vec3::new(0.8, -1.15, -1.0),
                        Vec3::new(-0.8, -1.15, -1.0),
                    ],
                    "toe" => &[Vec3::new(0.7, -0.42, -1.6), Vec3::new(-0.7, -0.42, -1.6)],
                    _ => continue,
                };
                for c in corners {
                    low = low.min(n.world.transform_point3(*c).y);
                }
            }
            let planted = self.planted * self.planted * (3.0 - 2.0 * self.planted);
            self.lifted = (self.at.y - low) * planted;
            for n in &mut self.nodes {
                n.world.translation.y += self.lifted;
            }
        }
        self.plant_feet(dt);
        for n in &mut self.nodes {
            match n.sent(&self.drive) {
                Some(Jet::Away(at, turn, size)) => {
                    n.world = Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, at);
                }
                // Too small to see, but not nothing: it still has to have an inverse.
                Some(Jet::Gone) => n.world.matrix3 *= 0.001,
                _ => {}
            }
        }
        self.fold_lost_arms();
    }

    /// Puts both feet flat on the ground, where they stay until they take a step, and bends the legs for that.
    fn plant_feet(&mut self, dt: f32) {
        /// How high the ankle is over the sole, and how far it is behind the joint of the toes.
        const ANKLE: f32 = 1.15;
        const BALL: f32 = 1.0;
        let Some(legs) = self.legs else { return };
        let now = self.moment(dt);
        let at = |i: usize| Vec3::from(self.nodes[i].world.translation);
        let points = |i: usize| {
            let ahead = self.nodes[i].world.transform_vector3(Vec3::NEG_Z);
            (-ahead.x).atan2(-ahead.z)
        };
        let mut stances =
            legs.map(|[thigh, shin, foot, _]| Stance { hip: at(thigh), knee: at(shin), ankle: at(foot), yaw: points(foot) });
        let placed = self.two.place(&now, stances);
        let firm = self.two.firm(now.planted * (1.0 - now.walk) * self.manner.footing, dt);
        if firm <= 0.0 {
            self.two.stoop(0.0, dt);
            return;
        }
        // On its toes, where the stance has it like that.
        let heels = legs.map(|[.., toe]| (-self.nodes[toe].angle.x).clamp(0.0, 40.0).to_radians());
        let mut ankles = [Vec3::ZERO; 2];
        let mut short = 0.0_f32;
        for i in 0..2 {
            let to = placed[i].at.with_y(self.at.y + ANKLE + BALL * heels[i].sin() + placed[i].lift);
            ankles[i] = stances[i].ankle.lerp(to, firm);
            short = short.max(two::short_of(&stances[i], ankles[i]));
        }
        // As low as it has to be for both to reach the ground.
        let short = self.two.stoop(short.min(3.0), dt);
        self.lifted -= short;
        self.nodes.iter_mut().for_each(|n| n.world.translation.y -= short);
        for stance in &mut stances {
            for joint in [&mut stance.hip, &mut stance.knee, &mut stance.ankle] {
                joint.y -= short;
            }
        }
        let mut moved = [[Affine3A::IDENTITY; 4]; 2];
        for (i, [_, _, foot, toe]) in legs.into_iter().enumerate() {
            let [thigh, shin] = two::reach(&stances[i], ankles[i]);
            let turned = |world: Affine3A, to: Quat| {
                let from = Quat::from_mat3a(&world.matrix3);
                from.slerp(to, firm)
            };
            let was = self.nodes[foot].world;
            let ankle = shin.transform_point3(stances[i].ankle);
            let level = Quat::from_rotation_y(placed[i].yaw);
            let sole = Affine3A::from_rotation_translation(turned(was, level * Quat::from_rotation_x(-heels[i])), ankle);
            let toes = self.nodes[toe].world;
            let joint = sole.transform_point3(self.nodes[toe].rest);
            let tips = Affine3A::from_rotation_translation(turned(toes, level), joint);
            moved[i] = [thigh, shin, sole * was.inverse(), tips * toes.inverse()];
        }
        for n in &mut self.nodes {
            if let Some([side, joint]) = n.leg {
                n.world = moved[side][joint] * n.world;
            }
        }
    }

    /// What was lost is as good as nothing, and at the shoulder.
    fn fold_lost_arms(&mut self) {
        for side in [0, 1] {
            if !self.lost[side] {
                continue;
            }
            let shoulder = self.nodes.iter().find(|n| n.base == "upper_arm" && usize::from(n.left) == side);
            let Some(shoulder) = shoulder.map(|n| n.world.translation) else { continue };
            for n in self.nodes.iter_mut().filter(|n| n.arm == Some(side)) {
                n.world = Affine3A { matrix3: bevy::math::Mat3A::from_diagonal(Vec3::splat(TUCKED)), translation: shoulder };
            }
        }
    }

    pub fn has_lost(&self, left: bool) -> bool {
        self.lost[usize::from(left)]
    }

    /// Everything below an upper arm is gone, or is there again with the next step.
    pub(crate) fn lose(&mut self, left: bool, gone: bool) {
        self.lost[usize::from(left)] = gone;
        self.fold_lost_arms();
    }

    /// The entity of an upper arm.
    pub(crate) fn upper_part(&self, left: bool) -> Option<Entity> {
        self.nodes.iter().find(|n| n.base == "upper_arm" && n.left == left).map(|n| n.entity)
    }

    /// An arm as it is now: the upper one first, then whatever hangs from it and can be seen. If its gun hangs on the hips
    /// while there is something else in the hand, that is apart.
    pub(crate) fn arm_of(&self, left: bool) -> [Vec<Jointed>; 2] {
        let upper = self.nodes.iter().position(|n| n.base == "upper_arm" && n.left == left);
        let below = |i: &usize| self.nodes[*i].arm == Some(usize::from(left)) && !self.is_away(&self.nodes[*i]);
        let apart = |i: &usize| {
            let mut up = Some(*i);
            self.away() > 0.3
                && std::iter::from_fn(|| up.inspect(|i| up = self.nodes[*i].parent)).any(|i| self.is_gun(&self.nodes[i]))
        };
        let (guns, arm): (Vec<_>, Vec<_>) = (0..self.nodes.len()).filter(below).partition(apart);
        [upper.into_iter().chain(arm).collect::<Vec<_>>(), guns].map(|parts| self.jointed(&parts))
    }

    /// From the space of an upper arm's model to the world, and how long it is, down to the elbow.
    pub(crate) fn upper_arm(&self, left: bool) -> Option<(Affine3A, f32)> {
        let i = self.nodes.iter().position(|n| n.base == "upper_arm" && n.left == left)?;
        let elbow = self.nodes.iter().find(|n| n.parent == Some(i) && n.base == "forearm");
        Some((self.nodes[i].drawn(), elbow.map_or(4.0, |n| n.rest.length())))
    }

    /// Lays the belts from the drums on its back to the guns, wherever those are.
    fn feed(&mut self) {
        let down = if self.weightless { Vec3::ZERO } else { Vec3::NEG_Y };
        for left in [false, true] {
            let find = |base: &str| self.nodes.iter().find(|n| n.left == left && n.base == base);
            let (Some(gun), Some(first)) = (find("gun"), find("belt0")) else { continue };
            let belt = Belt::between(first.world, gun.world, left, self.links, down);
            for n in self.nodes.iter_mut().filter(|n| n.left == left) {
                if let Some(link) = sleeves::which_link(&n.base) {
                    n.world = belt.link(link, self.links);
                }
            }
        }
    }

    /// How far its arms have let go of its own guns, from 0 to 1.
    fn away(&self) -> f32 {
        blade::stowed(self.drive.bare).max(self.hung())
    }

    /// How far those are on their way to the hips, which is where they go for whatever else it is handed.
    fn hung(&self) -> f32 {
        smooth(0.0, 0.6, self.armed)
    }

    /// How much of what it holds has burned away for its blade, from 0 to 1.
    fn burnt(&self) -> f32 {
        blade::burnt(self.drive.bare)
    }

    /// Where the hand or the arm is that carries something.
    fn carries(&self, carried: &Carried) -> Vec3 {
        self.nodes[carried.by].world.transform_point3(carried.on)
    }

    /// The fires that run over what it holds, as it draws its blade or puts it away.
    pub fn fires(&self) -> impl Iterator<Item = Fire> {
        let done = self.burnt();
        let burns = self.carried.iter().filter(move |held| {
            let lost = self.nodes[held.root].arm.is_some_and(|side| self.lost[side]);
            0.0 < done && done < 1.0 && !lost
        });
        burns.map(move |held| held.fire(self.nodes[held.root].world, self.carries(held), done))
    }

    /// Whether a gun in a hand hangs on the hips while there is something else in that.
    fn is_gun(&self, n: &Node) -> bool {
        n.base != "emitter" && n.parent.is_some_and(|p| self.nodes[p].base == "hand")
    }

    /// Moves a gun toward its place on the hips.
    fn hang_up(&mut self, i: usize) {
        if !self.is_gun(&self.nodes[i]) {
            return;
        }
        let there = self.on_the_hips(self.nodes[i].left);
        self.nodes[i].world = mix(self.nodes[i].world, there, self.hung());
    }

    fn on_the_hips(&self, left: bool) -> Affine3A {
        let hips = self.nodes.iter().find(|n| n.base == "pelvis").map_or(Affine3A::IDENTITY, |n| n.world);
        let (at, turn) = blade::holster(left, if self.four.is_some() { 1.6 } else { 0.0 });
        hips * Affine3A::from_rotation_translation(turn, at)
    }

    /// Bends the right arm to where the blade is swung, and puts out what only shows with it.
    fn wield(&mut self, dt: f32) {
        let mut held = self.held;
        let crowds = blade::Crowds { shoulder: self.hammers || self.coiled, chest: self.chested, four: self.four.is_some() };
        held.follow(self.drive.swing, self.drive.fast, crowds, dt, &mut self.hurry);
        self.held = held;
        // Where the arm is the sword, it is never put away.
        let share = if self.sworded { 1.0 } else { blade::drawn(self.drive.bare) };
        let find = |part: &str| self.nodes.iter().position(|n| !n.left && n.base == part);
        if let (Some(upper), Some(fore), Some(hand)) = (find("upper_arm"), find("forearm"), find("hand")) {
            let shoulder = Vec3::from(self.nodes[upper].world.translation);
            let fist = self.turn * held.turn;
            let wrist = shoulder + self.turn * held.fist - fist * FIST;
            let places = self.arm([upper, fore, hand], wrist, fist, 1.0, self.turn);
            for (part, place) in [upper, fore, hand].into_iter().zip(places) {
                self.nodes[part].world = mix(self.nodes[part].world, place, share);
            }
            // What is strapped to the forearm goes with it.
            let mut strapped = if self.sworded { vec![fore, hand] } else { vec![fore] };
            for i in 0..self.nodes.len() {
                let n = &self.nodes[i];
                let Some(up) = n.parent.filter(|up| i != hand && !n.tucked() && strapped.contains(up)) else { continue };
                let place = self.nodes[up].world * Affine3A::from_rotation_translation(self.local(n), n.rest + self.slid(n));
                self.nodes[i].world = place;
                strapped.push(i);
            }
        }
        for i in 0..self.nodes.len() {
            let n = &self.nodes[i];
            if !n.tucked() {
                continue;
            }
            let Some(up) = n.parent.map(|p| self.nodes[p].world) else { continue };
            let out = blade::out(&n.base, self.drive.bare);
            let at = n.rest + blade::inside(&n.base) * (1.0 - out);
            let turn =
                if n.base == "emitter" { Quat::IDENTITY } else { Quat::from_rotation_x(-blade::swung(&n.base, self.drive.bare)) };
            // Never quite nothing, which couldn't be turned round again.
            self.nodes[i].world = up * Affine3A::from_scale_rotation_translation(Vec3::splat(out.max(TUCKED)), turn, at);
        }
    }

    /// Where an upper arm, a forearm and a hand go for the wrist to be there and the hand turned like this.
    fn arm(&self, [upper, fore, hand]: [usize; 3], wrist: Vec3, fist: Quat, out: f32, body: Quat) -> [Affine3A; 3] {
        let shoulder = Vec3::from(self.nodes[upper].world.translation);
        let (long, short) = (self.nodes[fore].rest.length(), self.nodes[hand].rest.length());
        // It can't reach further than it is long.
        let wrist = shoulder + (wrist - shoulder).clamp_length_max(long + short - 0.02);
        let elbow = bend(shoulder, wrist, long, short, body * Vec3::new(out * 0.9, -0.7, 0.5));
        let hinge = (elbow - shoulder).cross(wrist - elbow).normalize_or(body * Vec3::X);
        // Both hang down from their joints when nothing turns them.
        let along = |way: Vec3| {
            let up = -way.normalize_or(Vec3::NEG_Y);
            Quat::from_mat3(&Mat3::from_cols(hinge, up, hinge.cross(up)))
        };
        [(along(elbow - shoulder), shoulder), (along(wrist - elbow), elbow), (fist, wrist)]
            .map(|(turn, at)| Affine3A::from_rotation_translation(turn, at))
    }

    /// Where the blade leaves the torch, which way it points, and which way it cuts.
    pub fn blade(&self) -> Option<(Vec3, Vec3, Vec3)> {
        let torch = |n: &&Node| n.base == CUP || n.base == "emitter" && self.drive.bare > 0.4;
        let torch = self.nodes.iter().find(torch)?.world;
        let way = |local: Vec3| torch.transform_vector3(local).normalize_or(local);
        Some((torch.transform_point3(blade::root()), way(Vec3::NEG_Z), way(Vec3::Y)))
    }

    /// Where a sword in both hands begins and ends, and which way its edge looks. Nothing while it is sealed.
    pub fn greatsword(&self) -> Option<(Vec3, Vec3, Vec3)> {
        let sword = self.nodes[self.great.filter(|_| self.swears && self.drive.vow < 0.5)?].world;
        Some((
            sword.transform_point3(greatsword::ROOT),
            sword.transform_point3(greatsword::TIP),
            sword.transform_vector3(Vec3::Y),
        ))
    }

    /// The same for whatever is in its right hand and its left one, if that is a blade: a sword in both of them counts for the
    /// right.
    pub fn blades(&self) -> [Option<(Vec3, Vec3, Vec3)>; 2] {
        let knife = |left: bool| {
            let knife = self.nodes.iter().find(|n| n.base == KNIFE && n.left == left)?.world;
            let (root, tip, edge) = knives::blade(left);
            Some((knife.transform_point3(root), knife.transform_point3(tip), knife.transform_vector3(edge)))
        };
        let lance = || {
            let lance = self.nodes.iter().find(|n| n.base == LANCE)?.world;
            let (root, tip, edge) = lance::head();
            Some((lance.transform_point3(root), lance.transform_point3(tip), lance.transform_vector3(edge)))
        };
        [self.greatsword().or_else(|| knife(false)).or_else(lance), knife(true)]
    }

    /// The middles of the seals on its case, or of that where they were.
    pub fn seals(&self) -> [Vec3; 4] {
        let sword = self.great.map_or(Affine3A::IDENTITY, |great| self.nodes[great].world);
        [3.1, 6.6, 10.1, 13.3].map(|at| sword.transform_point3(Vec3::NEG_Z * at))
    }

    /// Both fists.
    pub fn fists(&self) -> [Vec3; 2] {
        ["hand_R", "hand_L"]
            .map(|hand| self.nodes.iter().find(|n| n.name == hand).map_or(self.at, |n| n.world.transform_point3(FIST)))
    }

    /// Where heat leaves the open armor, and which way.
    pub fn gills(&self) -> impl Iterator<Item = (Vec3, Vec3)> {
        self.nodes.iter().filter(|n| n.base.starts_with("gill")).map(|n| {
            let way = n.world.transform_vector3(Vec3::new(0.0, -1.0, 0.25)).normalize_or(Vec3::Y);
            (n.world.transform_point3(Vec3::new(0.0, -1.0, 0.2)), way)
        })
    }

    /// How far a weapon for both hands is raised.
    fn held_up(&self) -> f32 {
        let [right, left] = self.drive.aims.raised;
        self.drive.aim.max(right).max(left).clamp(0.0, 1.0)
    }

    /// Puts a weapon that takes both hands in front of the chest, and both hands on it.
    fn hold(&mut self, great: usize, dt: f32) {
        /// On the shoulder it looks up a little instead.
        const SHOULDERED: Vec3 = Vec3::new(8.0, 0.0, 0.0);
        const CHESTED: Vec3 = Vec3::new(-3.0, 0.0, 0.0);
        let Some(chest) = self.nodes[great].parent else { return };
        // It goes with the chest wherever that leans, but not where it twists.
        let untwisted = if self.coiled || self.chested { 0.0 } else { -self.nodes[chest].angle.y.to_radians() };
        let untwisted = Quat::from_rotation_y(untwisted);
        let (_, body, at) = (self.nodes[chest].world * Affine3A::from_quat(untwisted)).to_scale_rotation_translation();
        let carried = body
            * match (self.coiled, self.chested) {
                (true, _) => quat(SHOULDERED),
                (_, true) => quat(CHESTED),
                _ => self.carry.carried,
            };
        // Barrels as long as a mech never look further down than this, however low the chest goes with a cut or a dash. They
        // would be in the ground.
        const DOWN: f32 = -0.2;
        let ahead = carried * Vec3::NEG_Z;
        let carried = if self.chested && ahead.y < DOWN {
            let level = (ahead.with_y(0.0).normalize_or(self.turn * Vec3::NEG_Z) * (1.0 - DOWN * DOWN).sqrt()).with_y(DOWN);
            Quat::from_rotation_arc(ahead, level) * carried
        } else {
            carried
        };
        // A long one is pointed where it flies.
        let carried = if self.carry.leads {
            let ahead = Transform::default().looking_to(self.turn * Vec3::new(0.0, 0.12, -1.0), body * Vec3::Y).rotation;
            carried.slerp(ahead, self.drive.boost.max(self.drive.launch).clamp(0.0, 1.0))
        } else {
            carried
        };
        let want = self.drive.great.map_or(carried, |way| {
            let aimed = Transform::default().looking_to(way, body * Vec3::Y).rotation;
            carried.slerp(aimed, self.held_up())
        });
        // Something this heavy doesn't snap round.
        self.points = if self.time < 0.1 { want } else { self.points.slerp(want, 1.0 - (-18.0 * dt).exp()) };
        let up = self.carry.shouldered * self.drive.steady * self.held_up();
        // One that stands beside it comes up to the shoulder as it is turned to where it points.
        let raised = smooth(0.0, 1.0, self.held_up().max(self.drive.boost).max(self.drive.launch));
        let beside = self.carry.alone.map_or(Vec3::ZERO, |alone| alone.beside * (1.0 - raised));
        let middle = |turn: Quat| at + body * (self.nodes[great].rest + up + beside) + turn * Vec3::Z * self.drive.kick;
        let away = self.away();
        if let Some(burn) = self.drive.aims.burns[0].filter(|_| away == 0.0) {
            // But with a beam coming out of it, it lies along that, and a kick only drives it straight back.
            let end = self.nodes[great].world.inverse().transform_point3(self.gun(false).0);
            for _ in 0..5 {
                let way = burn.out_of(middle(self.points) + Vec3::Y * self.lifted + self.points * end);
                self.points = Transform::default().looking_to(way, body * Vec3::Y).rotation;
            }
        }
        let turn = self.points;
        let middle = middle(turn);
        let gun = Affine3A::from_rotation_translation(turn, middle);
        // On the way to the hips the hands let go of it. What is built into the mech stays where it is.
        let (built_in, hung) = (self.coiled || self.chested, self.hung());
        let gun = if hung > 0.0 && !built_in { mix(gun, self.on_the_hips(false), hung) } else { gun };
        self.nodes[great].world = gun;
        for i in 0..self.nodes.len() {
            if self.nodes[i].parent == Some(great) {
                self.nodes[i].world = gun * {
                    let n = &self.nodes[i];
                    Affine3A::from_rotation_translation(self.local(n), n.rest + self.slid(n))
                };
            }
        }

        if self.chested {
            return;
        }
        // A cannon on the shoulder is only held while it aims, and the left arm stays free.
        let (hands, held) = if self.coiled { (1, self.held_up()) } else { (2, 1.0) };
        let grips = if self.coiled { [SHOULDER_GRIP, GRIPS[1]] } else { self.carry.grips };
        // For the blade the right hand keeps hold of what is left of it.
        let loose = [if built_in { away } else { hung }, away].map(|away| away.max(1.0 - held));
        if let Some(alone) = self.carry.alone {
            let fist = body.slerp(turn, raised) * self.carry.fists[0];
            let grip = gun.transform_point3(alone.grip.lerp(self.carry.grips[0], raised));
            self.put_hand(false, grip - fist * FIST, fist, 1.0, body, loose[0]);
            // The other is behind its back, and comes out from there when it flies.
            let chest = self.nodes[chest].world;
            let turned = Quat::from_mat3a(&chest.matrix3);
            let flies =
                self.drive.boost.max(self.drive.launch).max(self.drive.recline).max(self.drive.reaches).max(self.drive.limp);
            let loose = loose[1].max(smooth(0.0, 0.7, flies));
            self.put_hand(true, chest.transform_point3(alone.wrist), turned * alone.fist, -1.0, turned, loose);
            return;
        }
        for (left, grip, out) in [(false, grips[0], 1.0), (true, grips[1], -1.0)].into_iter().take(hands) {
            let fist = turn * self.carry.fists[usize::from(left)];
            let wrist = self.carry.wrist(left, gun.transform_point3(grip), fist);
            self.put_hand(left, wrist, fist, out, body, loose[usize::from(left)]);
        }
    }

    /// Puts both halves of its shield where they are, and the hands on them if they are shut.
    fn close_the_gate(&mut self) {
        let Some(chest) = self.nodes.iter().find(|n| n.base == "torso") else { return };
        let leaning = Quat::from_mat3a(&chest.world.matrix3);
        let untwisted = leaning * Quat::from_rotation_y(-chest.angle.y.to_radians());
        let (joint, away) = (chest.world, self.away());
        let up = smooth(0.0, 1.0, self.drive.guard) * (1.0 - away);
        // It goes along with the gun behind it, but it is a wall, and no wall leans far.
        let faces = untwisted.slerp(self.points, 0.6);
        let apart = smooth(0.0, 1.0, self.drive.open);
        for left in [false, true] {
            let find = |part: &str| self.nodes.iter().position(|n| n.left == left && n.base == part);
            let (Some(leaf), Some(fore)) = (find(POSTERN), find("forearm")) else { continue };
            let hangs = gate::on_the_arm(left, self.turn.slerp(untwisted, 0.7), self.nodes[fore].world);
            let shut = gate::shut(left, faces, joint.translation.into(), apart);
            let place = mix(hangs, shut, up);
            let hung = self.hung();
            self.nodes[leaf].world = if left || hung == 0.0 { place } else { mix(place, gate::on_the_back(joint), hung) };
            if up > 0.0 {
                let (grip, fist) = gate::held(left, shut);
                self.put_hand(left, grip - fist * FIST, fist, if left { -1.0 } else { 1.0 }, untwisted, 1.0 - up);
            }
        }
    }

    /// Bends an arm until its hand is there and turned like this, or only as far as it isn't `loose`.
    fn put_hand(&mut self, left: bool, wrist: Vec3, fist: Quat, out: f32, body: Quat, loose: f32) {
        let find = |part: &str| self.nodes.iter().position(|n| n.left == left && n.base == part);
        let (Some(upper), Some(fore), Some(hand)) = (find("upper_arm"), find("forearm"), find("hand")) else { return };
        let places = self.arm([upper, fore, hand], wrist, fist, out, body);
        for (part, place) in [upper, fore, hand].into_iter().zip(places) {
            self.nodes[part].world = if loose > 0.0 { mix(place, self.nodes[part].world, loose) } else { place };
        }
    }

    /// Holds both knives out for a blow, and lets the arms go again once that is over.
    fn thrust_knives(&mut self, dt: f32) {
        self.brace.follow(self.drive.bout, dt);
        let Some(chest) = self.nodes.iter().position(|n| n.base == "torso") else { return };
        let Some(hands) = self.brace.hands.filter(|_| self.brace.on > 0.0) else { return };
        let middle = self.nodes[chest].world.transform_point3(knives::MIDDLE);
        let on = smooth(0.0, 1.0, self.brace.on) * (1.0 - self.away());
        for (left, held) in [(false, hands[0]), (true, hands[1])] {
            let out = if left { -1.0 } else { 1.0 };
            self.put_hand(left, middle + self.turn * held.at, self.turn * held.turn, out, self.turn, 1.0 - on);
        }
        self.bring_what_arms_carry(on);
    }

    /// Holds a lance where that is to be, with the right hand on it, and hangs it across the back while both hands are full.
    fn couch_the_lance(&mut self, dt: f32) {
        let fast = self.drive.launch.max(self.drive.boost).max(self.drive.fast).min(1.0);
        self.couch.follow(self.drive.bout, fast, self.drive.orders, dt);
        let Some(chest) = self.nodes.iter().position(|n| n.base == "torso") else { return };
        let (chest, couch, away) = (self.nodes[chest].world, self.couch, self.away());
        let middle = chest.transform_point3(knives::MIDDLE);
        for (left, held) in [(false, couch.hands[0]), (true, couch.hands[1])] {
            let out = if left { -1.0 } else { 1.0 };
            self.put_hand(left, middle + self.turn * held.at, self.turn * held.turn, out, self.turn, away);
        }
        self.bring_what_arms_carry(1.0);
        let hand = self.nodes.iter().find(|n| n.name == "hand_R").map(|n| n.world);
        let (Some(hand), Some(lance)) = (hand, self.nodes.iter().position(|n| n.base == LANCE)) else { return };
        let slung = Affine3A::from_mat3_translation(chest.matrix3.into(), middle) * lance::on_the_back();
        self.nodes[lance].world = mix(lance::in_hand(hand, couch.slides), slung, self.hung());
    }

    /// What is fixed to an arm goes with it, and `on` is how far a knife points out of its fist as straight as in a blow.
    fn bring_what_arms_carry(&mut self, on: f32) {
        for i in 0..self.nodes.len() {
            let n = &self.nodes[i];
            let Some(up) = n.parent.map(|up| &self.nodes[up]) else { continue };
            if ["upper_arm", "forearm", "hand"].contains(&up.base.as_str()) && !["forearm", "hand"].contains(&n.base.as_str()) {
                let size = Vec3::splat(if n.tucked() { TUCKED } else { 1.0 });
                let turn = if n.base == KNIFE { self.local(n).slerp(Quat::IDENTITY, on) } else { self.local(n) };
                self.nodes[i].world = up.world * Affine3A::from_scale_rotation_translation(size, turn, n.rest);
            }
        }
    }

    /// Puts a sword where it swings that or on its back, and the hands on it that belong there.
    fn bear(&mut self, sword: usize, dt: f32) {
        let Some(chest) = self.nodes[sword].parent else { return };
        let (vow, bout) = (self.drive.vow.clamp(0.0, 1.0), self.drive.bout);
        let (chest, drawn, flies) = (self.nodes[chest].world, 1.0 - vow, self.drive.launch.max(self.drive.boost * 0.7));
        self.grasp.follow(bout, drawn, flies.max(self.drive.fast), dt);
        let grasp = self.grasp;
        let middle = chest.transform_point3(self.nodes[sword].rest);
        // Whatever else it takes into its hands, this goes on its back for that.
        let away = self.away();
        let (reaches, off, both) = greatsword::hands_on(drawn);
        let there =
            |held: greatsword::Held| Affine3A::from_rotation_translation(self.turn * held.turn, middle + self.turn * held.at);
        let slung = Affine3A::from_mat3_translation(chest.matrix3.into(), middle) * greatsword::on_the_back(self.clear);
        let place = mix(slung, there(grasp.sword), off * (1.0 - away));
        self.nodes[sword].world = place;
        for i in 0..self.nodes.len() {
            let n = &self.nodes[i];
            if n.base == SADDLE {
                self.nodes[i].world.translation += chest.matrix3 * bevy::math::Vec3A::Z * self.clear;
            } else if n.base.starts_with(CASE) {
                let (at, turn, there) = greatsword::opened(n.base == "case0", drawn);
                let size = Vec3::splat(if there { 1.0 } else { TUCKED });
                self.nodes[i].world = place * Affine3A::from_scale_rotation_translation(size, turn, n.rest + at);
            }
        }
        let turn = place.to_scale_rotation_translation().1;
        for (left, on, out) in [(false, reaches, 1.0), (true, both * (1.0 - flies.min(1.0)), -1.0)] {
            let find = |part: &str| self.nodes.iter().position(|n| n.left == left && n.base == part);
            let (Some(upper), Some(fore), Some(hand)) = (find("upper_arm"), find("forearm"), find("hand")) else { continue };
            let shoulder = Vec3::from(self.nodes[upper].world.translation);
            let grip = place.transform_point3(if left { LEFT_GRIP } else { Vec3::ZERO });
            let round = greatsword::round_the_hilt(turn, grip, shoulder);
            let free = there(grasp.fists[usize::from(left)]);
            let (_, loose, wrist) = free.to_scale_rotation_translation();
            let (fist, wrist) = (loose.slerp(round, on), wrist.lerp(grip - round * FIST, on));
            // With the afterburner, and for the blade, they do as the arms of others do.
            let own = (1.0 - away) * if on > 0.0 { 1.0 } else { 1.0 - self.drive.launch.min(1.0) * drawn };
            let places = self.arm([upper, fore, hand], wrist, fist, out, self.turn);
            for (part, place) in [upper, fore, hand].into_iter().zip(places) {
                self.nodes[part].world = mix(self.nodes[part].world, place, own);
            }
        }
    }

    /// Puts both hands on what was handed to it, and that in front of its right hip.
    fn take_up(&mut self, dt: f32) {
        let Some(chest) = self.nodes.iter().position(|n| n.base == "torso") else { return };
        let (mut pivot, mut up) = (self.nodes[chest].rest, self.nodes[chest].parent);
        while let Some(i) = up {
            pivot += self.nodes[i].rest;
            up = self.nodes[i].parent;
        }
        // It doesn't go along where the chest only twists.
        let untwisted = Quat::from_rotation_y(-self.nodes[chest].angle.y.to_radians());
        let (_, body, at) = (self.nodes[chest].world * Affine3A::from_quat(untwisted)).to_scale_rotation_translation();
        let way = self.drive.finisher.unwrap_or(body * Vec3::NEG_Z);
        let want = Transform::default().looking_to(way, body * Vec3::Y).rotation;
        // The heaviest thing it ever holds.
        let was = Quat::from_mat3a(&self.finisher.matrix3);
        let turn = if self.armed < 0.1 { want } else { was.slerp(want, 1.0 - (-12.0 * dt).exp()) };
        // Its beam comes out of the middle of it.
        let turn = self.drive.aims.burns[0].map_or(turn, |burn| {
            let way = burn.out_of(self.finisher.translation.into());
            Transform::default().looking_to(way, body * Vec3::Y).rotation
        });
        // It swings up from below.
        let rises = smooth(0.0, 1.0, self.armed);
        let low = Vec3::new(0.0, -3.0, 1.5) * (1.0 - rises);
        let middle = at + body * (FINISHER - pivot + low) + turn * Vec3::Z * self.drive.kick;
        self.finisher = Affine3A::from_rotation_translation(turn, middle);
        for (left, grip, out) in [(false, GRIPS[0], 1.0), (true, GRIPS[1], -1.0)] {
            let find = |part: &str| self.nodes.iter().position(|n| n.left == left && n.base == part);
            let (Some(upper), Some(fore), Some(hand)) = (find("upper_arm"), find("forearm"), find("hand")) else { continue };
            let arm = [upper, fore, hand];
            let fist = turn * Quat::from_rotation_x(0.45);
            let wrist = self.finisher.transform_point3(grip) - fist * FIST;
            for (part, place) in arm.into_iter().zip(self.arm(arm, wrist, fist, out, body)) {
                self.nodes[part].world = mix(self.nodes[part].world, place, rises);
            }
            // What is strapped to them goes along, but not the gun that has gone to the hips.
            let mut moved = arm.to_vec();
            for i in 0..self.nodes.len() {
                let n = &self.nodes[i];
                let strapped = !arm.contains(&i) && !n.tucked() && !self.is_gun(n);
                let Some(up) = n.parent.filter(|up| strapped && moved.contains(up)) else { continue };
                let place = Affine3A::from_rotation_translation(self.local(n), n.rest + self.slid(n));
                self.nodes[i].world = self.nodes[up].world * place;
                moved.push(i);
            }
        }
    }

    /// Where the middle of what was handed to it is, and how that is turned, once it has it.
    pub fn finisher(&self) -> Option<Affine3A> {
        (self.armed > 0.0).then_some(self.finisher)
    }

    fn local(&self, n: &Node) -> Quat {
        if let Some(out) = n.out {
            return Quat::from_axis_angle(out.cross(Vec3::Y).normalize_or(Vec3::X), n.angle.x.to_radians());
        }
        if n.base.starts_with("jaw") || n.base.starts_with(RAIL) {
            let axis = Vec3::NEG_Z.cross(n.rest.with_z(0.0)).normalize_or(Vec3::X);
            return Quat::from_axis_angle(axis, n.angle.x.to_radians());
        }
        if let Some(i) = moving::which_spine(&n.base) {
            return moving::spine(i, n.left, n.size, n.angle.x / 100.0, n.angle.y, n.angle.z).1;
        }
        match n.base.as_str() {
            SHIELD => moving::shield(n.left, n.angle.x / 100.0).1,
            MAST => lance::raised(n.left, self.drive.standards),
            BAND => {
                let side = if n.left { 1.0 } else { -1.0 };
                Quat::from_rotation_y(side * greatsword::PARTS * smooth(0.75, 0.55, self.drive.vow))
            }
            "fan" => Quat::from_rotation_y(if n.left { -self.spin } else { self.spin }),
            "barrels" => Quat::from_rotation_z(self.turned),
            "drum" => Quat::from_rotation_z(if n.left { -self.drums_turned } else { self.drums_turned }),
            "rotor" => Quat::from_rotation_z(self.rotors_turned[usize::from(n.left)]),
            "fan0" | "fan1" => {
                let side = if (n.base == "fan0") == n.left { 1.0 } else { -1.0 };
                Quat::from_rotation_y(side * FAN_ARMS * self.drive.fans[usize::from(n.left)])
            }
            // Two bundles that turn against each other.
            "chestgun" => Quat::from_rotation_z(if n.left { -self.chest_turned } else { self.chest_turned }),
            // Each hangs from its upper edge, on the outer flank and on the inner one.
            "door0" | "door1" => {
                let side = if (n.base == "door0") == n.left { -1.0 } else { 1.0 };
                Quat::from_rotation_z(side * DOORS_OPEN * swung(self.drive.doors))
            }
            "gate_upper" => Quat::from_rotation_x(UPPER_GATE * swung(self.drive.gates)),
            "gate_lower" => Quat::from_rotation_x(-LOWER_GATE * swung(self.drive.gates)),
            "hand" => self.wrist(n.angle),
            // It stays as level as it would be in a bent hand.
            _ if self.is_gun(n) => self.level(n.parent.map_or(Vec3::ZERO, |hand| self.nodes[hand].angle)) * quat(n.angle),
            _ => quat(n.angle),
        }
    }

    /// A hand at these angles. The stances bend it down until the gun in it is level. A big gun shows that, so there the wrist
    /// stays nearly straight, and the grip turns in the fist instead.
    fn wrist(&self, angle: Vec3) -> Quat {
        let straight = if self.grips { STRAIGHT * (1.0 - self.away()) } else { 0.0 };
        quat(angle * Vec3::new(1.0 - straight, 1.0, 1.0))
    }

    /// How a gun is turned in a hand at these angles.
    fn level(&self, angle: Vec3) -> Quat {
        self.wrist(angle).inverse() * quat(angle)
    }

    /// Whether it holds a big gun by its very end, so that all of that is ahead of the fist.
    fn reaches_out(&self) -> bool {
        self.grips && self.outstretched
    }

    /// How far up the arm the hands are in guns like that.
    fn drawn_in(&self) -> Vec3 {
        Vec3::Y * sleeves::IN * (1.0 - self.away())
    }

    /// How far a piece has moved from its place on whatever carries it.
    fn slid(&self, n: &Node) -> Vec3 {
        if let Some(i) = moving::which_spine(&n.base) {
            return moving::spine(i, n.left, n.size, n.angle.x / 100.0, n.angle.y, n.angle.z).0;
        }
        match n.base.as_str() {
            SHIELD => moving::shield(n.left, n.angle.x / 100.0).0,
            // They come out once the gates are out of their way.
            "chestgun" => Vec3::NEG_Z * (GUNS_OUT * smooth(0.45, 1.0, self.drive.gates) - 0.16 * self.drive.chest_kick),
            "barrel" => Vec3::Z * BARREL_KICK * self.drive.recoil[usize::from(n.left)],
            "barrels" => Vec3::Z * ROTARY_KICK * self.drive.recoil[usize::from(n.left)],
            "bore0" => Vec3::Z * BORE_KICK * self.drive.bores[0],
            "bore1" if self.gated => Vec3::Z * (BORE_KICK * self.drive.bores[1] - gate::OUT * smooth(0.0, 1.0, self.drive.open)),
            "bore1" => Vec3::Z * BORE_KICK * self.drive.bores[1],
            "bore2" => Vec3::Z * BORE_KICK * self.drive.bores[2],
            "bolt" => Vec3::Z * BOLT * self.drive.bolt,
            "tubes" => TUBES * -TUBES_KICK * self.drive.tubes,
            SALVO => sleeves::sunk(n.left, self.drive.spent),
            // A fist has no room among the barrels of a gun that is worn over the arm. It waits in the housing, and the gun
            // stays where it is.
            "hand" if self.links > 0 => self.drawn_in(),
            "gun" if self.links > 0 => {
                let hand = n.parent.map_or(Vec3::ZERO, |hand| self.nodes[hand].angle);
                self.wrist(hand).inverse() * -self.drawn_in()
            }
            MAUL => {
                let d = &self.drive;
                Vec3::Y * (DRAWN * d.drawn * (1.0 - d.struck) - THROWN * d.struck)
            }
            "leaf0" => Vec3::Y * LEAVES * self.drive.leaves[usize::from(n.left)],
            "leaf1" => Vec3::NEG_Y * LEAVES * self.drive.leaves[usize::from(n.left)],
            _ => Vec3::ZERO,
        }
    }

    /// A point fixed to a part, in the world, from its place on the unposed model.
    pub fn point(&self, part: &str, model: Vec3) -> Vec3 {
        let Some(mut i) = self.nodes.iter().position(|n| n.name == part) else {
            // On four legs, the joint of the one most like it.
            let like = part.replace("_R", "_front_R").replace("_L", "_rear_L");
            return self.nodes.iter().find(|n| n.name == like).map_or(self.at, |n| n.world.translation.into());
        };
        let world = self.nodes[i].world;
        let mut pivot = self.nodes[i].rest;
        while let Some(p) = self.nodes[i].parent {
            i = p;
            pivot += self.nodes[i].rest;
        }
        world.transform_point3(model - pivot)
    }

    pub fn direction(&self, part: &str, d: Vec3) -> Vec3 {
        self.nodes.iter().find(|n| n.name == part).map_or(d, |n| n.world.transform_vector3(d)).normalize_or(d)
    }

    /// Where each main engine's flame starts, which way it points, and how wide it is.
    pub fn exhausts(&self) -> [(Vec3, Vec3, f32); 2] {
        ["R", "L"].map(|side| {
            let find = |part: &str| self.nodes.iter().find(|n| n.base == part && n.left == (side == "L"));
            let Some(engine) = find("engine") else { return (self.at, Vec3::NEG_Y, 0.0) };
            let way = engine.world.transform_vector3(Vec3::NEG_Y).normalize_or(Vec3::NEG_Y);
            // One that hangs right from the hub of a fan of spines is a slim one, as large as the fan.
            if find(HUB).is_some_and(|hub| hub.rest.distance(engine.rest) < 0.1) {
                let size = find("spine0").map_or(1.0, |spine| spine.size);
                return (engine.world.transform_point3(Vec3::NEG_Y * moving::MOUTH.0 * size), way, moving::MOUTH.1 * size);
            }
            // Inside the ring of petals, however large it is.
            let axis = find("fan").map_or(Vec3::ZERO, |fan| fan.rest);
            let petal = find("petal0").map_or(axis + Vec3::new(RING, -4.6, 0.0), |petal| petal.rest);
            let wide = (petal - axis).xz().length() / RING;
            let mouth = Vec3::new(axis.x, petal.y - wide, axis.z);
            (engine.world.transform_point3(mouth), way, 1.2 * wide)
        })
    }

    /// The ends of the spines on its back as they are now: the number of each from the uppermost one, whether it is on the
    /// left, where it ends and which way it points there.
    pub fn tips(&self) -> impl Iterator<Item = (usize, bool, Vec3, Vec3)> {
        self.nodes.iter().filter_map(|n| {
            let i = moving::which_spine(&n.base)?;
            let end = moving::spine_end(i, n.left, n.size);
            Some((i, n.left, n.world.transform_point3(end), n.world.transform_vector3(end).normalize_or(Vec3::NEG_Y)))
        })
    }

    /// Where feet touch the ground, and 1 for a right one and -1 for a left one.
    pub fn feet(&self) -> Vec<(Vec3, f32)> {
        match &self.four {
            Some((four, _)) => four.soles().into_iter().zip(LEGS).map(|(at, leg)| (at, side_of(leg))).collect(),
            None => {
                [("foot_R", 1.0), ("foot_L", -1.0)].map(|(foot, s)| (self.point(foot, Vec3::new(1.98 * s, 0.1, 0.0)), s)).into()
            }
        }
    }

    /// Whether it goes on four legs, and so wants to know what is under it.
    pub fn on_four(&self) -> bool {
        self.four.is_some()
    }

    /// The feet that have come down since this was last asked. Of two legs only those that it moved to turn or to stand better.
    pub fn footfalls(&mut self) -> Vec<Footfall> {
        self.four.as_mut().map_or_else(|| self.two.footfalls(), |(four, _)| four.footfalls())
    }

    /// The thrusters on its shoulders, which push where the main engines can't: where each blows from, which way and how
    /// wide it is.
    pub fn puffers(&self) -> impl Iterator<Item = (Vec3, Vec3, f32)> {
        let on = |n: &Node, puffer: &Puffer| {
            let way = n.world.transform_vector3(puffer.way).normalize_or(Vec3::Y);
            (n.world.transform_point3(puffer.at), way, puffer.bore)
        };
        self.nodes.iter().flat_map(move |n| n.puffers.iter().map(move |puffer| on(n, puffer)))
    }

    /// The small thrusters: calves, pack and skirts.
    pub fn jets(&self) -> Vec<(Vec3, Vec3, f32)> {
        let mut out = Vec::new();
        if let Some((four, legs)) = &self.four {
            for (leg, at, way) in four.jets() {
                let shin = self.nodes[legs[leg][1]].world;
                out.push((shin.transform_point3(at), shin.transform_vector3(way).normalize_or(Vec3::NEG_Y), 0.5));
            }
            for z in [-BELLY.z, BELLY.z] {
                let way = self.direction("pelvis", Vec3::new(0.0, -1.0, 0.12));
                out.push((self.point("pelvis", BELLY.with_z(z)), way, 0.5));
            }
        }
        // An arm that is an engine burns like one.
        if let Some(mouth) = self.nodes.iter().find(|n| n.left && n.base == "hand").filter(|_| self.sworded) {
            let way = mouth.world.transform_vector3(Vec3::NEG_Y).normalize_or(Vec3::NEG_Y);
            out.push((mouth.world.transform_point3(MOUTH), way, 1.3));
        }
        for (side, s) in [("R", 1.0), ("L", -1.0)] {
            if self.four.is_some() {
                out.push((
                    self.point("torso", Vec3::new(0.5 * s, 10.3, 2.75)),
                    self.direction("torso", Vec3::new(0.0, -1.0, 0.55)),
                    0.42,
                ));
                continue;
            }
            let shin = format!("shin_{side}");
            for dx in [-0.48, 0.48] {
                out.push((
                    self.point(&shin, Vec3::new((1.95 + dx) * s, 2.6, 2.1)),
                    self.direction(&shin, Vec3::new(0.0, -1.0, 0.42)),
                    0.42,
                ));
            }
            out.push((
                self.point("torso", Vec3::new(0.5 * s, 10.3, 2.75)),
                self.direction("torso", Vec3::new(0.0, -1.0, 0.55)),
                0.42,
            ));
            let rear = format!("skirt_rear_{side}");
            out.push((self.point(&rear, Vec3::new(1.25 * s, 6.7, 1.9)), self.direction(&rear, Vec3::new(0.0, -1.0, 0.35)), 0.3));
        }
        out
    }

    /// Every part's name, entity and place. Parts are drawn where the joints put them, so their
    /// entities have no parents of their own.
    pub fn placed(&self) -> impl Iterator<Item = (&str, Entity, Transform)> {
        let done = self.burnt();
        let parts = self.nodes.iter().map(move |n| {
            let left = self.left_of(n, done);
            // It shrinks toward the hand that holds it.
            let shrunk = n.held.filter(|_| 0.0 < left && left < 1.0).map(|held| {
                let hand = Affine3A::from_translation(self.carries(&self.carried[held]));
                hand * Affine3A::from_scale(Vec3::splat(left)) * hand.inverse() * n.world
            });
            let mut place = Transform::from_matrix(Mat4::from(shrunk.unwrap_or(n.world)));
            let gone = left == 0.0 || self.drive.unarmed && self.is_weapon(n);
            place.scale *= if gone {
                Vec3::ZERO
            } else if shrunk.is_none() {
                n.bulk * left
            } else {
                n.bulk
            };
            (n.name.as_str(), n.entity, place)
        });
        let cloak = self.cloak.as_ref().map(|cloak| (CLOAK, cloak.entity, Transform::from_translation(self.at)));
        parts.chain(cloak)
    }

    /// Every part that can be seen, as a rigid thing on a joint, for whoever takes the mech apart.
    pub fn joints(&self) -> Vec<Jointed> {
        self.jointed(&(0..self.nodes.len()).filter(|&i| !self.is_away(&self.nodes[i])).collect::<Vec<_>>())
    }

    fn jointed(&self, seen: &[usize]) -> Vec<Jointed> {
        let place = |i: &usize| seen.iter().position(|other| other == i);
        let joint = |&i: &usize| {
            let n = &self.nodes[i];
            let mut place_of = Transform::from_matrix(Mat4::from(n.world));
            place_of.scale *= n.bulk;
            Jointed {
                entity: n.entity,
                place: place_of,
                parent: n.parent.as_ref().and_then(place),
                at: n.world.translation.into(),
                bounds: n.shape.bounds(),
            }
        };
        seen.iter().map(joint).collect()
    }

    /// The sheets of the cloak as they hang now, with the piece in [`Mech::joints`] that each hangs from.
    pub(crate) fn cloths(&self) -> Vec<(Entity, Hanging)> {
        let Some(cloak) = &self.cloak else { return Vec::new() };
        let seen: Vec<_> = self.nodes.iter().filter(|n| !self.is_away(n)).collect();
        let hanging = |(left, mesh, bounds, pin): (bool, Mesh, (Vec3, Vec3), Vec3)| Hanging {
            parent: seen.iter().position(|n| n.base == "shoulder" && n.left == left),
            mesh,
            bounds,
            from: self.at,
            at: self.at + pin,
        };
        cloak.sheets().map(|sheet| (cloak.entity, hanging(sheet))).collect()
    }

    /// How damaged a part is, from 0 to 1.
    fn damage(&self, part: &str) -> f32 {
        // Hits land unevenly: some parts of a beaten machine are nearly whole and some are wrecks.
        let share = 0.55 + 0.75 * (part.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) % 97) as f32 / 97.0;
        (self.drive.damage * share).max(self.hurt[place(part)])
    }

    /// Whether it is a gun or a part of one. What hangs from the shoulders of whoever has a fan of spines is no weapon.
    fn is_weapon(&self, n: &Node) -> bool {
        const FANNED: [&str; 3] = [crate::moving::HUB, crate::moving::SPINE, YOKE];
        const GUNS: [&str; 14] = [
            "gun", "barrel", "lance", "rotary", "leaf", "fan0", "fan1", "rotor", "rack", "tubes", "drum", "drone", "bolt",
            "great",
        ];
        let any = |names: &[&str]| names.iter().any(|name| n.base.starts_with(name));
        // All that comes with the gun of a ready-made mech goes with it: a second gun, a shield.
        let comes_with_a_gun = n.name.split_once('/').is_some_and(|(item, _)| item.ends_with("_gun"));
        comes_with_a_gun || if self.yoked { any(&FANNED) } else { any(&GUNS) }
    }

    /// How large what is left of a part is, if that burns away for the blade.
    fn left_of(&self, n: &Node, done: f32) -> f32 {
        if done == 0.0 {
            return 1.0;
        }
        match sleeves::which_link(&n.base) {
            Some(link) if self.links > 0 => burnt::link(link, self.links, done),
            _ if n.held.is_some() => burnt::size(done),
            _ => 1.0,
        }
    }

    fn is_away(&self, n: &Node) -> bool {
        // Half burned away is gone as far as anything that hits it is concerned.
        if self.burnt() > 0.5 && self.left_of(n, 1.0) == 0.0 {
            return true;
        }
        if self.drive.unarmed && self.is_weapon(n) {
            return true;
        }
        n.arm.is_some_and(|side| self.lost[side])
            || n.tucked() && blade::out(&n.base, self.drive.bare) < 0.5
            || n.sent(&self.drive).is_some_and(|jet| jet != Jet::Home)
    }

    /// Where a line first meets the mech as it stands now: which part, and the place in the world.
    pub fn first_touch(&self, from: Vec3, way: Vec3, far: f32) -> Option<(usize, Touch)> {
        let mut best: Option<(usize, Touch)> = None;
        for (i, n) in self.nodes.iter().enumerate().filter(|(_, n)| !n.shape.is_empty() && !self.is_away(n)) {
            let local = n.drawn().inverse();
            let limit = best.map_or(far, |(_, touch)| touch.far);
            let (from, way) = (local.transform_point3(from), local.transform_vector3(way));
            if let Some(touch) = n.shape.first_touch(from, way, limit, self.damage(&n.name)) {
                let (at, out) = (n.drawn().transform_point3(touch.at), (local.matrix3.transpose() * touch.out).normalize());
                best = Some((i, Touch { far: touch.far, at, out }));
            }
        }
        best
    }

    /// Leaves a scar where a shot struck. It is given in the world, and stays on the part that was
    /// struck and on the ones it reaches over to.
    pub fn wound(&self, scars: &mut Scars, scar: Scar) {
        for n in self.nodes.iter().filter(|n| n.scars != 0 && !self.is_away(n)) {
            let (drawn, local) = (n.drawn(), n.drawn().inverse());
            let at = local.transform_point3(scar.at);
            if n.shape.near(at, scar.reach * 0.7) {
                let out = (drawn.matrix3.transpose() * scar.out).normalize();
                let way = local.transform_vector3(scar.way).normalize();
                scars.wound(n.scars, Scar { at, out, way, ..scar });
            }
        }
    }

    /// Every part with a number of its own, for what the place lays on it.
    pub fn skins(&self) -> impl Iterator<Item = Skin> {
        let d = &self.drive;
        self.nodes.iter().filter(|n| n.scars != 0).filter_map(move |n| {
            let (min, max) = n.shape.bounds()?;
            let (drawn, half) = (n.drawn(), (max - min) / 2.0);
            let hot = ["engine", "vane", "petal"].iter().any(|of| n.base.starts_with(of));
            Some(Skin {
                part: n.scars,
                at: drawn.transform_point3((min + max) / 2.0),
                top: drawn.transform_point3((min + max) / 2.0 + Vec3::Y * half.y * 0.8),
                size: half.length() * 2.0,
                heat: if hot { d.heat.max(d.thrust.min(1.0) * 0.8) } else { 0.0 },
                away: self.is_away(n),
            })
        })
    }

    /// Sets the cloak on fire round a place in the world.
    pub fn scorch(&mut self, at: Vec3, reach: f32) {
        if let Some(cloak) = &mut self.cloak {
            cloak.scorch(at - self.at, reach);
        }
    }

    /// A place on a part, in the part's own space and back, for what stays with it.
    pub fn to_part(&self, part: usize, at: Vec3) -> Vec3 {
        self.nodes[part].drawn().inverse().transform_point3(at)
    }

    pub fn from_part(&self, part: usize, at: Vec3) -> Vec3 {
        self.nodes[part].drawn().transform_point3(at)
    }

    /// Gives back the lists its scars were kept in, once it is no longer drawn.
    pub fn let_go(&self, scars: &mut Scars) {
        self.nodes.iter().for_each(|n| scars.no_part(n.scars));
    }

    /// The end of the spear that its line is tied to, wherever that is.
    pub fn spear_tail(&self) -> Option<Vec3> {
        let spear = self.nodes.iter().find(|n| n.base == SPEAR)?;
        Some(spear.drawn().transform_point3(Vec3::Z * 1.8))
    }

    /// The same for one in two halves, which is one as long as they are shut.
    fn gate(&self) -> Option<raised::Face> {
        let half = |left: bool| self.nodes.iter().find(|n| n.base == POSTERN && n.left == left).map(Node::drawn);
        let (right, left) = (half(false)?, half(true)?);
        Some(raised::Face {
            middle: Vec3::from(right.translation + left.translation) / 2.0,
            right: (right.transform_vector3(Vec3::X) + left.transform_vector3(Vec3::X)) * 2.1,
            up: right.transform_vector3(Vec3::Y) * 6.4,
        })
    }

    /// The shield on its left arm, if it has one.
    pub fn bulwark(&self) -> Option<raised::Face> {
        if self.gated {
            return self.gate();
        }
        let shield = self.nodes.iter().find(|n| n.base == BULWARK)?;
        raised::Face::of(&shield.shape, shield.drawn())
    }

    /// Every one of `parts` that is inside one of the pieces in its hands or one of its great fists, that piece, how deep it is in
    /// there and where, seen from the piece. Whatever is no deeper than `least` doesn't count, nor do two parts that both are in its
    /// hands, nor what only shows with the blade.
    pub fn clips(&self, parts: fn(&str) -> bool, least: f32) -> Vec<(&str, &str, f32, Vec3)> {
        let shows = |n: &&Node| !n.tucked() && !n.shape.is_empty();
        let (held, body): (Vec<_>, Vec<_>) = self.nodes.iter().filter(shows).partition(|n| self.is_weapon(n) || n.base == MAUL);
        let body: Vec<_> = body.into_iter().filter(|n| parts(&n.name)).collect();
        let mut found = Vec::new();
        for (held, part) in held.iter().flat_map(|held| body.iter().map(move |part| (held, part))) {
            let there = held.drawn().inverse() * part.drawn();
            let into = part.shape.sinks_into(&held.shape, there, least).map(|(deep, at)| (deep, there.transform_point3(at)));
            // A thin edge can go through a plate that has no corner there.
            let back = held.shape.sinks_into(&part.shape, there.inverse(), least);
            let deepest = into.into_iter().chain(back).max_by(|a, b| a.0.total_cmp(&b.0));
            found.extend(deepest.map(|(deep, at)| (part.name.as_str(), held.name.as_str(), deep, at)));
        }
        found
    }

    /// The gun in a hand: the end of its barrel, and where an empty casing leaves it and which way.
    pub fn gun(&self, left: bool) -> (Vec3, (Vec3, Vec3)) {
        let side = if left { -1.0 } else { 1.0 };
        let find = |bases: &[&str]| self.nodes.iter().find(|n| n.left == left && bases.contains(&n.base.as_str()));
        let body = self.great.map(|great| &self.nodes[great]).or_else(|| find(&["gun", "rotary", "lance"]));
        let place = |n: Option<&Node>, spot: &dyn Fn(&Shape) -> Option<Vec3>| {
            n.and_then(|n| Some(n.drawn().transform_point3(spot(&n.shape)?))).unwrap_or(self.at + Vec3::Y * 9.0)
        };
        // Of three barrels it is the one that has just fired, or the middle one.
        let kicks = |n: &&Node| self.drive.bores[usize::from(n.base.as_bytes()[BORE.len()] - b'0')];
        let bores = self.nodes.iter().filter(|n| self.chested && n.base.starts_with(BORE));
        let bore =
            bores.max_by(|a, b| (kicks(a), a.name == "bore1").partial_cmp(&(kicks(b), b.name == "bore1")).expect("no NaN"));
        // The stub guns kick with the arm.
        if let Some(frame) = find(&["frame"]).filter(|_| self.hammers) {
            let out = Vec3::new(STUB.x * side, STUB.y, STUB.z);
            return (frame.drawn().transform_point3(out), (place(Some(frame), &|shape| shape.port(side)), way_out(self, side)));
        }
        if let Some(spout) = find(&[SPOUT]) {
            let mouth = spout.drawn().transform_point3(MOUTH + Vec3::NEG_Y * 0.8);
            return (mouth, (mouth, way_out(self, side)));
        }
        let muzzle = place(bore.or_else(|| find(&["barrels", "barrel"])).or(body), &Shape::front);
        let way = way_out(self, side);
        (muzzle, (place(body, &|shape| shape.port(side)), way))
    }

    /// The line of the barrel in a hand: its end, and the way it points from there.
    pub fn barrel(&self, left: bool) -> Option<(Vec3, Vec3)> {
        let (gun, way) = match (self.great, &self.barrels[usize::from(left)]) {
            (Some(great), _) => (great, Vec3::NEG_Z),
            (None, Some(barrel)) => (*barrel.chain.last()?, barrel.way),
            _ => return None,
        };
        Some((self.gun(left).0, self.nodes[gun].world.transform_vector3(way).normalize_or(Vec3::NEG_Z)))
    }

    /// [`Mech::gun`] for one of the guns in its torso.
    pub fn chest_gun(&self, left: bool) -> (Vec3, (Vec3, Vec3)) {
        let side = if left { -1.0 } else { 1.0 };
        let gun = self.nodes.iter().find(|n| n.left == left && n.base == "chestgun");
        let muzzle = gun.and_then(|n| Some(n.drawn().transform_point3(n.shape.front()?)));
        // The casings drop out from under the gates.
        let port = self.point("torso", Vec3::new(0.8 * side, 10.4, -2.4));
        let way = self.direction("torso", Vec3::new(0.7 * side, -0.5, -0.5));
        (muzzle.unwrap_or_else(|| self.point("torso", Vec3::new(0.9 * side, 11.6, -3.2))), (port, way))
    }

    /// Throws off its outer armor, or puts it on again. The plates over the hips are gone then, and what is
    /// left of the shoulders and limbs is the frame inside.
    pub fn shed(&mut self, off: bool) {
        for n in &mut self.nodes {
            let left = match n.base.as_str() {
                // Not quite nothing, which couldn't be turned round again.
                base if base.starts_with("skirt") => Vec3::splat(0.004),
                "shoulder" => Vec3::splat(0.74),
                "forearm" | "shin" => Vec3::new(0.8, 1.0, 0.8),
                "upper_arm" | "thigh" => Vec3::new(0.86, 1.0, 0.86),
                _ => Vec3::ONE,
            };
            n.bulk = if off { n.whole * left } else { n.whole };
        }
    }

    /// The middles of the plates that it throws off, and the way out from each.
    pub fn plates(&self) -> Vec<(Vec3, Vec3)> {
        let worn = ["skirt_front", "skirt_side", "skirt_rear", "shoulder", "forearm", "shin", "thigh"];
        let middle = self.point("torso", Vec3::new(0.0, 9.0, 0.0));
        let on = self.nodes.iter().filter(|n| worn.contains(&n.base.as_str()));
        let place = |n: &Node| {
            let at = n.drawn().transform_point3(n.shape.middle());
            (at, (at - middle).normalize_or(Vec3::Y))
        };
        on.map(place).collect()
    }

    /// Takes all its scars away.
    pub fn heal(&self, scars: &mut Scars) {
        self.nodes.iter().for_each(|n| scars.heal(n.scars));
    }

    /// Whether this is a tile that lifts, or what one of those lies on.
    fn lies_over_fire(&self, part: &str) -> bool {
        let lifts = |n: &Node| knives::row(&n.base).is_some();
        self.nodes.iter().any(|n| lifts(n) && (n.name == part || n.parent.is_some_and(|up| self.nodes[up].name == part)))
    }

    /// The number each part's shader reads: damage, heat, flash and the list of its scars.
    pub fn tag(&self, part: &str) -> u32 {
        let d = &self.drive;
        let hot = ["engine", "vane", "petal", SPINE].iter().any(|of| part.starts_with(of));
        let great = part == GREAT || part.starts_with("jaw") || part.starts_with(RAIL);
        let heat = if let Some(light) = part.strip_prefix("light").and_then(|light| light.parse::<f32>().ok()) {
            (d.wound * LIGHTS - light).clamp(0.0, 1.0) * 0.7
        } else if part == COIL {
            0.0
        } else if part == CELL {
            0.12 + 0.6 * d.wound
        } else if great && self.swears {
            d.glow
        } else if great {
            // A rifle glows dully deep in its bore, and more once it is steady.
            let least = if self.carry.leads { 0.06 } else { 0.0 };
            (d.open * 0.6).max(least + 0.35 * d.steady)
        } else if blade::HIDDEN.iter().any(|hidden| part.starts_with(hidden)) {
            // They glow brighter the hotter the blade runs.
            d.bare * (0.55 + 0.45 * d.heat)
        } else if part.starts_with(FLAP) {
            // The grilles inside are as hot as what they are held into.
            d.flaps
        } else if self.scales.is_some() && (part == SCALES || part == "torso") {
            d.scales
        } else if part.starts_with(KNIFE) || part.starts_with(LANCE) {
            d.glow
        } else if part.starts_with(MAST) {
            // The lamps are lit once it is up.
            0.04 + 0.7 * smooth(0.55, 1.0, d.standards)
        } else if self.lies_over_fire(part) {
            d.scales
        } else if let Some(spine) = moving::which_spine(part.trim_end_matches(['_', 'R', 'L'])) {
            d.heat.max((d.primed * 1.7 - 0.1 * spine as f32).clamp(0.0, 1.0) * 0.8)
        } else if hot {
            d.heat
        } else if self.tanked && part.starts_with(DOOR) {
            d.doors
        } else if self.tanked && ["gun", "barrel", "skirt_side"].iter().any(|of| part.starts_with(of)) {
            GLOWS * d.cells[usize::from(part.ends_with("_L"))]
        } else if self.shelled && (part.starts_with(SCUTE) || part == "torso") {
            GLOWS * d.shell
        } else if self.links > 0 && part.starts_with("barrels") {
            // Never so hot that it is white all over: then nothing would be left of its shape.
            d.seared * 0.5
        } else if let Some(gun) =
            self.nodes.iter().find(|n| n.glows && n.name == part && matches!(n.base.as_str(), "gun" | "barrel"))
        {
            // The metal round it glows red from more than half of that.
            d.loads[usize::from(gun.left)] * 0.55
        } else {
            d.thrust.min(1.0) * 0.7
        };
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u32;
        let node = self.nodes.iter().find(|n| n.name == part);
        let done = self.burnt();
        let burns = node.filter(|_| 0.0 < done && done < 1.0).and_then(|n| {
            let held = &self.carried[n.held.filter(|_| n.arm.is_none_or(|side| !self.lost[side]))?];
            Some(held.tag(self.nodes[held.root].world, n.drawn(), self.carries(held), done))
        });
        byte(self.damage(part))
            | burns.unwrap_or_else(|| byte(heat) << 8 | burnt::flash(self.flash))
            | node.map_or(0, |n| n.scars) << 24
    }
}

/// The heat at which what glows is as bright as it gets. From there on the metal round it would.
const GLOWS: f32 = 0.55;
/// What a cloak is called among the parts.
const CLOAK: &str = "cloak";
/// How strongly whatever hangs from a mech falls. It is more than on Earth, or something this large would seem to
/// float.
const FALLS: f32 = 24.0;

fn side_of(part: &str) -> f32 {
    if part.ends_with("_L") { -1.0 } else { 1.0 }
}

/// How most weapons for both hands are held: the wrists are above and behind the posts that the fists close round, and carried
/// it hangs down a little and across.
fn over_posts() -> Hold {
    Hold {
        grips: GRIPS,
        fists: [Quat::from_rotation_x(0.45); 2],
        hollow: FIST,
        twist: TWIST,
        carried: quat(Vec3::new(-13.0, 9.0, 0.0)),
        leads: false,
        shouldered: Vec3::ZERO,
        sights: Vec3::ZERO,
        alone: None,
    }
}

/// How much of its weight a mech shows. 1 is as it is meant to be, and 0 leaves it out.
#[derive(Clone, Copy, Debug)]
pub struct Manner {
    /// How far it gives, hangs back and swings after its own moves and after hits.
    pub heft: f32,
    /// How far its hips turn to where it slides.
    pub hips: f32,
    /// Whether its feet stay where they are put down.
    pub footing: f32,
    /// How much of its body it puts into a cut.
    pub blade: f32,
}

impl Default for Manner {
    fn default() -> Self {
        Self { heft: 1.0, hips: 1.0, footing: 1.0, blade: 1.0 }
    }
}

/// The joints of a leg, from the hip down.
const LEG: [&str; 4] = ["thigh", "shin", "foot", "toe"];
/// The right ones and the left ones.
const PAIR: [[&str; 4]; 2] = [["thigh_R", "shin_R", "foot_R", "toe_R"], ["thigh_L", "shin_L", "foot_L", "toe_L"]];

/// The joints of two legs that stand on the ground, if it has those.
fn two_legs(nodes: &[Node]) -> Option<[[usize; 4]; 2]> {
    let mut legs = [[0; 4]; 2];
    for (leg, names) in legs.iter_mut().zip(PAIR) {
        for (part, name) in leg.iter_mut().zip(names) {
            *part = nodes.iter().position(|n| n.name == name)?;
        }
    }
    (!nodes.iter().any(|n| n.base == KEEL)).then_some(legs)
}

/// Four legs, if these are the parts of a mech that has them.
fn four_legs(nodes: &[Node]) -> Option<(Four, [[usize; 3]; 4])> {
    let find = |name: String| nodes.iter().position(|n| n.name == name);
    let mut legs = [[0; 3]; 4];
    for (parts, leg) in legs.iter_mut().zip(LEGS) {
        for (i, part) in parts.iter_mut().zip(["thigh", "shin", "foot"]) {
            *i = find(format!("{part}_{leg}"))?;
        }
    }
    let hips = nodes[find("pelvis".into())?].rest;
    Some((Four::new(hips, legs.map(|leg| leg.map(|part| nodes[part].rest))), legs))
}

/// Finds what is in both hands and on both arms, and says of every part whether it belongs to that. `great` is whether a
/// weapon for both hands is one that they hold.
fn what_it_holds(nodes: &mut [Node], great: bool) -> Vec<Carried> {
    let find = |name: &str| nodes.iter().position(|n| n.name == name);
    let (hands, arms) = (["hand_R", "hand_L"].map(find), ["forearm_R", "forearm_L"].map(find));
    let mut all: Vec<Carried> = Vec::new();
    for i in 0..nodes.len() {
        let (n, side) = (&nodes[i], usize::from(nodes[i].left));
        // The blade itself, a sword that is all of an arm and a hose that is a hand are no such thing.
        let in_hand = n.parent.is_some() && hands.contains(&n.parent) && !["emitter", CUP, SPOUT].contains(&n.base.as_str());
        let by = if in_hand {
            n.parent.map(|hand| (hand, FIST))
        } else if great && n.name == GREAT {
            hands[0].map(|hand| (hand, FIST))
        } else if [BULWARK, POSTERN].contains(&n.base.as_str()) {
            arms[side].map(|arm| (arm, burnt::STRAPPED))
        } else {
            None
        };
        let held = if let Some((by, on)) = by {
            all.push(Carried { root: i, by, on, low: Vec3::splat(f32::MAX), high: Vec3::splat(f32::MIN) });
            Some(all.len() - 1)
        } else {
            n.parent.and_then(|up| nodes[up].held)
        };
        nodes[i].held = held;
        let Some((held, (low, high))) = held.map(|held| &mut all[held]).zip(nodes[i].shape.bounds()) else { continue };
        let (mut off, mut at) = (Vec3::ZERO, i);
        while at != held.root {
            off += nodes[at].rest;
            at = nodes[at].parent.expect("it hangs from there");
        }
        (held.low, held.high) = (held.low.min(low + off), held.high.max(high + off));
    }
    // One without a surface is nowhere.
    for held in all.iter_mut().filter(|held| held.low.x > held.high.x) {
        (held.low, held.high) = (Vec3::ZERO, Vec3::ZERO);
    }
    all
}

/// The gun that an arm points, if it has one there. What both hands hold is aimed by itself: see [`Mech::hold`].
fn barrel_of(nodes: &[Node], left: bool) -> Option<Barrel> {
    if nodes.iter().any(|n| n.name == GREAT) {
        return None;
    }
    let side = if left { -1.0 } else { 1.0 };
    let find = |bases: &[&str]| nodes.iter().position(|n| n.left == left && bases.contains(&n.base.as_str()));
    let (gun, way, end) = if let Some(gun) = find(&["gun", "rotary", "lance"]) {
        let front = nodes[gun].shape.front().unwrap_or(Vec3::NEG_Z * 6.0);
        (gun, Vec3::NEG_Z, front)
    } else if let Some(spout) = find(&[SPOUT]) {
        (spout, Vec3::NEG_Y, MOUTH + Vec3::NEG_Y * 0.8)
    } else {
        // The stub guns over the fists.
        let frame = find(&["frame"]).filter(|_| nodes.iter().any(|n| n.base == MAUL))?;
        (frame, Vec3::NEG_Y, Vec3::new(STUB.x * side, STUB.y, STUB.z))
    };
    let mut chain = vec![gun];
    while nodes[chain[0]].base != "upper_arm" {
        chain.insert(0, nodes[chain[0]].parent?);
    }
    Some(Barrel { chain, way, end })
}

/// Which way an empty casing leaves a gun on that side.
fn way_out(mech: &Mech, side: f32) -> Vec3 {
    (Vec3::Y * 0.8 + mech.direction("torso", Vec3::X * side)).normalize()
}

/// How far the gates swing, in radians, and how far the guns behind them come out, in metres.
/// The upper one stops short of the head's eyes.
const UPPER_GATE: f32 = 1.08;
const LOWER_GATE: f32 = 1.4;
const GUNS_OUT: f32 = 1.1;
/// How far a barrel slides back, and mortar tubes down along their own axis, in metres.
const BARREL_KICK: f32 = 0.85;
const TUBES_KICK: f32 = 0.8;
const ROTARY_KICK: f32 = 0.5;
const BORE_KICK: f32 = 1.7;
/// How far the bolt of a rail gun slides back, in metres, and how far the arms of a fan open, in radians.
const BOLT: f32 = 1.2;
const FAN_ARMS: f32 = 0.489;
/// How far each leaf of a shield moves, in metres.
const LEAVES: f32 = 1.45;
const TUBES: Vec3 = Vec3::new(0.0, 0.899, -0.438);

/// Part of the way from one place to another. Neither may be scaled.
fn mix(from: Affine3A, to: Affine3A, share: f32) -> Affine3A {
    let turn = |of: Affine3A| Quat::from_mat3a(&of.matrix3);
    let turned = turn(from).slerp(turn(to), share);
    Affine3A::from_rotation_translation(turned, Vec3::from(from.translation.lerp(to.translation, share)))
}

/// They drop open with some weight, go a little too far and settle.
fn swung(open: f32) -> f32 {
    smooth(0.0, 1.0, open) + 0.09 * (open * std::f32::consts::PI).sin() * open
}

fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let x = ((at - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Where the elbow of an arm this long goes to reach from the shoulder to the wrist, as far to the side
/// of `out` as it can.
fn bend(shoulder: Vec3, wrist: Vec3, long: f32, short: f32, out: Vec3) -> Vec3 {
    let way = (wrist - shoulder).normalize_or(Vec3::NEG_Y);
    let far = shoulder.distance(wrist).clamp((long - short).abs() + 0.05, long + short - 0.02);
    let along = (long * long - short * short + far * far) / (2.0 * far);
    let off = (long * long - along * along).max(0.0).sqrt();
    shoulder + way * along + out.reject_from_normalized(way).normalize_or(Vec3::Y) * off
}

/// Head, torso, hips, then arm, leg and engine, each left before right.
pub const PLACES: usize = 9;

/// Which of the places above a drawn part belongs to.
fn place(part: &str) -> usize {
    let side = usize::from(part.ends_with("_R"));
    let is = |names: &[&str]| names.iter().any(|name| part.starts_with(name));
    if is(&["head", VISOR, COLLAR]) {
        0
    } else if is(&["torso", "gate", "chestgun", SCALES, YOKE]) {
        1
    } else if is(&["pelvis", "skirt"]) {
        2
    } else if is(&["thigh", "shin", "foot", "toe", FLAP, blade::CALF]) {
        5 + side
    } else if is(&["engine", "vane", "petal", "fan", HUB, SPINE]) {
        7 + side
    } else {
        // Everything else hangs from a shoulder.
        3 + side
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aim::Burn;
    use crate::kit::Kit;

    #[test]
    fn a_lance_leaves_the_other_hand_empty() {
        let plain = crate::bare::body(&Kit::default());
        assert!(!plain.lanced && !plain.knifed && !plain.swears);
        let arms = Kit { right_hand: "precedence", left_hand: "precedence", ..Kit::default() };
        let lancer = crate::bare::body(&arms);
        assert!(lancer.lanced);
        for held in ["lance", "rotary", "barrels", "gun"] {
            assert!(lancer.nodes.iter().all(|n| n.base != held), "it has a {held} as well");
        }
    }

    /// Every weapon for the hands that has a model, with whether anything of it is gone while the blade is out. The others are
    /// built into a chest or a shoulder, or are the hand itself.
    const HELD: [(&str, bool); 32] = [
        ("lance", true),
        ("rotary", true),
        ("thresher", true),
        ("chandelier", true),
        ("bellringer", true),
        ("daybreaker", true),
        ("sunspear", true),
        ("floodgate", true),
        ("millstone", true),
        ("plumbline", true),
        ("landslide", true),
        ("solstice", true),
        ("stormglass", true),
        ("loom", true),
        ("volute", false),
        ("epitaph", false),
        ("brood", false),
        ("estoc", false),
        ("gaffer", true),
        ("entourage", false),
        ("vow", false),
        ("foregone", true),
        ("lychgate", true),
        ("misericords", true),
        ("precedence", true),
        ("seawall_gun", true),
        ("crosscurrent_gun", true),
        ("carapace_gun", true),
        ("cloudburst_gun", true),
        ("skipjack_gun", true),
        ("marlin_gun", true),
        ("groundswell_gun", true),
    ];

    #[test]
    fn what_it_holds_is_gone_while_its_blade_is_out_and_comes_back() {
        for (item, goes) in HELD {
            let mut mech = crate::bare::body(&Kit { right_hand: item, left_hand: item, ..Kit::default() });
            assert_eq!(!mech.carried.is_empty(), goes, "{item}");
            let mut pose = |bare: f32| {
                mech.drive.bare = bare;
                (0..60).for_each(|_| mech.step(1.0 / 60.0));
                let sizes: Vec<_> = mech.placed().map(|(_, _, place)| place.scale.max_element()).collect();
                let held: Vec<_> = mech.nodes.iter().zip(sizes).filter(|(n, _)| n.held.is_some()).collect();
                let (all, none) = (held.iter().all(|(_, size)| *size > 0.9), held.iter().all(|(_, size)| *size == 0.0));
                (all, none, mech.fires().count(), mech.carried.len())
            };
            let (all, _, fires, _) = pose(0.0);
            assert!(all && fires == 0, "{item} is there");
            let (all, _, fires, things) = pose(0.3);
            assert!(all && fires == things, "{item} burns in {fires} of {things} places");
            let (_, none, fires, _) = pose(1.0);
            assert!(none && fires == 0, "{item} is gone");
            let (all, _, fires, _) = pose(0.0);
            assert!(all && fires == 0, "{item} is back");
        }
    }

    /// A tag has no room for a place further out, and the fire would begin somewhere on the way there.
    #[test]
    fn no_part_of_what_it_holds_is_too_long_to_burn() {
        for (item, _) in HELD {
            let mech = crate::bare::body(&Kit { right_hand: item, left_hand: item, ..Kit::default() });
            for n in &mech.nodes {
                let Some((held, (low, high))) = n.held.map(|held| &mech.carried[held]).zip(n.shape.bounds()) else { continue };
                assert!(held.reaches(low) && held.reaches(high), "{item}, {}: {low} to {high}", n.name);
            }
        }
    }

    #[test]
    fn parts_belong_to_the_place_that_is_hit() {
        for (part, at) in [
            ("head", 0),
            ("skirt_rear_L", 2),
            ("rack_L", 3),
            ("lance_R", 4),
            ("toe_L", 5),
            ("shin_R", 6),
            ("vane2_L", 7),
            ("fan_R", 8),
            ("spine3_R", 8),
            ("shield_L", 3),
            ("flap1_R", 6),
            ("visor", 0),
            ("scales", 1),
        ] {
            assert_eq!(place(part), at, "{part}");
        }
    }

    /// Legs and engines of the real model, near enough.
    #[test]
    fn what_was_handed_to_it_lies_along_its_beam_however_fast_that_swings() {
        let mut pieces = Vec::new();
        add_to(&mut pieces, "pelvis", None, [0.0, 8.2, 0.0]);
        add_to(&mut pieces, "torso", Some("pelvis"), [0.0, 1.0, 0.0]);
        let mut mech = Mech::new(pieces);
        mech.drive.finisher = Some(Vec3::NEG_Z);
        (0..90).for_each(|_| mech.step(1.0 / 60.0));
        for step in 1..40 {
            let to = Vec3::new(step as f32 * 60.0, 200.0, -3_000.0);
            let way = to.normalize();
            mech.drive.finisher = Some(way);
            mech.drive.aims.burns[0] = Some(Burn { way, to: Some(to) });
            mech.step(1.0 / 60.0);
            let held = mech.finisher().unwrap();
            let gap = (to - Vec3::from(held.translation)).normalize();
            let off = held.transform_vector3(Vec3::NEG_Z).angle_between(gap);
            assert!(off < 0.002, "{step}: {off}");
        }
    }

    fn add_to(pieces: &mut Vec<Piece>, name: &str, parent: Option<&str>, rest: [f32; 3]) {
        pieces.push(Piece {
            name: name.into(),
            parent: parent.map(Into::into),
            rest: rest.into(),
            bulk: Vec3::ONE,
            entity: Entity::PLACEHOLDER,
            shape: Arc::default(),
            scars: 0,
            swing: None,
            puffers: Vec::new(),
            glows: false,
        });
    }

    fn figure() -> Mech {
        let mut pieces = Vec::new();
        let mut add = |name: &str, parent: Option<&str>, rest: [f32; 3]| add_to(&mut pieces, name, parent, rest);
        add("pelvis", None, [0.0, 8.2, 0.0]);
        for (side, s) in [("R", 1.0), ("L", -1.0)] {
            let part = |of: &str| format!("{of}_{side}");
            add(&part("thigh"), Some("pelvis"), [1.7 * s, -0.4, 0.0]);
            add(&part("shin"), Some(&part("thigh")), [0.1 * s, -3.4, 0.0]);
            add(&part("foot"), Some(&part("shin")), [0.1 * s, -3.2, 0.0]);
            add(&part("engine"), Some("pelvis"), [2.0 * s, 4.0, 3.0]);
        }
        Mech::new(pieces)
    }

    fn sole(m: &Mech) -> f32 {
        ["foot_R", "foot_L"]
            .iter()
            .flat_map(|part| {
                let foot = m.nodes.iter().find(|n| n.name == *part).unwrap().world;
                [-1.0, 1.9].map(|z| foot.transform_point3(Vec3::new(0.0, -1.15, z)).y)
            })
            .fold(f32::MAX, f32::min)
    }

    #[test]
    fn planted_feet_stand_on_whatever_height_it_is_at() {
        let mut m = figure();
        for height in [0.0, 95.0] {
            m.at.y = height;
            for (walk, charge, lean) in [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 20.0)] {
                m.drive = Drive { walk, charge, lean: Vec2::splat(lean), ..default() };
                for step in 0..90 {
                    m.drive.stride = step as f32 * 0.1;
                    m.step(1.0 / 60.0);
                }
                assert!((sole(&m) - height).abs() < 0.35, "{:?} stands at {}, not {height}", m.drive, sole(&m));
            }
        }
    }

    #[test]
    fn leaving_and_meeting_the_deck_never_jumps() {
        let mut m = figure();
        m.drive.charge = 1.0;
        for _ in 0..120 {
            m.step(1.0 / 60.0);
        }
        for grounded in [false, true] {
            m.grounded = grounded;
            for _ in 0..40 {
                let before = m.nodes[0].world.translation.y;
                m.step(1.0 / 60.0);
                let moved = (m.nodes[0].world.translation.y - before).abs();
                assert!(moved < 1.6, "the hips moved {moved} m in one step");
            }
        }
    }

    #[test]
    fn an_elbow_is_where_both_halves_of_the_arm_reach() {
        for wrist in [Vec3::new(1.0, -3.0, -3.0), Vec3::new(-3.0, -2.0, -4.0), Vec3::new(0.2, -1.0, 0.0)] {
            let elbow = bend(Vec3::ZERO, wrist, 3.2, 3.0, Vec3::X);
            assert!((elbow.length() - 3.2).abs() < 0.01 && (elbow.distance(wrist) - 3.0).abs() < 0.01, "{wrist}: {elbow}");
            assert!(elbow.x > 0.0 || wrist.x < 0.0);
        }
        // Out of reach, the arm is straight.
        let elbow = bend(Vec3::ZERO, Vec3::NEG_Z * 9.0, 3.2, 3.0, Vec3::X);
        assert!(elbow.is_finite() && elbow.distance(Vec3::NEG_Z * 3.2) < 0.4, "{elbow}");
    }

    #[test]
    fn engines_swing_toward_the_way_they_are_asked_to_blow_and_no_further() {
        let mut m = figure();
        let at_rest = m.exhausts()[0].1;
        let to = Quat::from_rotation_y(0.4) * at_rest;
        for (ask, reached) in [(to, true), (-at_rest, false)] {
            m.drive.exhaust = Some(ask);
            for _ in 0..120 {
                m.step(1.0 / 60.0);
            }
            assert_eq!(m.exhausts()[0].1.angle_between(ask) < 0.05, reached);
            assert!(m.exhausts()[0].1.is_finite());
        }
    }

    #[test]
    fn an_engine_swings_out_to_its_own_side_but_hardly_in_to_the_other() {
        let mut m = figure();
        let at_rest = m.exhausts().map(|(_, way, _)| way);
        m.drive.exhaust = Some(Vec3::X);
        for _ in 0..120 {
            m.step(1.0 / 60.0);
        }
        let [right, left] = [0, 1].map(|i| m.exhausts()[i].1.angle_between(at_rest[i]));
        assert!((right - OUT).abs() < 0.1 && (left - IN).abs() < 0.1, "{right} {left}");
    }

    #[test]
    fn lying_back_it_blows_ahead_of_itself() {
        let ahead = |recline: f32, grounded: bool| {
            let mut m = figure();
            m.grounded = grounded;
            m.drive = Drive { recline, exhaust: Some(Vec3::new(0.0, -0.5, -0.9).normalize()), ..default() };
            for _ in 0..120 {
                m.step(1.0 / 60.0);
            }
            m.exhausts().map(|(_, way, _)| -way.z)
        };
        for grounded in [true, false] {
            for (stands, lies) in ahead(0.0, grounded).into_iter().zip(ahead(1.0, grounded)) {
                assert!(lies > 0.7 && lies > stands + 0.2, "{stands} {lies}, grounded: {grounded}");
            }
        }
    }
}
