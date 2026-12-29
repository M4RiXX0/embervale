use crate::textures::Tile;
mod biomes;
mod mesh;
pub mod water;
pub(crate) use biomes::Biome;
mod windfall;
pub use windfall::DownTree;
mod trees;
use bevy::prelude::*;
use std::collections::{HashMap, HashSet};
pub use trees::Forest;
use trees::*;

pub const CHUNK: i32 = 16;
pub const MIN_Y: i32 = -256;
pub const MAX_Y: i32 = 512;
pub const SEA: i32 = 0;
pub const MAX_RADIUS: i32 = 65_536;
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    pub radius: i32,
    pub wrap: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            radius: MAX_RADIUS,
            wrap: true,
        }
    }
}
impl Settings {
    pub fn valid(self) -> bool {
        (16..=MAX_RADIUS).contains(&self.radius)
    }
    pub fn canonical(self, mut p: IVec3) -> Option<IVec3> {
        let r = self.radius;
        for v in [&mut p.x, &mut p.z] {
            if !(-r..r).contains(v) {
                if !self.wrap {
                    return None;
                }
                let offset = v.rem_euclid(2 * r);
                *v = if offset >= r { offset - 2 * r } else { offset };
            }
        }
        Some(p)
    }
    pub fn cross(self, eye: &mut Vec3) -> bool {
        if !self.wrap {
            return false;
        }
        let r = self.radius as f32;
        let mut crossed = false;
        for v in [&mut eye.x, &mut eye.z] {
            if *v >= r {
                *v -= 2. * r;
                crossed = true;
            } else if *v < -r {
                *v += 2. * r;
                crossed = true;
            }
        }
        crossed
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Block {
    Grass,
    Dirt,
    Stone,
    Wood,
    Leaves,
    Planks,
    Bricks,
    Chest,
    Stick,
    Pebble,
    Tuft,
    Birch,
    Spruce,
    BirchLeaves,
    SpruceLeaves,
    OakSapling,
    BirchSapling,
    SpruceSapling,
    FallenX,
    FallenZ,
    Bark,
    Rope,
    PickHead,
    AxeHead,
    SpadeHead,
    SwordBlade,
    KnifeBlade,
    Sand,
    Sandstone,
    Snow,
    Poppy,
    Daisy,
    Cornflower,
    Fern,
    Reed,
    Bush,
    RaspberryBush,
    BlueberryBush,
    Mushroom,
    Raspberry,
    Blueberry,
    Pickaxe,
    Axe,
    Shovel,
    Sword,
    Dagger,
    Cap,
    Tunic,
    Trousers,
    Sandals,
    WoodHelm,
    WoodChest,
    WoodLegs,
    WoodBoots,
    IronHelm,
    IronChest,
    IronLegs,
    IronBoots,
}

impl Block {
    pub const EQUIPMENT_COUNT: usize = 5;
    pub fn tool_index(self) -> Option<usize> {
        (self as usize)
            .checked_sub(Self::Pickaxe as usize)
            .filter(|&i| i < Self::EQUIPMENT_COUNT)
    }
    pub fn garment(self) -> Option<(crate::game::Layer, usize)> {
        let n = (self as usize).checked_sub(Self::Cap as usize)?;
        Some((crate::game::Layer::ALL[n / 4], n % 4))
    }
    pub fn stackable(self) -> bool {
        (self as usize) < Self::Pickaxe as usize
    }
    pub const ALL: [Self; 58] = [
        Self::Grass,
        Self::Dirt,
        Self::Stone,
        Self::Wood,
        Self::Leaves,
        Self::Planks,
        Self::Bricks,
        Self::Chest,
        Self::Stick,
        Self::Pebble,
        Self::Tuft,
        Self::Birch,
        Self::Spruce,
        Self::BirchLeaves,
        Self::SpruceLeaves,
        Self::OakSapling,
        Self::BirchSapling,
        Self::SpruceSapling,
        Self::FallenX,
        Self::FallenZ,
        Self::Bark,
        Self::Rope,
        Self::PickHead,
        Self::AxeHead,
        Self::SpadeHead,
        Self::SwordBlade,
        Self::KnifeBlade,
        Self::Sand,
        Self::Sandstone,
        Self::Snow,
        Self::Poppy,
        Self::Daisy,
        Self::Cornflower,
        Self::Fern,
        Self::Reed,
        Self::Bush,
        Self::RaspberryBush,
        Self::BlueberryBush,
        Self::Mushroom,
        Self::Raspberry,
        Self::Blueberry,
        Self::Pickaxe,
        Self::Axe,
        Self::Shovel,
        Self::Sword,
        Self::Dagger,
        Self::Cap,
        Self::Tunic,
        Self::Trousers,
        Self::Sandals,
        Self::WoodHelm,
        Self::WoodChest,
        Self::WoodLegs,
        Self::WoodBoots,
        Self::IronHelm,
        Self::IronChest,
        Self::IronLegs,
        Self::IronBoots,
    ];
    pub fn placeable(self) -> bool {
        (self as usize) <= Self::Chest as usize
            || matches!(self, Self::Sand | Self::Snow | Self::Sandstone)
            || self.log()
            || self.leaf()
            || self.fallen()
    }
    pub fn log(self) -> bool {
        matches!(self, Self::Wood | Self::Birch | Self::Spruce)
    }
    pub fn leaf(self) -> bool {
        matches!(self, Self::Leaves | Self::BirchLeaves | Self::SpruceLeaves)
    }
    pub fn fallen(self) -> bool {
        matches!(self, Self::FallenX | Self::FallenZ)
    }
    pub fn sapling(self) -> bool {
        matches!(
            self,
            Self::OakSapling | Self::BirchSapling | Self::SpruceSapling
        )
    }
    pub fn catalog(self) -> bool {
        self.placeable() || self.gather() || self.food()
    }
    pub fn gather(self) -> bool {
        self.sapling() || self.flora() || matches!(self, Self::Stick | Self::Pebble | Self::Tuft)
    }
    pub fn flora(self) -> bool {
        matches!(
            self,
            Self::Poppy
                | Self::Daisy
                | Self::Cornflower
                | Self::Fern
                | Self::Reed
                | Self::Bush
                | Self::RaspberryBush
                | Self::BlueberryBush
                | Self::Mushroom
        )
    }
    pub fn fruit(self) -> Option<Block> {
        match self {
            Self::RaspberryBush => Some(Self::Raspberry),
            Self::BlueberryBush => Some(Self::Blueberry),
            _ => None,
        }
    }
    pub fn food(self) -> bool {
        matches!(self, Self::Blueberry | Self::Raspberry)
    }
    fn bounds(self) -> Vec3 {
        match self {
            Self::Reed => Vec3::new(0.85, 1., 0.85),
            Self::Mushroom => Vec3::new(0.48, 0.42, 0.48),
            Self::Daisy | Self::Poppy | Self::Cornflower => Vec3::new(0.55, 0.67, 0.55),
            Self::Fern => Vec3::new(0.85, 0.78, 0.85),
            Self::Stick => Vec3::new(1., 0.06, 1.),
            Self::Pebble => Vec3::new(13. / 32., 6. / 32., 13. / 32.),
            b if b.sapling() => Vec3::new(0.78, 0.9, 0.78),
            Self::Tuft => Vec3::new(0.76, 0.58, 0.76),
            _ => Vec3::ONE,
        }
    }

    pub fn name_key(self) -> &'static str {
        match self {
            Self::Sand => "item.sand",
            Self::Sandstone => "item.sandstone",
            Self::Snow => "item.snow",
            Self::Poppy => "item.poppy",
            Self::Daisy => "item.daisy",
            Self::Cornflower => "item.cornflower",
            Self::Fern => "item.fern",
            Self::Reed => "item.reed",
            Self::Bush => "item.bush",
            Self::RaspberryBush => "item.raspberry_bush",
            Self::BlueberryBush => "item.blueberry_bush",
            Self::Mushroom => "item.mushroom",
            Self::Raspberry => "item.raspberry",
            Self::Blueberry => "item.blueberry",
            Self::Grass => "item.grass",
            Self::Dirt => "item.dirt",
            Self::Stone => "item.stone",
            Self::Wood => "item.wood",
            Self::Leaves => "item.leaves",
            Self::Planks => "item.planks",
            Self::Bricks => "item.bricks",
            Self::Chest => "item.chest",
            Self::Stick => "item.stick",
            Self::Pebble => "item.pebble",
            Self::Tuft => "item.tuft",
            Self::Birch => "item.birch",
            Self::Spruce => "item.spruce",
            Self::BirchLeaves => "item.birch_leaves",
            Self::SpruceLeaves => "item.spruce_leaves",
            Self::OakSapling => "item.oak_sapling",
            Self::BirchSapling => "item.birch_sapling",
            Self::SpruceSapling => "item.spruce_sapling",
            Self::FallenX => "item.fallen_x",
            Self::FallenZ => "item.fallen_z",
            Self::Bark => "item.bark",
            Self::Rope => "item.rope",
            Self::PickHead => "item.pick_head",
            Self::AxeHead => "item.axe_head",
            Self::SpadeHead => "item.spade_head",
            Self::SwordBlade => "item.sword_blade",
            Self::KnifeBlade => "item.knife_blade",
            Self::Cap => "gear.hat",
            Self::Tunic => "gear.shirt",
            Self::Trousers => "gear.pants",
            Self::Sandals => "gear.shoes",
            Self::WoodHelm => "gear.wood_helm",
            Self::WoodChest => "gear.wood_chest",
            Self::WoodLegs => "gear.wood_legs",
            Self::WoodBoots => "gear.wood_boots",
            Self::IronHelm => "gear.iron_helm",
            Self::IronChest => "gear.iron_chest",
            Self::IronLegs => "gear.iron_legs",
            Self::IronBoots => "gear.iron_boots",
            tool => crate::game::tool(tool.tool_index().unwrap()).key.as_str(),
        }
    }
    pub(crate) fn tile(self, normal: IVec3) -> Tile {
        match self {
            Self::Grass if normal == IVec3::Y => Tile::GrassTop,
            Self::Grass if normal == IVec3::NEG_Y => Tile::Dirt,
            Self::Grass => Tile::GrassSide,
            Self::Sand => Tile::Sand,
            Self::Sandstone => Tile::Sandstone,
            Self::Snow => Tile::Snow,
            Self::Poppy => Tile::Poppy,
            Self::Daisy => Tile::Daisy,
            Self::Cornflower => Tile::Cornflower,
            Self::Fern => Tile::Fern,
            Self::Reed => Tile::Reed,
            Self::Bush => Tile::Bush,
            Self::RaspberryBush => Tile::RaspberryBush,
            Self::BlueberryBush => Tile::BlueberryBush,
            Self::Mushroom => Tile::Mushroom,
            Self::Raspberry => Tile::Raspberry,
            Self::Blueberry => Tile::Blueberry,
            Self::Dirt => Tile::Dirt,
            Self::Stone => Tile::Stone,
            Self::Wood if normal.y != 0 => Tile::LogTop,
            Self::Wood => Tile::LogSide,
            Self::Leaves => Tile::Leaves,
            Self::Planks => Tile::Planks,
            Self::Bricks => Tile::Bricks,
            Self::Chest if normal.y != 0 => Tile::Planks,
            Self::Chest => Tile::Chest,
            Self::Stick => Tile::Stick,
            Self::Pebble => Tile::Pebble,
            Self::Tuft => Tile::Tuft,
            Self::Birch | Self::Spruce if normal.y != 0 => Tile::LogTop,
            Self::FallenX if normal.x != 0 => Tile::LogTop,
            Self::FallenZ if normal.z != 0 => Tile::LogTop,
            Self::FallenX | Self::FallenZ => Tile::LogSide,
            Self::Birch => Tile::Birch,
            Self::Spruce => Tile::Spruce,
            Self::BirchLeaves => Tile::BirchLeaves,
            Self::SpruceLeaves => Tile::SpruceLeaves,
            Self::OakSapling => Tile::OakSapling,
            Self::BirchSapling => Tile::BirchSapling,
            Self::SpruceSapling => Tile::SpruceSapling,
            Self::Bark => Tile::Bark,
            Self::Rope => Tile::Rope,
            Self::PickHead => Tile::PickHead,
            Self::AxeHead => Tile::AxeHead,
            Self::SpadeHead => Tile::SpadeHead,
            Self::SwordBlade => Tile::SwordBlade,
            Self::KnifeBlade => Tile::KnifeBlade,
            b if b.garment().is_some() => crate::textures::WEAR[b as usize - Self::Cap as usize],
            tool => crate::game::tool(tool.tool_index().unwrap())
                .head
                .tile(normal),
        }
    }
}

#[derive(Resource, Default)]
pub struct World {
    pub settings: Settings,
    seed: Option<u32>,
    pub(crate) biomes: bool,
    // Only edited columns persist, including explicit air in excavations.
    pub edits: HashMap<IVec2, std::collections::BTreeMap<i32, Option<Block>>>,
    pub dirty: HashSet<IVec2>,
    pub map_dirty: HashSet<IVec2>,
    pub forest: Forest,
    pub depleted: HashSet<IVec3>,
}

pub fn chunk_of(p: IVec3) -> IVec2 {
    p.xz().div_euclid(IVec2::splat(CHUNK))
}

#[derive(Default)]
struct Column {
    rocky: bool,
    biome: Biome,
    height: Option<i32>,
    features: Vec<(i32, Block)>,
}
impl Column {
    fn block(&self, y: i32) -> Option<Block> {
        if let Some(h) = self.height
            && y <= h
        {
            return Some(if self.biome.sandy() && y >= h - 2 {
                Block::Sand
            } else if self.biome.sandy() && y >= h - 5 {
                Block::Sandstone
            } else if self.biome == Biome::Peaks && y == h {
                Block::Snow
            } else if self.rocky {
                Block::Stone
            } else if y == h {
                Block::Grass
            } else if y >= h - 3 {
                Block::Dirt
            } else {
                Block::Stone
            });
        }
        self.features
            .iter()
            .find(|(level, _)| *level == y)
            .map(|t| t.1)
    }
}

fn hash(seed: u32, x: i32, z: i32) -> u32 {
    let mut v = seed ^ (x as u32).wrapping_mul(0x9e3779b9) ^ (z as u32).wrapping_mul(0x85ebca6b);
    v = (v ^ (v >> 16)).wrapping_mul(0x7feb352d);
    v = (v ^ (v >> 15)).wrapping_mul(0x846ca68b);
    v ^ (v >> 16)
}
// Cache only generated terrain. Each worker has a bounded, direct-mapped table;
// the key includes generation settings, so switching worlds needs no flush.
struct CachedColumn {
    biomes: bool,
    seed: u32,
    settings: Settings,
    pos: IVec2,
    column: Column,
}

// Adjacent chunk meshes overlap. Cache their shared terrain columns and tree roots
// per worker to avoid repeating procedural-noise work without locks or unbounded memory.
const GROUND_SIDE: usize = 32;
const GROUND_SIZE: usize = GROUND_SIDE * GROUND_SIDE;
const TREE_SIZE: usize = 128;
struct CachedGround {
    biomes: bool,
    seed: u32,
    settings: Settings,
    pos: IVec2,
    height: i32,
    rocky: bool,
    biome: Biome,
}
struct CachedTree {
    biomes: bool,
    seed: u32,
    settings: Settings,
    pos: IVec2,
    tree: Option<(i32, u32)>,
}
// Every position in a contiguous 32x32 window has its own slot.
fn ground_index(pos: IVec2) -> usize {
    (pos.x as usize % GROUND_SIDE) + (pos.y as usize % GROUND_SIDE) * GROUND_SIDE
}
struct NoiseCell {
    key: (u32, i32, IVec2),
    values: [f32; 4],
}
thread_local! {
    // Consecutive columns usually share all four lattice values for a scale.
    static NOISE_CELLS: std::cell::RefCell<[Option<NoiseCell>;16]> = const {
        std::cell::RefCell::new([const {None};16])
    };
    static COLUMNS: std::cell::RefCell<[Option<CachedColumn>;256]> = const {
        std::cell::RefCell::new([const {None};256])
    };
    static GROUND_COLUMNS: std::cell::RefCell<[Option<CachedGround>;GROUND_SIZE]> = const {
        std::cell::RefCell::new([const {None};GROUND_SIZE])
    };
    static TREE_ROOTS: std::cell::RefCell<[Option<CachedTree>;TREE_SIZE]> = const {
        std::cell::RefCell::new([const {None};TREE_SIZE])
    };
}
impl World {
    // Only natural, never player-placed deep stone yields a nugget.
    pub fn has_iron(&self, p: IVec3) -> bool {
        p.y <= -5
            && !self.depleted.contains(&p)
            && !self
                .edits
                .get(&p.xz())
                .is_some_and(|c| c.contains_key(&p.y))
            && self
                .seed
                .is_some_and(|seed| hash(seed ^ (p.y as u32), p.x, p.z).is_multiple_of(3))
    }

    pub fn generate(seed: u32, settings: Settings) -> Self {
        assert!(settings.valid());
        Self {
            seed: Some(seed),
            biomes: true,
            settings,
            ..default()
        }
    }
    // Periodic value noise: an integer number of cells spans each axis, even for partial chunks.
    fn noise(&self, seed: u32, p: IVec2, scale: i32, salt: u32) -> f32 {
        let width = self.settings.radius * 2;

        let n = (width / scale).max(2);
        let q = (p + IVec2::splat(self.settings.radius)).as_vec2() * (n as f32 / width as f32);
        let cell = q.floor().as_ivec2();
        let f = q.fract();
        let t = f * f * (Vec2::splat(3.) - 2. * f);
        let val = |x: i32, z: i32| {
            hash(seed ^ salt, (cell.x + x) % n, (cell.y + z) % n) as f32 / u32::MAX as f32 * 2. - 1.
        };
        let key = (seed ^ salt, n, cell);
        let [a, b, c, d] = NOISE_CELLS.with_borrow_mut(|cells| {
            let slot = &mut cells[salt as usize % 16];
            if let Some(hit) = slot
                && hit.key == key
            {
                return hit.values;
            }
            let values = [val(0, 0), val(1, 0), val(0, 1), val(1, 1)];
            *slot = Some(NoiseCell { key, values });
            values
        });
        a.lerp(b, t.x).lerp(c.lerp(d, t.x), t.y)
    }
    fn height(&self, seed: u32, p: IVec2) -> i32 {
        let noise = |size, salt| self.noise(seed, p, size, salt);
        let land = noise(96, 123);
        if self.biomes {
            return self.landform(seed, p, land).0;
        }
        let ridges = land.max(0.).powi(2);
        let folds = noise(28, 456);
        let erosion = noise(10, 789);
        let valley = (1. - land.abs() * 4.).max(0.);
        SEA + (land * 4.
            + folds * (1.55 + 5. * ridges)
            + erosion * (0.46 + 1.4 * ridges)
            + ridges * 29.
            - valley * 2.)
            .round() as i32
    }
    fn column(&self, p: IVec2) -> Column {
        let mut c = self.landscape(p);
        if let Some(seed) = self.seed {
            self.scatter(&mut c, seed, p);
        }
        c
    }
    // A map sample includes trees but never non-solid flowers or pickups.
    fn landscape(&self, p: IVec2) -> Column {
        let Some(seed) = self.seed else {
            return Column::default();
        };
        let mut c = self.cached_ground(seed, p);
        for dx in -REACH..=REACH {
            for dz in -REACH..=REACH {
                if !in_crown(dx, dz) {
                    continue;
                }
                if let Some(h) = self.tree(seed, p + IVec2::new(dx, dz)) {
                    Self::grow(&mut c, h, -dx, -dz);
                }
            }
        }
        c
    }
    fn ground(&self, seed: u32, p: IVec2) -> Column {
        if self.biomes {
            let (h, biome) = self.landform(seed, p, self.noise(seed, p, 96, 123));
            return Column {
                height: Some(h),
                biome,
                rocky: biome == Biome::Peaks,
                ..default()
            };
        }
        let h = self.height(seed, p);
        Column {
            biome: Biome::Legacy,
            rocky: h > 16
                && p.abs().max_element() > 5
                && h > 20 + (self.noise(seed, p, 7, 991) * 5.) as i32,
            height: Some(h),
            features: Vec::new(),
        }
    }
    fn cached_ground(&self, seed: u32, p: IVec2) -> Column {
        let index = ground_index(p);
        GROUND_COLUMNS.with_borrow_mut(|table| {
            let slot = &mut table[index];
            if let Some(entry) = slot
                && entry.biomes == self.biomes
                && entry.seed == seed
                && entry.settings == self.settings
                && entry.pos == p
            {
                return Column {
                    height: Some(entry.height),
                    rocky: entry.rocky,
                    biome: entry.biome,
                    ..default()
                };
            }
            let column = self.ground(seed, p);
            *slot = Some(CachedGround {
                biomes: self.biomes,
                biome: column.biome,
                seed,
                settings: self.settings,
                pos: p,
                height: column.height.expect("generated ground has a height"),
                rocky: column.rocky,
            });
            column
        })
    }
    fn tree(&self, seed: u32, q: IVec2) -> Option<(i32, u32)> {
        let root = self.settings.canonical(IVec3::new(q.x, 0, q.y))?.xz();
        let spacing = 22;
        let roll = hash(seed ^ 9845, root.x, root.y);
        if !roll.is_multiple_of(spacing) || root.abs().max_element() < 5 {
            return None;
        }
        let index = (roll / spacing) as usize % TREE_SIZE;
        TREE_ROOTS.with_borrow_mut(|table| {
            let slot = &mut table[index];
            if let Some(entry) = slot
                && entry.biomes == self.biomes
                && entry.seed == seed
                && entry.settings == self.settings
                && entry.pos == root
            {
                return entry.tree;
            }
            let tree = self.tree_candidate(seed, root);
            *slot = Some(CachedTree {
                biomes: self.biomes,
                seed,
                settings: self.settings,
                pos: root,
                tree,
            });
            tree
        })
    }
    fn tree_candidate(&self, seed: u32, root: IVec2) -> Option<(i32, u32)> {
        let variant = hash(seed ^ 521, root.x, root.y);

        let ground = self.cached_ground(seed, root);
        let density = match ground.biome {
            Biome::Legacy => (0.53 + self.noise(seed, root, 38, 772) * 1.25).clamp(0.045, 0.98),
            Biome::Meadow => 0.045,
            Biome::Grove => 0.64,
            Biome::Forest | Biome::Taiga => 0.89,
            _ => return None,
        };
        if (variant & 255) as f32 >= density * 256. {
            return None;
        }
        let h = ground.height.unwrap();
        if h >= 19 || ground.rocky {
            return None;
        }
        let v = variant >> 8;
        if v.is_multiple_of(9) {
            let axis = if v & 16 == 0 { IVec2::X } else { IVec2::Y };
            if (-2..=2).all(|i| {
                let q = root + axis * i;
                self.settings
                    .canonical(IVec3::new(q.x, 0, q.y))
                    .is_some_and(|p| self.height(seed, p.xz()) == h)
            }) {
                return Some((h, v | FALLEN));
            }
        }
        // Reserve a small gap around each trunk, also across the wrap seam.
        for x in -1..=1 {
            for z in -1..=1 {
                if let Some(q) = self
                    .settings
                    .canonical(IVec3::new(root.x + x, 0, root.y + z))
                {
                    let other = hash(seed ^ 9845, q.x, q.z);
                    if other.is_multiple_of(22) && other < hash(seed ^ 9845, root.x, root.y) {
                        return None;
                    }
                }
            }
        }
        let climate = self.noise(seed, root, 46, 903);
        let species = if ground.biome == Biome::Grove {
            1
        } else if ground.biome == Biome::Taiga || h > 10 || climate < -0.24 {
            2
        } else if climate > 0.34 {
            1
        } else {
            match v % 10 {
                0 => 2,
                1..=3 => 1,
                _ => 0,
            }
        };
        Some((h, v | species << 24))
    }
    fn grow(c: &mut Column, (h, variant): (i32, u32), dx: i32, dz: i32) {
        forest_column(c, h, variant, dx, dz, false);
    }
    fn scatter(&self, c: &mut Column, seed: u32, p: IVec2) {
        let y = c.height.unwrap() + 1;
        if c.block(y).is_none() {
            if self.biomes && p.abs().max_element() > 3 {
                if let Some(b) = self.vegetation(seed, p, c) {
                    c.features.push((y, b));
                }
                return;
            }
            // One complete starter set on either side of the spawn clearing.
            let find = match (p.x.abs(), p.y) {
                (0, 0) => None,
                (1, -1) => Some(Block::Stick),
                (2, -1..=0) => Some(Block::Pebble),
                (1..=3, -2) => Some(Block::Tuft),
                _ => {
                    let roll = hash(seed ^ 0x3d87, p.x, p.y) % 128;
                    if c.rocky {
                        (roll < 6).then_some(Block::Pebble)
                    } else if roll < 2 {
                        Some(Block::Pebble)
                    } else if roll < 5 || (roll < 15 && !c.features.is_empty()) {
                        Some(Block::Stick)
                    } else if (16..48).contains(&roll)
                        && ((roll - 16) as f32) < 12. + self.noise(seed, p, 7, 151) * 28.
                    {
                        Some(Block::Tuft)
                    } else {
                        None
                    }
                }
            };
            if let Some(b) = find {
                c.features.push((y, b));
            }
        }
    }
    /// Highest solid surface, including trees, excavations and placed blocks.
    pub fn map_surface(&self, pos: IVec2) -> Option<(i32, Block, Biome)> {
        let p = self.settings.canonical(IVec3::new(pos.x, 0, pos.y))?.xz();
        let col = self.landscape(p);
        let edits = self.edits.get(&p);
        let ceiling = col
            .height
            .into_iter()
            .chain(col.features.iter().map(|t| t.0))
            .chain(edits.and_then(|e| e.keys().next_back().copied()))
            .max()?;
        for y in (MIN_Y..=ceiling).rev() {
            if let Some(b) = edits
                .and_then(|e| e.get(&y))
                .copied()
                .unwrap_or_else(|| col.block(y))
                && b.placeable()
            {
                return Some((y, b, col.biome));
            }
        }
        None
    }
    pub fn spawn(&self) -> Vec3 {
        // Empty sky above the spawn column cannot contain a landing surface.
        let column = self.column(IVec2::ZERO);
        let ceiling = column
            .height
            .into_iter()
            .chain(column.features.iter().map(|t| t.0))
            .chain(
                self.edits
                    .get(&IVec2::ZERO)
                    .and_then(|e| e.keys().next_back().copied()),
            )
            .max()
            .unwrap_or(SEA)
            .min(MAX_Y);
        let top = (MIN_Y..=ceiling)
            .rev()
            .find(|&y| self.solid(IVec3::new(0, y, 0)))
            .unwrap_or(SEA);
        Vec3::new(0.5, top as f32 + 2.65, 0.5)
    }
    pub fn block(&self, p: IVec3) -> Option<Block> {
        if !(MIN_Y..=MAX_Y).contains(&p.y) {
            return None;
        }
        let p = self.settings.canonical(p)?;
        if let Some(b) = self.edits.get(&p.xz()).and_then(|col| col.get(&p.y)) {
            return *b;
        }
        let seed = self.seed?;
        let pos = p.xz();
        let index = ((pos.x & 15) | ((pos.y & 15) << 4)) as usize;
        COLUMNS.with_borrow_mut(|table| {
            let slot = &mut table[index];
            if let Some(entry) = slot
                && entry.biomes == self.biomes
                && entry.seed == seed
                && entry.settings == self.settings
                && entry.pos == pos
            {
                return entry.column.block(p.y);
            }
            let column = self.column(pos);
            let result = column.block(p.y);
            *slot = Some(CachedColumn {
                biomes: self.biomes,
                seed,
                settings: self.settings,
                pos,
                column,
            });
            result
        })
    }
    pub fn solid(&self, p: IVec3) -> bool {
        self.block(p).is_some_and(Block::placeable)
    }
    pub fn editable(&self, p: IVec3) -> bool {
        (MIN_Y + 1..=MAX_Y).contains(&p.y) && self.settings.canonical(p).is_some()
    }
    pub fn set(&mut self, p: IVec3, block: Option<Block>) {
        self.set_block(p, block, true);
    }
    fn set_block(&mut self, p: IVec3, block: Option<Block>, prune_twigs: bool) {
        if !self.editable(p) {
            return;
        }
        let p = self.settings.canonical(p).unwrap();
        if block.is_none() && self.block(p + IVec3::Y).is_some_and(Block::gather) {
            self.set(p + IVec3::Y, None);
        }
        if block.is_none() && self.has_iron(p) && self.block(p) == Some(Block::Stone) {
            self.depleted.insert(p);
        }
        // A log or leaf replaced by a builder is no longer part of a wild tree.
        let prune = prune_twigs && block.is_none() && self.block(p).is_some_and(Block::log);
        self.map_dirty.insert(p.xz());
        self.forest.forget(p);
        if !block.is_some_and(|b| b.log() || b.leaf() || b.gather())
            && self.column(p.xz()).block(p.y) == block
        {
            if let Some(col) = self.edits.get_mut(&p.xz()) {
                col.remove(&p.y);
                if col.is_empty() {
                    self.edits.remove(&p.xz());
                }
            }
        } else {
            self.edits.entry(p.xz()).or_default().insert(p.y, block);
        }
        if prune {
            self.prune_twigs(p);
        }
        for dx in -1..=1 {
            for dz in -1..=1 {
                if let Some(q) = self.settings.canonical(p + IVec3::new(dx, 0, dz)) {
                    self.dirty.insert(chunk_of(q));
                }
            }
        }
    }
    fn stick_axes(&self, cell: IVec3) -> (Vec3, Vec3) {
        let p = self.settings.canonical(cell).unwrap_or(cell);
        match hash(self.seed.unwrap_or_default(), p.x, p.z) & 3 {
            0 => (Vec3::NEG_Z, Vec3::X),
            1 => (Vec3::X, Vec3::Z),
            2 => (Vec3::Z, Vec3::NEG_X),
            _ => (Vec3::NEG_X, Vec3::NEG_Z),
        }
    }
    fn stick_hit(&self, cell: IVec3, origin: Vec3, dir: Vec3, near: f32, far: f32) -> bool {
        static MASK: std::sync::OnceLock<[u32; 32]> = std::sync::OnceLock::new();
        let rows = MASK.get_or_init(|| {
            let mut rows = [0u32; 32];
            let path = crate::paths::assets().join("textures/blocks/stick.png");
            let Some(image) = crate::paths::read_limited(&path, 4194304)
                .ok()
                .and_then(|b| crate::textures::png(&b, 512, 512).ok())
            else {
                return [u32::MAX; 32];
            };
            for (x, y, pixel) in image
                .resize_exact(32, 32, image::imageops::FilterType::Nearest)
                .to_rgba8()
                .enumerate_pixels()
            {
                if pixel[3] >= 128 {
                    let bit = 1u32 << x;
                    for row in &mut rows[y.saturating_sub(2) as usize..=(y + 2).min(31) as usize] {
                        *row |= bit | bit << 1 | bit >> 1 | bit << 2 | bit >> 2;
                    }
                }
            }
            rows
        });
        let (up, across) = self.stick_axes(cell);
        let steps = ((far - near) * 64.).ceil().max(1.) as usize;
        (0..=steps).any(|i| {
            let q = origin - cell.as_vec3() - Vec3::splat(0.5)
                + dir * (near + (far - near) * i as f32 / steps as f32);
            let x = ((q.dot(across) + 0.5) * 32.).clamp(0., 31.) as usize;
            let y = ((0.5 - q.dot(up)) * 32.).clamp(0., 31.) as usize;
            rows[y] & (1 << x) != 0
        })
    }
    /// Grid traversal: returns the first solid voxel and the preceding empty voxel.
    pub fn raycast(&self, origin: Vec3, direction: Vec3, reach: f32) -> Option<(IVec3, IVec3)> {
        if !direction.is_finite() || direction.length_squared() < 0.00001 {
            return None;
        }
        let dir = direction.normalize();
        let mut cell = origin.floor().as_ivec3();
        let step = dir.signum().as_ivec3();
        let delta = Vec3::new(
            if dir.x == 0.0 {
                f32::INFINITY
            } else {
                1.0 / dir.x.abs()
            },
            if dir.y == 0.0 {
                f32::INFINITY
            } else {
                1.0 / dir.y.abs()
            },
            if dir.z == 0.0 {
                f32::INFINITY
            } else {
                1.0 / dir.z.abs()
            },
        );
        let mut next = Vec3::ZERO;
        for axis in 0..3 {
            next[axis] = if dir[axis] == 0.0 {
                f32::INFINITY
            } else {
                ((cell[axis] as f32 + if dir[axis] > 0.0 { 1.0 } else { 0.0 }) - origin[axis])
                    / dir[axis]
            };
        }
        let mut previous = cell;
        loop {
            if let Some(b) = self.block(cell)
                && (b.placeable() || {
                    let size = match b {
                        Block::Pebble => b.bounds() + Vec3::new(0.12, 0.05, 0.12),
                        Block::Tuft => Vec3::new(0.84, 0.60, 0.84),
                        _ => b.bounds(),
                    };
                    let base = cell.as_vec3() + (Vec3::ONE - size) * Vec3::new(0.5, 0., 0.5);
                    let mut near = 0.0_f32;
                    let mut far = reach;
                    for i in 0..3 {
                        let d = base[i] - origin[i];
                        if dir[i] == 0. {
                            if d > 0. || d + size[i] < 0. {
                                far = -1.;
                            }
                            continue;
                        }
                        let (a, b) = (d / dir[i], (d + size[i]) / dir[i]);
                        near = near.max(a.min(b));
                        far = far.min(a.max(b));
                    }
                    near <= far
                        && (b != Block::Stick || self.stick_hit(cell, origin, dir, near, far))
                })
            {
                return Some((cell, previous));
            }
            let axis = if next.x <= next.y && next.x <= next.z {
                0
            } else if next.y <= next.z {
                1
            } else {
                2
            };
            if next[axis] > reach {
                return None;
            }
            previous = cell;
            cell[axis] += step[axis];
            next[axis] += delta[axis];
        }
    }
}
#[cfg(test)]
mod tests;
#[test]
#[ignore = "manual timing; run with --ignored --nocapture"]
fn compare_sizes() {
    fn run<const N: i32>(seed: u32) -> (usize, u128, u128) {
        let mut world = World::generate(
            seed,
            Settings {
                radius: 10000,
                wrap: true,
            },
        );
        let mut count = 0;
        let t = std::time::Instant::now();
        for x in -64 / N..64 / N {
            for z in -64 / N..64 / N {
                count += std::hint::black_box(world.mesh_with_side::<N>(IVec2::new(x, z)))
                    .count_vertices();
            }
        }
        let full = t.elapsed().as_micros();
        let t = std::time::Instant::now();
        for i in 0..48 {
            let p = IVec3::new(i * 37 % 120 - 60, -16, i * 19 % 120 - 60);
            world.set(p, None);
            let mut keys = std::collections::HashSet::new();
            for x in -1..=1 {
                for z in -1..=1 {
                    keys.insert((p.xz() + IVec2::new(x, z)).div_euclid(IVec2::splat(N)));
                }
            }
            for k in keys {
                std::hint::black_box(world.mesh_with_side::<N>(k));
            }
            world.set(p, Some(Block::Stone));
        }
        (count, full, t.elapsed().as_micros() / 48)
    }
    println!("seed vertices full16_us full32_us edit16_us edit32_us");
    for i in 0..12 {
        let seed = [123, 456, 789][i % 3];
        let (a, b) = if i % 2 == 0 {
            (run::<16>(seed), run::<32>(seed))
        } else {
            let b = run::<32>(seed);
            (run::<16>(seed), b)
        };
        assert_eq!(a.0, b.0);
        println!("sample {} {} {} {} {} {}", seed, a.0, a.1, b.1, a.2, b.2);
    }
}
