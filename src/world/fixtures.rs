//! Direction and hinges belong to placed objects, never to inventory stacks.
//! One record per object, even across a chunk boundary or a wrap seam.
use super::{Block, Hitbox, World};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::FRAC_PI_2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Facing {
    #[default]
    South,
    East,
    North,
    West,
}

impl Facing {
    pub fn from_direction(v: Vec3) -> Self {
        if v.x.abs() > v.z.abs() {
            if v.x > 0. { Self::East } else { Self::West }
        } else if v.z >= 0. {
            Self::South
        } else {
            Self::North
        }
    }
    pub fn front(self) -> IVec3 {
        match self {
            Self::South => IVec3::Z,
            Self::East => IVec3::X,
            Self::North => IVec3::NEG_Z,
            Self::West => IVec3::NEG_X,
        }
    }
    pub fn right(self) -> IVec3 {
        IVec3::Y.cross(self.front())
    }
    // Read each large texture as a single 64x32 image. Seen from behind,
    // the right half of the box is on the left of the texture.
    pub fn chest_uv(
        self,
        b: Block,
        second: bool,
        normal: IVec3,
        local: Vec3,
    ) -> (crate::textures::Tile, [f32; 2]) {
        let q = local - Vec3::splat(0.5);
        let facing = self.front();
        let nz = normal.dot(facing);
        let tile = b.tile(IVec3::new(normal.dot(self.right()), normal.y, nz));
        let width = if b == Block::LargeChest { 2. } else { 1. };
        let x = (0.5 + q.dot(self.right().as_vec3()) + f32::from(second)) / width;
        let y = 1. - local.y;
        let uv = if normal.y != 0 {
            [x, 0.5 + q.dot(facing.as_vec3())]
        } else if nz != 0 {
            [if nz > 0 { x } else { 1. - x }, y]
        } else {
            [0.5 + q.dot(IVec3::Y.cross(normal).as_vec3()), y]
        };
        (tile, uv)
    }
    pub fn rotation(self) -> Quat {
        Quat::from_rotation_y(self as u8 as f32 * FRAC_PI_2)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Fixture {
    pub facing: Facing,
    pub flat: bool,
    pub right: bool,
    pub paired: bool,
    pub open: bool,
}

pub(crate) const THICKNESS: f32 = 4. / 32.;
const LEVER: f32 = (1. - THICKNESS) * 0.5;
impl Fixture {
    pub fn new(facing: Facing, flat: bool) -> Self {
        Self {
            facing,
            flat,
            ..default()
        }
    }

    fn extension(self, b: Block) -> Option<IVec3> {
        if b == Block::LargeChest {
            Some(self.facing.right())
        } else {
            b.door().then_some(IVec3::Y)
        }
    }
    fn partner(self, root: IVec3) -> IVec3 {
        root + self.facing.right() * if self.right { -1 } else { 1 }
    }

    /// Final poses use exact cardinal axes, including the horizontal hatch.
    pub fn bounds(self, cell: IVec3, b: Block) -> Hitbox {
        if !b.hinged() {
            return Hitbox::cube(cell);
        }
        let front = self.facing.front().as_vec3();
        let right = self.facing.right().as_vec3();
        let axis = if self.flat {
            if self.open { -front } else { Vec3::Y }
        } else if self.open {
            if self.right { right } else { -right }
        } else {
            front
        };
        let offset = if self.open || b.door() { LEVER } else { 0. };
        let center = cell.as_vec3() + 0.5 + axis * offset;
        let half = Vec3::splat(0.5) - axis.abs() * LEVER;
        Hitbox {
            min: center - half,
            max: center + half,
        }
    }

    /// Local panel meshes are centred at the origin. A door turns about
    /// its outer stile. The inset window also slides back into the reveal.
    pub fn panel(self, b: Block, amount: f32) -> Transform {
        let angle = amount * FRAC_PI_2;
        let (sin, cos) = angle.sin_cos();
        let sign = if self.right { 1. } else { -1. };
        let (offset, rotation) = if self.flat {
            (
                Vec3::new(0., sin * cos, cos - 1.),
                Quat::from_rotation_x(angle - FRAC_PI_2),
            )
        } else {
            let z = if b.door() { 1. - sin } else { -sin * cos };
            (
                Vec3::new(sign * (1. - cos), 0., z),
                Quat::from_rotation_y(-sign * angle),
            )
        };
        let yaw = self.facing.rotation();
        Transform {
            translation: Vec3::new(0.5, if b.door() { 1. } else { 0.5 }, 0.5)
                + yaw * offset * LEVER,
            rotation: yaw * rotation,
            ..default()
        }
    }
}

impl World {
    /// Resolve clicks on either half. Old single chests have no record.
    pub fn fixture_root(&self, cell: IVec3, b: Block) -> Option<IVec3> {
        let p = self.settings.canonical(cell)?;
        if self.fixtures.contains_key(&p) || !(b.door() || b == Block::LargeChest) {
            return Some(p);
        }
        if b.door() {
            return self
                .fixtures
                .contains_key(&(p - IVec3::Y))
                .then_some(p - IVec3::Y);
        }
        [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z]
            .into_iter()
            .find_map(|dir| {
                let root = self.settings.canonical(p - dir)?;
                (self.fixtures.get(&root)?.facing.right() == dir && self.block(root) == Some(b))
                    .then_some(root)
            })
    }

    pub fn panel_bounds(&self, cell: IVec3, b: Block) -> Hitbox {
        self.fixture_root(cell, b)
            .and_then(|root| self.fixtures.get(&root))
            .copied()
            .unwrap_or_default()
            .bounds(cell, b)
    }

    pub fn footprint(&self, cell: IVec3, b: Block) -> [Option<IVec3>; 2] {
        let root = self.fixture_root(cell, b);
        [
            root,
            root.and_then(|p| {
                self.settings
                    .canonical(p + self.fixtures.get(&p)?.extension(b)?)
            }),
        ]
    }

    fn update_fixture(&mut self, root: IVec3, fixture: Fixture) {
        self.fixtures.insert(root, fixture);
        self.fixture_revision = self.fixture_revision.wrapping_add(1);
        if self.replica_changes.is_some() {
            self.fixture_changes.insert(root);
        }
    }

    fn partner(&self, root: IVec3, pose: Fixture) -> Option<(IVec3, Fixture)> {
        if !pose.paired {
            return None;
        }
        let p = self.settings.canonical(pose.partner(root))?;
        let other = *self.fixtures.get(&p)?;
        (self.block(p).is_some_and(Block::door)
            && other.paired
            && other.facing == pose.facing
            && other.open == pose.open
            && other.right != pose.right)
            .then_some((p, other))
    }

    fn pair_door(&self, p: IVec3, pose: &mut Fixture) -> Option<(IVec3, Fixture)> {
        for dir in [pose.facing.right(), -pose.facing.right()] {
            let Some(q) = self.settings.canonical(p + dir) else {
                continue;
            };
            let Some(mut other) = self.fixtures.get(&q).copied() else {
                continue;
            };
            if !self.block(q).is_some_and(Block::door)
                || other.paired
                || other.facing.right().abs() != dir.abs()
            {
                continue;
            }
            pose.facing = other.facing;
            pose.paired = true;
            pose.right = dir == -other.facing.right();
            pose.open = other.open;
            other.paired = true;
            other.right = !pose.right;
            return Some((q, other));
        }
        None
    }

    /// Validate every affected cell before replacing a tuft, changing a hinge
    /// or consuming an item. Prefer extending a double chest to the right.
    pub fn place_fixture(
        &mut self,
        cell: IVec3,
        b: Block,
        mut pose: Fixture,
        blocked: impl Fn(IVec3, Hitbox) -> bool,
    ) -> Option<[Option<IVec3>; 2]> {
        debug_assert!(b.chest() || b.hinged());
        let p = self.settings.canonical(cell)?;
        let partner = if b.door() {
            self.pair_door(p, &mut pose)
        } else {
            None
        };
        let free = |p| {
            self.editable(p)
                && matches!(self.block(p), None | Some(Block::Tuft))
                && !blocked(p, pose.bounds(p, b))
        };
        if !free(p) {
            return None;
        }
        let mut root = p;
        let mut cells = [Some(p), None];
        if let Some(d) = pose.extension(b) {
            if let Some(q) = self.settings.canonical(p + d).filter(|&q| free(q)) {
                cells[1] = Some(q);
            } else if b == Block::LargeChest {
                root = self.settings.canonical(p - d).filter(|&q| free(q))?;
                cells = [Some(root), Some(p)];
            } else {
                return None;
            }
        }
        if let Some((q, other)) = partner {
            for at in [q, q + IVec3::Y] {
                if blocked(at, other.bounds(at, b)) {
                    return None;
                }
            }
            self.update_fixture(q, other);
        }
        for at in cells.into_iter().flatten() {
            self.set_block(at, Some(b), false);
        }
        self.update_fixture(root, pose);
        Some(cells)
    }

    pub fn toggle_fixture(&mut self, cell: IVec3, blocked: impl Fn(Hitbox) -> bool) -> bool {
        let Some(b) = self.block(cell).filter(|b| b.hinged()) else {
            return false;
        };
        let Some(root) = self.fixture_root(cell, b) else {
            return false;
        };
        let Some(pose) = self.fixtures.get(&root).copied() else {
            return false;
        };
        let parts = [Some((root, pose)), self.partner(root, pose)];
        if pose.paired && parts[1].is_none() {
            return false;
        }
        for (p, mut next) in parts.into_iter().flatten() {
            next.open = !next.open;
            if blocked(next.bounds(p, b)) || (b.door() && blocked(next.bounds(p + IVec3::Y, b))) {
                return false;
            }
        }
        for (p, mut next) in parts.into_iter().flatten() {
            next.open = !next.open;
            self.update_fixture(p, next);
        }
        true
    }

    pub(super) fn detach_fixture(&mut self, cell: IVec3, b: Block) {
        let [Some(root), extension] = self.footprint(cell, b) else {
            return;
        };
        if self.replica_changes.is_some() {
            self.fixture_changes.insert(root);
        }
        self.fixture_revision = self.fixture_revision.wrapping_add(1);
        if let Some(pose) = self.fixtures.remove(&root)
            && let Some((q, mut other)) = self.partner(root, pose)
        {
            other.paired = false;
            self.update_fixture(q, other);
        }
        if let Some(q) = extension {
            let second = if root == cell { q } else { root };
            self.set_block(second, None, false);
        }
    }

    /// No orphan halves, overlapping roots, impossible hinge states or
    /// metadata on ordinary blocks may enter a save or a client replica.
    pub fn valid_fixtures(&self) -> bool {
        let mut occupied = std::collections::HashSet::new();
        for (&root, &pose) in &self.fixtures {
            if !self.editable(root) || self.settings.canonical(root) != Some(root) {
                return false;
            }
            let Some(b) = self.block(root) else {
                return false;
            };
            if !(b.chest() || b.hinged())
                || !occupied.insert(root)
                || pose.flat && b != Block::StickWindow
                || (pose.paired || pose.right) && !b.door()
                || pose.open && !b.hinged()
                || pose.paired && self.partner(root, pose).is_none()
            {
                return false;
            }
            if let Some(d) = pose.extension(b) {
                let Some(other) = self.settings.canonical(root + d) else {
                    return false;
                };
                if !occupied.insert(other) || self.block(other) != Some(b) {
                    return false;
                }
            }
        }
        self.edits.iter().all(|(p, col)| {
            col.iter().all(|(&y, b)| {
                !b.is_some_and(|b| b.hinged() || b == Block::LargeChest)
                    || occupied.contains(&IVec3::new(p.x, y, p.y))
            })
        })
    }
}

#[cfg(test)]
mod tests;
