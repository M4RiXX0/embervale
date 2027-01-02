//! Model-space movement shared by the local player and LAN avatars.
//! The pelvis follows the stance foot. Each leg then solves two segments
//! of constant length, including short races and crouched movement.
use super::{Body, Gait, Player, Rest, UNIT, body_transform};
use crate::avatar::Look;
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

impl Gait {
    fn weight(&self) -> f32 {
        (self.swing.length() / 0.44).min(1.)
    }
    fn stride(&self) -> f32 {
        self.phase.sin()
    }
    fn pelvis_height(&self, player: &Player, hip: f32) -> f32 {
        let reach = self.stride().powi(2);
        let dip = (0.024 + reach * (0.092 + self.run * 0.047)) * hip * self.weight();
        (hip - player.pose_drop() - self.bow - dip - self.landing * 0.08).max(0.1)
    }
    fn walk_leg(&self, hip: f32, height: f32, side: f32) -> (Quat, f32) {
        let cycle = -side * self.stride();
        // Hold the foot low while it travels back. The other knee bends
        // through the passing position before reaching for the next step.
        let recovery = (-side * self.phase.cos()).max(0.).powi(2);
        let raise = self.weight() * (0.045 * cycle.abs() + recovery * (0.105 + self.run * 0.115));
        let reach = self.swing * cycle * hip;
        let x = hip * 0.071 * side + reach.x * 0.67;
        let down = (height - raise).max(0.045);
        let z = reach.y * 1.04;
        let length = Vec3::new(x, down, z).length();
        let angle = -z.atan2(down.hypot(x));
        let tilt = x.atan2(down);
        let bend = (length / hip).min(1.).acos();
        (
            Quat::from_rotation_z(tilt) * Quat::from_rotation_x(angle),
            bend,
        )
    }
}

pub(crate) fn part_pose(
    part: Body,
    look: Look,
    tf: &Transform,
    player: &Player,
    gait: &Gait,
) -> Transform {
    // At the zenith, forward has no horizontal projection. Right still
    // determines heading and remains stable through the whole head turn.
    let right = *tf.right();
    let yaw = (-right.z).atan2(right.x);
    let facing = Quat::from_rotation_y(yaw + std::f32::consts::PI);
    let hip = look.legs() * UNIT;
    let side = match part {
        Body::Head | Body::Torso => 0.,
        Body::Thigh(s) | Body::Shin(s) => s as f32,
    };
    let breath = gait.breath.sin();
    let mut pivot = player.feet(tf);
    let swim = player.swim;
    let lean = swim.blend * (0.08 + 0.42 * swim.power());
    let (base, bend) = match player.rest {
        Rest::Lying => {
            pivot += facing * Vec3::new(0., 0.22, 0.875);
            (
                Quat::from_rotation_y(side * 0.08) * Quat::from_rotation_x(-FRAC_PI_2),
                0.,
            )
        }
        Rest::Sitting => {
            pivot.y += 0.155;
            if side == 0. {
                // A little weight on the trailing hand. Keep the chin level.
                (
                    Quat::from_euler(EulerRot::YXZ, 0.09, -0.135 + breath * 0.014, 0.055),
                    0.,
                )
            } else {
                let (splay, bend) = if side > 0. {
                    (0.20, 0.85_f32)
                } else {
                    (-0.41, 0.38)
                };
                let angle = -(0.045 / (hip * bend.cos())).acos();
                (
                    Quat::from_rotation_y(splay) * Quat::from_rotation_x(angle),
                    bend,
                )
            }
        }
        Rest::None => {
            let height = gait.pelvis_height(player, hip);
            let shift = gait.phase.cos() * gait.weight();
            pivot += facing * Vec3::new(0.023 * shift, height, -0.61 * lean.sin());
            if side == 0. {
                let twist = gait.twist - gait.swing.y * gait.stride() * 0.22;
                let roll = -0.039 * shift - gait.swing.x * 0.12;
                let incline = lean
                    + gait.run * 0.16
                    + gait.bow
                    + gait.landing * 0.13
                    + if player.crouched {
                        0.10
                    } else {
                        0.008 * breath
                    };
                (Quat::from_euler(EulerRot::YXZ, twist, incline, roll), 0.)
            } else {
                let (stride, bend) = gait.walk_leg(hip, height, side);
                let kick = side * (swim.phase * 2.).sin() * swim.blend;
                (
                    stride * Quat::from_rotation_x(lean + kick * 0.32),
                    bend + kick.max(0.) * 0.29,
                )
            }
        }
    };
    let axis = Vec3::X * (side * look.hip_offset());
    pivot += facing * (axis - base * axis);
    let mut tr = body_transform(part, pivot, facing * base, hip, bend);
    if part == Body::Head {
        let pitch = if player.on_back() {
            player.pitch
        } else {
            tf.forward().y.clamp(-1., 1.).asin()
        };
        let incline = if player.on_back() { -FRAC_PI_2 } else { 0. };
        let target = Quat::from_rotation_x(incline + (-0.75 * pitch).clamp(-0.88, 0.82));
        tr.rotation = facing * base.slerp(target, 0.85);
    }
    tr
}
