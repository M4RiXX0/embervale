//! Conservative terrain occlusion, evaluated in the gameplay camera only.
//! Four horizontal projections cover all compass directions, independent
//! of the camera pitch. A column holds a continuous interval of slopes
//! blocked at *every* horizontal angle in that column.
use super::*;
use bevy::{camera::visibility::VisibleEntities, math::Vec3A};
use std::any::TypeId;

#[derive(Component)]
pub struct Terrain;

// Overlap near the four diagonals so most boxes fit a single projection.
const EDGE: f32 = 1.5;
const MARGIN: f32 = 0.04;

#[derive(Copy, Clone, Default)]
struct Band {
    low: f32,
    high: f32,
    depth: f32,
}

impl Band {
    fn include(&mut self, other: Self) {
        if self.depth == 0. {
            *self = other;
        } else if other.high >= self.low && other.low <= self.high {
            if other.low < self.low || other.high > self.high {
                self.low = self.low.min(other.low);
                self.high = self.high.max(other.high);
                self.depth = self.depth.max(other.depth);
            }
        } else if other.high - other.low > self.high - self.low {
            // Never bridge even a narrow opening between separate bands.
            *self = other;
        }
    }
}

type Screen = [Band];
fn coordinate(value: f32, width: usize) -> f32 {
    (value + EDGE) * (width as f32 / (2. * EDGE))
}

fn fill(screen: &mut Screen, left: f32, right: f32, band: Band) {
    if band.low >= band.high {
        return;
    }
    // Round the occluder inward, the occludee outward.
    let first = coordinate(left, screen.len()).ceil() as usize;
    let end = (coordinate(right, screen.len()) as usize).min(screen.len());
    if first < end {
        for cell in &mut screen[first..end] {
            cell.include(band);
        }
    }
}

fn cover(screen: &mut Screen, lo: Vec3A, hi: Vec3A) {
    // z is distance along the projection axis. Keep clear of the near plane.
    let front = lo.z.max(1.);
    let back = hi.z;
    if back <= front || front > 64. {
        return;
    }
    let a = lo / front;
    let b = hi / front;
    let c = lo / back;
    let d = hi / back;
    // The front face is an exact rectangle. Slopes covering the full
    // depth interval can also cover the silhouette of the side faces.
    fill(
        screen,
        a.x,
        b.x,
        Band {
            low: a.y,
            high: b.y,
            depth: front,
        },
    );
    fill(
        screen,
        a.x.min(c.x),
        b.x.max(d.x),
        Band {
            low: a.y.max(c.y),
            high: b.y.min(d.y),
            depth: back,
        },
    );
    fill(
        screen,
        a.x.max(c.x),
        b.x.min(d.x),
        Band {
            low: a.y.min(c.y),
            high: b.y.max(d.y),
            depth: back,
        },
    );
}

fn hidden(screen: &Screen, lo: Vec3A, hi: Vec3A) -> bool {
    if lo.z <= 1. {
        return false;
    }
    let a = lo / lo.z;
    let b = hi / lo.z;
    let c = lo / hi.z;
    let d = hi / hi.z;
    let left = coordinate(a.x.min(c.x), screen.len());
    let right = coordinate(b.x.max(d.x), screen.len());
    if left < 0. || right > screen.len() as f32 {
        return false;
    }
    let low = a.y.min(c.y);
    let high = b.y.max(d.y);
    let first = left as usize;
    let end = right.ceil() as usize;
    first < end
        && screen[first..end]
            .iter()
            .all(|cell| cell.depth > 0. && cell.depth < lo.z && cell.low < low && cell.high > high)
}

#[derive(Default)]
pub struct Buffer {
    sides: [Vec<Band>; 4],
    previous: Option<(Vec3A, usize, u32)>,
}

impl Buffer {
    fn clear(&mut self, width: usize) {
        for side in &mut self.sides {
            side.clear();
            side.resize(width, Band::default());
        }
    }

    fn rasterize(&mut self, slab: &Aabb, delta: Vec3A) {
        let p = slab.center + delta;
        let s = slab.half_extents - Vec3A::splat(MARGIN);
        for side in 0..4 {
            let (origin, half) = project(side, p, s);
            cover(&mut self.sides[side], origin - half, origin + half);
        }
    }

    fn blocked(&self, bounds: &Aabb, delta: Vec3A) -> bool {
        let p = bounds.center + delta;
        let side = if p.z.abs() >= p.x.abs() {
            usize::from(p.z < 0.)
        } else {
            2 + usize::from(p.x < 0.)
        };
        let (origin, half) = project(side, p, bounds.half_extents + Vec3A::splat(MARGIN));
        hidden(&self.sides[side], origin - half, origin + half)
    }
}

fn project(side: usize, p: Vec3A, s: Vec3A) -> (Vec3A, Vec3A) {
    match side {
        0 => (p, s),
        1 => (Vec3A::new(p.x, p.y, -p.z), s),
        2 => (p.zyx(), s.zyx()),
        _ => (Vec3A::new(p.z, p.y, -p.x), s.zyx()),
    }
}

pub fn cull(
    balance: Res<crate::performance::Balance>,
    cache: Res<ChunkEntities>,
    mut cameras: Query<
        (&GlobalTransform, &mut VisibleEntities, &Projection),
        With<crate::view::Lens>,
    >,
    layers: Query<(&GlobalTransform, &Aabb), With<Terrain>>,
    mut buffer: Local<Buffer>,
) {
    let Ok((camera, mut visible, projection)) = cameras.single_mut() else {
        return;
    };
    let Projection::Perspective(lens) = projection else {
        return;
    };
    let half_height = lens.near * (lens.fov * 0.5).tan();
    let near_corner = Vec3::new(half_height * lens.aspect_ratio, half_height, lens.near);
    if near_corner.length_squared() >= 0.9 || !cache.initial_load_done {
        return;
    }
    let eye = Vec3A::from(camera.translation());
    // The four projections depend on position and terrain, not on camera
    // orientation. A fresh edit or translated world copy invalidates all four.
    let width = balance.occlusion_width();
    if width == 0 {
        return;
    }
    let key = (eye, width, cache.last_changed().get());
    if buffer.previous != Some(key) {
        buffer.previous = Some(key);
        buffer.clear(width);
        for &(k, offset) in cache.instances.keys() {
            let p = k * world::CHUNK + offset;
            let distance = ((p + IVec2::splat(world::CHUNK / 2)).as_vec2() - eye.xz()).abs();
            if distance.max_element() > 80. || cache.stale.contains(&k) {
                continue;
            }
            let delta = Vec3A::new(offset.x as f32, 0., offset.y as f32) - eye;
            for slab in &cache.meshes[&k].slabs {
                buffer.rasterize(slab, delta);
            }
        }
    }
    // Only terrain instances have translation-only transforms and conservative
    // bounds for procedural animation. The light retains its own caster lists.
    visible.get_mut(TypeId::of::<Mesh3d>()).retain(|&entity| {
        let Ok((tr, bounds)) = layers.get(entity) else {
            return true;
        };
        !buffer.blocked(bounds, Vec3A::from(tr.translation()) - eye)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(p: Vec3, half: Vec3) -> Aabb {
        Aabb::from_min_max(p - half, p + half)
    }

    #[test]
    fn keeps_nearby_objects_and_any_silhouette_protruding_above_a_ridge() {
        for direction in [
            Vec3::X,
            Vec3::Z,
            Vec3::NEG_X,
            Vec3::NEG_Z,
            Vec3::new(1., 0., 1.),
        ] {
            let mut view = Buffer::default();
            view.clear(192);
            view.rasterize(&bounds(12. * direction, Vec3::splat(3.)), Vec3A::ZERO);
            for (p, blocked) in [
                (direction * 80., true),
                (direction * 4., false),
                (direction * 80. + Vec3::Y * 30., false),
                (-direction * 80., false),
            ] {
                assert_eq!(
                    view.blocked(&bounds(p, Vec3::ONE), Vec3A::ZERO),
                    blocked,
                    "{p}"
                );
            }
        }
    }

    #[test]
    fn never_closes_a_gap_or_culls_the_opposite_copy_of_a_world() {
        let mut view = Buffer::default();
        view.clear(192);
        let half = Vec3::new(4., 2., 4.);
        for y in [-2.2, 2.2] {
            view.rasterize(&bounds(Vec3::new(0., y, -20.), half), Vec3A::Z * 32.);
        }
        let target = bounds(Vec3::new(0., 0., 60.), Vec3::splat(0.1));
        assert!(!view.blocked(&target, Vec3A::ZERO));
        assert!(!view.blocked(&target, Vec3A::NEG_Z * 128.));
        view.rasterize(&bounds(Vec3::new(0., 0., 12.), half), Vec3A::ZERO);
        assert!(view.blocked(&target, Vec3A::ZERO));
        assert!(!view.blocked(&target, Vec3A::NEG_Z * 128.));
    }

    #[test]
    fn every_rejected_ray_intersects_real_rock() {
        let solids = [
            bounds(Vec3::new(-8., 1., 14.), Vec3::new(3.5, 8., 4.)),
            bounds(Vec3::new(-3., -4., 12.), Vec3::new(2., 6., 3.)),
            bounds(Vec3::new(4., 3., 15.), Vec3::new(4., 3., 3.)),
            bounds(Vec3::new(-12., 10., 6.), Vec3::new(3., 4., 5.)),
            bounds(Vec3::new(6., -1., -8.), Vec3::new(3., 4., 5.)),
        ];
        let mut view = Buffer::default();
        view.clear(192);
        for solid in &solids {
            view.rasterize(solid, Vec3A::ZERO);
        }
        let mut rejected = 0;
        for x in -18..=18 {
            for y in -12..=12 {
                for z in -18..=18 {
                    let center = Vec3::new(x as f32 * 2.71, y as f32 * 2.34, z as f32 * 2.41);
                    let half = Vec3::new(1.05, 2.3, 0.97);
                    if !view.blocked(&bounds(center, half), Vec3A::ZERO) {
                        continue;
                    }
                    rejected += 1;
                    for i in 0..8 {
                        let corner = |b| if i & (1 << b) != 0 { 1. } else { -1. };
                        let ray =
                            Vec3A::from(center + half * Vec3::new(corner(0), corner(1), corner(2)));
                        assert!(
                            solids.iter().any(|solid| {
                                let a = solid.min() / ray;
                                let b = solid.max() / ray;
                                a.min(b).max_element().max(0.) < a.max(b).min_element().min(1.)
                            }),
                            "Unobstructed ray {ray:?}"
                        );
                    }
                }
            }
        }
        assert!(rejected > 1000, "{rejected}");
    }
}
