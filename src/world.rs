use crate::textures::Tile;
mod biomes;
mod caves;
pub(crate) mod fire;
mod hit;
mod mesh;
pub(crate) use hit::Hitbox;
pub(crate) use mesh::TerrainLayers;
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
const STICK_HEIGHT: f32 = 0.025;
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
    Flint,
    Branch,
    Granite,
    Basalt,
    Limestone,
    Slate,
    Waterweed,
    Heather,
    Edelweiss,
    RawMeat,
    Hide,
    Bone,
    Fur,
    Tusk,
    Horn,
    RawFish,
    Scales,
    FoxMeat,
    BoarMeat,
    HareMeat,
    ChamoisMeat,
    Venison,
    FoxPelt,
    HarePelt,
    BoarHide,
    DeerHide,
    ChamoisHide,
    Antler,
    RawPerch,
    RawHerring,
    PheasantMeat,
    Feather,
    Hearth,
    Roast,
    GrilledFish,
    TrailMeal,
    Waterskin,
    FullWaterskin,
    ToolBench,
    WolfPelt,
    WolfMeat,
    BearHide,
    BearMeat,
    Armorer,
    Campfire,
    Bedrock,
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
    LeatherHood,
    LeatherVest,
    LeatherLegs,
    LeatherBoots,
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
        (self as usize) < Self::Bedrock as usize
    }
    pub const ALL: [Self; Self::LeatherBoots as usize + 1] = [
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
        Self::Flint,
        Self::Branch,
        Self::Granite,
        Self::Basalt,
        Self::Limestone,
        Self::Slate,
        Self::Waterweed,
        Self::Heather,
        Self::Edelweiss,
        Self::RawMeat,
        Self::Hide,
        Self::Bone,
        Self::Fur,
        Self::Tusk,
        Self::Horn,
        Self::RawFish,
        Self::Scales,
        Self::FoxMeat,
        Self::BoarMeat,
        Self::HareMeat,
        Self::ChamoisMeat,
        Self::Venison,
        Self::FoxPelt,
        Self::HarePelt,
        Self::BoarHide,
        Self::DeerHide,
        Self::ChamoisHide,
        Self::Antler,
        Self::RawPerch,
        Self::RawHerring,
        Self::PheasantMeat,
        Self::Feather,
        Self::Hearth,
        Self::Roast,
        Self::GrilledFish,
        Self::TrailMeal,
        Self::Waterskin,
        Self::FullWaterskin,
        Self::ToolBench,
        Self::WolfPelt,
        Self::WolfMeat,
        Self::BearHide,
        Self::BearMeat,
        Self::Armorer,
        Self::Campfire,
        Self::Bedrock,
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
        Self::LeatherHood,
        Self::LeatherVest,
        Self::LeatherLegs,
        Self::LeatherBoots,
    ];
    pub fn rock(self) -> bool {
        matches!(
            self,
            Self::Stone | Self::Granite | Self::Basalt | Self::Limestone | Self::Slate
        )
    }
    /// Includes terrain that stops movement and rays but cannot be built.
    pub fn solid(self) -> bool {
        self == Self::Bedrock || self.placeable()
    }
    pub fn placeable(self) -> bool {
        (self as usize) <= Self::Chest as usize
            || self.rock()
            || matches!(
                self,
                Self::Sand
                    | Self::Snow
                    | Self::Sandstone
                    | Self::Hearth
                    | Self::Campfire
                    | Self::ToolBench
                    | Self::Armorer
            )
            || self.log()
            || self.leaf()
            || self.fallen()
    }
    pub fn fire(self) -> bool {
        matches!(self, Self::Campfire | Self::Hearth)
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
        self.placeable() || self.gather() || self.food() || self.waterskin()
    }
    pub fn gather(self) -> bool {
        self.sapling()
            || self.flora()
            || matches!(self, Self::Stick | Self::Pebble | Self::Flint | Self::Tuft)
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
                | Self::Heather
                | Self::Waterweed
                | Self::Edelweiss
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
        matches!(
            self,
            Self::Blueberry | Self::Raspberry | Self::Roast | Self::GrilledFish | Self::TrailMeal
        )
    }
    pub fn waterskin(self) -> bool {
        matches!(self, Self::Waterskin | Self::FullWaterskin)
    }
    pub(crate) fn bounds(self) -> Vec3 {
        let size = match self {
            Self::Heather => Vec3::new(0.82, 0.68, 0.82),
            Self::Edelweiss => Vec3::new(0.5, 0.5, 0.5),
            Self::Waterweed => Vec3::new(0.78, 0.90, 0.78),
            Self::Reed => Vec3::new(0.85, 1., 0.85),
            Self::Mushroom => Vec3::new(0.48, 0.42, 0.48),
            Self::Daisy | Self::Poppy | Self::Cornflower => Vec3::new(0.55, 0.67, 0.55),
            Self::Fern => Vec3::new(0.85, 0.78, 0.85),
            Self::Stick => Vec3::new(1., 0.06, 1.),
            Self::Flint => Vec3::new(11. / 32., 5. / 32., 9. / 32.),
            Self::Pebble => Vec3::new(13. / 32., 6. / 32., 13. / 32.),
            b if b.sapling() => Vec3::new(0.78, 0.9, 0.78),
            Self::Tuft => Vec3::new(0.76, 0.58, 0.76),
            _ => Vec3::ONE,
        };
        // A plant's two quads span the diagonals of its square footprint.
        // Match the visible silhouette and target box to whole sprite texels.
        if self.flora() || self.sapling() || self == Self::Tuft {
            let density = crate::textures::SPRITE as f32;
            let diagonal = density * std::f32::consts::SQRT_2;
            let side = (size.x * diagonal).round() / diagonal;
            Vec3::new(side, (size.y * density).round() / density, side)
        } else {
            size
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
            Self::Granite => "item.granite",
            Self::Basalt => "item.basalt",
            Self::Limestone => "item.limestone",
            Self::Slate => "item.slate",
            Self::Waterweed => "item.waterweed",
            Self::Heather => "item.heather",
            Self::Edelweiss => "item.edelweiss",
            Self::Wood => "item.wood",
            Self::Leaves => "item.leaves",
            Self::Planks => "item.planks",
            Self::Bricks => "item.bricks",
            Self::Chest => "item.chest",
            Self::Stick => "item.stick",
            Self::Pebble => "item.pebble",
            Self::Flint => "item.flint",
            Self::Branch => "item.branch",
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
            Self::RawMeat => "item.raw_meat",
            Self::Hide => "item.hide",
            Self::Bone => "item.bone",
            Self::Fur => "item.fur",
            Self::Tusk => "item.tusk",
            Self::Horn => "item.horn",
            Self::RawFish => "item.raw_fish",
            Self::Scales => "item.scales",
            Self::FoxMeat => "item.fox_meat",
            Self::BoarMeat => "item.boar_meat",
            Self::HareMeat => "item.hare_meat",
            Self::ChamoisMeat => "item.chamois_meat",
            Self::Venison => "item.venison",
            Self::FoxPelt => "item.fox_pelt",
            Self::HarePelt => "item.hare_pelt",
            Self::BoarHide => "item.boar_hide",
            Self::DeerHide => "item.deer_hide",
            Self::ChamoisHide => "item.chamois_hide",
            Self::Antler => "item.antler",
            Self::RawPerch => "item.raw_perch",
            Self::RawHerring => "item.raw_herring",
            Self::PheasantMeat => "item.pheasant_meat",
            Self::Feather => "item.feather",
            Self::WolfPelt => "item.wolf_pelt",
            Self::WolfMeat => "item.wolf_meat",
            Self::BearHide => "item.bear_hide",
            Self::BearMeat => "item.bear_meat",
            Self::Campfire => "item.campfire",
            Self::Hearth => "item.hearth",
            Self::Roast => "item.roast",
            Self::GrilledFish => "item.grilled_fish",
            Self::TrailMeal => "item.trail_meal",
            Self::Waterskin => "item.waterskin",
            Self::FullWaterskin => "item.full_waterskin",
            Self::ToolBench => "item.tool_bench",
            Self::Armorer => "item.armorer",
            Self::Bedrock => "item.bedrock",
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
            Self::LeatherHood => "gear.leather_hood",
            Self::LeatherVest => "gear.leather_vest",
            Self::LeatherLegs => "gear.leather_legs",
            Self::LeatherBoots => "gear.leather_boots",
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
            Self::Granite => Tile::Granite,
            Self::Basalt => Tile::Basalt,
            Self::Limestone => Tile::Limestone,
            Self::Slate => Tile::Slate,
            Self::Waterweed => Tile::Waterweed,
            Self::Heather => Tile::Heather,
            Self::Edelweiss => Tile::Edelweiss,
            Self::Wood if normal.y != 0 => Tile::LogTop,
            Self::Wood => Tile::LogSide,
            Self::Leaves => Tile::Leaves,
            Self::Planks => Tile::Planks,
            Self::Bricks => Tile::Bricks,
            Self::Chest if normal.y != 0 => Tile::Planks,
            Self::Chest => Tile::Chest,
            Self::Stick | Self::Branch => Tile::Stick,
            Self::Flint => Tile::Stone,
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
            Self::RawMeat => Tile::RawMeat,
            Self::Hide => Tile::Hide,
            Self::Bone => Tile::Bone,
            Self::Fur => Tile::Fur,
            Self::Tusk => Tile::Tusk,
            Self::Horn => Tile::Horn,
            Self::RawFish => Tile::RawFish,
            Self::Scales => Tile::Scales,
            Self::FoxMeat => Tile::FoxMeat,
            Self::BoarMeat => Tile::BoarMeat,
            Self::HareMeat => Tile::HareMeat,
            Self::ChamoisMeat => Tile::ChamoisMeat,
            Self::Venison => Tile::Venison,
            Self::FoxPelt => Tile::FoxPelt,
            Self::HarePelt => Tile::HarePelt,
            Self::BoarHide => Tile::BoarHide,
            Self::DeerHide => Tile::DeerHide,
            Self::ChamoisHide => Tile::ChamoisHide,
            Self::Antler => Tile::Antler,
            Self::RawPerch => Tile::RawPerch,
            Self::RawHerring => Tile::RawHerring,
            Self::PheasantMeat => Tile::PheasantMeat,
            Self::Feather => Tile::Feather,
            Self::WolfPelt => Tile::WolfPelt,
            Self::WolfMeat => Tile::WolfMeat,
            Self::BearHide => Tile::BearHide,
            Self::BearMeat => Tile::BearMeat,
            Self::Campfire => Tile::HearthTop,
            Self::Hearth if normal == IVec3::Y => Tile::HearthTop,
            Self::Hearth if normal == IVec3::NEG_Y => Tile::Stone,
            Self::Hearth => Tile::Hearth,
            Self::Roast => Tile::Roast,
            Self::GrilledFish => Tile::GrilledFish,
            Self::TrailMeal => Tile::TrailMeal,
            Self::Waterskin => Tile::Waterskin,
            Self::FullWaterskin => Tile::FullWaterskin,
            Self::ToolBench if normal == IVec3::Y => Tile::ToolBenchTop,
            Self::Armorer if normal == IVec3::Y => Tile::ArmorerTop,
            Self::ToolBench | Self::Armorer if normal == IVec3::NEG_Y => Tile::Planks,
            Self::ToolBench => Tile::ToolBench,
            Self::Armorer => Tile::Armorer,
            Self::Bedrock => Tile::Bedrock,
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

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) enum Generator {
    #[default]
    Legacy,
    Biomes,
    Ranges,
    Highlands,
    BroadOriginal,
    Broad,
    Wild,
}
impl Generator {
    pub(crate) fn ranges(self) -> bool {
        self == Self::Ranges || self.highlands()
    }
    pub(crate) fn highlands(self) -> bool {
        self == Self::Highlands || self.wide_biomes()
    }
    pub(crate) fn wide_biomes(self) -> bool {
        self == Self::BroadOriginal || self.lush_meadows()
    }
    pub(crate) fn lush_meadows(self) -> bool {
        matches!(self, Self::Broad | Self::Wild)
    }
    fn climate_scale(self) -> i32 {
        if self.wide_biomes() { 64 } else { 46 }
    }
}

#[derive(Resource, Default)]
pub struct World {
    pub settings: Settings,
    seed: Option<u32>,
    pub(crate) generator: Generator,
    // Only edited columns persist, including explicit air in excavations.
    pub edits: HashMap<IVec2, std::collections::BTreeMap<i32, Option<Block>>>,
    pub dirty: HashSet<IVec2>,
    pub replica_changes: Option<HashSet<IVec2>>,
    pub map_dirty: HashSet<IVec2>,
    pub forest: Forest,
    pub depleted: HashSet<IVec3>,
}

pub fn chunk_of(p: IVec3) -> IVec2 {
    p.xz().div_euclid(IVec2::splat(CHUNK))
}

#[derive(Clone, Copy)]
struct Strata {
    shift: i16,
    intrusion: f32,
    snow: u8,
}

#[derive(Default)]
struct Column {
    caves: caves::Caves,
    rocky: bool,
    strata: Option<Strata>,
    biome: Biome,
    height: Option<i32>,
    features: Vec<(i32, Block)>,
}
impl Column {
    // Gently folded beds cut across slopes instead of following the surface.
    fn rock_at(&self, y: i32) -> Block {
        let Some(bed) = self.strata else {
            return Block::Stone;
        };
        if y < -4 {
            // Narrow folded layers break up long underground walls. Keep
            // the old generators and the first iron-bearing levels intact.
            if self.caves.has_bedrock && y < -28 {
                let depth = -y + i32::from(bed.shift) / 3;
                return match depth.rem_euclid(59) {
                    5..=9 => Block::Slate,
                    31..=34 if depth < 128 => Block::Limestone,
                    31..=34 => Block::Granite,
                    46..=51 if bed.intrusion < 18. => Block::Basalt,
                    _ => Block::Stone,
                };
            }
            return Block::Stone;
        }
        // Below the high massif, sedimentary beds follow folded strata.
        // Higher up, inclined dykes cross the granite and weathered grey rock.
        let level = y + i32::from(bed.shift);
        let seam = bed.intrusion + (y as f32 * 0.26);
        match level {
            _ if (38.0..=49.).contains(&seam) => Block::Basalt,
            ..=0 => Block::Stone,
            1..=24 => Block::Limestone,
            25..=41 | 63..=75 => Block::Slate,
            42..=62 => Block::Granite,
            _ if seam < 5. => Block::Granite,
            _ if seam > 68. => Block::Slate,
            _ => Block::Stone,
        }
    }
    fn block(&self, y: i32) -> Option<Block> {
        if let Some(h) = self.height
            && y <= h
        {
            if self.caves.has_bedrock && y == MIN_Y {
                return Some(Block::Bedrock);
            }
            if self.caves.contains(y) {
                return None;
            }
            return Some(if self.rocky && self.biome.sandy() && y >= h - 5 {
                if self.biome == Biome::Ocean {
                    Block::Basalt
                } else {
                    Block::Limestone
                }
            } else if self.biome.sandy() && y >= h - 2 {
                Block::Sand
            } else if self.biome.sandy() && y >= h - 5 {
                Block::Sandstone
            } else if self.biome == Biome::Peaks
                && h - y < self.strata.map_or(1, |bed| i32::from(bed.snow))
            {
                Block::Snow
            } else if self.rocky {
                self.rock_at(y)
            } else if y == h {
                Block::Grass
            } else if y >= h - 3 {
                Block::Dirt
            } else {
                self.rock_at(y)
            });
        }
        self.features
            .iter()
            .find(|(level, _)| *level == y)
            .map(|t| t.1)
    }
}

pub(crate) fn hash(seed: u32, x: i32, z: i32) -> u32 {
    let mut v = seed ^ (x as u32).wrapping_mul(0x9e3779b9) ^ (z as u32).wrapping_mul(0x85ebca6b);
    v = (v ^ (v >> 16)).wrapping_mul(0x7feb352d);
    v = (v ^ (v >> 15)).wrapping_mul(0x846ca68b);
    v ^ (v >> 16)
}
// Cache only generated terrain. Each worker has a bounded, direct-mapped table;
// the key includes generation settings, so switching worlds needs no flush.
struct CachedColumn {
    generator: Generator,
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
// Independent scales for the surface and cave networks share this cache.
const NOISE_SIZE: usize = 128;
struct CachedGround {
    generator: Generator,
    seed: u32,
    settings: Settings,
    pos: IVec2,
    height: i32,
    rocky: bool,
    strata: Option<Strata>,
    biome: Biome,
}
struct CachedTree {
    generator: Generator,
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
    static NOISE_CELLS: std::cell::RefCell<[Option<NoiseCell>;NOISE_SIZE]> = const {
        std::cell::RefCell::new([const {None};NOISE_SIZE])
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
        p.y > MIN_Y
            && p.y <= -5
            && !self.depleted.contains(&p)
            && !self
                .edits
                .get(&p.xz())
                .is_some_and(|c| c.contains_key(&p.y))
            && self
                .seed
                .is_some_and(|seed| hash(seed ^ (p.y as u32), p.x, p.z).is_multiple_of(3))
            && self.block(p) == Some(Block::Stone)
    }

    /// Reproduce the same terrain when comparing old and new renderers.
    /// Used only by the smoke scenes and ignored performance tests.
    pub(crate) fn benchmark(seed: u32, settings: Settings) -> Self {
        let mut world = Self::generate(seed, settings);
        if std::env::var_os("EMBERVALE_BENCH_HIGHLANDS").is_some() {
            world.generator = Generator::Highlands;
        }
        world
    }

    pub fn generate(seed: u32, settings: Settings) -> Self {
        assert!(settings.valid());
        Self {
            seed: Some(seed),
            generator: Generator::Wild,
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
            let slot = &mut cells[salt as usize % NOISE_SIZE];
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
        if self.generator != Generator::Legacy {
            return self.relief(seed, p).elevation.round() as i32;
        }
        let land = noise(96, 123);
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
            self.carve(&mut c, seed, p);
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
        if self.generator != Generator::Legacy {
            return self.landform(seed, p);
        }
        let h = self.height(seed, p);
        Column {
            caves: default(),
            biome: Biome::Legacy,
            strata: None,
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
                && entry.generator == self.generator
                && entry.seed == seed
                && entry.settings == self.settings
                && entry.pos == p
            {
                return Column {
                    height: Some(entry.height),
                    rocky: entry.rocky,
                    strata: entry.strata,
                    biome: entry.biome,
                    ..default()
                };
            }
            let column = self.ground(seed, p);
            *slot = Some(CachedGround {
                generator: self.generator,
                biome: column.biome,
                seed,
                settings: self.settings,
                pos: p,
                height: column.height.expect("generated ground has a height"),
                rocky: column.rocky,
                strata: column.strata,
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
                && entry.generator == self.generator
                && entry.seed == seed
                && entry.settings == self.settings
                && entry.pos == root
            {
                return entry.tree;
            }
            let tree = self.tree_candidate(seed, root);
            *slot = Some(CachedTree {
                generator: self.generator,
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
        let mut density = match ground.biome {
            Biome::Legacy => (0.53 + self.noise(seed, root, 38, 772) * 1.25).clamp(0.045, 0.98),
            Biome::Meadow => 0.045,
            Biome::Hollow => 0.58,
            Biome::Marsh => 0.13,
            Biome::Grove => 0.64,
            Biome::Forest | Biome::Taiga => 0.89,
            _ => return None,
        };
        if self.generator.ranges() {
            let stand = self.noise(seed, root, 16, 3166);
            density *= (0.78 + stand * 0.68).clamp(0.12, 1.15);
            let clearing = if self.generator.highlands() && self.settings.radius >= 64 {
                16
            } else {
                10
            };
            if self.generator != Generator::Wild
                && root.abs().max_element() < clearing
                && self.settings.radius >= 32
            {
                return None;
            }
        }
        if (variant & 255) as f32 >= density * 256. {
            return None;
        }
        let h = ground.height.unwrap();
        if (!self.generator.ranges() && h >= 19) || ground.rocky {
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
                    if self.generator.ranges()
                        && h > 10
                        && (self.cached_ground(seed, q.xz()).height.unwrap() - h).abs() > 2
                    {
                        return None;
                    }
                    let other = hash(seed ^ 9845, q.x, q.z);
                    if other.is_multiple_of(22) && other < hash(seed ^ 9845, root.x, root.y) {
                        return None;
                    }
                }
            }
        }
        let climate = self.noise(seed, root, self.generator.climate_scale(), 903);
        let species = if ground.biome == Biome::Hollow {
            if v.is_multiple_of(3) { 2 } else { 1 }
        } else if matches!(ground.biome, Biome::Grove | Biome::Marsh) {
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
    // Mesh generation and picking share the same size, including at a seam.
    // The starter kits and player-planted tufts are always full height.
    fn plant_size(&self, pos: IVec3, block: Block) -> Vec3 {
        let mut size = block.bounds();
        if block == Block::Tuft
            && self.generator == Generator::Wild
            && let Some(p) = self.settings.canonical(pos)
            && p.xz().abs().max_element() > 3
            && !self
                .edits
                .get(&p.xz())
                .is_some_and(|e| e.contains_key(&p.y))
        {
            let hash = hash(self.seed.unwrap_or_default() ^ 0x7ab319, p.x, p.z);
            if hash % 100 < 43 {
                size.y = (13 + (hash >> 10 & 7)) as f32 / 64.;
            } else {
                size.y = (29 + (hash >> 10 & 15)) as f32 / 64.;
            }
        }
        size
    }

    fn starter_clearing(&self, p: IVec2) -> bool {
        // Leave an oval of open turf behind the two starter kits. A 17x11
        // foundation fits without harvesting flowers or picking up stones.
        self.generator.highlands()
            && self.settings.radius >= 64
            && p.y > 0
            && ((p.as_vec2() - Vec2::new(0., 6.)) / Vec2::new(12., 7.)).length_squared() <= 1.
    }
    fn scatter(&self, c: &mut Column, seed: u32, p: IVec2) {
        if self.generator != Generator::Wild && self.starter_clearing(p) {
            return;
        }
        let y = c.height.unwrap() + 1;
        if c.block(y).is_none() {
            if self.generator != Generator::Legacy && p.abs().max_element() > 3 {
                if let Some(b) = self.vegetation(seed, p, c) {
                    c.features.push((y, b));
                } else if self.generator == Generator::Wild && c.block(y - 1) == Some(Block::Grass)
                {
                    // Low grass is real ground cover. Clearing one tuft records
                    // an air edit just like picking a flowering plant.
                    let density = match c.biome {
                        Biome::Meadow => 67,
                        Biome::Grove => 28,
                        Biome::Forest | Biome::Taiga => 14,
                        _ => 0,
                    };
                    if hash(seed ^ 0xbc671e, p.x, p.y) % 100 < density {
                        c.features.push((y, Block::Tuft));
                    }
                }
                return;
            }
            // One complete starter set on either side of the spawn clearing.
            let find = match (p.x.abs(), p.y) {
                (0, 0) => None,
                (1, -1) => Some(Block::Stick),
                (2, -1) if self.generator == Generator::Wild => Some(Block::Flint),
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
        let mut col = self.landscape(p);
        let edits = self.edits.get(&p);
        if edits.is_some()
            && let Some(seed) = self.seed
        {
            self.carve(&mut col, seed, p);
        }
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
                && b.solid()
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
                && entry.generator == self.generator
                && entry.seed == seed
                && entry.settings == self.settings
                && entry.pos == pos
            {
                return entry.column.block(p.y);
            }
            let column = self.column(pos);
            let result = column.block(p.y);
            *slot = Some(CachedColumn {
                generator: self.generator,
                seed,
                settings: self.settings,
                pos,
                column,
            });
            result
        })
    }
    pub fn solid(&self, p: IVec3) -> bool {
        self.block(p).is_some_and(Block::solid)
    }
    pub(crate) fn supports_gatherable(&self, p: IVec3, item: Block) -> bool {
        self.solid(p - IVec3::Y) && self.submerged(p.as_vec3()) == (item == Block::Waterweed)
    }
    pub fn editable(&self, p: IVec3) -> bool {
        (MIN_Y + 1..=MAX_Y).contains(&p.y) && self.settings.canonical(p).is_some()
    }
    pub fn set(&mut self, p: IVec3, block: Option<Block>) {
        self.set_block(p, block, true);
    }
    fn set_block(&mut self, p: IVec3, block: Option<Block>, prune_twigs: bool) {
        if !self.editable(p) || block == Some(Block::Bedrock) {
            return;
        }
        let p = self.settings.canonical(p).unwrap();
        if block.is_none() && self.block(p + IVec3::Y).is_some_and(Block::gather) {
            self.set(p + IVec3::Y, None);
        }
        if block.is_none() && self.has_iron(p) {
            self.depleted.insert(p);
        }
        // A log or leaf replaced by a builder is no longer part of a wild tree.
        let prune = prune_twigs && block.is_none() && self.block(p).is_some_and(Block::log);
        if let Some(changes) = &mut self.replica_changes {
            changes.insert(p.xz());
        }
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
        self.invalidate(p);
    }
    pub(crate) fn invalidate(&mut self, p: IVec3) {
        self.map_dirty.insert(p.xz());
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
        if dir.y == 0. {
            return false;
        }
        let t = (cell.y as f32 + STICK_HEIGHT - origin.y) / dir.y;
        if !(near..=far).contains(&t) {
            return false;
        }
        static MASK: std::sync::OnceLock<[u64; 64]> = std::sync::OnceLock::new();
        let rows = MASK.get_or_init(|| {
            let mut rows = [0u64; 64];
            let image = crate::textures::sprite("textures/field/stick");
            for (i, pixel) in image.data.unwrap().as_chunks::<4>().0.iter().enumerate() {
                if pixel[3] >= 128 {
                    let y = i / 64;
                    let bit = 1u64 << (i % 64);
                    for row in &mut rows[y.saturating_sub(4)..=(y + 4).min(63)] {
                        for shift in 0..=4 {
                            *row |= bit << shift | bit >> shift;
                        }
                    }
                }
            }
            rows
        });
        let (up, across) = self.stick_axes(cell);
        let q = origin - cell.as_vec3() - Vec3::splat(0.5) + dir * t;
        let x = ((q.dot(across) + 0.5) * 64.).clamp(0., 63.) as usize;
        let y = ((0.5 - q.dot(up)) * 64.).clamp(0., 63.) as usize;
        rows[y] & (1 << x) != 0
    }
}
#[cfg(test)]
mod tests;
#[test]
#[ignore = "manual timing; run with --ignored --nocapture"]
fn compare_sizes() {
    fn run<const N: i32>(seed: u32) -> (usize, u128, u128) {
        let mut world = World::benchmark(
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
