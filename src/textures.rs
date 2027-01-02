mod objects;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const SIZE: usize = 32;
pub(crate) const SPRITE: usize = 64;

fn source_size(name: &str) -> [usize; 2] {
    if name.starts_with("textures/blocks/large_chest_") {
        [2 * SIZE, SIZE]
    } else {
        [resolution(name); 2]
    }
}

fn resolution(name: &str) -> usize {
    if name.starts_with("textures/blocks/") {
        SIZE
    } else {
        SPRITE
    }
}

// Pad the repeated patch, not each individual tile. A rectangle spans at
// most four blocks on each axis, avoiding texture stretching or shader changes.
pub(crate) const REPEAT: usize = 4;
const PAD: usize = 8;
const STRIDE: usize = SIZE * REPEAT + 2 * PAD;
const MIPS: u32 = 5;
const COUNT: usize = Tile::SprucePlanks as usize + 1;
// Square-ish grid keeps both dimensions below the GPU texture limit.
const COLS: usize = 10;
const ROWS: usize = COUNT.div_ceil(COLS);
const WIDTH: usize = COLS * STRIDE;
const HEIGHT: usize = ROWS * STRIDE;
fn origin(tile: usize) -> [usize; 2] {
    [tile % COLS * STRIDE, tile / COLS * STRIDE]
}
const GRASS_OVERLAY: &str = "textures/blocks/grass_block_side_overlay";
const FILES: [&str; COUNT + 1] = [
    "textures/blocks/dirt",
    "textures/blocks/grass_block_top",
    "textures/blocks/dirt",
    "textures/blocks/stone",
    "textures/blocks/oak_log",
    "textures/blocks/oak_log_top",
    "textures/blocks/oak_leaves",
    "textures/blocks/planks",
    "textures/blocks/bricks",
    "textures/blocks/chest_front",
    "textures/field/stick",
    "textures/field/pebble",
    "textures/field/tuft",
    "textures/items/rope",
    "textures/items/pick_head",
    "textures/items/axe_head",
    "textures/items/spade_head",
    "textures/items/sword_blade",
    "textures/items/knife_blade",
    "textures/items/wear0",
    "textures/items/wear1",
    "textures/items/wear2",
    "textures/items/wear3",
    "textures/items/wear4",
    "textures/items/wear5",
    "textures/items/wear6",
    "textures/items/wear7",
    "textures/items/wear8",
    "textures/items/wear9",
    "textures/items/wear10",
    "textures/items/wear11",
    "textures/blocks/oak_sprigs",
    "textures/blocks/birch",
    "textures/blocks/spruce",
    "textures/blocks/birch_leaves",
    "textures/blocks/spruce_leaves",
    "textures/field/oak_sapling",
    "textures/field/birch_sapling",
    "textures/field/spruce_sapling",
    "textures/items/bark",
    "textures/blocks/birch_sprigs",
    "textures/blocks/spruce_sprigs",
    "textures/blocks/sand",
    "textures/blocks/sandstone",
    "textures/blocks/snow",
    "textures/field/poppy",
    "textures/field/daisy",
    "textures/field/cornflower",
    "textures/field/fern",
    "textures/field/reed",
    "textures/field/bush",
    "textures/field/raspberry_bush",
    "textures/field/blueberry_bush",
    "textures/field/mushroom",
    "textures/items/raspberry",
    "textures/items/blueberry",
    "textures/blocks/granite",
    "textures/blocks/basalt",
    "textures/blocks/limestone",
    "textures/blocks/slate",
    "textures/field/waterweed",
    "textures/field/heather",
    "textures/field/edelweiss",
    "textures/items/hide",
    "textures/items/bone",
    "textures/items/tusk",
    "textures/items/horn",
    "textures/items/scales",
    "textures/items/fox_meat",
    "textures/items/boar_meat",
    "textures/items/hare_meat",
    "textures/items/chamois_meat",
    "textures/items/venison",
    "textures/items/fox_pelt",
    "textures/items/hare_pelt",
    "textures/items/boar_hide",
    "textures/items/deer_hide",
    "textures/items/chamois_hide",
    "textures/items/antler",
    "textures/items/raw_perch",
    "textures/items/raw_herring",
    "textures/items/pheasant_meat",
    "textures/items/feather",
    "textures/field/rock_chip",
    "textures/blocks/hearth_top",
    "textures/blocks/hearth",
    "textures/items/roast",
    "textures/items/grilled_fish",
    "textures/items/trail_meal",
    "textures/items/waterskin",
    "textures/items/full_waterskin",
    "textures/field/meadow_grass",
    "textures/field/bent_grass",
    "textures/field/wild_oats",
    "textures/blocks/tool_bench",
    "textures/blocks/tool_bench_top",
    "textures/blocks/armorer",
    "textures/items/wolf_pelt",
    "textures/items/wolf_meat",
    "textures/items/bear_hide",
    "textures/items/bear_meat",
    "textures/blocks/armorer_top",
    "textures/items/wear12",
    "textures/items/wear13",
    "textures/items/wear14",
    "textures/items/wear15",
    "textures/blocks/bedrock",
    "textures/blocks/chest_top",
    "textures/blocks/chest_side",
    "textures/blocks/large_chest_front",
    "textures/blocks/large_chest_back",
    "textures/blocks/large_chest_top",
    "textures/blocks/planks",
    "textures/blocks/planks",
    GRASS_OVERLAY,
];
const GRASS: [u8; 3] = [244, 237, 248];
const FOLIAGE: [u8; 3] = [255, 249, 242];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Tile {
    Dirt,
    GrassTop,
    GrassSide,
    Stone,
    LogSide,
    LogTop,
    Leaves,
    Planks,
    Bricks,
    ChestFront,
    Stick,
    Pebble,
    Tuft,
    Rope,
    PickHead,
    AxeHead,
    SpadeHead,
    SwordBlade,
    KnifeBlade,
    Wear0,
    Wear1,
    Wear2,
    Wear3,
    Wear4,
    Wear5,
    Wear6,
    Wear7,
    Wear8,
    Wear9,
    Wear10,
    Wear11,
    Sprigs,
    Birch,
    Spruce,
    BirchLeaves,
    SpruceLeaves,
    OakSapling,
    BirchSapling,
    SpruceSapling,
    Bark,
    BirchSprigs,
    SpruceSprigs,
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
    Granite,
    Basalt,
    Limestone,
    Slate,
    Waterweed,
    Heather,
    Edelweiss,
    Hide,
    Bone,
    Tusk,
    Horn,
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
    RockChip,
    HearthTop,
    Hearth,
    Roast,
    GrilledFish,
    TrailMeal,
    Waterskin,
    FullWaterskin,
    MeadowGrass,
    BentGrass,
    WildOats,
    ToolBench,
    ToolBenchTop,
    Armorer,
    WolfPelt,
    WolfMeat,
    BearHide,
    BearMeat,
    ArmorerTop,
    Wear12,
    Wear13,
    Wear14,
    Wear15,
    Bedrock,
    ChestTop,
    ChestSide,
    LargeChestFront,
    LargeChestBack,
    LargeChestTop,
    BirchPlanks,
    SprucePlanks,
}
pub const WEAR: [Tile; 16] = [
    Tile::Wear0,
    Tile::Wear1,
    Tile::Wear2,
    Tile::Wear3,
    Tile::Wear4,
    Tile::Wear5,
    Tile::Wear6,
    Tile::Wear7,
    Tile::Wear8,
    Tile::Wear9,
    Tile::Wear10,
    Tile::Wear11,
    Tile::Wear12,
    Tile::Wear13,
    Tile::Wear14,
    Tile::Wear15,
];

// Ground cutouts use only the upper-left rectangle of their atlas cell.
// Shape and physical resolution stay independent of the GUI sprites.
impl Tile {
    fn extents() -> &'static [[usize; 2]; COUNT] {
        // A crossed plant spans the diagonal of its footprint. Keep both
        // physical axes on the sprite grid regardless of source aspect ratio.
        static EXTENTS: std::sync::OnceLock<[[usize; 2]; COUNT]> = std::sync::OnceLock::new();
        EXTENTS.get_or_init(|| {
            let mut sizes = std::array::from_fn(|i| source_size(FILES[i]));
            for b in crate::world::Block::ALL {
                if b.flora() || b.sapling() || b == crate::world::Block::Tuft {
                    let size = b.bounds();
                    sizes[b.tile(IVec3::Y) as usize] =
                        [size.xz().length(), size.y].map(|v| (v * SPRITE as f32).round() as usize);
                }
            }
            for tile in [Self::MeadowGrass, Self::BentGrass, Self::WildOats] {
                sizes[tile as usize] = sizes[Self::Tuft as usize];
            }
            sizes
        })
    }

    pub fn extent(self) -> [usize; 2] {
        Self::extents()[self as usize]
    }

    fn coords(self, x: f32, y: f32) -> [f32; 2] {
        let [u, v] = origin(self as usize);
        [
            ((u + PAD) as f32 + x) / WIDTH as f32,
            ((v + PAD) as f32 + y) / HEIGHT as f32,
        ]
    }
    pub fn project(self, u: f32, v: f32) -> [f32; 2] {
        let side = resolution(FILES[self as usize]) as f32;
        self.coords((0.5 + u) * side, (0.5 - v) * side)
    }
    pub(crate) fn at(self, u: f32, v: f32) -> [f32; 2] {
        let [w, h] = self.extent();
        self.coords(u * w as f32, v * h as f32)
    }
    fn region(self, corner: usize, width: usize, height: usize) -> [f32; 2] {
        let [u, v] = [[0., 1.], [0., 0.], [1., 0.], [1., 1.]][corner];
        self.coords(u * width as f32, v * height as f32)
    }
    // Every solid rectangle uses the same few boundaries in its atlas cell.
    // Compute the normalized 16-bit coordinates at compile time.
    pub fn packed_patch(self, along_u: usize, along_v: usize) -> [[u16; 2]; 4] {
        const fn bounds<const LEN: usize>() -> [[u16; REPEAT + 1]; LEN] {
            let mut out = [[0; REPEAT + 1]; LEN];
            let mut cell = 0;
            while cell < LEN {
                let mut n = 0;
                while n <= REPEAT {
                    let texel = cell * STRIDE + PAD + n * SIZE;
                    out[cell][n] = ((texel * 65535 + LEN * STRIDE / 2) / (LEN * STRIDE)) as u16;
                    n += 1;
                }
                cell += 1;
            }
            out
        }
        const U: [[u16; REPEAT + 1]; COLS] = bounds();
        const V: [[u16; REPEAT + 1]; ROWS] = bounds();
        let x = &U[self as usize % COLS];
        let y = &V[self as usize / COLS];
        [
            [x[0], y[along_u]],
            [x[0], y[0]],
            [x[along_v], y[0]],
            [x[along_v], y[along_u]],
        ]
    }

    #[cfg(test)]
    pub fn repeated(self, corner: usize, along_u: usize, along_v: usize) -> [f32; 2] {
        // The first edge of the face goes up in texture space.
        self.region(corner, along_v * SIZE, along_u * SIZE)
    }
    pub fn beam_uv(self, width: f32, length: f32) -> [[f32; 2]; 4] {
        // Crop bark across the grain and repeat it along long branches.
        // Keep the entire concentric pattern on cut ends.
        if self == Tile::LogTop {
            return std::array::from_fn(|i| self.uv(i));
        }
        let left = -width * 0.5;
        [
            self.project(left, 0.5 - length),
            self.project(left, 0.5),
            self.project(-left, 0.5),
            self.project(-left, 0.5 - length),
        ]
    }
    pub fn uv(self, corner: usize) -> [f32; 2] {
        let [w, h] = self.extent();
        self.region(corner, w, h)
    }
}

pub(crate) fn png(
    bytes: &[u8],
    width: u32,
    height: u32,
) -> image::ImageResult<image::DynamicImage> {
    let mut reader =
        image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(width);
    limits.max_image_height = Some(height);
    limits.max_alloc = Some(16 * 1024 * 1024);
    reader.limits(limits);
    reader.decode()
}
fn decode(bytes: &[u8], name: &str) -> Vec<u8> {
    let [width, height] = source_size(name);
    match png(bytes, 512, 512) {
        Ok(img)
            if img.width() * height as u32 == img.height() * width as u32
                && (8..=512).contains(&img.height()) =>
        {
            img.resize_exact(
                width as u32,
                height as u32,
                image::imageops::FilterType::Nearest,
            )
            .into_rgba8()
            .into_raw()
        }
        _ => {
            warn!("assets/{name}.png: brak lub zły PNG (oczekiwano proporcji {width} × {height})");
            if name == GRASS_OVERLAY {
                return vec![0; width * height * 4];
            }
            (0..width * height)
                .flat_map(|i| {
                    if (i / width / 8 + i % width / 8).is_multiple_of(2) {
                        [255, 0, 255, 255]
                    } else {
                        [0, 0, 0, 255]
                    }
                })
                .collect()
        }
    }
}

fn read_texture(name: &str) -> Vec<u8> {
    crate::paths::read_limited(
        &crate::paths::assets().join(format!("{name}.png")),
        4 * 1024 * 1024,
    )
    .unwrap_or_default()
}

pub(crate) fn sprite(name: &str) -> Image {
    debug_assert_eq!(resolution(name), SPRITE);
    sprite_image(decode(&read_texture(name), name))
}

fn linear(value: u8) -> f32 {
    LinearRgba::from(Srgba::new(value as f32 / 255., 0., 0., 1.)).red
}
fn srgb(value: f32) -> u8 {
    (Srgba::from(LinearRgba::new(value, 0., 0., 1.)).red * 255.).round() as u8
}

fn tint(pixels: &mut [u8], color: [u8; 3]) {
    for pixel in pixels.as_chunks_mut::<4>().0 {
        for channel in 0..3 {
            pixel[channel] = srgb(linear(pixel[channel]) * linear(color[channel]));
        }
    }
}

fn overlay(base: &mut [u8], layer: &[u8]) {
    for (base, layer) in base
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(layer.as_chunks::<4>().0)
    {
        let alpha = layer[3] as f32 / 255.;
        for channel in 0..3 {
            base[channel] =
                srgb(linear(layer[channel]) * alpha + linear(base[channel]) * (1. - alpha));
        }
    }
}

fn build(files: &[Vec<u8>]) -> Vec<u8> {
    let mut tiles: Vec<_> = files
        .iter()
        .zip(FILES)
        .map(|(bytes, name)| decode(bytes, name))
        .collect();
    let mut layer = tiles.pop().unwrap();
    tint(&mut layer, GRASS);
    // Share the author's plank grain. Map its lightness into species palettes
    // once when baking the atlas, preserving dark seams between boards.
    for (tile, dark, light) in [
        (Tile::BirchPlanks, [72, 51, 31], [255, 240, 186]),
        (Tile::SprucePlanks, [23, 13, 16], [139, 99, 69]),
    ] {
        for pixel in tiles[tile as usize].as_chunks_mut::<4>().0 {
            let t = ((pixel[0] as f32 - 56.) / 151.).clamp(0., 1.);
            for i in 0..3 {
                pixel[i] = (dark[i] as f32 + (light[i] - dark[i]) as f32 * t).round() as u8;
            }
        }
    }
    tint(&mut tiles[Tile::GrassTop as usize], GRASS);
    overlay(&mut tiles[Tile::GrassSide as usize], &layer);
    tint(&mut tiles[Tile::Leaves as usize], FOLIAGE);
    tint(&mut tiles[Tile::Sprigs as usize], FOLIAGE);
    let mut data = vec![0; WIDTH * HEIGHT * 4];
    for (tile, pixels) in tiles.iter_mut().enumerate() {
        let [w, h] = Tile::extents()[tile];
        let field = FILES[tile].starts_with("textures/field/");
        if field && [w, h] != [SPRITE; 2] {
            let source =
                image::RgbaImage::from_raw(SPRITE as u32, SPRITE as u32, std::mem::take(pixels))
                    .unwrap();
            *pixels = image::imageops::resize(
                &source,
                w as u32,
                h as u32,
                image::imageops::FilterType::Nearest,
            )
            .into_raw();
        }
        let [u, v] = origin(tile);
        let coord = |v: usize, side: usize| {
            let t = v.saturating_sub(PAD).min(SIZE * REPEAT - 1);
            if field { t.min(side - 1) } else { t % side }
        };
        for y in 0..STRIDE {
            for x in 0..STRIDE {
                let source = (coord(y, h) * w + coord(x, w)) * 4;
                let target = ((y + v) * WIDTH + u + x) * 4;
                data[target..target + 4].copy_from_slice(&pixels[source..source + 4]);
            }
        }
    }
    data
}

// Stride is divisible by 16, so no 2x2 footprint crosses an atlas cell.
// Average linear light weighted by opacity, never the RGB of transparent holes.
fn mip_chain(data: &mut Vec<u8>) {
    use bevy::tasks::{AsyncComputeTaskPool, ParallelSliceMut};

    let lut: [f32; 256] = std::array::from_fn(|i| linear(i as u8));
    let mut start = 0;
    for level in 0..MIPS - 1 {
        let h = HEIGHT >> level;
        let w = WIDTH >> level;
        let next = data.len();
        data.resize(next + h * w, 0);
        let (source, mut output) = data.split_at_mut(next);
        let source = &source[start..];
        // Workers only write their own band and read the complete previous level.
        let band = 16 * w * 2;
        let filter = |index: usize, pixels: &mut [u8]| {
            for (p, dest) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let x = 2 * (p % (w / 2));
                let y = 2 * (index * 16 + p / (w / 2));
                let mut rgb = [0.; 3];
                let mut alpha = 0u32;
                for k in [0, 1, w, w + 1] {
                    let i = 4 * (y * w + x + k);
                    let a = u32::from(source[i + 3]);
                    alpha += a;
                    for c in 0..3 {
                        rgb[c] += lut[source[i + c] as usize] * a as f32;
                    }
                }
                dest[..3].copy_from_slice(&rgb.map(|v| srgb(v / alpha.max(1) as f32)));
                dest[3] = ((alpha + 2) / 4) as u8;
            }
        };
        if let Some(pool) = AsyncComputeTaskPool::try_get().filter(|p| p.thread_num() > 1) {
            output.par_chunk_map_mut(pool, band, filter);
        } else {
            filter(0, output);
        }
        start = next;
    }
}

pub fn atlas() -> Image {
    let files = FILES.map(read_texture);
    let bytes = (0..MIPS)
        .map(|level| (WIDTH >> level) * (HEIGHT >> level) * 4)
        .sum();
    let data = crate::paths::baked_pixels(
        &crate::paths::data().join(".cache/atlas.rgba"),
        (
            11u8,
            FILES,
            Tile::extents(),
            GRASS,
            FOLIAGE,
            WIDTH,
            HEIGHT,
            MIPS,
            &files,
        ),
        bytes,
        || {
            let mut data = build(&files);
            data.reserve_exact(bytes + 8 - data.len());
            mip_chain(&mut data);
            data
        },
    );
    let mut image = Image::new_uninit(
        Extent3d {
            width: WIDTH as u32,
            height: HEIGHT as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = MIPS;
    let mut sampler = bevy::image::ImageSamplerDescriptor::nearest();
    sampler.mipmap_filter = bevy::image::ImageFilterMode::Linear;
    image.sampler = ImageSampler::Descriptor(sampler);
    image
}

// Project the actual ring of stones / brick brazier instead of a cube.
fn fire_icon(atlas: &Image, block: crate::world::Block) -> Image {
    let mut rgba = vec![0; SPRITE * SPRITE * 4];
    let mut depth = vec![f32::INFINITY; SPRITE * SPRITE];
    let center = Vec3::new(0.5, crate::world::fire::height(block) / 2., 0.5);
    let pixels = atlas.data.as_ref().unwrap();
    crate::world::fire::pieces(block, |part| {
        for (i, out) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x = (i % SPRITE) as f32 + 0.5 - SPRITE as f32 * 0.5;
            let y = (i / SPRITE) as f32 + 0.5 - SPRITE as f32 * 0.5;
            let eye = center + Vec3::new(x, -2. * y, -x) / SPRITE as f32 + Vec3::splat(2.);
            let Some((d, _, Some(axis))) = part.bounds.clip(eye, -Vec3::ONE, depth[i]) else {
                continue;
            };
            depth[i] = d;
            let p = eye - Vec3::splat(d);
            let (uv, shade) = match axis {
                0 => (p.zy(), 0.74),
                1 => (p.xz(), 1.15),
                _ => (p.xy(), 0.94),
            };
            let tile = part.face(axis);
            let [x, y] = origin(tile as usize);
            let [w, h] = tile.extent();
            let pixel = |v: f32, size: usize| ((v * size as f32) as usize).min(size - 1);
            let src = 4 * ((y + PAD + pixel(1. - uv.y, h)) * WIDTH + x + PAD + pixel(uv.x, w));
            for c in 0..3 {
                out[c] = (pixels[src + c] as f32 * part.tint[c] as f32 / 255. * shade) as u8;
            }
            out[3] = 255;
        }
    });
    sprite_image(rgba)
}

/// Inverse project a cube onto a transparent sprite using the exact terrain atlas.
pub fn icon(atlas: &Image, block: crate::world::Block) -> Image {
    // Gatherables can have a separate inventory/hand sprite while their world
    // cutout and targeting mask share the same field texture.
    use crate::world::Block;
    if block.chest() || block.hinged() {
        return objects::model(atlas, block);
    }
    if block.backpack() {
        return objects::backpack(block == Block::LargeBackpack);
    }
    if block.fire() {
        return fire_icon(atlas, block);
    }
    let override_name = match block {
        Block::Flint => Some("flint"),
        Block::Branch => Some("branch"),
        b if b.gather() => FILES[b.tile(IVec3::Y) as usize].strip_prefix("textures/field/"),
        _ => None,
    };
    if let Some(base) = override_name {
        let name = format!("textures/items/{base}");
        let bytes = read_texture(&name);
        if !bytes.is_empty() {
            return sprite_image(decode(&bytes, &name));
        }
        let source = FILES[block.tile(IVec3::Y) as usize];
        if source.starts_with("textures/field/") {
            return sprite(source);
        }
    }
    let pixels = atlas.data.as_ref().unwrap();
    let mut rgba = vec![0u8; SPRITE * SPRITE * 4];
    let side = SPRITE as f32;
    let half = side * 0.5;
    for (i, out) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = (i % SPRITE) as f32 + 0.5 - half;
        let y = (i / SPRITE) as f32 + 0.5;
        let (normal, u, v, shade) = if !block.solid() {
            (IVec3::Y, (x + half) / side, y / side, 1.)
        } else if y < half - x.abs() * 0.5 {
            (IVec3::Y, (y + x * 0.5) / half, (y - x * 0.5) / half, 1.12)
        } else {
            (
                IVec3::X,
                x.abs() / half,
                (y - half + x.abs() * 0.5) / half,
                if x < 0. { 0.92 } else { 0.70 },
            )
        };
        if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
            continue;
        }
        let [w, h] = block.tile(normal).extent();
        let [tx, ty] = origin(block.tile(normal) as usize);
        let row = ty + PAD + (v * h as f32) as usize;
        let col = PAD + (u * w as f32) as usize + tx;
        let offset = 4 * (row * WIDTH + col);
        out.copy_from_slice(&pixels[offset..offset + 4]);
        for c in &mut out[..3] {
            *c = (*c as f32 * shade) as u8;
        }
    }
    sprite_image(rgba)
}

/// Iron is a character resource, so it has no terrain tile.
pub fn iron_icon() -> Image {
    let rows = [
        "................",
        "................",
        "................",
        ".......#######..",
        ".....##WWWWWW##.",
        "...##WWSSSSWB#..",
        ".##WWSSSSWWBB#..",
        "#WWSSSSWWBBBB#..",
        "#WWWWWW#BBBD##..",
        "#SSSSSS#BD##....",
        "#BBBBBB###......",
        ".######.........",
        "................",
        "................",
        "................",
        "................",
    ];
    let mut rgba = Vec::with_capacity(SPRITE * SPRITE * 4);
    for y in 0..SPRITE {
        for x in 0..SPRITE {
            rgba.extend_from_slice(&match rows[y * 16 / SPRITE].as_bytes()[x * 16 / SPRITE] {
                b'W' => [244, 253, 255, 255],
                b'S' => [182, 212, 227, 255],
                b'B' => [104, 144, 177, 255],
                b'D' => [57, 86, 127, 255],
                b'#' => [19, 30, 51, 255],
                _ => [0; 4],
            });
        }
    }
    sprite_image(rgba)
}

/// Keep both tiles at native resolution. Reuse the grain across species.
pub(crate) fn coat_image(species: crate::life::Species) -> Image {
    use crate::life::Species;
    use std::sync::OnceLock;
    static GRAIN: OnceLock<[Vec<u8>; 3]> = OnceLock::new();
    let grain = GRAIN.get_or_init(|| {
        ["fur", "plumage", "scales"]
            .map(|name| sprite(&format!("textures/mobs/{name}")).data.unwrap())
    });
    let detail = &grain[match species {
        Species::Pheasant => 1,
        Species::Herring | Species::Perch => 2,
        _ => 0,
    }];
    let name = species.key().strip_prefix("mob.").unwrap();
    let coat = sprite(&format!("textures/mobs/{name}")).data.unwrap();
    let mut pixels = Vec::with_capacity(coat.len() * 2);
    for (a, b) in coat
        .as_chunks::<{ SPRITE * 4 }>()
        .0
        .iter()
        .zip(detail.as_chunks::<{ SPRITE * 4 }>().0.iter())
    {
        pixels.extend_from_slice(a);
        pixels.extend_from_slice(b);
    }
    pixel_image(pixels, 2 * SPRITE)
}

fn sprite_image(rgba: Vec<u8>) -> Image {
    pixel_image(rgba, SPRITE)
}

fn pixel_image(rgba: Vec<u8>, width: usize) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: SPRITE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    image
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ground_texel_density() {
        for (tile, w, h) in [
            (Tile::Rope, 64, 64),
            (Tile::Wear0, 64, 64),
            (Tile::Blueberry, 64, 64),
            (Tile::Stick, 64, 64),
            (Tile::Tuft, 69, 37),
            (Tile::Stone, 32, 32),
            (Tile::Pebble, 64, 64),
        ] {
            let a = tile.uv(0);
            let b = tile.uv(2);
            assert_eq!(((b[0] - a[0]) * WIDTH as f32).round() as usize, w);
            assert_eq!(((a[1] - b[1]) * HEIGHT as f32).round() as usize, h);
        }
        let a = Tile::Stone.project(-0.21, 0.);
        let b = Tile::Stone.project(0.21, 0.18);
        assert_eq!(((b[0] - a[0]) * WIDTH as f32).round(), 13.);
        assert_eq!(((a[1] - b[1]) * HEIGHT as f32).round(), 6.);
    }
    #[test]
    fn cutouts_and_pebbles_use_the_world_sprite_grid() {
        use crate::world::Block;
        for block in Block::ALL {
            if block.flora() || block.sapling() || block == Block::Tuft {
                let [w, h] = block.tile(IVec3::Y).extent();
                let size = block.bounds();
                assert!(
                    (size.xz().length() * 64. - w as f32).abs() < 0.0001,
                    "{block:?}"
                );
                assert_eq!(size.y * 64., h as f32);
                assert!(w <= SIZE * REPEAT && h <= SIZE * REPEAT);
            }
        }
        let left = Tile::RockChip.project(-0.25, 0.);
        let right = Tile::RockChip.project(0.25, 0.25);
        assert_eq!(((right[0] - left[0]) * WIDTH as f32).round(), 32.);
        assert_eq!(((left[1] - right[1]) * HEIGHT as f32).round(), 16.);
    }

    pub(super) fn pixels() -> Vec<u8> {
        build(&FILES.map(|name| {
            crate::paths::read_limited(
                &crate::paths::assets().join(format!("{name}.png")),
                4 * 1024 * 1024,
            )
            .unwrap()
        }))
    }
    #[test]
    fn shipped_textures_match_their_pixel_grid() {
        for (dir, side) in [
            ("blocks", 32),
            ("items", 64),
            ("field", 64),
            ("characters", 64),
            ("mobs", 64),
        ] {
            let path = crate::paths::assets().join("textures").join(dir);
            for entry in std::fs::read_dir(path).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_some_and(|ext| ext == "png") {
                    assert_eq!(
                        image::image_dimensions(&path).unwrap(),
                        if dir == "blocks"
                            && path
                                .file_stem()
                                .unwrap()
                                .to_string_lossy()
                                .starts_with("large_chest_")
                        {
                            (64, 32)
                        } else {
                            (side, side)
                        },
                        "{}",
                        path.display()
                    );
                }
            }
        }
        for species in crate::life::Species::ALL {
            let name = species.key().strip_prefix("mob.").unwrap();
            assert!(!read_texture(&format!("textures/mobs/{name}")).is_empty());
            assert_eq!(coat_image(species).size(), UVec2::new(128, 64));
        }
        for name in [
            "textures/mobs/markings",
            "textures/mobs/scales",
            "textures/mobs/plumage",
            "textures/mobs/fur",
            "textures/characters/weave",
        ] {
            assert!(!read_texture(name).is_empty());
        }
    }

    #[test]
    fn inventory_preserves_every_item_texel() {
        let atlas = Image {
            data: Some(pixels()),
            ..default()
        };
        for block in crate::world::Block::ALL {
            let name = FILES[block.tile(IVec3::Y) as usize];
            if name.starts_with("textures/items/")
                && block.tool_index().is_none()
                && !block.backpack()
            {
                let original = png(&read_texture(name), 64, 64).unwrap().into_rgba8();
                assert_eq!(
                    icon(&atlas, block).data.unwrap(),
                    original.into_raw(),
                    "{name}"
                );
            }
        }
    }

    #[test]
    fn legacy_items_and_missing_sprites_use_the_new_grid() {
        let old = include_bytes!("../assets/textures/blocks/stone.png");
        for bytes in [old.as_slice(), &[]] {
            assert_eq!(decode(bytes, "textures/items/rope").len(), 64 * 64 * 4);
            assert_eq!(decode(bytes, "textures/blocks/stone").len(), 32 * 32 * 4);
        }
    }

    #[test]
    fn shadow_fast_path_covers_only_opaque_tiles() {
        // Keep the UV cutoff in terrain_depth.wgsl in sync with the atlas.
        assert_eq!((Tile::LogTop as usize, COLS, ROWS, COUNT), (5, 10, 12, 114));
        for row in &pixels().as_chunks::<{ WIDTH * 4 }>().0[..STRIDE] {
            assert!(
                row[..Tile::LogTop as usize * STRIDE * 4]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|p| p[3] == 255)
            );
        }
    }
    #[test]
    fn packed_patch_preserves_solid_atlas_coordinates() {
        use bevy::math::IVec3;
        for block in crate::world::Block::ALL.into_iter().filter(|b| b.solid()) {
            for normal in [IVec3::X, IVec3::Y, IVec3::NEG_Y, IVec3::Z] {
                let tile = block.tile(normal);
                for u in 1..=REPEAT {
                    for v in 1..=REPEAT {
                        for (i, uv) in tile.packed_patch(u, v).into_iter().enumerate() {
                            for (packed, actual) in uv.into_iter().zip(tile.repeated(i, u, v)) {
                                assert!((packed as f32 / 65535. - actual).abs() <= 1. / 65535.);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn atlas_preserves_leaf_cutouts_and_tints_grass() {
        let data = pixels();
        let width = WIDTH;
        let mut holes = 0;
        for y in PAD..PAD + SIZE {
            for x in PAD..PAD + SIZE {
                let grass = (y * width + Tile::GrassTop as usize * STRIDE + x) * 4;
                assert!(data[grass + 1] > data[grass] && data[grass] > data[grass + 2]);
                assert_eq!(data[grass + 3], 255);
                let leaf = (y * width + Tile::Leaves as usize * STRIDE + x) * 4;
                holes += usize::from(data[leaf + 3] < 128);
            }
        }
        assert!(holes > 0 && holes < SIZE * SIZE);
    }
    #[test]
    fn narrow_beams_use_block_scale_bark() {
        let [a, b, c, _] = Tile::Birch.beam_uv(0.25, 1.5);
        assert_eq!(((c[0] - b[0]) * WIDTH as f32).round(), 8.);
        assert_eq!(((a[1] - b[1]) * HEIGHT as f32).round(), 48.);
    }
    #[test]
    fn sprigs_have_both_shadow_casters_and_gaps_at_mask_cutoff() {
        let data = pixels();
        for tile in [
            Tile::Sprigs,
            Tile::BirchSprigs,
            Tile::SpruceSprigs,
            Tile::BirchLeaves,
            Tile::SpruceLeaves,
        ] {
            let mut covered = 0;
            for y in PAD..PAD + SIZE {
                for x in PAD..PAD + SIZE {
                    let [u, v] = origin(tile as usize);
                    let i = ((y + v) * WIDTH + u + x) * 4;
                    covered += usize::from(data[i + 3] >= 128);
                }
            }
            assert!((1..SIZE * SIZE).contains(&covered));
        }
    }
    #[test]
    fn mip_cells_stay_separate_and_transparent_rgb_does_not_bleed() {
        let mut pixels = vec![0; WIDTH * HEIGHT * 4];
        for (i, p) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            p.copy_from_slice(if i % WIDTH >= STRIDE {
                &[0, 255, 0, 255]
            } else if i % 2 == 0 {
                &[255, 0, 0, 255]
            } else {
                &[0, 0, 255, 0]
            });
        }
        mip_chain(&mut pixels);
        let mut offset = WIDTH * HEIGHT * 4;
        for level in 1..MIPS {
            let side = STRIDE >> level;
            let edge = offset + side * 4;
            assert_eq!(
                &pixels[edge - 4..edge + 4],
                &[255, 0, 0, 128, 0, 255, 0, 255]
            );
            offset += side * side * COLS * ROWS * 4;
        }
        assert_eq!(offset, pixels.len());
    }
    #[test]
    fn missing_grass_overlay_is_transparent_but_missing_block_is_visible() {
        let missing = decode(&[], FILES[COUNT]);
        assert_eq!(missing, vec![0; SIZE * SIZE * 4]);
        let stone = decode(&[], FILES[Tile::Stone as usize]);
        assert!(stone.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 255));
    }

    #[test]
    fn transparent_overlay_leaves_dirt_unchanged() {
        let mut base = [90, 60, 30, 255];
        overlay(&mut base, &[255, 255, 255, 0]);
        assert_eq!(base, [90, 60, 30, 255]);
    }
    #[test]
    fn atlas_border_duplicates_edge_pixels() {
        let data = pixels();
        let width = WIDTH;
        for tile in 0..COUNT {
            let [u, v] = origin(tile);
            let edge = (v * width + u) * 4;
            let inner = edge + (width + 1) * 4;
            assert_eq!(&data[edge..edge + 4], &data[inner..inner + 4]);
        }
    }
}

#[test]
fn png_dimensions_are_bounded() {
    let bytes = include_bytes!("../assets/textures/blocks/stone.png");
    assert!(png(bytes, 32, 32).is_ok());
    assert!(png(bytes, 31, 32).is_err());
    assert!(png(bytes, 32, 31).is_err());
    assert!(png(&bytes[..8], 32, 32).is_err());
}

#[test]
fn merged_texture_repeats_without_gutters() {
    let data = tests::pixels();
    let pitch = WIDTH;
    let tile = Tile::GrassTop;
    let a = tile.repeated(0, 2, 4);
    let b = tile.repeated(2, 2, 4);
    assert_eq!(((b[0] - a[0]) * pitch as f32).round(), 128.);
    assert_eq!(((a[1] - b[1]) * HEIGHT as f32).round(), 64.);
    for y in 0..SIZE * REPEAT {
        for x in 0..SIZE * REPEAT {
            let sample = |x: usize, y: usize| {
                let i = ((y + PAD) * pitch + tile as usize * STRIDE + x + PAD) * 4;
                &data[i..i + 4]
            };
            assert_eq!(sample(x, y), sample(x % SIZE, y % SIZE));
        }
    }
}
