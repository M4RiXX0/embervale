//! Detached trees live in the save, not in the transient render entities.
use super::*;

const CENTER: Vec3 = Vec3::new(8.5, 0.5, 8.5);
const DURATION: f32 = 1.05;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct DownTree {
    cut: IVec3,
    dir: IVec3,
    ground: i32,
    pub parts: Vec<(IVec3, Block)>,
    sapling: bool,
    #[serde(skip)]
    pub(crate) age: f32,
}

impl DownTree {
    // Keep the original local level when chopping from either end or reloading.
    fn timber_piece(offset: IVec3) -> bool {
        offset.xz() == IVec2::ZERO && offset.y % 2 == 0
    }

    pub fn wood_yield(&self) -> u8 {
        self.parts
            .iter()
            .filter(|(p, b)| b.log() && Self::timber_piece(*p))
            .count() as u8
    }

    pub fn logs(&self) -> u8 {
        self.parts.iter().filter(|(_, b)| b.log()).count() as u8
    }
    pub fn advance(&mut self, dt: f32) {
        self.age = (self.age + dt).min(DURATION);
    }
    pub fn settle(&mut self) {
        self.age = DURATION;
    }
    pub(crate) fn valid(&self, s: Settings) -> bool {
        let mut seen = HashSet::new();
        let Some(&(_, wood)) = self.parts.iter().find(|(_, b)| b.log()) else {
            return false;
        };
        let trunk = self
            .parts
            .iter()
            .take_while(|(p, b)| p.xz() == IVec2::ZERO && b.log())
            .count();
        self.parts.len() <= 256
            && trunk > 0
            && self.logs() <= 64
            && s.canonical(self.cut) == Some(self.cut)
            && (MIN_Y + 1..=MAX_Y).contains(&self.cut.y)
            && (MIN_Y..=MAX_Y).contains(&self.ground)
            && [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z].contains(&self.dir)
            && self.parts.iter().enumerate().all(|(i, &(q, b))| {
                (-REACH..=REACH).contains(&q.x)
                    && (-REACH..=REACH).contains(&q.z)
                    && in_crown(q.x, q.z)
                    && (i >= trunk || q.y == self.parts[0].0.y.saturating_add(i as i32))
                    && (i < trunk || q.xz() != IVec2::ZERO || !b.log())
                    && (0..=13).contains(&q.y)
                    && seen.insert(q)
                    && (b.log() || b.leaf())
                    && b.seedling() == wood.seedling()
            })
    }
    pub fn mesh(&self) -> Mesh {
        let mut local = World::default();
        for &(p, b) in &self.parts {
            let q = p + IVec3::new(8, 0, 8);
            local.set(q, Some(b));
            if b.log() {
                local.forest.owned.insert(q, (IVec3::ZERO, 0));
            }
        }
        local.mesh(IVec2::ZERO)
    }
    pub fn pose(&self, settings: Settings, eye: Vec3) -> Transform {
        let t = (self.age / DURATION).min(1.);
        let d = self.dir.as_vec3();
        let rotation = Quat::from_axis_angle(Vec3::Y.cross(d), t * t * std::f32::consts::FRAC_PI_2);
        let start = self.cut.as_vec3() + Vec3::splat(0.5);
        let end = (start + d).with_y(self.ground as f32 + 1.36);
        let pivot = start.lerp(end, t * t);
        // Choose the closest wrapped copy by the centre of the remaining piece.
        let trunk = self
            .parts
            .iter()
            .take_while(|(p, b)| p.xz() == IVec2::ZERO && b.log())
            .count();
        let mid = rotation * Vec3::Y * (self.parts[0].0.y as f32 + trunk as f32 * 0.5);
        let mut offset = pivot + mid - eye;
        settings.cross(&mut offset);
        Transform {
            translation: eye + offset - mid - rotation * CENTER,
            rotation,
            ..default()
        }
    }
    // Clip a ray in the same local coordinates used for the rendered mesh.
    fn intersect(
        &self,
        settings: Settings,
        eye: Vec3,
        dir: Vec3,
        reach: f32,
    ) -> Option<(f32, i32)> {
        if self.age < DURATION {
            return None;
        }
        let pose = self.pose(settings, eye);
        let inv = pose.rotation.inverse();
        let origin = inv * (eye - pose.translation) - CENTER;
        if origin.length_squared() > (reach + 16.).powi(2) {
            return None;
        }
        let ray = inv * dir;
        let mut best = None;
        let mut limit = reach;
        for &(p, b) in &self.parts {
            let half = if b.leaf() {
                Vec3::splat(0.5)
            } else {
                Vec3::new(0.34, 0.5, 0.34)
            };
            let diff = p.as_vec3() - origin;
            let (mut lo, mut hi) = (0.0_f32, limit);
            for i in 0..3 {
                if ray[i].abs() < 1e-6 {
                    if diff[i].abs() > half[i] {
                        hi = -1.;
                    }
                    continue;
                }
                let a = (diff[i] - half[i]) / ray[i];
                let b = (diff[i] + half[i]) / ray[i];
                lo = lo.max(a.min(b));
                hi = hi.min(a.max(b));
            }
            if lo <= hi {
                limit = lo;
                best = Some((lo, p.y));
            }
        }
        best
    }
    /// Peel a section from the nearer end. The last slice owns the crown tip.
    pub fn split(&mut self, level: i32) -> Vec<(Block, u8)> {
        let mut layers = self
            .parts
            .iter()
            .filter(|(p, b)| b.log() && p.xz() == IVec2::ZERO)
            .map(|(p, _)| p.y);
        let first = layers.next().unwrap();
        let last = layers.next_back().unwrap_or(first);
        let bottom = level - first <= last - level;
        let wood = self.parts[0].1;
        let mut log = false;
        let mut branches = 0u8;
        let mut foliage = None;
        self.parts.retain(|&(p, b)| {
            let remove = first == last || if bottom { p.y <= first } else { p.y >= last };
            if remove {
                if b.log() {
                    if Self::timber_piece(p) {
                        log = true;
                    } else {
                        branches += 1;
                    }
                } else {
                    foliage = Some(b);
                }
            }
            !remove
        });
        let mut drops = Vec::with_capacity(6);
        if log {
            drops.extend([(wood, 1), (Block::Bark, 1)]);
        }
        if branches > 0 {
            drops.push((Block::Branch, branches.div_ceil(2)));
        }
        if let Some(b) = foliage {
            drops.push((Block::Stick, 1));
            drops.push((b, 1));
        }
        if self.sapling && (foliage.is_some() || self.parts.is_empty()) {
            drops.push((wood.seedling(), 1));
            self.sapling = false;
        }
        drops
    }
}

impl World {
    pub fn wood_yield(&self, hit: IVec3) -> Option<u8> {
        Some(
            self.cut(hit, false)?
                .iter()
                .filter(|(p, b)| b.log() && DownTree::timber_piece(*p - hit))
                .count() as u8,
        )
    }

    pub fn fell(&mut self, hit: IVec3, away: Vec3) -> Option<&DownTree> {
        let mut parts = self.cut(hit, true)?;
        let cut = self.settings.canonical(hit)?;
        for (p, _) in &mut parts {
            *p -= hit;
        }
        let logs = parts.iter().filter(|(_, b)| b.log()).count();
        let mut dirs = [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z];
        dirs.sort_by(|a, b| away.dot(b.as_vec3()).total_cmp(&away.dot(a.as_vec3())));
        let length = parts.iter().map(|(p, _)| p.y + 1).max()?;
        let dir = dirs
            .into_iter()
            .find(|&d| self.settings.canonical(cut + d * length).is_some())?;
        // cut() already excluded foliage shared with neighbouring crowns.
        for &(q, _) in &parts {
            self.set_block(cut + q, None, false);
        }
        // Land on the highest supporting surface along the trunk. Do not write
        // horizontal blocks over terrain, buildings, or the remaining stump.
        let ground = parts
            .iter()
            .filter(|(q, b)| q.xz() == IVec2::ZERO && b.log())
            .map(|(q, _)| {
                let p = cut + dir * (q.y + 1);
                (MIN_Y..=(cut.y + 2).min(MAX_Y))
                    .rev()
                    .find(|&y| {
                        self.block(p.with_y(y))
                            .is_some_and(|b| b.solid() && !b.leaf() && !b.log())
                    })
                    .unwrap_or(MIN_Y)
            })
            .max()?;
        self.forest.down.push(DownTree {
            cut,
            dir,
            ground,
            parts,
            sapling: logs >= 3,
            age: 0.,
        });
        self.forest.down.last()
    }
    pub fn down_hit(&self, eye: Vec3, dir: Vec3, reach: f32) -> Option<(usize, i32, Vec3)> {
        let dir = dir.try_normalize()?;
        let (index, (distance, level)) = self
            .forest
            .down
            .iter()
            .enumerate()
            .filter_map(|(i, t)| Some((i, t.intersect(self.settings, eye, dir, reach)?)))
            .min_by(|a, b| a.1.0.total_cmp(&b.1.0))?;
        if self.raycast(eye, dir, distance).is_some() {
            return None;
        }
        Some((index, level, eye + dir * (distance - 0.05).max(0.)))
    }
}

#[test]
fn crown_first_across_seam_preserves_remaining_logs_and_one_sapling() {
    let mut world = World {
        settings: Settings {
            radius: 16,
            wrap: true,
        },
        ..default()
    };
    let root = IVec3::new(15, 1, 0);
    for i in 0..15 {
        world.set(root + IVec3::X * i - IVec3::Y, Some(Block::Grass));
    }
    world.plant_tree(root, Block::SpruceSapling).unwrap();
    for _ in 0..3 {
        world.advance_forest(20., Vec3::ZERO);
    }
    let count = world.wood_yield(root).unwrap();
    assert!(count < world.timber(root).unwrap());
    let settings = world.settings;
    let tree = world.fell(root, Vec3::X).unwrap();
    let pose = tree.pose(settings, root.as_vec3());
    assert!(
        pose.transform_point(CENTER)
            .distance(root.as_vec3() + Vec3::splat(0.5))
            < 0.001
    );
    world.forest.down[0].settle();
    let (_, y, _) = world
        .down_hit(Vec3::new(-15.5, 4., 0.5), Vec3::NEG_Y, 6.)
        .unwrap();
    assert_eq!(y, 0);
    assert_eq!(world.forest.down[0].wood_yield(), count);
    let mut items = world.forest.down[0].split(13);
    assert!(items.contains(&(Block::SpruceSapling, 1)));
    assert!(world.valid_forest());
    let mut restored: Forest = ron::from_str(&ron::to_string(&world.forest).unwrap()).unwrap();
    let tree = &mut restored.down[0];
    while !tree.parts.is_empty() {
        items.extend(tree.split(0));
    }
    assert_eq!(items.iter().filter(|(b, _)| b.sapling()).count(), 1);
    assert_eq!(
        items
            .iter()
            .filter(|(b, _)| *b == Block::Spruce)
            .map(|(_, n)| *n)
            .sum::<u8>(),
        count
    );
}
