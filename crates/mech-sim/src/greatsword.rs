//! A sword as long as its mech is tall, in both hands, and the two blows it is good for. One is a level sweep that takes
//! in everything before it and beside it: the way out is up, over the blade, or well away. The other comes down from
//! overhead and splits the ground, and the split runs on ahead: the way out of that is to the side.
//!
//! Before either it is raised, and its edge follows whoever it is meant for. Then it flashes and the direction stands
//! still, and its mech goes there with it. A blade like that is something to stand behind, too: from when it is raised until
//! it has struck, half of what comes from ahead ends on it. In the moment after that there is nothing in the way.
//!
//! One of the aces has sworn not to draw it: see [`Vow`]. Until that breaks, the same two triggers are its fists.

use crate::aces::Ace;
use crate::beam::LET_GO;
use crate::combat::{Projectile, Weapon, stray};
use crate::loadout::Slot;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, ticks};
use crate::mech::{forward, look};
use crate::tuning::Tuning;
use crate::units::Unit;
use crate::world::{EventKind, World};

/// Whoever its eye is on and nearer than this is what a blow is meant for. A sword doesn't need a lock.
const SEEKS: Fp = fp_int(260);
/// The cosine of how far round to each side a sweep reaches, and of how far a fist does.
const SWEEPS: Fp = Fp::lit("-0.34");
const HOOKS: Fp = Fp::lit("0.35");
/// How far down from its feet all of them still reach.
const BELOW: Fp = fp_int(6);
/// How far to each side the blade itself strikes when it comes down, and how far up.
const NARROW: Fp = fp_int(4);
const TALL: Fp = fp_int(28);
/// The middle of a split is this high above the ground, and it climbs and drops so much on its way.
const RIFT: Fp = fp_int(3);
const STEPS: Fp = fp_int(6);
/// No higher than this above the ground, the blade still gets there and splits it.
const LOW: Fp = fp_int(12);
/// Ticks that the arms take to come to rest after a blow.
const RESTS: u16 = 26;
/// What a slam still does at its edge.
const FAR_END: Fp = Fp::lit("0.4");

/// Ticks that it takes to break the seals and draw.
pub(crate) const BREAKS: u16 = 84;
/// What everybody near gets when they burst: how far, how much, how far toward a stagger and how hard.
const BURST: (Fp, Fp, Fp, Fp) = (fp_int(110), fp_int(160), fp_int(50), fp_int(230));
/// What is left of a hit from ahead on its folded arms, and of any while it draws.
const FOLDED: Fp = Fp::lit("0.5");
const DRAWING: Fp = Fp::lit("0.2");
/// The cosine of how far round those cover, and the blade when it is up.
const COVERS: Fp = Fp::lit("0.34");

/// The blows, by what they look like.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Stroke {
    /// Level and wide. Jump over it.
    Sweep,
    /// From overhead, and the ground splits. Get out of its line.
    Cleave,
    /// A fist at the end of a long lunge. Get out of its line.
    Hook,
    /// Both fists into the ground, and all round it heaves. Jump.
    Slam,
    /// One long knife, straight ahead at the end of a lunge. Get out of its line.
    Stab,
    /// Both knives, level and across each other. Jump over them.
    Shear,
    /// A lance, as far as an arm and a lance reach. Get out of its line.
    Thrust,
    /// The same at the end of a long run. Get out of its line in time.
    Charge,
}

impl Stroke {
    /// Whether the way out is up. Otherwise it is to the side.
    pub fn is_jumped(self) -> bool {
        matches!(self, Self::Sweep | Self::Slam | Self::Shear)
    }

    /// Whose trigger it is.
    pub fn slot(self) -> Slot {
        match self {
            Self::Sweep | Self::Hook | Self::Stab | Self::Thrust => Slot::RightHand,
            Self::Cleave | Self::Slam | Self::Shear | Self::Charge => Slot::LeftHand,
        }
    }
}

/// How far a blow is, each from 0 to 1.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    /// It is raised, and follows whoever it is meant for.
    Rises(Fp),
    /// It flashes, and its direction stands still. This is the time to dodge.
    Flashes(Fp),
    /// On the way there.
    Comes(Fp),
    /// It has struck, and the arms come to rest.
    Rests(Fp),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Reaping {
    pub stroke: Stroke,
    pub stage: Stage,
}

/// Penitent has sworn not to draw the sword on its back. It lasts until half of its armor is gone.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Vow {
    /// It fights with its fists. Between blows its arms are folded, and take half of whatever comes from ahead.
    Sealed,
    /// The seals have burst and it draws. So many ticks are left of that.
    Breaks(u16),
    Broken,
}

impl Vow {
    /// How far the sword is drawn, from 0 to 1.
    pub fn drawn(self) -> Fp {
        match self {
            Self::Sealed => Fp::ZERO,
            Self::Breaks(left) => Fp::ONE - Fp::from_num(left) / i32::from(BREAKS),
            Self::Broken => Fp::ONE,
        }
    }
}

/// The numbers of one blow.
struct Swing {
    windup: u16,
    flash: u16,
    /// How fast its mech goes there, for how many ticks at most, and how near is near enough.
    speed: Fp,
    lunge: u16,
    near: Fp,
    reach: Fp,
    /// It passes under whoever has their feet this far above its own.
    high: Fp,
    damage: Fp,
    impact: Fp,
    push: Fp,
    reload: u16,
    /// How fast what runs ahead of it does, if anything.
    runs: Fp,
}

impl Swing {
    /// Seconds until it strikes somebody this far off.
    fn takes(&self, far: Fp) -> Fp {
        let goes = mul(self.speed, Fp::from_num(self.lunge) / 60);
        let first = (far - self.near).clamp(Fp::ZERO, goes) / self.speed.max(Fp::ONE);
        let beyond = far - goes - self.reach;
        if self.runs > 0 && beyond > 0 { first + (beyond + self.reach / 2) / self.runs } else { first }
    }
}

fn swing(stroke: Stroke, own: &Tuning) -> Swing {
    let sweep = Swing {
        windup: ticks(own.sword_windup).max(2),
        flash: ticks(own.sword_flash).max(1),
        speed: own.sword_speed,
        lunge: ticks(own.sword_lunge).max(1),
        near: own.sword_reach / 3,
        reach: own.sword_reach,
        high: own.sword_high,
        damage: own.sword_damage,
        impact: own.sword_impact,
        push: own.sword_push,
        reload: ticks(own.sword_reload).max(1),
        runs: Fp::ZERO,
    };
    let part = |of: Fp, percent: i32| mul(of, fp_int(percent) / 100);
    match stroke {
        Stroke::Sweep => sweep,
        Stroke::Cleave => Swing {
            lunge: (sweep.lunge / 2).max(1),
            near: own.sword_reach / 2,
            high: TALL,
            damage: own.sword_cleave,
            runs: own.sword_rift_speed,
            ..sweep
        },
        Stroke::Hook => Swing {
            speed: part(own.sword_speed, 115),
            lunge: sweep.lunge,
            near: fp_int(9),
            reach: fp_int(15),
            high: fp_int(15),
            damage: part(own.sword_damage, 45),
            impact: part(own.sword_impact, 70),
            ..sweep
        },
        Stroke::Stab => Swing { near: fp_int(11), reach: part(own.sword_reach, 85), high: fp_int(14), ..sweep },
        Stroke::Shear => Swing {
            // It comes from both sides at once, and that takes a moment longer.
            windup: sweep.windup * 5 / 4,
            flash: sweep.flash * 5 / 4,
            lunge: (sweep.lunge * 2 / 3).max(1),
            near: own.sword_reach / 2,
            damage: own.sword_cleave,
            ..sweep
        },
        Stroke::Thrust => Swing { near: part(own.sword_reach, 70), high: fp_int(16), ..sweep },
        Stroke::Charge => Swing {
            windup: sweep.windup * 3 / 2,
            flash: sweep.flash * 3 / 2,
            speed: part(own.sword_speed, 130),
            lunge: sweep.lunge * 5 / 2,
            near: part(own.sword_reach, 60),
            high: fp_int(16),
            damage: own.sword_cleave,
            ..sweep
        },
        Stroke::Slam => Swing {
            windup: sweep.windup * 5 / 4,
            // There is no way there to give it away, and off the ground takes a moment.
            flash: sweep.flash * 8 / 5,
            speed: Fp::ZERO,
            lunge: 1,
            reach: fp_int(58),
            high: fp_int(7),
            damage: part(own.sword_damage, 42),
            impact: part(own.sword_impact, 70),
            ..sweep
        },
    }
}

impl World {
    /// Whether this one still keeps a vow, and how far that is broken. Nothing for whoever never made one.
    pub fn vow(&self, index: usize) -> Option<Vow> {
        let sword = self.mechs.get(index)?.loadout.weapon(Slot::RightHand) == Weapon::Greatsword;
        self.rival(index).filter(|rival| sword && rival.ace == Ace::Penitent).map(|rival| rival.vow)
    }

    fn stroke(&self, index: usize, slot: Slot) -> Stroke {
        let kind = self.rigs.get(index).map_or(Fp::ZERO, |rig| rig.weapons[slot.mount()].sword_kind);
        if kind > 0 {
            return match (kind == 1, slot == Slot::LeftHand) {
                (true, false) => Stroke::Stab,
                (true, true) => Stroke::Shear,
                (false, false) => Stroke::Thrust,
                (false, true) => Stroke::Charge,
            };
        }
        match (slot == Slot::LeftHand, self.vow(index).is_none_or(|vow| vow == Vow::Broken)) {
            (false, true) => Stroke::Sweep,
            (true, true) => Stroke::Cleave,
            (false, false) => Stroke::Hook,
            (true, false) => Stroke::Slam,
        }
    }

    /// What this one's sword is doing, if it has one and does anything.
    pub fn reaping(&self, index: usize) -> Option<Reaping> {
        let mech = &self.mechs[index];
        if mech.loadout.weapon(Slot::RightHand) != Weapon::Greatsword || mech.blade.open() {
            return None;
        }
        let share = |left: u16, whole: u16| Fp::ONE - Fp::from_num(left.min(whole)) / i32::from(whole.max(1));
        [Slot::RightHand, Slot::LeftHand].into_iter().find_map(|slot| {
            let mount = &mech.weapons[slot.mount()];
            if mount.windup == 0 && mount.left == 0 && mount.next == 0 {
                return None;
            }
            let stroke = self.stroke(index, slot);
            let swing = swing(stroke, &self.rig(index).weapons[slot.mount()]);
            let stage = if mount.windup > swing.flash {
                Stage::Rises(share(mount.windup - swing.flash, swing.windup.saturating_sub(swing.flash)))
            } else if mount.windup > 0 {
                Stage::Flashes(share(mount.windup, swing.flash))
            } else if mount.left > 0 {
                Stage::Comes(share(mount.left, swing.lunge))
            } else {
                Stage::Rests(share(mount.next, RESTS))
            };
            Some(Reaping { stroke, stage })
        })
    }

    /// `windup` is how long the sword is still raised, `left` how long its mech is still on the way, and `next` how long
    /// the arms need after that. The way it goes is in the sights of the weapon.
    pub(crate) fn wield(&mut self, index: usize, slot: Slot, pulled: bool) {
        let at = slot.mount();
        let other = if slot == Slot::LeftHand { Slot::RightHand } else { Slot::LeftHand };
        let stroke = self.stroke(index, slot);
        let swing = swing(stroke, &self.rigs[index].weapons[at]);
        let mech = &mut self.mechs[index];
        // The afterburner needs both arms at its sides.
        if mech.charging || mech.burn_ticks > 0 {
            if mech.weapons[at].windup > 0 || mech.weapons[at].left > 0 {
                self.drop_blow(index, slot);
            }
            return;
        }
        // Both hands are on it, so there is one blow at a time.
        let busy = |mount: &crate::Mount| mount.windup > 0 || mount.left > 0 || mount.wait > 0;
        let taken = busy(&mech.weapons[other.mount()]);
        let mount = &mut mech.weapons[at];
        if mount.windup == 0 && mount.left == 0 {
            if pulled && mount.wait == 0 && !taken {
                (mount.windup, mount.next) = (swing.windup, 0);
                mech.sights[at] = Vec3Fp::ZERO;
                self.tell(index, EventKind::Primed { mount: at as u8 });
            }
            return;
        }
        if mount.windup > 0 {
            mount.windup -= 1;
            let left = mount.windup;
            if left <= swing.flash && mech.sights[at] == Vec3Fp::ZERO {
                self.mechs[index].sights[at] = self.blow_goes(index, &swing, Fp::from_num(left) / 60);
            }
            if left > 0 {
                return;
            }
            let mech = &mut self.mechs[index];
            mech.weapons[at].left = swing.lunge;
            (mech.quick_ticks, mech.dash_ticks) = (0, 0);
            let direction = mech.sights[at];
            self.tell(index, EventKind::Lunges { stroke, direction });
        }
        let way = self.mechs[index].sights[at];
        let there = stroke == Stroke::Slam || self.has_come_near(index, way, swing.near);
        let mech = &mut self.mechs[index];
        mech.weapons[at].left -= 1;
        if swing.speed > 0 {
            mech.velocity = way.scaled(swing.speed);
        }
        if mech.weapons[at].left > 0 && !there {
            return;
        }
        mech.velocity = mech.velocity.scaled(Fp::lit("0.2"));
        let mounts = &mut mech.weapons;
        (mounts[at].left, mounts[at].next, mounts[at].wait) = (0, RESTS, swing.reload);
        mounts[other.mount()].wait = mounts[other.mount()].wait.max(swing.reload);
        self.blow_lands(index, slot, stroke, &swing, way);
    }

    /// Gives up a blow that hasn't landed.
    fn drop_blow(&mut self, index: usize, slot: Slot) {
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        (mount.windup, mount.left, mount.next, mount.wait) = (0, 0, 0, mount.wait.max(LET_GO));
    }

    /// Whoever is thrown off their feet loses the blow they were about to strike.
    pub(crate) fn drop_blows(&mut self, index: usize) {
        for slot in [Slot::RightHand, Slot::LeftHand] {
            let mech = &self.mechs[index];
            let mount = &mech.weapons[slot.mount()];
            if mech.loadout.weapon(slot) == Weapon::Greatsword && (mount.windup > 0 || mount.left > 0) {
                self.drop_blow(index, slot);
            }
        }
    }

    /// Which way a blow goes that lands so many seconds from now: where its target will be, or else where it looks.
    fn blow_goes(&self, index: usize, swing: &Swing, later: Fp) -> Vec3Fp {
        /// Whoever is faster than this is gone before it is there.
        const LEADS: Fp = fp_int(110);
        let mech = &self.mechs[index];
        let middle = mech.middle();
        let near = |unit: &Unit| unit.alive && (unit.middle() - middle).length() < SEEKS;
        let prey = mech.lock_target.map(|target| self.seems(index, usize::from(target)));
        let way = match prey.filter(near) {
            Some(mut unit) => {
                let speed = unit.velocity.length();
                if speed > LEADS {
                    unit.velocity = unit.velocity.scaled(LEADS / speed);
                }
                let miss = self.misses_by(index, unit.velocity);
                let mut there = unit.middle();
                // More than once, since where it will be changes how long it takes.
                for _ in 0..3 {
                    there = unit.middle() + unit.velocity.scaled(later + swing.takes((there - middle).length()));
                }
                // It can't fall through the ground.
                there.y = there.y.max(unit.middle().y.min(unit.size.middle));
                let way = (there - middle).normalized();
                if miss == 0 { way } else { stray(way, miss, self.next_id.wrapping_mul(2_654_435_769)) }
            }
            None => look(mech.aim_yaw, mech.aim_pitch),
        };
        let way = self.swayed(index, way);
        // Along the ground it goes over what lies about, and never into it.
        let way = if mech.grounded { Vec3Fp { y: way.y.max(Fp::lit("0.02")), ..way } } else { way };
        if way == Vec3Fp::ZERO { Vec3Fp::ZERO.with_flat(forward(mech.body_yaw)) } else { way.normalized() }
    }

    /// Whether somebody is right in front of it, or something that it can't get through.
    fn has_come_near(&self, index: usize, way: Vec3Fp, near: Fp) -> bool {
        let (middle, side) = (self.mechs[index].middle(), self.side(index));
        self.units().any(|(_, unit)| {
            let to = unit.middle() - middle;
            unit.alive
                && unit.side != side
                && to.flat().length() - unit.size.radius < near
                && to.y.abs() < near + unit.size.height
                && to.dot(way) > 0
        })
    }

    /// It strikes everybody it reaches from where its mech is now.
    fn blow_lands(&mut self, index: usize, slot: Slot, stroke: Stroke, swing: &Swing, way: Vec3Fp) {
        let (middle, feet, side) = (self.mechs[index].middle(), self.mechs[index].position.y, self.side(index));
        let flat = if way.flat() == Vec2Fp::ZERO { forward(self.mechs[index].body_yaw) } else { way.flat().normalized() };
        self.tell(index, EventKind::Reaped { stroke, at: middle, direction: Vec3Fp::ZERO.with_flat(flat), reach: swing.reach });
        for victim in 0..self.crowd() {
            let unit = self.unit(victim);
            if !unit.alive || unit.side == side {
                continue;
            }
            let to = unit.middle() - middle;
            let gap = (to.flat().length() - unit.size.radius).max(Fp::ZERO);
            let up = unit.position.y - feet;
            if gap >= swing.reach || up >= swing.high || up + unit.size.height <= -BELOW {
                continue;
            }
            let on = if to.flat() == Vec2Fp::ZERO { Fp::ONE } else { to.flat().normalized().dot(flat) };
            let struck = match stroke {
                Stroke::Slam => true,
                Stroke::Sweep => gap == 0 || on >= SWEEPS,
                Stroke::Hook => gap == 0 || on >= HOOKS,
                Stroke::Shear => gap == 0 || on >= HOOKS,
                Stroke::Cleave | Stroke::Stab | Stroke::Thrust | Stroke::Charge => {
                    let off = to.flat().dot(Vec2Fp::new(-flat.z, flat.x)).abs();
                    off < unit.size.radius + NARROW && to.flat().dot(flat) > -unit.size.radius
                }
            };
            if !struck || !self.in_sight(middle, unit.middle()) {
                continue;
            }
            let share = if stroke == Stroke::Slam { Fp::ONE - mul(gap / swing.reach, Fp::ONE - FAR_END) } else { Fp::ONE };
            let out = if to.flat() == Vec2Fp::ZERO { flat } else { to.flat().normalized() };
            let at = unit.middle() - Vec3Fp::ZERO.with_flat(out.scaled(unit.size.radius));
            let (damage, impact) = (mul(swing.damage, share), mul(swing.impact, share));
            self.sear(victim, index, Weapon::Greatsword, at, damage, impact, out.scaled(mul(swing.push, share)));
        }
        // What stands about where it goes through breaks.
        let (ahead, wide) = match stroke {
            Stroke::Slam => (Fp::ZERO, swing.reach / 2),
            Stroke::Cleave => (swing.reach / 2, swing.reach / 3),
            _ => (swing.reach / 2, swing.reach / 2 + fp_int(4)),
        };
        let at = middle + Vec3Fp::ZERO.with_flat(flat.scaled(ahead));
        self.blast_props(at, wide, swing.damage * 2, index, None);
        self.strike_landmarks(index, flat, swing.reach, stroke != Stroke::Slam);
        if stroke == Stroke::Sweep {
            let ahead = |to: Vec3Fp| to.y.abs() < fp_int(16) && to.flat().normalized().dot(flat) >= SWEEPS;
            self.sweep_away(middle, swing.reach, side, ahead);
        }
        if stroke == Stroke::Cleave {
            self.split_the_ground(index, slot, flat);
        }
    }

    /// From where the blade went in the ground splits, on and on that way.
    fn split_the_ground(&mut self, index: usize, slot: Slot, flat: Vec2Fp) {
        let own = self.rigs[index].weapons[slot.mount()];
        let feet = self.mechs[index].position;
        let from = feet + Vec3Fp::ZERO.with_flat(flat.scaled(own.sword_reach / 2)) + Vec3Fp::up(STEPS);
        let from = self.clear_of_walls(index, from);
        let down = Vec3Fp::up(-LOW - STEPS);
        let Some((share, _)) = self.first_touch_nearby(from, down) else { return };
        let from = from + down.scaled(share) + Vec3Fp::up(RIFT);
        self.launch(index, slot, from, Vec3Fp::ZERO.with_flat(flat.scaled(own.sword_rift_speed)));
        let rift = self.projectiles.last_mut().expect("just launched");
        rift.fuse = ticks(own.sword_rift_reach / own.sword_rift_speed).max(1);
    }

    /// Keeps a split on the ground, up and down low steps. Where there is none it is over.
    pub(crate) fn guide_rift(&self, rift: &mut Projectile) {
        let next = rift.position + rift.velocity.per_tick();
        let from = Vec3Fp { y: rift.position.y - RIFT + STEPS, ..next };
        let down = Vec3Fp::up(-STEPS * 2);
        match self.first_touch_nearby(from, down) {
            Some((share, _)) if share > 0 => rift.position.y = (from + down.scaled(share)).y + RIFT,
            // Up against something higher than a step, which it is about to run into.
            Some(_) => {}
            None => rift.fuse = rift.age,
        }
    }

    /// What blow somebody is about to strike this one with, and whether it can't be turned any more.
    pub fn reaped_at(&self, me: usize) -> Option<(Stroke, bool)> {
        /// How near its line one has to be, once that stands still.
        const CLOSE: Fp = fp_int(13);
        let (here, side) = (&self.mechs[me], self.side(me));
        let foes = self.mechs.iter().enumerate().filter(|(index, mech)| mech.alive() && self.side(*index) != side);
        foes.filter_map(|(index, mech)| {
            let Reaping { stroke, stage } = self.reaping(index)?;
            let slot = stroke.slot();
            let own = &self.rigs.get(index)?.weapons[slot.mount()];
            let swing = swing(stroke, own);
            let comes = mul(swing.speed, Fp::from_num(swing.lunge) / 60) + swing.reach;
            let far = if stroke == Stroke::Cleave { comes + own.sword_rift_reach } else { comes + fp_int(10) };
            let to = here.middle() - mech.middle();
            if matches!(stage, Stage::Rests(_)) || to.length() > far {
                return None;
            }
            if matches!(stage, Stage::Rises(_)) {
                return (mech.lock_target == Some(me as u8)).then_some((stroke, false));
            }
            let way = mech.sights[slot.mount()];
            let off = to - way.scaled(to.dot(way));
            let meant = match stroke {
                Stroke::Slam => true,
                Stroke::Sweep | Stroke::Shear => off.length() < swing.reach + CLOSE,
                Stroke::Cleave | Stroke::Hook | Stroke::Stab | Stroke::Thrust | Stroke::Charge => {
                    to.dot(way) > 0 && off.length() < CLOSE
                }
            };
            meant.then_some((stroke, true))
        })
        .max_by_key(|(_, now)| *now)
    }

    /// The vow lasts until half of the armor is gone. Then the seals burst, everybody near is thrown back, and it draws.
    pub(crate) fn keep_the_vow(&mut self, index: usize) {
        let Some(vow) = self.vow(index) else { return };
        let mech = &self.mechs[index];
        let arrived = self.rival(index).is_some_and(|rival| rival.arrives == 0);
        let next = match vow {
            Vow::Sealed if arrived && mech.armor < self.rigs[index].body.armor_max / 2 => Vow::Breaks(BREAKS),
            Vow::Breaks(left) if left > 1 => Vow::Breaks(left - 1),
            Vow::Breaks(_) => Vow::Broken,
            _ => return,
        };
        let rival = self.rivals.iter_mut().find(|rival| rival.mech == index && rival.is_here());
        rival.expect("whoever made it").vow = next;
        let mech = &mut self.mechs[index];
        if next != Vow::Broken {
            // Nothing moves it now.
            (mech.stagger_ticks, mech.impact) = (0, Fp::ZERO);
            mech.velocity = mech.velocity.with_flat(mech.velocity.flat().scaled(Fp::lit("0.8")));
        }
        if vow == Vow::Sealed {
            for slot in [Slot::RightHand, Slot::LeftHand] {
                self.drop_blow(index, slot);
            }
            let (middle, side) = (self.mechs[index].middle(), self.side(index));
            self.tell(index, EventKind::SealsBroke);
            let (reach, damage, impact, push) = BURST;
            self.blast_units(middle, reach, damage, impact, push, index, Some(side));
            self.sweep_away(middle, reach, side, |_| true);
        } else if next == Vow::Broken {
            self.tell(index, EventKind::SwordDrawn);
        }
    }

    /// Whether it has its hands full with drawing.
    pub(crate) fn draws(&self, index: usize) -> bool {
        matches!(self.vow(index), Some(Vow::Breaks(_)))
    }

    /// How much of a hit that pushes this way gets past the arms that somebody has folded, or the blade that they hold
    /// up before them.
    pub(crate) fn past_the_sword(&self, index: usize, push: Vec2Fp) -> Fp {
        let mech = &self.mechs[index];
        if mech.loadout.weapon(Slot::RightHand) != Weapon::Greatsword || mech.stagger_ticks > 0 {
            return Fp::ONE;
        }
        let vow = self.vow(index);
        let strikes = self.reaping(index).is_some_and(|reaping| !matches!(reaping.stage, Stage::Rests(_)));
        let covered = match vow {
            Some(Vow::Breaks(_)) => return DRAWING,
            Some(Vow::Sealed) => (!strikes).then_some(FOLDED),
            _ => strikes.then(|| self.rigs[index].weapons[Slot::RightHand.mount()].sword_guard / 100),
        };
        let ahead = push != Vec2Fp::ZERO && -push.normalized().dot(forward(mech.body_yaw)) > COVERS;
        covered.filter(|_| ahead).unwrap_or(Fp::ONE)
    }
}
