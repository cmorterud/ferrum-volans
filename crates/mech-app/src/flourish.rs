//! What a rival throws up as they come, as they change at half of their armor, and as they leave: dust, sparks, steam and
//! lightning. When any of it happens is in the simulation (`acts.rs`).

use crate::Draw;
use crate::art::floor_under;
use crate::combat::{Combat, Sides, spark};
use crate::dust::Dust;
use crate::look::art_shows;
use crate::menu;
use crate::sim::{Happened, Shown, Sim, vec3};
use crate::topple;
use bevy::prelude::*;
use mech_art::fx::{Dice, Fx, Kind, Puff};
use mech_art::loose::Loose;
use mech_sim::{Ace, EventKind};
use std::f32::consts::TAU;

/// Sparks off steel on stone.
const HOT: Vec3 = Vec3::new(4.6, 2.5, 0.9);
/// What Merrin takes along of the storm.
const BOLT: Vec3 = Vec3::new(1.6, 2.5, 4.6);
/// Hush's smoke, and the steam of whoever changes.
const SOOT: Vec3 = Vec3::new(0.075, 0.08, 0.09);
const STEAM: Vec3 = Vec3::new(0.74, 0.76, 0.8);

pub fn plugin(app: &mut App) {
    let drawn = not(menu::on_stage).and_then(art_shows).and_then(resource_exists::<Fx>);
    app.add_systems(Update, flourish.run_if(drawn).after(Draw::Camera).before(Draw::Effects));
}

/// Everything there is to throw about, and where whoever does stands.
struct Hand<'a> {
    fx: &'a mut Fx,
    loose: &'a mut Loose,
    combat: &'a mut Combat,
    dust: &'a mut Dust,
    feet: Vec3,
    velocity: Vec3,
    /// How high the ground under them is, unless that is too far down to matter.
    ground: Option<f32>,
}

impl Hand<'_> {
    /// Dust that goes out along the ground all round.
    fn ring(&mut self, count: u32, fast: f32, size: Vec2, life: f32) {
        let Some(ground) = self.ground else { return };
        for index in 0..count {
            let turn = (index as f32 + self.dust.dice.unit()) / count as f32 * TAU;
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let velocity = out * fast * self.dust.dice.range(0.7, 1.1) + Vec3::Y * self.dust.dice.range(1.0, 7.0);
            self.dust.puff(self.fx, self.feet.with_y(ground + 2.5) + out * 5.0, velocity, size, life, 1.5);
        }
    }

    /// Smoke or steam that stays about where it is.
    fn cloud(&mut self, up: f32, wide: f32, velocity: Vec3, size: Vec2, life: f32, (color, hide): (Vec3, f32)) {
        let at = self.feet + Vec3::Y * up + self.dust.dice.ball() * wide;
        self.fx.puff(Puff {
            kind: Kind::Smoke,
            born: self.fx.now,
            life: life * self.dust.dice.range(0.8, 1.2),
            at,
            velocity,
            drag: 1.4,
            size,
            color: color * self.dust.dice.range(0.8, 1.2),
            hide,
            seed: self.dust.dice.unit(),
            weight: 0.0,
        });
    }

    /// Lightning from somewhere on them.
    fn bolts(&mut self, count: u32, reach: f32) {
        for _ in 0..count {
            let from = self.feet + Vec3::Y * 11.0 + self.dust.dice.ball() * 5.0;
            let way = self.dust.dice.ball().normalize_or(Vec3::Y);
            self.fx.puff(Puff {
                kind: Kind::Arc,
                born: self.fx.now,
                life: self.dust.dice.range(0.12, 0.3),
                at: from,
                velocity: way * reach * self.dust.dice.range(0.5, 1.0),
                drag: 0.0,
                size: Vec2::splat(0.9),
                color: BOLT,
                hide: 0.0,
                seed: self.dust.dice.unit(),
                weight: 0.0,
            });
        }
    }

    fn sparks(&mut self, at: Vec3, count: u32, away: Vec3, wide: f32) {
        for _ in 0..count {
            let velocity = away + self.combat.scatter() * wide;
            let life = 0.4 + 0.5 * self.combat.dice();
            self.combat.add(crate::combat::Particle { fall: 60.0, ..spark(at, velocity, life, 0.4, HOT) });
        }
    }

    /// One tick of the way in, `left` before they are there.
    fn comes(&mut self, ace: Ace, left: i32) {
        let near = self.ground.is_some_and(|ground| self.feet.y - ground < 16.0);
        match ace {
            // Its heels plough up whatever there is.
            Ace::Marrow if near && (0..38).contains(&left) => {
                let ground = self.ground.unwrap_or(self.feet.y);
                let (way, side) = (self.velocity.with_y(0.0), self.velocity.with_y(0.0).normalize_or(Vec3::Z).cross(Vec3::Y));
                for foot in [side * 4.0, side * -4.0] {
                    let at = self.feet.with_y(ground + 1.5) + foot;
                    let velocity = way * 0.35 + foot * self.dust.dice.range(1.5, 6.0) + Vec3::Y * self.dust.dice.range(4.0, 16.0);
                    self.dust.puff(self.fx, at, velocity, Vec2::new(3.5, 14.0), 1.4, 1.7);
                    self.sparks(at, 4, way * 0.6 + foot * 3.0 + Vec3::Y * 16.0, 20.0);
                }
                if left % 9 == 0 {
                    self.dust.debris(self.fx, self.loose, self.feet.with_y(ground + 1.0), 2, 26.0, 1.4);
                }
            }
            // What goes on ahead of it is pushed out from under it.
            Ace::Volans if (12..80).contains(&left) && left % 7 == 0 => self.ring(6, 62.0, Vec2::new(3.0, 11.0), 1.2),
            // It comes in like something that was thrown out of a fire, and glows there for a while.
            Ace::Cinder if left > 0 && left % 2 == 0 => {
                let behind = -self.velocity.normalize_or_zero() * 6.0;
                self.sparks(self.feet + Vec3::Y * 10.0 + behind, 7, self.velocity * 0.25, 24.0);
                self.cloud(10.0, 3.0, self.velocity * 0.1, Vec2::new(3.0, 11.0), 1.4, (SOOT, 0.6));
            }
            Ace::Cinder if (-56..=0).contains(&left) && left % 5 == 0 => {
                let at = self.feet + Vec3::Y * 11.0 + self.dust.dice.ball() * 4.0;
                self.sparks(at, 3, Vec3::Y * 17.0, 13.0);
            }
            Ace::Merrin if (-64..150).contains(&left) && left % 9 == 0 => {
                self.bolts(3, 30.0);
                self.combat.flash(self.feet + Vec3::new(9.0, -4.0, 9.0), Vec3::new(0.5, 0.75, 1.0), 2.2e8, 0.2);
            }
            Ace::Merrin if left == -1 => {
                self.bolts(9, 44.0);
                self.combat.surge(self.feet + Vec3::Y * 11.0, Vec3::ZERO, 46.0, BOLT, 5.0e8);
            }
            _ => {}
        }
    }

    /// Penitent doesn't brake, and it shows.
    fn slam(&mut self) {
        self.ring(30, 120.0, Vec2::new(5.0, 21.0), 1.5);
        self.ring(9, 40.0, Vec2::new(6.0, 18.0), 1.1);
        self.dust.debris(self.fx, self.loose, self.feet, 16, 44.0, 2.4);
        self.combat.flash(self.feet + Vec3::Y * 5.0, Vec3::new(1.0, 0.8, 0.6), 4.0e8, 0.3);
    }

    /// One tick of the way out, `since` they were beaten.
    fn goes(&mut self, ace: Ace, since: u32) {
        match ace {
            // There is smoke, and when it is gone so is Hush.
            Ace::Hush if (8..34).contains(&since) => {
                for _ in 0..3 {
                    let velocity = self.dust.dice.ball() * 13.0 + Vec3::Y * 3.0;
                    self.cloud(9.0, 7.0, velocity, Vec2::new(9.0, 27.0), 2.1, (SOOT, 0.9));
                }
            }
            // From where each step begins.
            Ace::Anneke if (24..104).contains(&since) && (since - 24) % 20 < 2 => self.ring(6, 26.0, Vec2::new(4.0, 13.0), 1.1),
            Ace::Merrin if since > 4 && since.is_multiple_of(5) => self.bolts(2, 30.0),
            Ace::Volans if since > 26 && since < 95 && since.is_multiple_of(7) => self.ring(6, 62.0, Vec2::new(3.0, 11.0), 1.2),
            // Everybody else trails some of what is broken in them.
            _ if since.is_multiple_of(if self.velocity.length() > 30.0 { 4 } else { 12 })
                && !matches!(ace, Ace::Hush | Ace::Merrin) =>
            {
                self.cloud(13.0, 2.0, self.velocity * 0.1 + Vec3::Y * 5.0, Vec2::new(2.0, 8.0), 1.3, (SOOT * 2.0, 0.4));
            }
            _ => {}
        }
    }

    fn takes_off(&mut self, ace: Ace) {
        match ace {
            Ace::Volans | Ace::Hush | Ace::Anneke | Ace::Verdict | Ace::Vigil | Ace::Marshal => {}
            // It is only a spark, and then it isn't.
            Ace::Cinder => {
                self.sparks(self.feet + Vec3::Y * 9.0, 46, self.velocity * 0.2 + Vec3::Y * 16.0, 58.0);
                self.ring(16, 60.0, Vec2::new(5.0, 18.0), 1.6);
            }
            Ace::Merrin => {
                self.bolts(14, 60.0);
                self.combat.surge(self.feet + Vec3::Y * 9.0, Vec3::ZERO, 70.0, BOLT, 8.0e8);
                self.ring(22, 74.0, Vec2::new(6.0, 24.0), 2.0);
            }
            _ => self.ring(24, 78.0, Vec2::new(7.0, 26.0), 2.2),
        }
    }

    /// Smoke out of all that is broken, and then every fire in them is lit again at once.
    fn rises(&mut self, since: u32, ticks: u32, hot: Vec3) {
        const LIT: u32 = 62;
        if since < LIT - 20 && since / 7 != since.saturating_sub(ticks) / 7 {
            self.cloud(10.0, 5.0, Vec3::Y * 8.0, Vec2::new(3.0, 9.0), 0.9, (SOOT, 0.55));
            let at = self.feet + Vec3::Y * 9.0 + self.dust.dice.ball() * 5.0;
            self.sparks(at, 5, Vec3::Y * 6.0, 26.0);
        }
        // Without the dust: the camera is close by.
        if since >= LIT && since < LIT + ticks {
            let middle = self.feet + Vec3::Y * 11.0;
            self.combat.surge(middle, Vec3::ZERO, 60.0, hot, 6.0e8);
            self.sparks(middle, 40, Vec3::Y * 14.0, 62.0);
        }
    }

    /// Plates let go, steam comes out from under them, and then whatever was held back is awake.
    fn turns(&mut self, hot: Vec3) {
        let middle = self.feet + Vec3::Y * 11.0;
        self.combat.surge(middle, Vec3::ZERO, 60.0, hot, 6.0e8);
        self.sparks(middle, 26, Vec3::Y * 14.0, 62.0);
        self.ring(18, 60.0, Vec2::new(5.0, 20.0), 1.8);
        for index in 0..12 {
            let turn = index as f32 / 12.0 * TAU;
            let out = Vec3::new(turn.cos(), 0.35, turn.sin()) * self.dust.dice.range(22.0, 40.0);
            self.cloud(12.0, 1.5, out, Vec2::new(2.5, 12.0), 1.1, (STEAM, 0.5));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn flourish(
    mut happened: MessageReader<Happened>,
    (sim, shown, sides): (Res<Sim>, Res<Shown>, Sides),
    mut dust: Local<Option<Dust>>,
    mut last: Local<u32>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
    mut combat: ResMut<Combat>,
) {
    let world = &sim.world;
    let ticks = world.tick.saturating_sub(*last).min(3);
    *last = world.tick;
    let Some(rival) = sim.foe().filter(|rival| world.comes_and_goes(rival.mech)) else {
        happened.clear();
        return;
    };
    let (ace, mech, shown) = (rival.ace, rival.mech, &shown.0[rival.mech]);
    let dust = dust.get_or_insert_with(|| Dust { tint: Vec3::ZERO, dice: Dice(131) });
    dust.tint = topple::tint(sim.place());
    let ground = floor_under(&sim, shown.position);
    let ground = (!sim.in_space() && shown.position.y - ground < 60.0).then_some(ground);
    let mut hand = Hand {
        fx: &mut fx,
        loose: &mut loose,
        combat: &mut combat,
        dust,
        feet: shown.position,
        velocity: vec3(world.mechs[mech].velocity),
        ground,
    };
    for Happened(event) in happened.read().filter(|happened| happened.0.mech == mech) {
        match event.kind {
            EventKind::Landed { .. } if ace == Ace::Penitent && world.comes_in(mech).is_some() => hand.slam(),
            EventKind::Turned => hand.turns(sides.right_hand(mech).hot),
            EventKind::TakesOff => hand.takes_off(ace),
            // They are gone from there, and this is why nobody saw it.
            EventKind::LampLit { from, .. } => {
                let feet = std::mem::replace(&mut hand.feet, vec3(from));
                for _ in 0..34 {
                    let velocity = hand.dust.dice.ball() * 15.0 + Vec3::Y * 4.0;
                    hand.cloud(9.0, 7.0, velocity, Vec2::new(12.0, 27.0), 2.1, (SOOT, 0.9));
                }
                hand.feet = feet;
            }
            _ => {}
        }
    }
    if let Some(since) = world.rises(mech) {
        hand.rises(since, ticks, sides.right_hand(mech).hot);
    }
    for back in (0..ticks).rev() {
        if let Some(left) = world.comes_in(mech) {
            hand.comes(ace, left + back as i32);
        } else if let Some(since) = world.leaves_since(mech).and_then(|since| since.checked_sub(back)) {
            hand.goes(ace, since);
        }
    }
}
