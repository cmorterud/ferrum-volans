//! What shows how two rotary guns on the arms are doing: the barrels turn and heat up with every round, steam comes off them once
//! they have run too hot, and the racks stand empty until they are full again.

use crate::Draw;
use crate::art::{self, Drawn};
use crate::sim::{Shown, Sim};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    mech::{Drive, Mech as Body},
};
use mech_sim::{Mech, Rig, Slot, TICKS_PER_SECOND, Weapon};

/// Steam, puffs a second from each gun.
const PUFFS: f32 = 34.0;
/// The share of a reload after which new missiles slide into the tubes, and are in.
const LOADS: f32 = 0.7;
const LOADED: f32 = 0.95;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, steam.in_set(Draw::Effects).after(art::flames));
}

/// Whether this mech has its guns on its arms, both on one trigger.
pub(crate) fn has_them(mech: &Mech) -> bool {
    mech.loadout.weapon(Slot::RightHand) == Weapon::Downpour
}

/// Moves what the guns and the racks move.
pub(crate) fn work(d: &mut Drive, mech: &Mech, rig: &Rig, seconds: f32) {
    let Some(pouring) = mech.pouring(rig) else { return };
    let glides = |value: &mut f32, to: f32, rate: f32| *value += (to - *value) * (1.0 - (-rate * seconds).exp());
    let (spin, heat): (f32, f32) = (pouring.spin.to_num(), pouring.heat.to_num());
    glides(&mut d.barrels, spin * (0.7 + 0.6 * heat), if spin > 0.0 { 12.0 } else { 1.6 });
    glides(&mut d.seared, if pouring.vents { heat.powf(0.6) } else { heat }, 8.0);

    let (racks, own) = (&mech.weapons[Slot::LeftHand.mount()], &rig.weapons[Slot::LeftHand.mount()]);
    d.spent = if racks.left > 0 {
        1.0 - f32::from(racks.left) / own.missile_count.to_num::<f32>().max(1.0)
    } else {
        let whole = own.missile_reload.to_num::<f32>() * TICKS_PER_SECOND as f32;
        let done = 1.0 - f32::from(racks.wait) / whole.max(1.0);
        1.0 - ((done - LOADS) / (LOADED - LOADS)).clamp(0.0, 1.0)
    };
}

/// White steam off barrels that have run too hot, for as long as they stand still.
fn steam(
    time: Res<Time>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    bodies: Query<(&Drawn, &Body)>,
    mut fx: ResMut<Fx>,
    mut dice: Local<Option<Dice>>,
) {
    let seconds = time.delta_secs().min(0.05);
    let dice = dice.get_or_insert_with(|| Dice(48));
    for (drawn, body) in bodies.iter().filter(|(drawn, _)| drawn.present) {
        let Some(mech) = sim.world.mechs.get(drawn.mech).filter(|mech| mech.alive() && has_them(mech) && !mech.blade.open())
        else {
            continue;
        };
        let Some(pouring) = mech.pouring(&sim.world.rig(drawn.mech)).filter(|pouring| pouring.vents) else { continue };
        let heat: f32 = pouring.heat.to_num();
        for left in [false, true] {
            if dice.unit() > seconds * PUFFS * heat {
                continue;
            }
            let (muzzle, (breech, _)) = body.gun(left);
            let puff = Puff {
                kind: Kind::Smoke,
                born: fx.now,
                life: dice.range(0.5, 1.1),
                at: breech.lerp(muzzle, dice.range(0.35, 1.0)),
                velocity: shown.0[drawn.mech].velocity * 0.7 + Vec3::Y * dice.range(7.0, 15.0) + dice.ball() * 5.0,
                drag: 1.8,
                size: Vec2::new(0.6, 3.4),
                color: Vec3::splat(1.5),
                hide: 0.3 * heat,
                seed: dice.unit(),
                weight: 0.0,
            };
            fx.puff(puff);
        }
    }
}
