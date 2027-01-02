//! Angles are relative to the moving torso. The same arm solves both the
//! player's own grip and visible equipment on LAN characters.
use crate::{
    avatar::{Arm, ELBOW, Look, Segment},
    life::Strike,
    player::{Gait, Player},
    world::Block,
};
use bevy::prelude::*;

#[derive(Default)]
pub struct Motion {
    pub item: Option<Block>,
    switch: f32,
    swing: f32,
    strike: Option<f32>,
    pub cast: f32,
    pub recoil: Vec2,
}

impl Motion {
    pub fn advance(
        &mut self,
        dt: f32,
        item: Option<Block>,
        strike: Option<f32>,
        mining: bool,
        tap: bool,
    ) {
        if self.item != item {
            self.item = item;
            self.switch = 1.;
            self.swing = 0.;
        }
        self.switch = (self.switch - 5.2 * dt).max(0.);
        self.strike = strike;
        if strike.is_some() {
            self.swing = 0.;
            return;
        }
        let seconds = item
            .and_then(Block::tool_index)
            .map_or(0.34, |i| crate::game::tool(i).swing_seconds * 0.81);
        self.swing = (self.swing - dt / seconds).max(0.);
        if (mining || tap) && self.swing == 0. {
            self.swing = 1.;
        }
    }
}

fn ease(t: f32) -> f32 {
    let v = t.clamp(0., 1.);
    v * v * (3. - 2. * v)
}

/// Start by drawing the shoulder back. Transfer weight through the hit,
/// then let the hand follow through as the chest unwinds.
pub(crate) fn turn(item: Option<Block>, strike: Option<f32>) -> f32 {
    let Some(t) = strike else { return 0. };
    let strength = match item {
        Some(Block::Sword) => 0.29,
        Some(Block::Axe | Block::Pickaxe) => 0.19,
        _ => 0.13,
    };
    let wind = ease(t / 0.18);
    let sweep = ease((t - 0.18) / (Strike::CONTACT - 0.08));
    strength * (-wind + 2. * sweep) * ease((1. - t) / 0.42)
}

// lift and across aim the hand, bend folds the elbow, flex and roll
// turn only the held object about its handle.
#[derive(Clone, Copy, Default)]
struct Angles {
    lift: f32,
    across: f32,
    bend: f32,
    flex: f32,
    roll: f32,
}

impl Angles {
    fn new(lift: f32, across: f32, bend: f32, flex: f32, roll: f32) -> Self {
        Self {
            lift,
            across,
            bend,
            flex,
            roll,
        }
    }
    fn blend(self, b: Self, t: f32) -> Self {
        Self::new(
            self.lift.lerp(b.lift, t),
            self.across.lerp(b.across, t),
            self.bend.lerp(b.bend, t),
            self.flex.lerp(b.flex, t),
            self.roll.lerp(b.roll, t),
        )
    }
}

/// A cut passes through the contact pose at speed. A thrust reaches its
/// fullest extension there and retracts along the same line.
fn attack(item: Option<Block>, t: f32, pitch: f32) -> (Angles, f32) {
    use Angles as A;
    let (a, b, thrust) = match item {
        Some(Block::Sword) => (
            A::new(1.88, -0.77, 0.87, 0.24, -0.43),
            A::new(1.03, 1.26, 0.29, 1.27, 0.94),
            false,
        ),
        Some(Block::Pickaxe | Block::Axe) => (
            A::new(2.27, -0.33, 1.02, 0.38, -0.22),
            A::new(0.79, 0.57, 0.13, 1.25, 0.33),
            false,
        ),
        Some(Block::Shovel) => (
            A::new(1.38, -0.21, 0.88, 0.22, -0.29),
            A::new(0.94, 0.45, 0.18, 1.48, 0.24),
            true,
        ),
        Some(Block::Dagger) => (
            A::new(1.03, -0.14, 1.02, 0.67, 0.48),
            A::new(1.53, 0.39, 0.05, 1.47, 0.17),
            true,
        ),
        _ => (
            A::new(0.97, -0.21, 1.09, 0., 0.),
            A::new(1.53, 0.52, 0.08, 0., 0.),
            true,
        ),
    };
    let contact = Strike::CONTACT;
    let start = contact * 0.45;
    let end = if thrust {
        contact
    } else {
        2. * contact - start
    };
    let progress = ease((t - start) / (end - start));
    let mut aim = a.blend(b, progress);
    if !thrust {
        // Unfold the elbow on the fast part of the arc, yielding slightly
        // at the far end of the cut.
        let extension = 4. * progress * (1. - progress);
        aim.bend = aim.bend.lerp(0.11, extension);
        aim.flex += 0.35 * extension;
    }
    aim.lift += pitch * 0.76;
    let weight = ease(t / start) * ease((1. - t) / (1. - end));
    (aim, weight)
}

pub(crate) struct Pose {
    upper: Quat,
    elbow: Quat,
    wrist: Quat,
}
impl Pose {
    pub(crate) fn segment(&self, part: Segment, look: Look) -> Transform {
        match part {
            Segment::Upper(side) => {
                Transform::from_translation(look.shoulder(side)).with_rotation(self.upper)
            }
            Segment::Forearm(_) => Transform::from_translation(ELBOW).with_rotation(self.elbow),
        }
    }
    pub(crate) fn grip(&self) -> Transform {
        Transform::from_translation(Vec3::NEG_Y * 8. - ELBOW).with_rotation(self.wrist)
    }
}

pub(crate) fn pose(
    side: Arm,
    gait: &Gait,
    player: &Player,
    tf: &Transform,
    motion: &Motion,
    first: bool,
) -> Pose {
    let (stride, breath, run) = gait.rhythm();
    let d = side.side();
    let right = side == Arm::Right;
    let held = right && motion.item.is_some();
    let pitch = if player.on_back() {
        0.
    } else {
        tf.forward().y.clamp(-1., 1.).asin()
    };
    let (swim, phase, power) = player.swim.stroke();
    let mut spread = d * (0.165 + 0.014 * breath + gait.spread) - stride.x * 0.24;
    let mut a = Angles::default();
    if player.sitting() {
        (a, spread) = if right {
            (
                Angles::new(-0.49 - 0.014 * breath, 0.06, 0.12, 0., 0.),
                -0.29,
            )
        } else {
            (
                Angles::new(1.02 - 0.016 * breath, -0.29, 0.75, 0., 0.),
                -0.09,
            )
        };
    } else if player.on_back() {
        spread = d * (0.25 + 0.018 * breath);
        a.lift = 0.04 + 0.03 * d;
        a.bend = 0.12;
    } else {
        let swing = d * stride.y;
        a.lift = 0.09 + (0.79 + 0.18 * run) * swing;
        a.bend = 0.22 + 0.64 * run + 0.24 * swing;
        if held {
            a.lift = 0.57 + 0.34 * swing + 0.014 * breath;
            a.bend = 0.59 + 0.21 * run;
            a.flex = 0.13;
            a.across = -0.09;
        }
        if first && right {
            spread = if held {
                0.
            } else {
                -0.21 * (-pitch).clamp(0., 1.)
            };
            let lift = match motion.item {
                Some(Block::Pickaxe | Block::Axe | Block::Shovel) => 1.19,
                Some(Block::Sword) => 1.18,
                Some(b) if !b.placeable() => 1.40,
                Some(_) => 1.75,
                None => 1.79 + 0.28 * pitch.min(0.),
            };
            a.lift = lift + 0.74 * pitch.clamp(-1.54, 0.85) + 0.012 * breath + 0.12 * swing;
            a.bend = 0.27 + 0.09 * run;
            a.across = if held { 0.09 } else { 0.28 };
            if motion.item.is_some_and(|b| b.tool_index().is_some()) {
                a.flex = 0.38;
            }
        }
        let pull = d * phase.sin() * (0.17 + 0.42 * power);
        let lift = 1.38 + swim * (0.08 + 0.42 * power) + 0.30 * pitch.min(0.) - pull;
        if held {
            a.lift += (lift - 1.) * 0.18 * swim;
        } else {
            a = a.blend(
                Angles::new(
                    lift,
                    d * 0.04 - 0.23 * phase.cos(),
                    0.53 + pull * 0.36,
                    0.,
                    0.,
                ),
                swim,
            );
            spread *= 1. - swim;
        }
    }
    if right {
        a.lift -= 0.35 * ease(motion.switch);
        let t = motion
            .strike
            .or_else(|| (motion.swing > 0.).then_some(1. - motion.swing));
        if let Some(t) = t {
            let (mut aim, mut weight) = attack(motion.item, t, pitch);
            if first {
                // Keep the arc inside the narrower view from the eyes.
                // Still rotate around the shoulder, not the camera.
                aim.lift = 1.67 + 0.64 * (aim.lift - 1.5) + 0.28 * pitch;
                aim.across = 0.26 + 0.46 * aim.across - gait.twist;
                aim.bend *= 0.64;
                aim.roll *= 0.57;
                aim.flex *= 0.93;
            }
            if motion.strike.is_none() {
                aim.across *= 0.62;
                weight *= 0.8;
            }
            a = a.blend(aim, weight);
            spread *= 1. - weight;
        }
        a.lift += 6. * motion.recoil.x + 0.24 * motion.cast;
        a.across += 0.23 * motion.cast;
        a.roll += 4. * motion.recoil.y + 0.34 * motion.cast;
    } else {
        a.lift -= gait.twist * 0.85;
    }
    Pose {
        upper: Quat::from_rotation_z(spread)
            * Quat::from_rotation_y(a.across)
            * Quat::from_rotation_x(-a.lift + a.bend * 0.58),
        elbow: Quat::from_rotation_x(-a.bend),
        wrist: Quat::from_rotation_y(a.roll) * Quat::from_rotation_x(a.flex),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Block::*;

    #[test]
    fn strikes_follow_through_contact_then_return_to_the_same_grip() {
        for item in [
            None,
            Some(Sword),
            Some(Dagger),
            Some(Pickaxe),
            Some(Axe),
            Some(Shovel),
        ] {
            let frame = |t| attack(item, t, 0.);
            let hit = Strike::CONTACT;
            assert_eq!(frame(0.).1, 0.);
            assert_eq!(frame(1.).1, 0.);
            assert_eq!(frame(hit).1, 1.);
            assert!(frame(hit).0.bend < frame(hit * 0.45).0.bend);
            assert_eq!(turn(item, Some(0.)), 0.);
            assert_eq!(turn(item, Some(1.)), 0.);
            assert!(turn(item, Some(0.15)) < 0.);
            assert!(turn(item, Some(0.55)) > 0.);
            match item {
                Some(Sword) => assert!(frame(hit - 0.05).0.across < frame(hit + 0.05).0.across),
                Some(Pickaxe | Axe) => assert!(frame(hit - 0.05).0.lift > frame(hit + 0.05).0.lift),
                _ => assert_eq!(frame(hit + 0.05).0.bend, frame(hit).0.bend),
            }
        }
    }

    #[test]
    fn elbow_and_grip_stay_attached_through_every_stroke() {
        let look = Look::default();
        for first in [false, true] {
            for held in [None, Some(Sword), Some(Dagger), Some(Pickaxe), Some(Shovel)] {
                let mut gait = Gait::default();
                let mut motion = Motion {
                    item: held,
                    ..default()
                };
                let mut prev = None::<Vec3>;
                for i in 0..=100 {
                    motion.strike = Some(i as f32 * 0.01);
                    gait.twist = turn(held, motion.strike);
                    let arm = pose(
                        Arm::Right,
                        &gait,
                        &Player::default(),
                        &Transform::IDENTITY,
                        &motion,
                        first,
                    );
                    let upper = arm.segment(Segment::Upper(Arm::Right), look);
                    let elbow =
                        upper.mul_transform(arm.segment(Segment::Forearm(Arm::Right), look));
                    let grip = elbow.mul_transform(arm.grip());
                    assert!(grip.rotation.is_normalized());
                    assert!(
                        (elbow.translation.distance(grip.translation) - ELBOW.length()).abs()
                            < 1e-4
                    );
                    if let Some(p) = prev {
                        assert!(p.distance(grip.translation) < 1.1);
                    }
                    prev = Some(grip.translation);
                }
            }
        }
    }
}
