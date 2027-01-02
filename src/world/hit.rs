//! Solid geometry is shared by movement, aiming and line of sight.
//! Gatherable objects are selectable but never obstruct movement.
use super::*;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Hitbox {
    pub min: Vec3,
    pub max: Vec3,
}

impl Hitbox {
    pub fn cube(p: IVec3) -> Self {
        let min = p.as_vec3();
        Self {
            min,
            max: min + Vec3::ONE,
        }
    }

    pub fn overlaps(self, other: Self) -> bool {
        self.min.cmplt(other.max).all() && self.max.cmpgt(other.min).all()
    }

    // Clip the ray against all three slabs. Keep the actual entry face for
    // building next to a beam, which may differ from the voxel entry face.
    pub(crate) fn clip(
        self,
        eye: Vec3,
        dir: Vec3,
        reach: f32,
    ) -> Option<(f32, f32, Option<usize>)> {
        let mut near = 0_f32;
        let mut far = reach;
        let mut face = None;
        for i in 0..3 {
            if dir[i] == 0. {
                if eye[i] < self.min[i] || eye[i] >= self.max[i] {
                    return None;
                }
                continue;
            }
            let a = (self.min[i] - eye[i]) / dir[i];
            let b = (self.max[i] - eye[i]) / dir[i];
            if a.min(b) > near {
                near = a.min(b);
                face = Some(i);
            }
            far = far.min(a.max(b));
            if near > far {
                return None;
            }
        }
        Some((near, far, face))
    }
}

impl World {
    pub(crate) fn solid_boxes(&self, cell: IVec3, mut emit: impl FnMut(Hitbox)) {
        if let Some(b) = self.block(cell).filter(|b| b.solid()) {
            if b.hinged() {
                emit(self.panel_bounds(cell, b));
            } else if self.shaped(cell, b) {
                self.wood_boxes(cell, b, emit);
            } else {
                emit(Hitbox::placed(cell, b));
            }
        }
    }

    pub(crate) fn solid_at(&self, point: Vec3) -> Option<Hitbox> {
        let mut hit = None;
        self.solid_boxes(point.floor().as_ivec3(), |bounds| {
            if point.cmpge(bounds.min).all() && point.cmplt(bounds.max).all() {
                hit = Some(bounds);
            }
        });
        hit
    }

    pub fn raycast(&self, eye: Vec3, dir: Vec3, reach: f32) -> Option<(IVec3, IVec3)> {
        self.target(eye, dir, reach)
            .map(|(hit, adjacent, _)| (hit, adjacent))
    }

    pub(crate) fn target(&self, eye: Vec3, dir: Vec3, reach: f32) -> Option<(IVec3, IVec3, Block)> {
        self.cast(eye, dir, reach, true)
    }

    pub(crate) fn obstructed(&self, eye: Vec3, offset: Vec3) -> bool {
        self.cast(eye, offset, offset.length(), false).is_some()
    }

    fn cast(
        &self,
        eye: Vec3,
        direction: Vec3,
        reach: f32,
        gather: bool,
    ) -> Option<(IVec3, IVec3, Block)> {
        if !eye.is_finite() || !reach.is_finite() || reach < 0. {
            return None;
        }
        let dir = direction.try_normalize()?;
        let mut cell = eye.floor().as_ivec3();
        let step = dir.signum().as_ivec3();
        let delta = dir.abs().recip();
        let mut next = Vec3::splat(f32::INFINITY);
        for i in 0..3 {
            if dir[i] != 0. {
                next[i] = (cell[i] as f32 + f32::from(dir[i] > 0.) - eye[i]) / dir[i];
            }
        }
        let mut previous = cell;
        loop {
            let exit = next.min_element();
            if exit > 0.
                && let Some(b) = self.block(cell)
            {
                if self.shaped(cell, b) || b.hinged() || b.fire() {
                    let mut nearest = None;
                    self.solid_boxes(cell, |bounds| {
                        if let Some((near, _, face)) = bounds.clip(eye, dir, reach)
                            && nearest.is_none_or(|(t, _)| near < t)
                        {
                            nearest = Some((near, face));
                        }
                    });
                    if let Some((_, face)) = nearest {
                        let mut adjacent = previous;
                        if let Some(axis) = face {
                            adjacent = cell;
                            adjacent[axis] -= step[axis];
                        }
                        return Some((cell, adjacent, b));
                    }
                } else if b.solid() {
                    return Some((cell, previous, b));
                } else if gather && let Some(parts) = pieces::forage(b) {
                    let local = eye - cell.as_vec3();
                    if parts
                        .iter()
                        .any(|part| part.bounds.clip(local, dir, reach).is_some())
                    {
                        return Some((cell, previous, b));
                    }
                } else if gather {
                    let size = self.plant_size(cell, b);
                    let min = cell.as_vec3() + (Vec3::ONE - size) * Vec3::new(0.5, 0., 0.5);
                    let bounds = Hitbox {
                        min,
                        max: min + size,
                    };
                    if let Some((near, far, _)) = bounds.clip(eye, dir, reach)
                        && (b != Block::Stick || self.stick_hit(cell, eye, dir, near, far))
                    {
                        return Some((cell, previous, b));
                    }
                }
            }
            if exit > reach {
                return None;
            }
            // Cross tied planes together. A ray touching just a corner must
            // not select a block to either side of the diagonal.
            for i in 0..3 {
                if next[i] == exit {
                    previous = cell;
                    cell[i] += step[i];
                    next[i] += delta[i];
                }
            }
        }
    }
}
