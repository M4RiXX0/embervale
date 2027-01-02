//! Compose 64 px source masks, then pack the visible faces at world pixel density.
use super::Look;
use crate::{game::Layer, textures::SPRITE};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Surface {
    Detail,
    Face,
    Briefs,
    Top,
    Weave,
    Linen,
    Skin,
    Hair,
    Sleeve,
    Gear(Layer, usize),
}

const NAMES: [&str; 4 * Layer::ALL.len() + 5] = [
    "weave",
    "skin",
    "hair",
    "sleeve",
    "cloth_head",
    "cloth_chest",
    "cloth_legs",
    "cloth_feet",
    "wood_head",
    "wood_chest",
    "wood_legs",
    "wood_feet",
    "iron_head",
    "iron_chest",
    "iron_legs",
    "iron_feet",
    "leather_head",
    "leather_chest",
    "leather_legs",
    "leather_feet",
    "linen",
];

const BYTES: usize = SPRITE * SPRITE * 4;
const FACE: usize = NAMES.len() + 1;
const BRIEFS: usize = FACE + 1;
const TOP: usize = BRIEFS + 3;
const BARE: usize = TOP + 3;
const CELLS: usize = BARE + 1;

fn load(name: &str) -> Vec<u8> {
    crate::textures::sprite(&format!("textures/characters/{name}"))
        .data
        .unwrap()
}

fn masks() -> &'static std::collections::HashMap<String, Vec<u8>> {
    static DATA: OnceLock<std::collections::HashMap<String, Vec<u8>>> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut names = [
            "teeth", "nose", "cheeks", "freckles", "scar", "paint", "glasses", "ear", "ear_elf",
        ]
        .map(String::from)
        .to_vec();
        for part in ["eyes", "iris", "lashes", "shine", "brows", "mouth"] {
            names.extend((0..4).map(|i| format!("{part}_{i}")));
        }
        for part in ["locks", "fringe"] {
            names.extend((0..7).map(|i| format!("{part}_{i}")));
        }
        for part in ["briefs_m", "briefs_f", "top"] {
            names.extend(["front", "back", "side"].map(|s| format!("{part}_{s}")));
        }
        names
            .into_iter()
            .map(|name| {
                let pixels = load(&name);
                (name, pixels)
            })
            .collect()
    })
}

/// Sample a silhouette at model resolution. Each column spans the first
/// through last opaque texel and can be extruded as a single solid strip.
pub(super) fn profile(
    name: &str,
    width: usize,
    height: usize,
) -> impl Iterator<Item = (f32, f32, f32)> {
    let mask = &masks()[name];
    (0..width).filter_map(move |x| {
        let u = (2 * x + 1) * SPRITE / (2 * width);
        let mut rows = (0..height).filter(|y| {
            let v = (2 * y + 1) * SPRITE / (2 * height);
            mask[(v * SPRITE + u) * 4 + 3] >= 128
        });
        let first = rows.next()?;
        let last = rows.next_back().unwrap_or(first);
        let px = 1. / super::PIXELS;
        Some((
            (x as f32 + 0.5) * px,
            first as f32 * px,
            (last + 1) as f32 * px,
        ))
    })
}

fn base() -> &'static [u8] {
    static DATA: OnceLock<Vec<u8>> = OnceLock::new();
    DATA.get_or_init(|| {
        NAMES
            .iter()
            .flat_map(|name| load(name))
            .chain(std::iter::repeat_n(255, BYTES))
            .collect()
    })
}

fn cell(data: &[u8], index: usize) -> &[u8] {
    &data[index * BYTES..(index + 1) * BYTES]
}

fn overlay(dst: &mut [u8], mask: &[u8], rgb: u32) {
    let [_, r, g, b] = rgb.to_be_bytes();
    for (out, src) in dst
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(mask.as_chunks::<4>().0)
    {
        let a = u32::from(src[3]);
        if a == 0 {
            continue;
        }
        for (i, c) in [r, g, b].into_iter().enumerate() {
            let tinted = u32::from(src[i]) * u32::from(c) / 255;
            out[i] = ((tinted * a + u32::from(out[i]) * (255 - a) + 127) / 255) as u8;
        }
    }
}

fn pixels(look: Look) -> Vec<u8> {
    use super::{INK, Race::*, Sex, head::mix};
    let palette = look.palettes();
    let [skin, hair, eye, cloth] = std::array::from_fn(|i| palette[i].1[look.colors[i]]);
    let [style, eyes, mouth, detail] = look.styles;
    let mut data = Vec::with_capacity(CELLS * BYTES);
    data.extend_from_slice(base());
    let masks = masks();
    let start = Surface::Hair.index() * BYTES;
    overlay(
        &mut data[start..start + BYTES],
        &masks[&format!("locks_{style}")],
        0x999999,
    );
    let mut bare = vec![255; BYTES];
    overlay(&mut bare, cell(base(), Surface::Skin.index()), skin);
    let mut face = bare.clone();
    let mut paint = |name: &str, c| overlay(&mut face, &masks[name], c);
    paint("cheeks", mix(skin, 0xee6056, 45));
    paint("nose", mix(skin, 0x43172b, 40));
    let dark = mix(hair, 0x100e22, 45);
    for (name, c) in [
        ("eyes", 0xfffaf1),
        ("iris", eye),
        ("lashes", INK),
        ("shine", 0xffffff),
        ("brows", dark),
    ] {
        paint(&format!("{name}_{eyes}"), c);
    }
    paint(&format!("mouth_{mouth}"), mix(skin, 0x481325, 80));
    if mouth == 2 {
        paint("teeth", 0xfff6e5);
    }
    match (detail, look.race) {
        (1, _) | (0, Halfling) => paint("freckles", mix(skin, 0x491321, 56)),
        (2, _) => paint("scar", mix(skin, 0x8e3545, 70)),
        (3, _) => paint("paint", cloth),
        (0, Dusk | HalfDusk) => paint("paint", eye),
        (4, _) => paint("glasses", INK),
        _ => {}
    }
    data.extend(face);
    let briefs = if look.sex == Sex::Male {
        "briefs_m"
    } else {
        "briefs_f"
    };
    let weave = cell(base(), Surface::Weave.index());
    let offset = (SPRITE * 4 + 16) * 4;
    let dye = u32::from_be_bytes([0, weave[offset], weave[offset + 1], weave[offset + 2]]);
    for garment in [briefs, "top"] {
        for side in ["front", "back", "side"] {
            let mut section = bare.clone();
            let mut fabric = masks[&format!("{garment}_{side}")].clone();
            for (p, l) in fabric
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(cell(base(), Surface::Linen.index()).as_chunks::<4>().0)
            {
                for i in 0..3 {
                    p[i] = (u16::from(p[i]) * u16::from(l[i]) / 255) as u8;
                }
            }
            overlay(&mut section, &fabric, dye);
            data.extend(section);
        }
    }
    data.extend(bare);
    data
}

// Pack patches in horizontal rows. Identical faces share a patch, including
// the two arms and the corresponding faces in the studio portrait.
const SIDE: usize = 512;

pub(crate) struct SkinAtlas {
    source: Vec<u8>,
    data: Vec<u8>,
    patches: std::collections::HashMap<(usize, UVec2), UVec2>,
    cursor: UVec2,
    row: u32,
}

impl SkinAtlas {
    pub fn new(look: Look) -> Self {
        Self {
            source: pixels(look),
            data: vec![255; SIDE * SIDE * 4],
            patches: default(),
            cursor: UVec2::ZERO,
            row: 0,
        }
    }

    pub fn image(self) -> Image {
        let mut image = Image::new(
            Extent3d {
                width: SIDE as u32,
                height: SIDE as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            self.data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::nearest();
        image
    }

    fn patch(&mut self, index: usize, size: UVec2) -> UVec2 {
        if let Some(&origin) = self.patches.get(&(index, size)) {
            return origin;
        }
        let (w, h) = (size.x as usize, size.y as usize);
        assert!(w > 0 && h > 0 && w <= SPRITE && h <= SPRITE);
        if self.cursor.x + size.x > SIDE as u32 {
            self.cursor = UVec2::new(0, self.cursor.y + self.row);
            self.row = 0;
        }
        let origin = self.cursor;
        assert!(origin.y + size.y <= SIDE as u32);
        self.cursor.x += size.x;
        self.row = self.row.max(size.y);
        self.patches.insert((index, size), origin);
        if index == Surface::Detail.index() {
            return origin;
        }
        // Average the source area of each texel before nearest sampling.
        // Narrow cuffs retain their trim and eyes retain their highlights.
        let src = cell(&self.source, index).as_chunks::<4>().0;
        for y in 0..h {
            for x in 0..w {
                let mut sum = [0u32; 3];
                let mut count = 0;
                for sy in y * SPRITE / h..(y + 1) * SPRITE / h {
                    for pixel in
                        &src[sy * SPRITE + x * SPRITE / w..sy * SPRITE + (x + 1) * SPRITE / w]
                    {
                        for i in 0..3 {
                            sum[i] += pixel[i] as u32;
                        }
                        count += 1;
                    }
                }
                let dst = ((origin.y as usize + y) * SIDE + origin.x as usize + x) * 4;
                self.data[dst..dst + 3]
                    .copy_from_slice(&sum.map(|v| ((v + count / 2) / count) as u8));
            }
        }
        origin
    }

    pub(super) fn uv(
        &mut self,
        surface: Surface,
        n: &[f32; 3],
        size: Vec2,
        corner: Vec2,
    ) -> [f32; 2] {
        let extent = (size * super::PIXELS).round().as_uvec2();
        let origin = self.patch(surface.side_index(n), extent);
        ((origin.as_vec2() + extent.as_vec2() * corner) / SIDE as f32).to_array()
    }

    pub fn tint(
        &mut self,
        surface: Surface,
        size: Vec2,
        local: Vec2,
        mut color: [u8; 4],
    ) -> [u8; 4] {
        let extent = (size * super::PIXELS).round().as_uvec2();
        let origin = self.patch(surface.index(), extent);
        let point = origin
            + (local * extent.as_vec2())
                .as_uvec2()
                .min(extent - UVec2::ONE);
        let offset = (point.y as usize * SIDE + point.x as usize) * 4;
        for (c, mask) in color[..3].iter_mut().zip(&self.data[offset..offset + 3]) {
            *c = (u16::from(*c) * u16::from(*mask) / 255) as u8;
        }
        color
    }
}

impl Surface {
    fn index(self) -> usize {
        match self {
            Self::Face => FACE,
            Self::Briefs => BRIEFS,
            Self::Top => TOP,
            Self::Detail => NAMES.len(),
            Self::Weave => 0,
            Self::Linen => NAMES.len() - 1,
            Self::Skin => 1,
            Self::Hair => 2,
            Self::Sleeve => 3,
            Self::Gear(layer, slot) => 4 + layer as usize * 4 + slot,
        }
    }

    fn side_index(self, n: &[f32; 3]) -> usize {
        match self {
            Self::Face if n[2] <= 0. => Self::Skin.index(),
            Self::Top | Self::Briefs if n[1] != 0. => BARE,
            Self::Top | Self::Briefs => {
                self.index()
                    + if n[2] > 0. {
                        0
                    } else if n[2] < 0. {
                        1
                    } else {
                        2
                    }
            }
            _ => self.index(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{avatar::Look, game::Gear};
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn layers_keep_transparent_pixels_and_tint_greys() {
        let mut dst = [10, 20, 30, 255, 10, 20, 30, 255, 10, 20, 30, 255];
        overlay(
            &mut dst,
            &[255, 255, 255, 0, 128, 128, 128, 255, 255, 255, 255, 128],
            0xff8000,
        );
        assert_eq!(dst, [10, 20, 30, 255, 128, 64, 0, 255, 133, 74, 15, 255]);
    }

    #[test]
    fn changing_iris_does_not_repaint_hair_or_clothing() {
        let mut look = Look::default();
        let original = pixels(look);
        look.colors[2] = (look.colors[2] + 1) % 6;
        let dyed = pixels(look);
        assert_ne!(cell(&original, FACE), cell(&dyed, FACE));
        for index in (0..CELLS).filter(|i| *i != FACE) {
            assert_eq!(cell(&original, index), cell(&dyed, index));
        }
    }

    #[test]
    fn face_and_underwear_are_mapped_to_the_correct_sides() {
        for (normal, index) in [
            (Vec3::Z, FACE),
            (-Vec3::Z, Surface::Skin.index()),
            (Vec3::X, Surface::Skin.index()),
        ] {
            assert_eq!(Surface::Face.side_index(&normal.to_array()), index);
        }
        for garment in [Surface::Briefs, Surface::Top] {
            for (offset, normal) in [Vec3::Z, -Vec3::Z, Vec3::X].into_iter().enumerate() {
                assert_eq!(
                    garment.side_index(&normal.to_array()),
                    garment.index() + offset
                );
            }
        }
    }

    #[test]
    fn source_masks_are_64px() {
        for name in NAMES.into_iter().chain(masks().keys().map(String::as_str)) {
            let path = crate::paths::assets().join(format!("textures/characters/{name}.png"));
            assert_eq!(image::image_dimensions(path).unwrap(), (64, 64));
        }
    }

    #[test]
    fn one_block_spans_64_texels_on_every_axis() {
        assert_eq!(super::super::PIXELS / crate::avatar::UNIT, 64.);
        for layer in Layer::ALL {
            let mut gear = Gear {
                clothes: [true; 4],
                ..default()
            };
            if layer != Layer::Cloth {
                gear.outer = [Some(layer); 4];
            }
            let mut atlas = SkinAtlas::new(default());
            let mesh = Look::default().mesh(gear, None, &mut atlas);
            for slot in 0..4 {
                let index = Surface::Gear(layer, slot).index();
                assert!(atlas.patches.keys().any(|(i, _)| *i == index));
            }
            let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!("missing UVs")
            };
            let positions = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            for (face, uv) in positions
                .as_chunks::<4>()
                .0
                .iter()
                .zip(uvs.as_chunks::<4>().0)
            {
                for i in 1..4 {
                    let distance = Vec3::from(face[0]).distance(face[i].into());
                    let texels = Vec2::from(uv[0]).distance(uv[i].into()) * SIDE as f32;
                    assert!((texels - distance * super::super::PIXELS).abs() < 0.001);
                }
            }
        }
    }
}
