//! How steeply a mech can shoot, up and down, and that nobody is safe or stuck for good because of it.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Arena, Bot, Buttons, EventKind, Fp, Input, Loadout, Slot, Steep, Tuning, Vec3Fp, Weapon, World, fp_int, math::angle_of,
    math::yaw_of,
};

const HANDS: [(Slot, Buttons); 2] = [(Slot::RightHand, Buttons::RIGHT_HAND), (Slot::LeftHand, Buttons::LEFT_HAND)];

/// Degrees up from level.
fn rise(way: Vec3Fp) -> f64 {
    let way = [way.x, way.y, way.z].map(|part| part.to_num::<f64>());
    way[1].atan2(way[0].hypot(way[2])).to_degrees()
}

/// Two mechs, the second this far ahead of and above the first, both held where they are.
struct Range {
    world: World,
    places: [Vec3Fp; 2],
}

impl Range {
    fn new(made: Loadout, ahead: i32, above: i32) -> Self {
        let world = World::with_loadouts(Arena::flat(4_000), Tuning::default(), &[made, Loadout::default()]);
        Self { world, places: [Vec3Fp::ints(0, (-above).max(0), 0), Vec3Fp::ints(0, above.max(0), -ahead)] }
    }

    fn step(&mut self, buttons: Buttons) {
        for (mech, place) in self.world.mechs.iter_mut().zip(self.places) {
            (mech.position, mech.velocity) = (place, Vec3Fp::ZERO);
            (mech.armor, mech.impact, mech.stagger_ticks) = (fp_int(2_000), Fp::ZERO, 0);
            (mech.energy, mech.hovering) = (fp_int(150), place.y > 0);
        }
        let eye = self.world.mechs[0].position + Vec3Fp::up(fp_int(20));
        let gap = self.world.mechs[1].middle() - eye;
        let pitch = angle_of(gap.flat().length(), gap.y) as i16;
        let mine = Input { yaw: yaw_of(gap.flat()), pitch, buttons, ..Input::default() };
        self.world.step(&[mine, Input::default()]);
    }

    /// How steeply everything went that left the gun in this hand, over a few seconds of pulling its trigger.
    fn shots(&mut self, slot: Slot, trigger: Buttons) -> Vec<f64> {
        let mut found = Vec::new();
        for tick in 0..300 {
            // Held long enough for what winds up.
            self.step(if tick % 150 > 60 { trigger } else { Buttons::default() });
            for event in &self.world.events {
                match event.kind {
                    EventKind::Launched { mount, direction, .. } if event.mech == 0 && usize::from(mount) == slot.mount() => {
                        found.push(rise(direction));
                    }
                    EventKind::Pierced { from, to, .. } if event.mech == 0 => found.push(rise(to - from)),
                    _ => {}
                }
            }
            if self.world.mechs[0].weapons[slot.mount()].windup == 0 {
                found.extend(self.world.mechs[0].beam.map(rise));
            }
        }
        found
    }
}

/// Every weapon that a hand can hold and that points at things.
fn guns() -> impl Iterator<Item = (Slot, Buttons, &'static str)> {
    HANDS.into_iter().flat_map(|(slot, trigger)| {
        slot.choices().filter(|item| item.fires.is_some_and(Weapon::points)).map(move |item| (slot, trigger, item.id))
    })
}

#[test]
fn nobody_shoots_straight_up_and_nearly_straight_down_only_from_the_air() {
    let limits = Tuning::default();
    // What a scatter gun or a stream throws past the way that the gun points, in degrees.
    const SPREAD: f64 = 8.0;
    let middle = |shots: &[f64]| shots.iter().sum::<f64>() / shots.len().max(1) as f64;
    let limit = |of: Fp| of.to_num::<f64>() + 2.0;
    let (up, down) = (limit(limits.aim_up), limit(limits.aim_down));
    let mut fired = 0;
    for (slot, trigger, id) in guns() {
        let mut made = Loadout::default();
        if made.set(slot, id).is_err() {
            continue;
        }
        // Right over it, and right under it.
        let high = Range::new(made, 12, 90).shots(slot, trigger);
        assert!(middle(&high) < up && high.iter().all(|rise| *rise < up + SPREAD), "{id} shoots up at {high:?}");
        let low = Range::new(made, 6, -90).shots(slot, trigger);
        assert!(middle(&low) > -down && low.iter().all(|rise| *rise > -down - SPREAD), "{id} shoots down at {low:?}");
        fired += usize::from(!high.is_empty() && !low.is_empty());
    }
    assert!(fired > 8, "only {fired} guns went off");
}

#[test]
fn a_shot_still_goes_where_it_is_meant_to_within_the_limits() {
    for (ahead, above) in [(100, 0), (100, 100), (60, -60), (30, -110), (200, 40)] {
        let mut range = Range::new(Loadout::default(), ahead, above);
        let shots = range.shots(Slot::RightHand, Buttons::RIGHT_HAND);
        let straight = f64::from(above).atan2(f64::from(ahead)).to_degrees();
        assert!(!shots.is_empty());
        assert!(shots.iter().all(|rise| (rise - straight).abs() < 5.0), "{ahead} ahead, {above} up: {shots:?}");
        assert_eq!(range.world.out_of_aim(0), None);
        assert!(range.world.in_reach(0, Slot::RightHand));
    }
}

#[test]
fn it_is_told_what_is_too_steep_and_missiles_do_not_care() {
    let mut range = Range::new(Loadout::default(), 15, 90);
    (0..60).for_each(|_| range.step(Buttons::default()));
    assert!(range.world.mechs[0].locked, "it can still be locked");
    assert_eq!(range.world.out_of_aim(0), Some(Steep::High));
    assert!(!range.world.in_reach(0, Slot::RightHand) && range.world.in_reach(0, Slot::Shoulders));
    // On its feet it can't bend as far down as in the air.
    range.world.mechs[0].locked = false;
    range.world.mechs[0].aim_pitch = -0x2800;
    range.world.mechs[0].grounded = true;
    assert_eq!(range.world.out_of_aim(0), Some(Steep::Low));
    range.world.mechs[0].grounded = false;
    assert_eq!(range.world.out_of_aim(0), None);
    range.world.tuning.aim_limits = Fp::ZERO;
    range.world.mechs[0].aim_pitch = 0x3FFF;
    assert_eq!(range.world.out_of_aim(0), None);
}

#[test]
fn hanging_over_a_bot_is_no_safe_place() {
    for gun in ["sunspear", "millstone", "breakwater"] {
        let mut made = Loadout::default();
        made.set(Slot::RightHand, gun).unwrap();
        made.set(Slot::LeftHand, gun).unwrap();
        let mut world = World::with_loadouts(Arena::flat(4_000), Tuning::default(), &[Loadout::default(), made]);
        let mut bot = Bot::new(2, 0x8000);
        let mut lost = 0.0;
        for tick in 0..2_400 {
            // Always right over its head, wherever it goes, but no faster than a mech flies.
            let over = world.mechs[1].position + Vec3Fp::up(fp_int(80));
            let me = &mut world.mechs[0];
            let gap = over - me.position;
            let step = if tick == 0 { gap } else { gap.normalized().scaled(gap.length().min(Fp::lit("0.9"))) };
            (me.position, me.velocity, me.hovering) = (me.position + step, Vec3Fp::ZERO, true);
            (me.armor, me.energy, me.impact) = (fp_int(5_000), fp_int(150), Fp::ZERO);
            let before = me.armor;
            let theirs = bot.think(&world, 1);
            // No missiles, which would find their own way up.
            let theirs = Input { buttons: theirs.buttons.without(Buttons::SHOULDERS), ..theirs };
            world.step(&[Input::default(), theirs]);
            lost += (before.min(world.tuning_of(0).armor_max) - world.mechs[0].armor).to_num::<f64>().max(0.0);
        }
        assert!(lost > 600.0, "{gun}: whoever hangs over it loses only {lost} in 40 seconds");
    }
}
