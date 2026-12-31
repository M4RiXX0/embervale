use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const SIZE: usize = 32;
pub(crate) const SPRITE: usize = 64;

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
const COUNT: usize = Tile::Scales as usize + 1;
// Square-ish grid keeps both dimensions below the GPU texture limit.
const COLS: usize = 9;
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
    "textures/blocks/grass_block_side",
    "textures/blocks/stone",
    "textures/blocks/oak_log",
    "textures/blocks/oak_log_top",
    "textures/blocks/oak_leaves",
    "textures/blocks/planks",
    "textures/blocks/bricks",
    "textures/blocks/chest",
    "textures/blocks/stick",
    "textures/blocks/pebble",
    "textures/blocks/tuft",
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
    "textures/blocks/oak_sapling",
    "textures/blocks/birch_sapling",
    "textures/blocks/spruce_sapling",
    "textures/items/bark",
    "textures/blocks/birch_sprigs",
    "textures/blocks/spruce_sprigs",
    "textures/blocks/sand",
    "textures/blocks/sandstone",
    "textures/blocks/snow",
    "textures/blocks/poppy",
    "textures/blocks/daisy",
    "textures/blocks/cornflower",
    "textures/blocks/fern",
    "textures/blocks/reed",
    "textures/blocks/bush",
    "textures/blocks/raspberry_bush",
    "textures/blocks/blueberry_bush",
    "textures/blocks/mushroom",
    "textures/items/raspberry",
    "textures/items/blueberry",
    "textures/blocks/granite",
    "textures/blocks/basalt",
    "textures/blocks/limestone",
    "textures/blocks/slate",
    "textures/blocks/waterweed",
    "textures/blocks/heather",
    "textures/blocks/edelweiss",
    "textures/items/raw_meat",
    "textures/items/hide",
    "textures/items/bone",
    "textures/items/fur",
    "textures/items/tusk",
    "textures/items/horn",
    "textures/items/raw_fish",
    "textures/items/scales",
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
    Chest,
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
    RawMeat,
    Hide,
    Bone,
    Fur,
    Tusk,
    Horn,
    RawFish,
    Scales,
}
pub const WEAR: [Tile; 12] = [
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
];

// Ground cutouts use only the upper-left rectangle of their atlas cell.
// Shape and physical resolution stay independent of the GUI sprites.
impl Tile {
    pub fn extent(self) -> [usize; 2] {
        match self {
            Tile::Tuft => [32, 19],
            _ => [resolution(FILES[self as usize]); 2],
        }
    }
    fn coords(self, x: f32, y: f32) -> [f32; 2] {
        let [u, v] = origin(self as usize);
        [
            ((u + PAD) as f32 + x) / WIDTH as f32,
            ((v + PAD) as f32 + y) / HEIGHT as f32,
        ]
    }
    pub fn project(self, u: f32, v: f32) -> [f32; 2] {
        self.coords((0.5 + u) * SIZE as f32, (0.5 - v) * SIZE as f32)
    }
    fn region(self, corner: usize, width: usize, height: usize) -> [f32; 2] {
        let [u, v] = [[0., 1.], [0., 0.], [1., 0.], [1., 1.]][corner];
        self.coords(u * width as f32, v * height as f32)
    }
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
    let size = resolution(name);
    match png(bytes, 512, 512) {
        Ok(img) if img.width() == img.height() && (8..=512).contains(&img.width()) => img
            .resize_exact(
                size as u32,
                size as u32,
                image::imageops::FilterType::Nearest,
            )
            .into_rgba8()
            .into_raw(),
        _ => {
            warn!("assets/{name}.png: brak lub zly PNG (kwadrat 8-512 px)");
            if name == GRASS_OVERLAY {
                return vec![0; size * size * 4];
            }
            (0..size * size)
                .flat_map(|i| {
                    if (i / size / 8 + i % size / 8).is_multiple_of(2) {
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
    tint(&mut tiles[Tile::GrassTop as usize], GRASS);
    overlay(&mut tiles[Tile::GrassSide as usize], &layer);
    tint(&mut tiles[Tile::Leaves as usize], FOLIAGE);
    tint(&mut tiles[Tile::Sprigs as usize], FOLIAGE);
    {
        let tile = Tile::Tuft;
        let [w, h] = tile.extent();
        let pixels = &mut tiles[tile as usize];
        let source =
            image::RgbaImage::from_raw(SIZE as u32, SIZE as u32, std::mem::take(pixels)).unwrap();
        let patch = image::imageops::resize(
            &source,
            w as u32,
            h as u32,
            image::imageops::FilterType::Nearest,
        );
        for y in 0..SIZE {
            for x in 0..SIZE {
                pixels.extend_from_slice(
                    &patch.get_pixel(x.min(w - 1) as u32, y.min(h - 1) as u32).0,
                );
            }
        }
    }
    let width = WIDTH;
    let mut data = vec![0; width * HEIGHT * 4];
    for (tile, pixels) in tiles.iter().enumerate() {
        // Keep the 128 px patch and UV boundaries fixed: four blocks or two sprites.
        let side = resolution(FILES[tile]);
        let coord = |v: usize| v.saturating_sub(PAD).min(SIZE * REPEAT - 1) % side;
        for y in 0..STRIDE {
            for x in 0..STRIDE {
                let source = (coord(y) * side + coord(x)) * 4;
                let [u, v] = origin(tile);
                let target = ((y + v) * width + u + x) * 4;
                data[target..target + 4].copy_from_slice(&pixels[source..source + 4]);
            }
        }
    }
    data
}

// Stride is divisible by 16, so no 2x2 footprint crosses an atlas cell.
// Average linear light weighted by opacity, never the RGB of transparent holes.
fn mip_chain(data: &mut Vec<u8>) {
    let lut: [f32; 256] = std::array::from_fn(|i| linear(i as u8));
    let mut start = 0;
    for level in 0..MIPS - 1 {
        let h = HEIGHT >> level;
        let w = WIDTH >> level;
        let next = data.len();
        data.reserve(h * w);
        for y in (0..h).step_by(2) {
            for x in (0..w).step_by(2) {
                let mut rgb = [0.; 3];
                let mut alpha = 0u32;
                for k in [0, 1, w, w + 1] {
                    let i = start + 4 * (y * w + x + k);
                    let a = u32::from(data[i + 3]);
                    alpha += a;
                    for c in 0..3 {
                        rgb[c] += lut[data[i + c] as usize] * a as f32;
                    }
                }
                data.extend(rgb.map(|v| srgb(v / alpha.max(1) as f32)));
                data.push(((alpha + 2) / 4) as u8);
            }
        }
        start = next;
    }
}

pub fn atlas() -> Image {
    use std::{
        fs,
        hash::{DefaultHasher, Hash, Hasher},
    };
    let files = FILES.map(read_texture);
    let mut hash = DefaultHasher::new();
    (8u8, FILES, SIZE, SPRITE, GRASS, FOLIAGE, &files).hash(&mut hash);
    let key = hash.finish().to_string();
    let width = WIDTH;
    let dir = crate::paths::data().join(".cache");
    let path = dir.join("atlas.png");
    let stamp = dir.join("atlas.key");
    let data = crate::paths::read_config(&stamp)
        .ok()
        .filter(|s| s == &key)
        .and_then(|_| crate::paths::read_limited(&path, 2 * 1024 * 1024).ok())
        .and_then(|bytes| png(&bytes, width as u32, HEIGHT as u32).ok())
        .filter(|img| img.width() == width as u32 && img.height() == HEIGHT as u32)
        .map(|img| img.into_rgba8().into_raw())
        .unwrap_or_else(|| {
            let data = build(&files);
            use image::ImageEncoder;
            let mut encoded = Vec::new();
            if fs::create_dir_all(&dir).is_ok()
                && image::codecs::png::PngEncoder::new(&mut encoded)
                    .write_image(
                        &data,
                        width as u32,
                        HEIGHT as u32,
                        image::ExtendedColorType::Rgba8,
                    )
                    .is_ok()
                && crate::paths::replace(&path, &encoded).is_ok()
            {
                let _ = crate::paths::replace(&stamp, key.as_bytes());
            }
            data
        });
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: HEIGHT as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    mip_chain(image.data.as_mut().unwrap());
    image.texture_descriptor.mip_level_count = MIPS;
    let mut sampler = bevy::image::ImageSamplerDescriptor::nearest();
    sampler.mipmap_filter = bevy::image::ImageFilterMode::Linear;
    image.sampler = ImageSampler::Descriptor(sampler);
    image
}

/// Inverse project a cube onto a transparent sprite using the exact terrain atlas.
pub fn icon(atlas: &Image, block: crate::world::Block) -> Image {
    // Gatherables can have a separate inventory/hand sprite while their world
    // cutout and targeting mask keep using the original block texture.
    use crate::world::Block;
    let sprite = match block {
        Block::Flint => Some("flint"),
        Block::Branch => Some("branch"),
        b if b.gather() => FILES[b.tile(IVec3::Y) as usize].strip_prefix("textures/blocks/"),
        _ => None,
    };
    if let Some(base) = sprite {
        let name = format!("textures/items/{base}");
        let bytes = read_texture(&name);
        if !bytes.is_empty() {
            return sprite_image(decode(&bytes, &name));
        }
    }
    let pixels = atlas.data.as_ref().unwrap();
    let mut rgba = vec![0u8; SPRITE * SPRITE * 4];
    let side = SPRITE as f32;
    let half = side * 0.5;
    for (i, out) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = (i % SPRITE) as f32 + 0.5 - half;
        let y = (i / SPRITE) as f32 + 0.5;
        let (normal, u, v, shade) = if !block.placeable() {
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

fn sprite_image(rgba: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: SPRITE as u32,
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
            (Tile::Stick, 32, 32),
            (Tile::Tuft, 32, 19),
            (Tile::Stone, 32, 32),
            (Tile::Pebble, 32, 32),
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
            ("characters", 64),
            ("mobs", 64),
        ] {
            let path = crate::paths::assets().join("textures").join(dir);
            for entry in std::fs::read_dir(path).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_some_and(|ext| ext == "png") {
                    assert_eq!(
                        image::image_dimensions(&path).unwrap(),
                        (side, side),
                        "{}",
                        path.display()
                    );
                }
            }
        }
        for name in [
            "textures/mobs/wisp",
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
            if name.starts_with("textures/items/") && block.tool_index().is_none() {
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
        assert_eq!((Tile::Leaves as usize, COLS, ROWS, COUNT), (6, 9, 8, 71));
        for row in &pixels().as_chunks::<{ WIDTH * 4 }>().0[..STRIDE] {
            assert!(
                row[..6 * STRIDE * 4]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|p| p[3] == 255)
            );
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
