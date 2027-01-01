//! Directional cascades are square to keep shadow texels stable. Only a
//! fraction of each square can project shadows onto the camera frustum.
use bevy::{
    camera::{
        primitives::{Aabb, Frustum, HalfSpace},
        visibility::{CascadesVisibleEntities, NoFrustumCulling},
    },
    light::{CascadeShadowConfig, Cascades},
    math::{Affine3A, DVec2, Vec3A},
    prelude::*,
};

/// Bevy snaps each cascade to whole texels in light space. With a moving
/// sun the grid rotates about the world origin, which can displace it by
/// hundreds of texels per frame in a remote settlement. Accumulate only
/// the displacement caused by rotation, measured at the eye. Translation
/// with a stationary sun keeps Bevy's original stable snapping.
pub struct Grid {
    view: Entity,
    axes: [Vec3; 2],
    phase: DVec2,
}

impl Grid {
    fn rotate(&mut self, axes: [Vec3; 2], eye: Vec3) {
        let delta = |i: usize| (axes[i] - self.axes[i]).as_dvec3().dot(eye.as_dvec3());
        self.phase += DVec2::new(delta(0), delta(1));
        self.axes = axes;
    }

    fn offset(&self, spacing: f32) -> Vec2 {
        let step = f64::from(spacing);
        (self.phase - (self.phase / step).round() * step).as_vec2()
    }
}

type PlayerView = (With<Camera3d>, With<crate::view::Lens>);

pub fn stabilize(
    cameras: Query<(Entity, &GlobalTransform), PlayerView>,
    mut lights: Query<&mut Cascades, With<DirectionalLight>>,
    mut previous: Local<Option<Grid>>,
) {
    let (Ok((view, camera)), Ok(mut cascades)) = (cameras.single(), lights.single_mut()) else {
        *previous = None;
        return;
    };
    let Some(slices) = cascades.cascades.get_mut(&view) else {
        *previous = None;
        return;
    };
    let Some(first) = slices.first() else {
        return;
    };
    let basis = first.world_from_cascade;
    let axes = [basis.x_axis.truncate(), basis.y_axis.truncate()];
    let Some(grid) = previous.as_mut().filter(|g| g.view == view) else {
        *previous = Some(Grid {
            view,
            axes,
            phase: DVec2::ZERO,
        });
        return;
    };
    grid.rotate(axes, camera.translation());
    for slice in slices {
        let shift = grid.offset(slice.texel_size);
        // Keep the receiver's matrix and the caster view in lockstep. The
        // change never exceeds half a texel in either direction.
        let delta = axes[0] * shift.x + axes[1] * shift.y;
        slice.world_from_cascade.w_axis += delta.extend(0.);
        slice.clip_from_world.w_axis.x -= shift.x * slice.clip_from_cascade.x_axis.x;
        slice.clip_from_world.w_axis.y -= shift.y * slice.clip_from_cascade.y_axis.y;
    }
}

struct Receivers {
    planes: [(HalfSpace, f32); 6],
    margin: f32,
}

impl Receivers {
    fn new(
        mut frustum: Frustum,
        camera: &GlobalTransform,
        direction: Vec3A,
        near: f32,
        far: f32,
        margin: f32,
    ) -> Self {
        let forward = *camera.forward();
        let offset = forward.dot(camera.translation());
        frustum.half_spaces[4] = HalfSpace::new(forward.extend(-offset - near));
        frustum.half_spaces[5] = HalfSpace::new((-forward).extend(offset + far));
        Self {
            planes: frustum
                .half_spaces
                .map(|plane| (plane, plane.normal().dot(direction))),
            margin,
        }
    }

    /// Intersect the interval of possible shadow travel distances with each
    /// camera plane, expanded by the box support radius. Using a different
    /// support point per plane overestimates visibility, never underestimates it.
    fn can_receive(&self, caster: &Aabb, transform: Affine3A) -> bool {
        let center = transform.transform_point3a(caster.center);
        let mut enter = 0.0_f32;
        let mut leave = f32::INFINITY;
        for (plane, speed) in &self.planes {
            let normal = plane.normal();
            let gap = normal.dot(center)
                + plane.d()
                + caster.relative_radius(&normal, &transform.matrix3)
                + self.margin;
            if *speed > 0. {
                enter = enter.max(-gap / speed);
            } else if *speed < 0. {
                leave = leave.min(-gap / speed);
            } else if gap < 0. {
                return false;
            }
            if leave < enter {
                return false;
            }
        }
        true
    }
}

pub fn cull(
    mut lights: Query<(
        &GlobalTransform,
        &DirectionalLight,
        &CascadeShadowConfig,
        &Cascades,
        &mut CascadesVisibleEntities,
    )>,
    cameras: Query<(&GlobalTransform, &Frustum), With<Camera3d>>,
    casters: Query<(&GlobalTransform, &Aabb), Without<NoFrustumCulling>>,
) {
    for (sun, light, config, cascades, mut visible) in &mut lights {
        if !light.shadows_enabled {
            continue;
        }
        for (view, layers) in &mut visible.entities {
            let (Ok((camera, frustum)), Some(slices)) =
                (cameras.get(*view), cascades.cascades.get(view))
            else {
                continue;
            };
            let mut near = config.minimum_distance;
            for ((layer, slice), &far) in layers.iter_mut().zip(slices).zip(&config.bounds) {
                // Leave room for normal bias, the shadow filter and large world coordinates.
                let margin = 0.15
                    + light.shadow_depth_bias.abs()
                    + slice.texel_size * (light.shadow_normal_bias.abs() + 5.);
                let receivers =
                    Receivers::new(*frustum, camera, (*sun.forward()).into(), near, far, margin);
                layer.retain(|&id| {
                    casters.get(id).ok().is_none_or(|(transform, bounds)| {
                        receivers.can_receive(bounds, transform.affine())
                    })
                });
                near = far * (1. - config.overlap_proportion);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn view(direction: Vec3A) -> Receivers {
        let projection = Mat4::perspective_infinite_reverse_rh(1.0, 1.5, 0.1);
        Receivers::new(
            Frustum::from_clip_from_world(&projection),
            &GlobalTransform::IDENTITY,
            direction,
            5.,
            30.,
            0.5,
        )
    }

    #[test]
    fn rotation_stays_sub_texel_at_the_outermost_world_coordinates() {
        let axes = |time| {
            let frame = super::super::body_transform(super::super::sun_direction(time));
            [*frame.right(), *frame.up()]
        };
        let eye = Vec3::new(-65_512., 282., 65_403.);
        let mut grid = Grid {
            view: Entity::PLACEHOLDER,
            axes: axes(0.62),
            phase: DVec2::ZERO,
        };
        let spacing = 26.0 / 1024.;
        let initial = grid.axes[0].as_dvec3().dot(eye.as_dvec3());
        for i in 1..=90 {
            grid.rotate(axes(0.62 + i as f32 * 0.0001), eye);
            let shift = grid.offset(spacing);
            assert!(shift.abs().max_element() <= spacing * 0.5);
            let x = grid.axes[0].as_dvec3().dot(eye.as_dvec3()) - f64::from(shift.x);
            let difference = (x - initial) / f64::from(spacing);
            assert!((difference - difference.round()).abs() < 1e-5);
        }
        let offset = grid.offset(spacing);
        grid.rotate(grid.axes, Vec3::ZERO);
        assert_eq!(offset, grid.offset(spacing));
    }

    #[test]
    fn keeps_offscreen_casters_but_rejects_shadows_going_away() {
        let bounds = Aabb::from_min_max(-Vec3::ONE, Vec3::ONE);
        let above = Affine3A::from_translation(Vec3::new(0., 80., -12.));
        assert!(view(Vec3A::NEG_Y).can_receive(&bounds, above));
        assert!(!view(Vec3A::Y).can_receive(&bounds, above));
        assert!(!view(Vec3A::NEG_Y).can_receive(&bounds, Affine3A::IDENTITY));
        assert!(view(Vec3A::NEG_Z).can_receive(&bounds, Affine3A::IDENTITY));
        assert!(view(Vec3A::X).can_receive(&bounds, Affine3A::from_translation(Vec3::Z * -31.4)));
    }

    #[test]
    fn every_ray_reaching_a_visible_point_passes_the_test() {
        let bounds = Aabb::from_min_max(-Vec3::ONE, Vec3::ONE);
        for sun in [0.08, 0.65, 1.57, 3.06] {
            let ray = -super::super::sun_direction(sun);
            let receivers = view(ray.into());
            for depth in [5., 15., 30.] {
                for x in [-0.81, 0., 0.81] {
                    for y in [-0.54, 0., 0.54] {
                        for distance in [0., 90., 600.] {
                            let point = depth * Vec3::new(x, y, -1.) - distance * ray;
                            let transform = Affine3A::from_scale_rotation_translation(
                                Vec3::new(0.5, 3., 1.),
                                Quat::from_rotation_x(1.3),
                                point,
                            );
                            assert!(receivers.can_receive(&bounds, transform));
                        }
                    }
                }
            }
        }
    }
}
