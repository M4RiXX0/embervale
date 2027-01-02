//! The camera is a child of the player's eye. Movement, combat, mining,
//! placing blocks and saving always use the physical player's transform.
use crate::{
    menu::Menu,
    player::Player,
    world::{Hitbox, World},
};
use bevy::prelude::*;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Perspective {
    #[default]
    Eyes,
    Behind,
    Front,
}

impl Perspective {
    pub fn next(self) -> Self {
        match self {
            Self::Eyes => Self::Behind,
            Self::Behind => Self::Front,
            Self::Front => Self::Eyes,
        }
    }

    fn offset(self) -> Vec3 {
        match self {
            Self::Eyes => Vec3::ZERO,
            Self::Behind => Vec3::new(1.34, 0.73, 5.75),
            Self::Front => Vec3::new(0., 0.20, -4.25),
        }
    }
}

#[derive(Component, Default)]
pub struct Lens {
    requested: Perspective,
    pub active: Perspective,
    length: f32,
}

pub fn camera() -> impl Bundle {
    (
        Lens::default(),
        Camera3d::default(),
        crate::lighting::camera(),
    )
}

const PADDING: Vec3 = Vec3::splat(0.21);

/// Sweep a small box, including the near-plane corners. Clip candidate
/// cells before looking up blocks, then use real trunk and timber bounds.
pub(crate) fn clearance(world: &World, origin: Vec3, delta: Vec3) -> f32 {
    let end = origin + delta;
    let first = (origin.min(end) - PADDING).floor().as_ivec3();
    let last = (origin.max(end) + PADDING).floor().as_ivec3();
    let mut limit = delta.length();
    let ray = delta.normalize_or_zero();
    let expand = |b: Hitbox| Hitbox {
        min: b.min - PADDING,
        max: b.max + PADDING,
    };
    for z in first.z..=last.z {
        for x in first.x..=last.x {
            for y in first.y..=last.y {
                let p = IVec3::new(x, y, z);
                if expand(Hitbox::cube(p)).clip(origin, ray, limit).is_none() {
                    continue;
                }
                world.solid_boxes(p, |b| {
                    if let Some((near, _, _)) = expand(b).clip(origin, ray, limit) {
                        limit = near;
                    }
                });
            }
        }
    }
    limit
}

impl Lens {
    fn place(&mut self, world: &World, eye: &Transform, mode: Perspective, dt: f32) -> Transform {
        if mode == Perspective::Eyes {
            self.requested = mode;
            self.active = mode;
            return Transform::IDENTITY;
        }
        let offset = mode.offset();
        let limit = clearance(world, eye.translation, eye.rotation * offset);
        // Pull in instantly, ease out when the obstruction clears. Separate
        // thresholds avoid alternating between views right next to a wall.
        if self.requested != mode {
            self.requested = mode;
            self.length = limit;
        } else {
            self.length = limit.min(self.length.lerp(limit, 1. - (-12. * dt).exp()));
        }
        if self.length < if self.active == mode { 0.88 } else { 1.08 } {
            self.active = Perspective::Eyes;
            return Transform::IDENTITY;
        }
        self.active = mode;
        let local = offset.normalize() * self.length;
        let target = if mode == Perspective::Behind {
            Vec3::new(0., -0.44, -3.8)
        } else {
            Vec3::NEG_Y * 0.60
        };
        Transform::from_translation(local).looking_at(target, Vec3::Y)
    }
}

pub fn follow(
    world: Res<World>,
    (menu, settings): (Res<Menu>, Res<crate::graphics::Graphics>),
    time: Res<Time>,
    session: Res<crate::game::Session>,
    (gait, pulse): (Res<crate::player::Gait>, Res<crate::fx::Pulse>),
    player: Single<(&Transform, &Player), Without<Lens>>,
    mut camera: Single<(&mut Transform, &mut Lens)>,
) {
    let (tf, lens) = &mut *camera;
    let (eye, player) = *player;
    let dt = time.delta_secs().min(0.1);
    let mut pose = if player.on_back() && menu.perspective != Perspective::Eyes {
        // Keep external cameras out of the ground when the gaze is vertical.
        let mut horizontal = *eye;
        horizontal.rotation = player.heading();
        let delta = if menu.perspective == Perspective::Behind {
            Vec3::new(1.65, 2.1, 3.35)
        } else {
            Vec3::new(-1.35, 2.1, -4.6)
        };
        let limit = clearance(&world, eye.translation, horizontal.rotation * delta);
        if limit > 1.1 {
            lens.active = menu.perspective;
            lens.requested = menu.perspective;
            lens.length = limit;
            let basis = eye.rotation.inverse() * horizontal.rotation;
            let local = Transform::from_translation(delta.normalize() * limit)
                .looking_at(Vec3::new(0., -0.18, -0.75), Vec3::Y);
            Transform::from_rotation(basis).mul_transform(local)
        } else {
            lens.active = Perspective::Eyes;
            Transform::IDENTITY
        }
    } else {
        lens.place(&world, eye, menu.perspective, dt)
    };
    if lens.active == Perspective::Eyes && !player.on_back() {
        let forward = Vec3::Y.cross(*eye.right());
        let reach = 0.11 + 0.072 * (-eye.forward().y).max(0.);
        let limit = clearance(&world, eye.translation, forward * reach);
        pose.translation = eye.rotation.inverse() * forward * limit;
    }
    if settings.motion_percent > 0 && session.present() {
        let weight = settings.motion_percent as f32 * 0.01;
        let kick = pulse.recoil();
        let mut roll = kick.y;
        if lens.active == Perspective::Eyes && menu.perspective == Perspective::Eyes {
            let (mut offset, sway) = gait.camera_offset();
            offset.y -= 0.085 * (session.returning / crate::game::RETURN_TIME).powi(4);
            pose.translation += offset * weight;
            roll += sway;
        }
        pose.rotation *=
            Quat::from_rotation_z(roll * weight) * Quat::from_rotation_x(kick.x * weight);
    }
    tf.set_if_neq(pose);
}

/// Keep the reticle on the actual mining ray when looking over one shoulder.
/// Work in eye space to avoid losing precision near the edges of a large world.
pub fn reticle(
    lens: Single<(&Lens, &Camera, &Transform)>,
    eye: Single<&Transform, With<Player>>,
    aim: Res<crate::target::Aim>,
    world: Res<World>,
    mut cross: Single<&mut Node, With<crate::hud::Crosshair>>,
) {
    let (lens, camera, tf) = *lens;
    let mut center = Vec2::splat(50.);
    if lens.active == Perspective::Behind
        || (lens.active == Perspective::Eyes && *tf != Transform::IDENTITY)
    {
        let distance = aim
            .0
            .and_then(|(p, block)| {
                let bounds = if block.hinged() {
                    world.panel_bounds(p, block)
                } else {
                    Hitbox::placed(p, block)
                };
                bounds.clip(eye.translation, *eye.forward(), 6.)
            })
            .map_or(3.8, |(near, _, _)| near);
        if let Some(ndc) = camera.world_to_ndc(&GlobalTransform::from(*tf), Vec3::NEG_Z * distance)
            && ndc.is_finite()
        {
            center += ndc.xy() * Vec2::new(50., -50.);
        }
    }
    if cross.left != percent(center.x) || cross.top != percent(center.y) {
        cross.left = percent(center.x);
        cross.top = percent(center.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Block;

    #[test]
    fn modes_cycle_and_track_both_sides_of_the_eye() {
        let w = World::default();
        let eye = Transform::from_xyz(0.5, 50., 0.5).with_rotation(Quat::from_rotation_y(1.7));
        let mut lens = Lens::default();
        let behind = lens.place(&w, &eye, Perspective::Eyes.next(), 0.);
        assert!(behind.translation.z > 4.);
        assert!(behind.rotation.mul_vec3(Vec3::NEG_Z).z < -0.95);
        let front = lens.place(&w, &eye, Perspective::Behind.next(), 0.);
        assert!(front.translation.z < -4.);
        assert!(front.rotation.mul_vec3(Vec3::NEG_Z).z > 0.95);
        assert_eq!(
            lens.place(&w, &eye, Perspective::Front.next(), 0.),
            Transform::IDENTITY
        );
    }

    #[test]
    fn retracts_before_walls_and_corners_then_returns_without_crossing_a_wall() {
        let mut w = World::default();
        let start = Vec3::new(0.85, 50.5, 0.5);
        let eye = Transform::from_translation(start);
        let mut lens = Lens::default();
        w.set(IVec3::new(1, 50, 3), Some(Block::Bricks));
        assert!((clearance(&w, start, Vec3::Z * 5.) - 2.29).abs() < 0.001);
        let mode = Perspective::Behind;
        let safe = lens.place(&w, &eye, mode, 0.016);
        assert!(safe.translation.z > 1. && safe.translation.z < 2.30);
        let wall = IVec3::new(0, 50, 1);
        w.set(wall, Some(Block::Stone));
        assert_eq!(lens.place(&w, &eye, mode, 0.016), Transform::IDENTITY);
        assert_eq!(lens.active, Perspective::Eyes);
        w.set(wall, Some(Block::Tuft));
        for _ in 0..60 {
            let pose = lens.place(&w, &eye, mode, 0.016);
            assert!(pose.translation.z <= safe.translation.z + 0.001);
        }
        assert_eq!(lens.active, mode);
    }
}
