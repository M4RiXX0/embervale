use super::*;

impl World {
    fn wild(&self, p: IVec3, block: Block) -> bool {
        self.settings.canonical(p).is_some_and(|q| {
            !self
                .edits
                .get(&q.xz())
                .is_some_and(|e| e.contains_key(&q.y))
                && self.block(q) == Some(block)
        })
    }
}
pub(super) const REACH: i32 = 3;
pub(super) fn in_crown(x: i32, z: i32) -> bool {
    x * x + z * z <= 10
}
pub(super) const FALLEN: u32 = 1 << 28;
const STEP: f32 = 20.;
const REGROW_SECONDS: f32 = 75.;
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Bud {
    variant: u32,
    time: f32,
    stage: u8,
}
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Forest {
    pub down: Vec<DownTree>,
    buds: HashMap<IVec3, Bud>,
    #[serde(default)]
    berries: HashMap<IVec3, (Block, f32)>,
    // Ownership is removed on any player edit, even replacing a log with the same material.
    pub(super) owned: HashMap<IVec3, (IVec3, u32)>,
}
impl Forest {
    pub(crate) fn for_mesh(&self) -> Self {
        Self {
            owned: self.owned.clone(),
            ..default()
        }
    }
    pub(super) fn forget(&mut self, p: IVec3) {
        self.berries.remove(&p);
        self.buds.remove(&p);
        self.owned.remove(&p);
    }
}
fn species(v: u32) -> (Block, Block, Block, i32) {
    use Block::*;
    match (v >> 24) & 3 {
        1 => (Birch, BirchLeaves, BirchSapling, 6),
        2 => (Spruce, SpruceLeaves, SpruceSapling, 8),
        _ => (Wood, Leaves, OakSapling, 5),
    }
}
fn height(v: u32) -> i32 {
    species(v).3 + (v % 4) as i32
}
impl Block {
    pub fn seedling(self) -> Block {
        match self {
            Self::Birch | Self::BirchLeaves => Self::BirchSapling,
            Self::Spruce | Self::SpruceLeaves => Self::SpruceSapling,
            _ => Self::OakSapling,
        }
    }
}
// Branch layers are two blocks apart. Each set bit identifies one tier
// below the treetop. The same query works across chunk and wrap boundaries.
fn branches(v: u32, wood: Block, x: i32, z: i32) -> u8 {
    let reach = x.abs().max(z.abs());
    if reach == 0 || reach > 2 || x.abs() + z.abs() > 3 {
        return 0;
    }
    let mut mask = 0;
    for tier in 0..=3 {
        let depth = tier * 2;
        if height(v) - depth < 3 || (tier > 2 && wood != Block::Spruce) {
            break;
        }
        let (dir, side) = if x.abs() > z.abs() {
            (if x > 0 { 0 } else { 2 }, z * x.signum())
        } else {
            (if z > 0 { 1 } else { 3 }, -x * z.signum())
        };
        let turn = ((v >> 4) as i32 + tier + dir).rem_euclid(4);
        let length = match (wood, tier) {
            (Block::Spruce, 0) => 0,
            (_, 0) => 1,
            (Block::Birch, _) | (Block::Spruce, 1) => 1 + i32::from(turn % 2 == 0),
            _ => 2,
        };
        if reach > length || (tier > 0 && wood != Block::Spruce && turn == 3) {
            continue;
        }
        // A lateral fork must always have its radial parent on this tier.
        if side != 0
            && (tier == 0
                || side
                    != if (v >> (8 + tier * 4 + dir)) & 1 == 0 {
                        1
                    } else {
                        -1
                    })
        {
            continue;
        }
        mask |= 1 << tier;
    }
    mask
}
fn twig_column(c: &mut Column, h: i32, v: u32, x: i32, z: i32, distant: bool) {
    let (wood, leaf, _, _) = species(v);
    let top = h + height(v);
    if x == 0 && z == 0 {
        for y in h + 1..=top {
            c.features.insert(0, (y, wood));
        }
        c.features.push((top + 1, leaf));
        return;
    }
    let here = branches(v, wood, x, z);
    let adjacent = branches(v, wood, x - 1, z)
        | branches(v, wood, x + 1, z)
        | branches(v, wood, x, z - 1)
        | branches(v, wood, x, z + 1);
    for tier in 0..=3 {
        let y = top - tier * 2;
        let bit = 1 << tier;
        if here & bit != 0 {
            // At distance merge each side branch into the leaf canopy. This only
            // affects the worker's natural features, never edits or simulation.
            if distant {
                c.features.push((y, leaf));
            } else if !c.features.iter().any(|&(level, b)| level == y && b.log()) {
                c.features.insert(0, (y, wood));
            }
            c.features.push((y + 1, leaf));
        } else if (adjacent & bit != 0 && (tier == 0 || x.abs().max(z.abs()) >= 2))
            || (tier == 0 && x.abs() + z.abs() == 1)
        {
            c.features.push((y, leaf));
        }
    }
}
pub(super) fn forest_column(c: &mut Column, h: i32, v: u32, x: i32, z: i32, distant: bool) {
    if v & FALLEN == 0 {
        return twig_column(c, h, v, x, z, distant);
    }
    if x.abs() + z.abs() <= 2 {
        if v & 16 == 0 && z == 0 {
            c.features.push((h + 1, Block::FallenX))
        }
        if v & 16 != 0 && x == 0 {
            c.features.push((h + 1, Block::FallenZ))
        }
    }
}
fn shape(root: IVec3, v: u32) -> Vec<(IVec3, Block)> {
    let mut shape = Vec::new();
    for x in -REACH..=REACH {
        for z in -REACH..=REACH {
            if !in_crown(x, z) {
                continue;
            }
            let mut col = Column::default();
            World::grow(&mut col, (root.y - 1, v), x, z);
            for (y, b) in col.features {
                shape.push((IVec3::new(root.x + x, y, root.z + z), b));
            }
        }
    }
    shape
}
impl World {
    // Only prune generated foliage. A builder's leaf block is an explicit edit.
    pub(super) fn prune_twigs(&mut self, cut: IVec3) {
        let dirs = [
            IVec3::X,
            IVec3::NEG_X,
            IVec3::Y,
            IVec3::NEG_Y,
            IVec3::Z,
            IVec3::NEG_Z,
        ];
        for dir in dirs {
            let Some(p) = self.settings.canonical(cut + dir) else {
                continue;
            };
            let Some(b) = self.block(p).filter(|b| b.leaf()) else {
                continue;
            };
            let generated = self.forest.owned.contains_key(&p) || self.wild(p, b);
            if generated
                && !dirs
                    .iter()
                    .any(|&d| self.block(p + d).is_some_and(Block::log))
            {
                self.set(p, None);
            }
        }
    }
    pub fn plant_tree(&mut self, p: IVec3, b: Block) -> Result<(), &'static str> {
        let p = self.settings.canonical(p).ok_or("crop.boundary")?;
        if !b.sapling()
            || !self.editable(p)
            || self.submerged(p.as_vec3())
            || self.block(p).is_some()
            || !matches!(self.block(p - IVec3::Y), Some(Block::Grass | Block::Dirt))
        {
            return Err("crop.ground");
        }
        if self.forest.buds.len() >= 256 {
            return Err("crop.limit");
        }
        let kind = match b {
            Block::BirchSapling => 1,
            Block::SpruceSapling => 2,
            _ => 0,
        };
        let variant = kind << 24 | hash(self.seed.unwrap_or_default(), p.x, p.z) >> 8;
        if p.y + height(variant) + 1 > MAX_Y {
            return Err("crop.boundary");
        }
        self.set(p, Some(b));
        self.forest.buds.insert(
            p,
            Bud {
                variant,
                time: 0.,
                stage: 0,
            },
        );
        Ok(())
    }
    pub fn pick_berries(
        &mut self,
        hit: IVec3,
        pack: &mut crate::pack::Pack,
    ) -> Result<(), &'static str> {
        let p = self.settings.canonical(hit).ok_or("crop.boundary")?;
        let bush = self.block(p).ok_or("crop.missing")?;
        let fruit = bush.fruit().ok_or("crop.missing")?;
        if self.forest.berries.len() >= 256 {
            return Err("crop.limit");
        }
        let mut next = *pack;
        if next.insert(fruit, 3) != 0 {
            return Err("crop.space");
        }
        *pack = next;
        self.set(p, Some(Block::Bush));
        self.forest.berries.insert(p, (bush, REGROW_SECONDS));
        Ok(())
    }
    pub fn advance_forest(&mut self, dt: f32, eye: Vec3) {
        self.advance_around(dt, eye, &[]);
    }
    pub(crate) fn advance_around(
        &mut self,
        dt: f32,
        eye: Vec3,
        others: &[crate::game::server::Observer],
    ) {
        let mut ripe = Vec::new();
        for (&p, (b, t)) in &mut self.forest.berries {
            *t -= dt;
            if *t <= 0. {
                ripe.push((p, *b));
            }
        }
        for (p, b) in ripe {
            self.forest.berries.remove(&p);
            if self.block(p) == Some(Block::Bush) && self.solid(p - IVec3::Y) {
                self.set(p, Some(b));
            }
        }
        let mut ready = Vec::new();
        for (&p, bud) in &mut self.forest.buds {
            bud.time += dt;
            if bud.time >= STEP {
                ready.push(p)
            }
        }
        ready.sort_by_key(|p| p.to_array());
        for root in ready {
            let Some(mut bud) = self.forest.buds.remove(&root) else {
                continue;
            };
            let v = bud.variant;
            let (log, _, sapling, _) = species(v);
            if !matches!(
                self.block(root - IVec3::Y),
                Some(Block::Grass | Block::Dirt)
            ) || (0..=bud.stage as i32).any(|i| {
                let p = root + IVec3::Y * i;
                if bud.stage == 0 {
                    self.block(p) != Some(sapling)
                } else {
                    self.forest.owned.get(&p) != Some(&(root, v))
                }
            }) {
                continue;
            }
            let next = match bud.stage {
                0 | 1 => (0..=bud.stage as i32 + 1)
                    .map(|i| (root + IVec3::Y * i, log))
                    .collect(),
                _ => shape(root, v),
            };
            if next.iter().any(|&(p, _)| {
                let Some(q) = self.settings.canonical(p) else {
                    return true;
                };
                let mut relative = p.as_vec3() - eye;
                if self.settings.wrap {
                    let width = (self.settings.radius * 2) as f32;
                    for i in [0, 2] {
                        relative[i] -= (relative[i] / width).round() * width;
                    }
                }
                !self.editable(p)
                    || crate::player::overlaps(-relative, IVec3::ZERO, 0.)
                    || others.iter().any(|o| {
                        let mut d = o.tf.translation - p.as_vec3();
                        self.settings.cross(&mut d);
                        crate::player::overlaps(d, IVec3::ZERO, o.lowering)
                    })
                    || (p != root
                        && self.block(p).is_some()
                        && self.forest.owned.get(&q) != Some(&(root, v)))
            }) {
                bud.time = STEP - 3.;
                self.forest.buds.insert(root, bud);
                continue;
            }
            for (p, b) in next {
                let p = self.settings.canonical(p).unwrap();
                self.set(p, Some(b));
                self.forest.owned.insert(p, (root, v));
            }
            if bud.stage < 2 {
                bud.stage += 1;
                bud.time = 0.;
                self.forest.buds.insert(root, bud);
            }
        }
    }
    pub fn valid_forest(&self) -> bool {
        let valid = |p: IVec3, v: u32| {
            self.settings.canonical(p) == Some(p)
                && self.editable(p)
                && v >> 24 < 3
                && p.y + height(v) < MAX_Y
        };
        self.forest
            .down
            .iter()
            .all(|tree| tree.valid(self.settings))
            && self.forest.berries.len() <= 256
            && self.forest.berries.iter().all(|(&p, &(b, t))| {
                self.settings.canonical(p) == Some(p)
                    && self.editable(p)
                    && b.fruit().is_some()
                    && (0.0..=REGROW_SECONDS).contains(&t)
                    && self.block(p) == Some(Block::Bush)
                    && self.solid(p - IVec3::Y)
            })
            && self.forest.buds.len() <= 256
            && self.forest.buds.iter().all(|(&p, b)| {
                valid(p, b.variant)
                    && b.stage <= 2
                    && (0.0..=STEP).contains(&b.time)
                    && self.block(p)
                        == Some(if b.stage == 0 {
                            species(b.variant).2
                        } else {
                            species(b.variant).0
                        })
            })
            && self.forest.owned.iter().all(|(&p, &(root, v))| {
                valid(root, v)
                    && self.settings.canonical(p) == Some(p)
                    && self
                        .edits
                        .get(&p.xz())
                        .is_some_and(|e| e.contains_key(&p.y))
                    && shape(root, v).iter().any(|&(q, b)| {
                        self.settings.canonical(q) == Some(p) && self.block(p) == Some(b)
                    })
            })
    }
}
impl World {
    fn other_tree(&self, hit: IVec3, p: IVec3, block: Block) -> bool {
        let Some(seed) = self.seed else { return false };
        for x in -REACH..=REACH {
            for z in -REACH..=REACH {
                let root = p.xz() - IVec2::new(x, z);
                if root == hit.xz() || !in_crown(x, z) {
                    continue;
                }
                let Some(tree @ (h, v)) = self.tree(seed, root) else {
                    continue;
                };
                if v & FALLEN != 0 {
                    continue;
                }
                let mut col = Column::default();
                Self::grow(&mut col, tree, x, z);
                if col
                    .block(p.y)
                    .is_some_and(|b| b == block || (b.leaf() && block.leaf()))
                    && self.wild(IVec3::new(root.x, h + height(v), root.y), species(v).0)
                {
                    return true;
                }
            }
        }
        false
    }
    fn trunk(&self, q: IVec3) -> Option<(i32, u32)> {
        let (base, v) = if let Some(&(root, v)) = self.forest.owned.get(&q) {
            if root.xz() != q.xz() {
                return None;
            }
            (root.y - 1, v)
        } else {
            self.tree(self.seed?, q.xz())?
        };
        (v & FALLEN == 0 && (base + 1..=base + height(v)).contains(&q.y)).then_some((base, v))
    }

    /// The one-block axe action should not turn a twig into a full building log.
    pub fn single_drop(&self, q: IVec3, block: Block) -> Block {
        if block.log()
            && self.shaped(q, block)
            && !self
                .trunk(q)
                .is_some_and(|(base, v)| species(v).0 == block && (q.y - base - 1) % 2 == 0)
        {
            Block::Branch
        } else {
            block
        }
    }

    pub(super) fn cut(&self, hit: IVec3, canopy: bool) -> Option<Vec<(IVec3, Block)>> {
        let q = self.settings.canonical(hit)?;
        let owner = self.forest.owned.get(&q).copied();
        let (base, v) = self.trunk(q)?;
        let log = species(v).0;
        let top = base + height(v);
        let belongs = |p: IVec3, b: Block| {
            if owner.is_some() {
                self.settings.canonical(p).is_some_and(|key| {
                    self.forest.owned.get(&key).copied() == owner && self.block(key) == Some(b)
                })
            } else {
                self.wild(p, b)
            }
        };
        let end = (hit.y..=top)
            .take_while(|&y| belongs(hit.with_y(y), log))
            .last()?;
        let mut parts: Vec<_> = (hit.y..=end).map(|y| (hit.with_y(y), log)).collect();
        for (p, b) in shape(hit.with_y(base + 1), v) {
            if (b.log() && (p.xz() == hit.xz() || !(hit.y..=end).contains(&p.y)))
                || (b.leaf() && (!canopy || end != top || p.y < hit.y))
            {
                continue;
            }
            if belongs(p, b) && (owner.is_some() || !self.other_tree(hit, p, b)) {
                parts.push((p, b));
            }
        }
        Some(parts)
    }
    pub fn timber(&self, hit: IVec3) -> Option<u8> {
        Some(self.cut(hit, false)?.len() as u8)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_last_support_prunes_only_generated_leaves() {
        let mut w = World::default();
        let root = IVec3::Y;
        w.set(IVec3::ZERO, Some(Block::Grass));
        w.plant_tree(root, Block::OakSapling).unwrap();
        for _ in 0..3 {
            w.advance_forest(STEP, Vec3::splat(18.));
        }
        let top = *w
            .forest
            .owned
            .keys()
            .max_by_key(|p| (p.y, -p.x.abs() - p.z.abs()))
            .unwrap();
        assert_eq!(w.block(top), Some(Block::Leaves));
        let builder = top - IVec3::Y + IVec3::X;
        w.set(builder, Some(Block::Leaves));
        w.set(top - IVec3::Y, None);
        assert_eq!(w.block(top), None);
        assert_eq!(w.block(builder), Some(Block::Leaves));
    }
    #[test]
    fn distant_trees_keep_the_trunk_and_canopy_outline() {
        for v in [37, 1 << 24 | 79, 2 << 24 | 457] {
            for x in -REACH..=REACH {
                for z in -REACH..=REACH {
                    let mut near = Column::default();
                    let mut far = Column::default();
                    twig_column(&mut near, 0, v, x, z, false);
                    twig_column(&mut far, 0, v, x, z, true);
                    assert_eq!(near.features.len(), far.features.len());
                    for (y, block) in near.features {
                        let expected = if (x != 0 || z != 0) && block.log() {
                            species(v).1
                        } else {
                            block
                        };
                        assert!(far.features.contains(&(y, expected)));
                    }
                }
            }
        }
    }
    #[test]
    fn twig_clusters_touch_connected_wood() {
        for kind in 0..3 {
            for seed in 0..64 {
                let v = kind << 24 | (hash(73, seed, 0) >> 8);
                let blocks = shape(IVec3::ZERO, v);
                let map: HashMap<_, _> = blocks.iter().copied().collect();
                assert_eq!(map.len(), blocks.len());
                assert!(map.len() <= 256);
                let mut logs = 0;
                for (p, b) in blocks {
                    let connected = |q: &IVec3| map.get(q).is_some_and(|b| b.log());
                    if b.leaf() {
                        assert!(
                            [IVec3::X, IVec3::Y, IVec3::Z]
                                .into_iter()
                                .any(|d| connected(&(p + d)) || connected(&(p - d))),
                            "{v} {p}"
                        );
                    } else {
                        logs += 1;
                        assert!(
                            p == IVec3::ZERO
                                || if p.xz() == IVec2::ZERO {
                                    connected(&(p - IVec3::Y))
                                } else {
                                    (p.x != 0 && connected(&(p - IVec3::X * p.x.signum())))
                                        || (p.z != 0 && connected(&(p - IVec3::Z * p.z.signum())))
                                }
                        );
                    }
                }
                assert!((height(v) + 5..=64).contains(&logs));
            }
        }
    }

    #[test]
    fn planted_species_respect_obstacles_and_player_edits() {
        for (sapling, wood) in [
            (Block::OakSapling, Block::Wood),
            (Block::BirchSapling, Block::Birch),
            (Block::SpruceSapling, Block::Spruce),
        ] {
            let mut w = World {
                settings: Settings {
                    radius: 16,
                    wrap: true,
                },
                ..default()
            };
            let root = IVec3::new(15, 1, 1);
            let eye = Vec3::splat(10.);
            assert!(w.plant_tree(root, sapling).is_err());
            w.set(root - IVec3::Y, Some(Block::Dirt));
            w.plant_tree(root, sapling).unwrap();
            w.advance_forest(STEP, root.as_vec3() + Vec3::Y);
            assert_eq!(w.block(root), Some(sapling));
            w.advance_forest(STEP, eye);
            assert_eq!(w.timber(root), Some(2));
            w.advance_forest(STEP, eye);
            assert_eq!(w.timber(root), Some(3));
            let barrier = root + IVec3::Y * 4;
            w.set(barrier, Some(Block::Bricks));
            w.advance_forest(STEP, eye);
            assert_eq!(w.block(barrier), Some(Block::Bricks));
            assert_eq!(w.timber(root), Some(3));
            w.set(barrier, None);
            w.advance_forest(STEP, eye);
            assert!(w.valid_forest());
            assert_eq!(w.block(root), Some(wood));
            assert!(w.timber(root).unwrap() >= 7);
            assert_eq!(w.single_drop(root, wood), wood);
            assert_eq!(w.single_drop(root + IVec3::Y, wood), Block::Branch);
            let branch = *w
                .forest
                .owned
                .keys()
                .find(|&&q| q.xz() != root.xz() && w.block(q) == Some(wood))
                .unwrap();
            assert_eq!(w.single_drop(branch, wood), Block::Branch);
            assert_eq!(
                w.mesh_snapshot(chunk_of(root))
                    .mesh(chunk_of(root))
                    .count_vertices(),
                w.mesh(chunk_of(root)).count_vertices()
            );
            let leaf = *w
                .forest
                .owned
                .keys()
                .find(|&&q| q.x < 0 && w.block(q).is_some_and(Block::leaf))
                .unwrap();
            let kept = w.block(leaf);
            w.set(leaf, kept);
            w.fell(root, Vec3::X).unwrap();
            assert_eq!(w.block(leaf), kept);
            assert!(w.forest.owned.is_empty());
        }
    }
    #[test]
    fn natural_forests_have_three_species_and_grounded_windfall() {
        let w = World::generate(123, default());
        let mut found = [false; 5];
        for x in -120..120 {
            for z in -120..120 {
                let q = IVec2::new(x, z);
                if let Some((h, v)) = w.tree(123, q) {
                    let p = IVec3::new(x, h + 1, z);
                    if v & FALLEN == 0 {
                        assert_eq!(w.block(p), Some(species(v).0));
                        found[((v >> 24) & 3) as usize] = true;
                    } else {
                        let axis = if v & 16 == 0 { IVec3::X } else { IVec3::Z };
                        if (-2..=2).all(|i| {
                            w.block(p + axis * i).is_some_and(Block::fallen)
                                && w.solid(p + axis * i - IVec3::Y)
                        }) {
                            found[3 + usize::from(v & 16 != 0)] = true;
                        }
                    }
                }
            }
        }
        assert!(found.into_iter().all(|b| b));
    }
    #[test]
    fn cut_across_seam_keeps_stump_and_replaced_blocks() {
        let settings = Settings {
            radius: 16,
            wrap: true,
        };
        let (mut w, root, h, variant) = (0..256)
            .find_map(|seed| {
                let w = World::generate(seed, settings);
                (-16..16).find_map(|z| {
                    let root = IVec2::new(15, z);
                    let (h, v) = w.tree(seed, root)?;
                    (v & FALLEN == 0
                        && species(v).0 == Block::Wood
                        && w.wild(IVec3::new(16, h + height(v), z), Block::Wood))
                    .then(|| (World::generate(seed, settings), root, h, v))
                })
            })
            .unwrap();
        let hit = IVec3::new(root.x - 32, h + 2, root.y);
        let top = h + height(variant);
        let fork = (hit + IVec3::X).with_y(top);
        let leaf = hit.with_y(top + 1);
        w.set(leaf, Some(Block::Leaves));
        assert!(w.timber(hit).unwrap() >= (top - h) as u8);
        assert!(w.fell(hit, Vec3::X).unwrap().mesh().count_vertices() > 0);
        assert_eq!(w.block(hit - IVec3::Y), Some(Block::Wood));
        assert_eq!(w.block(fork), None);
        assert_eq!(w.block(leaf), Some(Block::Leaves));
        assert_eq!(w.timber(hit), None);
        w.set(hit, Some(Block::Wood));
        assert_eq!(w.timber(hit), None);
    }

    #[test]
    fn overlapping_canopies_keep_shared_leaves() {
        let mut w = World::generate(123, Settings::default());
        for x in -64..64 {
            for z in -64..64 {
                let root = IVec2::new(x, z);
                let Some(tree @ (h, v)) = w.tree(123, root) else {
                    continue;
                };
                if v & FALLEN != 0 || species(v).0 != Block::Wood {
                    continue;
                }
                let hit = IVec3::new(x, h + 1, z);
                let mut column = Column::default();
                World::grow(&mut column, tree, 2, 0);
                for (y, _) in column.features {
                    let p = IVec3::new(x + 2, y, z);
                    if w.wild(p, Block::Leaves) && w.other_tree(hit, p, Block::Leaves) {
                        w.fell(hit, Vec3::X).unwrap();
                        assert_eq!(w.block(p), Some(Block::Leaves));
                        return;
                    }
                }
            }
        }
        panic!("expected overlapping canopies");
    }
}
