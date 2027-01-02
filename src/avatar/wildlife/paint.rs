//! One atlas per species. The left tile contains the coloured coat, the
//! right tile supplies the finer neutral grain for tinted details.
use super::{Mesh, Model};
use bevy::mesh::VertexAttributeValues;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Paint {
    Glow,
    Shell,
    Wing,
    PerchBack,
    Fin,
    SeaBack,
    SeaFin,
    Belly,
    Gill,
    EyeRing,
    FishEye,
    Stripe,
    Shine,
    Emerald,
    Gold,
    Ink,
    Chest,
    Breast,
    Collar,
    Beak,
    Tip,
    Wattle,
    Iris,
    Pupil,
    Leg,
    Amber,
    Rust,
    Umber,
    Quill,
    DarkFox,
    Cream,
    DarkBoar,
    Bristle,
    DarkHare,
    White,
    DarkDeer,
    Pale,
    DarkChamois,
    Buff,
    Spot,
    Mane,
    Hoof,
    Brush,
    Snout,
    Nose,
    Pink,
    Antler,
    Beam,
    Branch,
    Point,
    Ivory,
    Tusk,
    Edge,
    Ear,
    Orange,
    Brown,
    Black,
    Glint,
    Shadow,
    Bone,
    DarkBear,
    Ruff,
    Muzzle,
    DarkWolf,
    Saddle,
    Chin,
    Claw,
    Highlight,
    Lip,
    Tongue,
    Inner,
    Tuft,
    Honey,
    Coat,
}
impl Paint {
    fn rgb(self) -> u32 {
        if self == Self::Coat {
            return 0xffffff;
        }
        static PALETTE: OnceLock<[u32; Paint::Coat as usize]> = OnceLock::new();
        PALETTE.get_or_init(|| {
            let pixels = crate::textures::sprite("textures/mobs/markings")
                .data
                .unwrap();
            std::array::from_fn(|i| {
                let x = 4 * (i % 16) + 2;
                let y = 4 * (i / 16) + 2;
                let p = (y * crate::textures::SPRITE + x) * 4;
                u32::from_be_bytes([0, pixels[p], pixels[p + 1], pixels[p + 2]])
            })
        })[self as usize]
    }
}

#[derive(Default)]
pub(super) struct Painted(Model<'static>);
impl Painted {
    pub(super) fn make_cube(&mut self, paint: Paint, pos: [f32; 3], size: [f32; 3]) -> Mesh {
        let mut cube = self.0.make_cube(paint.rgb(), pos, size, None);
        let Some(VertexAttributeValues::Float32x2(uv)) = cube.attribute_mut(Mesh::ATTRIBUTE_UV_0)
        else {
            unreachable!()
        };
        let offset = if paint == Paint::Coat { 0. } else { 0.5 };
        for point in uv {
            point[0] = point[0] * 0.5 + offset;
        }
        cube
    }
    pub(super) fn add(&mut self, paint: Paint, pos: [f32; 3], size: [f32; 3]) {
        let cube = self.make_cube(paint, pos, size);
        self.merge(cube);
    }
    pub(super) fn merge(&mut self, cube: Mesh) {
        self.0.merge(cube);
    }
    pub(super) fn finish(self) -> Mesh {
        self.0.mesh.unwrap()
    }
}
