use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Race {
    #[default]
    Human,
    Elf,
    Dusk,
    Dwarf,
    HalfElf,
    Halfling,
    HalfDusk,
}
use Race::*;
const FLEECE: u32 = 0xffe6bc;
fn armor_color(layer: Layer) -> u32 {
    match layer {
        Layer::Leather => 0xa65534,
        Layer::Iron => IRON,
        _ => 0x976039,
    }
}
mod head;
mod wildlife;
pub(crate) use wildlife::{animal, firefly};
mod surface;
use crate::{game::Layer, world::Block};
pub use head::FEATURES;
pub(crate) use surface::{SkinAtlas, Surface};

pub(crate) const UNIT: f32 = 1. / 16.;
const PIXELS: f32 = crate::textures::SPRITE as f32 * UNIT;

// Model dimensions are whole texels. Half-texel centres keep odd widths
// symmetric, including the two arms and the centre of the face.
pub(crate) fn grid(size: [f32; 3]) -> [f32; 3] {
    ((Vec3::from(size) * PIXELS).round().max(Vec3::ONE) / PIXELS).to_array()
}

#[derive(Deserialize)]
pub(crate) struct RaceDefinition {
    pub(crate) hp: u32,
    pub(crate) mp: u32,
    pub(crate) hp_per_level: u32,
    pub(crate) mp_per_level: u32,
    name_key: String,
    skin: [u32; 6],
    hair: [u32; 6],
    race: Race,
}

#[derive(Deserialize)]
struct AppearanceCatalog {
    skin_key: String,
    hair_key: String,
    beard_key: String,
    eyes_key: String,
    eyes: [u32; 6],
    outfit_key: String,
    outfit: [u32; 6],
    races: Vec<RaceDefinition>,
}

fn appearance_catalog() -> &'static AppearanceCatalog {
    use std::sync::OnceLock;
    static CATALOG: OnceLock<AppearanceCatalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let catalog: AppearanceCatalog = crate::data::load_ron("races.ron")
            .unwrap_or_else(|error| panic!("Nie można wczytać definicji ras: {error}"));
        assert!(
            !catalog.skin_key.is_empty()
                && !catalog.hair_key.is_empty()
                && !catalog.beard_key.is_empty()
                && !catalog.eyes_key.is_empty()
                && !catalog.outfit_key.is_empty()
                && catalog.races.len() == Race::ALL.len()
                && Race::ALL.iter().all(|race| {
                    catalog
                        .races
                        .iter()
                        .filter(|definition| definition.race == *race)
                        .count()
                        == 1
                })
                && catalog.races.iter().all(|definition| {
                    !definition.name_key.is_empty()
                        && definition.hp > 0
                        && definition.mp > 0
                        && definition.hp_per_level > 0
                        && definition.mp_per_level > 0
                        && definition
                            .skin
                            .iter()
                            .chain(definition.hair.iter())
                            .all(|&color| color <= 0x00ff_ffff)
                })
                && catalog
                    .eyes
                    .iter()
                    .chain(catalog.outfit.iter())
                    .all(|&color| color <= 0x00ff_ffff),
            "Nieprawidłowy katalog ras lub palet wyglądu"
        );
        catalog
    })
}

impl Race {
    pub const ALL: [Self; 7] = [Human, Elf, Dusk, Dwarf, HalfElf, Halfling, HalfDusk];

    pub(crate) fn definition(self) -> &'static RaceDefinition {
        appearance_catalog()
            .races
            .iter()
            .find(|definition| definition.race == self)
            .expect("Brak definicji rasy")
    }

    pub fn name_key(self) -> &'static str {
        &self.definition().name_key
    }

    #[cfg(test)]
    fn skin(self) -> [u32; 6] {
        self.definition().skin
    }
}
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sex {
    #[default]
    Male,
    Female,
}
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    pub sex: Sex,
    pub race: Race,
    pub colors: [usize; 4],
    #[serde(default)]
    pub styles: [usize; 4],
}
pub fn color(n: u32) -> Color {
    Color::srgb_u8((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
impl Look {
    pub fn palettes(self) -> [(&'static str, [u32; 6]); 4] {
        let catalog = appearance_catalog();
        let race = self.race.definition();
        let hair_key = if self.race == Dwarf && self.sex == Sex::Male {
            &catalog.beard_key
        } else {
            &catalog.hair_key
        };
        [
            (&catalog.skin_key, race.skin),
            (hair_key, race.hair),
            (&catalog.eyes_key, catalog.eyes),
            (&catalog.outfit_key, catalog.outfit),
        ]
    }
    fn decode(text: &str) -> Option<Self> {
        let v: Self = ron::from_str(text).ok()?;
        v.valid().then_some(v)
    }
    pub(crate) fn valid(self) -> bool {
        let v = self;
        v.colors.iter().all(|&i| i < 6)
            && v.styles
                .iter()
                .zip(FEATURES)
                .all(|(&i, (_, choices))| i < choices.len())
    }
    pub fn load() -> Self {
        crate::paths::read_config(crate::paths::data().join("character.ron"))
            .ok()
            .and_then(|s| Self::decode(&s))
            .unwrap_or_default()
    }
    pub fn save(self) -> std::io::Result<()> {
        crate::paths::settings(
            "character.ron",
            ron::to_string(&self).map_err(std::io::Error::other)?,
        )
    }
}
// Bake the little blocks into one mesh; directional face shading keeps the
// palette readable independently of the world's sun and exposure.
#[derive(Default)]
struct Model<'a> {
    mesh: Option<Mesh>,
    atlas: Option<&'a mut SkinAtlas>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Arm {
    Left,
    Right,
}
/// The elbow is just behind the centre of the sleeve. The outside edge
/// stays closed on flexion and the grip stays fixed in the palm.
pub const ELBOW: Vec3 = Vec3::new(0., -4., -1.65);
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Segment {
    Upper(Arm),
    Forearm(Arm),
}
impl Segment {
    pub fn side(self) -> Arm {
        match self {
            Self::Upper(a) | Self::Forearm(a) => a,
        }
    }
}
impl Arm {
    pub fn side(self) -> f32 {
        if self == Self::Left { 1. } else { -1. }
    }
}
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Body {
    Head,
    Torso,
    Thigh(i8),
    Shin(i8),
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Portrait,
    Body(Body),
    Arm(Segment),
}
impl Model<'_> {
    fn add(&mut self, c: u32, pos: [f32; 3], size: [f32; 3]) {
        self.cuboid(c, pos, size, Some(Surface::Detail));
    }
    fn textured(&mut self, surface: Surface, c: u32, pos: [f32; 3], size: [f32; 3]) {
        self.cuboid(c, pos, size, Some(surface));
    }
    fn cuboid(&mut self, c: u32, pos: [f32; 3], size: [f32; 3], surface: Option<Surface>) {
        let cube = self.make_cube(c, pos, size, surface);
        self.merge(cube);
    }
    fn make_cube(
        &mut self,
        c: u32,
        pos: [f32; 3],
        size: [f32; 3],
        surface: Option<Surface>,
    ) -> Mesh {
        // Actors without a skin atlas are authored directly in world units.
        let size = if self.atlas.is_some() {
            grid(size)
        } else {
            let density = crate::textures::SPRITE as f32;
            size.map(|v| (v * density).round().max(1.) / density)
        };
        let mut cube = Mesh::from(Cuboid::from_size(size.into()))
            .transformed_by(Transform::from_translation(pos.into()));
        {
            let xyz = cube
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let normals = cube
                .attribute(Mesh::ATTRIBUTE_NORMAL)
                .unwrap()
                .as_float3()
                .unwrap();
            let uv = xyz
                .iter()
                .zip(normals)
                .map(|(&v, n)| {
                    let q = (Vec3::from(v) - Vec3::from(pos)) / Vec3::from(size);
                    let size = Vec3::from(size);
                    let (local, extent) = if n[0] != 0. {
                        (Vec2::new(-q.z * n[0], -q.y), size.zy())
                    } else if n[1] != 0. {
                        (Vec2::new(q.x, q.z * n[1]), size.xz())
                    } else {
                        (Vec2::new(q.x * n[2], -q.y), size.xy())
                    };
                    let corner = (local + Vec2::splat(0.5)).round();
                    if let (Some(surface), Some(atlas)) = (surface, self.atlas.as_deref_mut()) {
                        atlas.uv(surface, n, extent, corner)
                    } else {
                        // Crop the 64x64 coat instead of stretching it across tiny ears and paws.
                        let density = crate::textures::SPRITE as f32;
                        let origin = ((Vec2::ONE - extent) * (density * 0.5)).floor() / density;
                        (origin + corner * extent).to_array()
                    }
                })
                .collect::<Vec<_>>();
            cube.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
        }
        let rgb = color(c).to_linear();
        let normals = cube
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .unwrap()
            .as_float3()
            .unwrap();
        let colors = normals
            .iter()
            .map(|[x, y, z]| {
                let k = face_light(Vec3::new(*x, *y, *z));
                if surface == Some(Surface::Face) && *z > 0. {
                    [k, k, k, 1.]
                } else {
                    [rgb.red * k, rgb.green * k, rgb.blue * k, 1.]
                }
            })
            .collect::<Vec<_>>();
        cube.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        cube
    }
    fn merge(&mut self, cube: Mesh) {
        if let Some(mesh) = &mut self.mesh {
            mesh.merge(&cube).unwrap()
        } else {
            self.mesh = Some(cube)
        }
    }
}
fn face_light(n: Vec3) -> f32 {
    0.64 + 0.36 * n.y + 0.24 * n.z - 0.19 * n.x
}

// Replace only the back face. Its four edges stay flush with the hips,
// and the UVs still span one continuous rear panel.
fn round_seat(hips: &mut Mesh, atlas: &mut SkinAtlas, center: Vec3, size: Vec3) {
    use bevy::mesh::{Indices, PrimitiveTopology};
    let normals = hips
        .attribute(Mesh::ATTRIBUTE_NORMAL)
        .unwrap()
        .as_float3()
        .unwrap();
    let remaining = hips
        .indices()
        .unwrap()
        .iter()
        .filter(|&i| normals[i][2] >= 0.)
        .map(|i| i as u32)
        .collect();
    hips.insert_indices(Indices::U32(remaining));

    const STEPS: u32 = 4;
    let depth = 1. / PIXELS;
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    for row in 0..=STEPS {
        for col in 0..=STEPS {
            let uv = Vec2::new(col as f32, row as f32) / STEPS as f32;
            let x = 1. - 2. * uv.x;
            let y = 1. - 2. * uv.y;
            let dx = 1. - x * x;
            let dy = 1. - y * y;
            let pos = center + Vec3::new(x, y, -1.) * size * 0.5 - Vec3::Z * depth * dx * dy;
            let normal = Vec3::new(
                4. * depth * x * dy / size.x,
                4. * depth * y * dx / size.y,
                -1.,
            )
            .normalize();
            let k = face_light(normal);
            positions.push(pos.to_array());
            normals.push(normal.to_array());
            colors.push([k, k, k, 1.]);
            uvs.push(atlas.uv(Surface::Briefs, &Vec3::NEG_Z.to_array(), size.xy(), uv));
            if row < STEPS && col < STEPS {
                let a = row * (STEPS + 1) + col;
                let b = a + STEPS + 1;
                indices.extend([a, b, a + 1, a + 1, b, b + 1]);
            }
        }
    }
    let panel = Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(indices));
    hips.merge(&panel).unwrap();
}

const GOLD: u32 = 0xffc258;
pub fn ears() -> Mesh {
    let mut m = Model::default();
    for (x, z, h) in [(-0.2, 0.05, 0.7), (0., -0.16, 0.87), (0.2, 0.12, 0.61)] {
        m.add(0xb78d32, [x, h / 2., z], [0.044, h, 0.044]);
        for side in [-1., 1.] {
            m.add(
                0x929338,
                [x + side * 0.055, h * 0.54, z],
                [0.094, 0.04, 0.056],
            );
            m.add(
                0xb9a538,
                [x + side * 0.107, h * 0.54 + 0.052, z],
                [0.042, 0.13, 0.05],
            );
            for i in 0..4 {
                let t = i as f32;
                let width = 0.074 - t * 0.008;
                m.add(
                    if i % 2 == 0 { 0xffc146 } else { 0xe49d2b },
                    [
                        x + side * width * 0.43,
                        h - 0.09 + t * 0.064 + side * 0.013,
                        z,
                    ],
                    [width, 0.079, width * 1.52],
                );
            }
            m.add(
                0xffe98a,
                [x + side * 0.041, h + 0.166, z],
                [0.016, 0.116, 0.021],
            );
        }
        m.add(0xffeb87, [x, h + 0.15, z], [0.045, 0.103, 0.041]);
    }
    m.mesh.unwrap()
}
fn backpack(m: &mut Model<'_>, large: bool, leg: f32, w: f32, armored: bool) {
    let (width, height, depth) = if large {
        (w + 0.5, 8.5, 4.)
    } else {
        (w - 1., 6.5, 3.)
    };
    let y = leg + 5.25;
    let back = if armored { 2.75 } else { 2.5 };
    let z = -back - depth * 0.5;
    let flap = if large { 0xc9763e } else { 0xe9994c };
    let strap = 0x683824;
    let edge = 0x422935;
    m.textured(Surface::Weave, 0x985032, [0., y, z], [width, height, depth]);
    m.add(
        flap,
        [0., y + height * 0.32, z - 0.18],
        [width + 0.25, height * 0.38, depth + 0.25],
    );
    m.add(
        edge,
        [0., y + height * 0.12, z - depth * 0.5 - 0.25],
        [width, 0.25, 0.25],
    );
    m.add(
        0xb86737,
        [0., y - height * 0.22, z - depth * 0.5 - 0.35],
        [width * 0.64, 2.25, 1.],
    );
    m.add(
        flap,
        [0., y - height * 0.22 + 0.7, z - depth * 0.5 - 0.44],
        [width * 0.69, 1., 1.25],
    );
    m.add(
        GOLD,
        [0., y - height * 0.22 + 0.22, z - depth * 0.5 - 1.10],
        [0.65, 0.65, 0.25],
    );
    if large {
        m.textured(
            Surface::Weave,
            0x4ba292,
            [0., y + height * 0.5 + 0.7, z],
            [width + 1.5, 2., 2.75],
        );
        for side in [-1., 1.] {
            m.add(
                0x235f58,
                [side * (width * 0.5 + 0.78), y + height * 0.5 + 0.7, z],
                [0.25, 1.25, 1.75],
            );
        }
    }
    for side in [-1., 1.] {
        let x = side * width * 0.30;
        m.add(
            strap,
            [x, y + height * 0.22, z - depth * 0.5 - 0.4],
            [0.75, height * 0.57, 0.25],
        );
        m.add(
            GOLD,
            [x, y + height * 0.13, z - depth * 0.5 - 0.64],
            [1., 0.75, 0.25],
        );
        if large {
            m.add(strap, [x, y + height * 0.5 + 0.65, z], [0.75, 2.25, 3.]);
        }
        let x = side * w * 0.31;
        m.add(strap, [x, leg + 7., back + 0.12], [0.88, 6.75, 0.38]);
        m.add(strap, [x, leg + 10.20, 0.], [0.88, 0.55, back * 2. + 0.5]);
        m.add(GOLD, [x, leg + 5.7, back + 0.35], [1., 0.55, 0.25]);
    }
}

const TROUSERS: u32 = 0x414563;
const BOOT: u32 = 0x422c31;
const IRON: u32 = 0x899bb5;
const EDGE: u32 = 0xc4d1db;
const INK: u32 = 0x202136;
impl Look {
    fn dimensions(self) -> (f32, f32) {
        match self.race {
            Dwarf => (10., 8.),
            Halfling => (7.5, 8.5),
            Elf | Dusk => (7.5, 13.),
            HalfElf | HalfDusk => (7.75, 12.5),
            Human => (8., 12.),
        }
    }
    pub fn legs(self) -> f32 {
        self.dimensions().1
    }
    pub(crate) fn hip_offset(self) -> f32 {
        (self.dimensions().0 - if self.sex == Sex::Female { 0.5 } else { 0. }) * UNIT * 0.25
    }
    fn arm_width(self) -> f32 {
        match self.race {
            Dwarf => 4.25,
            Halfling => 3.25,
            _ if self.sex == Sex::Female => 3.5,
            _ => 4.,
        }
    }
    pub fn shoulder(self, arm: Arm) -> Vec3 {
        let width = self.dimensions().0 - if self.sex == Sex::Female { 0.5 } else { 0. };
        Vec3::new(
            arm.side() * (width + self.arm_width()) * 0.5,
            self.legs() + 9.,
            -0.25,
        )
    }
    pub fn mesh(self, gear: crate::game::Gear, bag: Option<Block>, atlas: &mut SkinAtlas) -> Mesh {
        self.build(gear, Part::Portrait, bag, atlas)
    }
    pub fn body(
        self,
        gear: crate::game::Gear,
        part: Body,
        bag: Option<Block>,
        atlas: &mut SkinAtlas,
    ) -> Mesh {
        self.build(gear, Part::Body(part), bag, atlas)
    }
    pub fn arm(self, gear: crate::game::Gear, part: Segment, atlas: &mut SkinAtlas) -> Mesh {
        let pivot = self.shoulder(part.side())
            + match part {
                Segment::Upper(_) => Vec3::ZERO,
                Segment::Forearm(_) => ELBOW,
            };
        self.build(gear, Part::Arm(part), None, atlas)
            .transformed_by(Transform::from_translation(-pivot))
    }
    fn build(
        self,
        gear: crate::game::Gear,
        part: Part,
        bag: Option<Block>,
        atlas: &mut SkinAtlas,
    ) -> Mesh {
        let palettes = self.palettes();
        let [skin, _, _, cloth] = std::array::from_fn(|i| palettes[i].1[self.colors[i]]);
        let mut m = Model {
            mesh: None,
            atlas: Some(atlas),
        };

        if part == Part::Body(Body::Head) {
            self.head(self.helmet(gear), |surface, rgb, pos, size| {
                m.textured(surface, rgb, pos, size)
            });
            return m.mesh.unwrap();
        }
        let female = self.sex == Sex::Female;
        let [_, shirt, pants, shoes] = gear.clothes;
        let plate = |i: usize| gear.outer[i].map(armor_color);
        let outfit = |i: usize| Surface::Gear(gear.outer[i].unwrap_or(Layer::Cloth), i);
        let (width, leg) = self.dimensions();
        let w = width - if female { 0.5 } else { 0. };
        let arm = self.arm_width();
        let shadow = |rgb: u32| ((rgb & 0xfefefe) >> 1) + ((rgb & 0xfcfcfc) >> 2);
        for joint in [Arm::Right, Arm::Left] {
            let side = joint.side();
            let upper = part == Part::Portrait || part == Part::Arm(Segment::Upper(joint));
            let forearm = part == Part::Portrait || part == Part::Arm(Segment::Forearm(joint));
            if upper || forearm {
                let Vec3 { x, z, .. } = self.shoulder(joint);
                let y = leg + 1.;
                let start: f32 = if forearm { -1. } else { 4. };
                let end: f32 = if upper { 9. } else { 4. };
                // End the skin inside the cuff. A second cap at the shoulder
                // would be coplanar with the sleeve in both projections.
                let bare_end = if shirt { 3.25 } else { end };
                if bare_end > start {
                    m.textured(
                        Surface::Skin,
                        skin,
                        [x, y + (bare_end + start) / 2., z],
                        [arm, bare_end - start, 4.],
                    );
                }
                if forearm && shirt && plate(1).is_none() {
                    m.add(shadow(cloth), [x, y + 3., z], [arm + 0.5, 0.5, 4.5]);
                    m.add(GOLD, [x, y + 3.375, z], [arm + 0.5, 0.25, 4.5]);
                }
                if shirt {
                    let cuff = start.max(3.);
                    m.textured(
                        Surface::Sleeve,
                        cloth,
                        [x, y + (end + cuff) / 2., z],
                        [arm + 0.25, end - cuff, 4.25],
                    );
                }
                if upper && let Some(c) = plate(1) {
                    m.textured(outfit(1), c, [x, y + 7.5, z], [arm + 0.75, 3.5, 4.75]);
                    m.add(
                        if gear.outer[1] == Some(Layer::Leather) {
                            FLEECE
                        } else {
                            shadow(c)
                        },
                        [x, y + 5.75, z],
                        [arm + 1., 0.5, 5.],
                    );
                    m.add(
                        GOLD,
                        [x + side * arm * 0.34, y + 6.5, z + 2.375],
                        [0.42, 0.42, 0.22],
                    );
                }
                if forearm && let Some(c) = plate(1) {
                    m.textured(outfit(1), c, [x, y + 2.7, z], [arm + 0.5, 2., 4.5]);
                    m.add(GOLD, [x, y + 2., z], [arm + 0.75, 0.25, 4.75]);
                }
                if part != Part::Portrait {
                    return m.mesh.unwrap();
                }
            }
            let thigh = part == Part::Portrait || part == Part::Body(Body::Thigh(side as i8));
            let shin = part == Part::Portrait || part == Part::Body(Body::Shin(side as i8));
            let x = side * w * 0.25;
            let knee = leg * 0.5;
            // Keep the same seam in the portrait and the articulated model.
            for (enabled, bottom, top) in [(thigh, knee, leg), (shin, 0., knee)] {
                if !enabled {
                    continue;
                }
                // Only expose the ankle below trousers. Hidden skin would
                // otherwise share the end caps of the articulated clothes.
                if !pants || bottom == 0. {
                    let end = if pants { 1.25 } else { top };
                    m.textured(
                        Surface::Skin,
                        skin,
                        [x, (bottom + end) * 0.5, 0.],
                        [w / 2. - 0.5, end - bottom, 4.],
                    );
                }
                if pants {
                    let hem = bottom.max(1.25);
                    m.textured(
                        Surface::Gear(Layer::Cloth, 2),
                        TROUSERS,
                        [x, (hem + top) * 0.5, 0.],
                        [w / 2. - 0.25, top - hem, 4.25],
                    );
                }
                if let Some(c) = plate(2) {
                    let hem = bottom.max(knee - 1.5);
                    m.textured(
                        outfit(2),
                        c,
                        [x, (hem + top) * 0.5, 0.],
                        [w / 2., top - hem, 4.5],
                    );
                }
            }
            if thigh && let Some(c) = plate(2) {
                m.add(shadow(c), [x, leg * 0.5, 2.25], [w / 2. - 0.38, 1.72, 0.36]);
                m.add(c, [x, leg * 0.52, 2.48], [w / 2. - 0.72, 1.18, 0.24]);
                m.add(GOLD, [x, leg * 0.46, 2.62], [w / 2. - 0.48, 0.32, 0.15]);
            }
            if shin && (shoes || plate(3).is_some()) {
                let foot = plate(3).unwrap_or(BOOT);
                m.textured(outfit(3), foot, [x, 1., 0.3], [w / 2. - 0.02, 2., 4.8]);
                m.add(INK, [x, 0.25, 0.3], [w / 2., 0.5, 5.25]);
                m.add(shadow(foot), [x, 1.52, 2.71], [w / 2. - 0.22, 0.55, 0.32]);
                m.add(GOLD, [x, 2.77, 2.34], [1., 0.45, 0.16]);
                m.textured(outfit(3), foot, [x, 2.55, 0.], [w / 2., 1.5, 4.6]);
            }
        }
        if matches!(part, Part::Body(Body::Thigh(_) | Body::Shin(_))) {
            return m.mesh.unwrap();
        }
        let waist = w - if female { 0.5 } else { 0. };
        // Contiguous sections of the torso, not clothing shells over the skin.
        let rise = if female { 3.5 } else { 4. };
        let hips = Vec3::new(w, rise, 4.25);
        if !pants && plate(2).is_none() {
            let center = Vec3::new(0., leg + rise * 0.5, 0.);
            let mut briefs = m.make_cube(
                0xffffff,
                center.to_array(),
                hips.to_array(),
                Some(Surface::Briefs),
            );
            round_seat(&mut briefs, m.atlas.as_deref_mut().unwrap(), center, hips);
            m.merge(briefs);
        } else {
            m.textured(
                Surface::Skin,
                skin,
                [0., leg + rise * 0.5, 0.],
                hips.to_array(),
            );
        }
        let waist_top = if female { 6. } else { 10. };
        m.textured(
            Surface::Skin,
            skin,
            [0., leg + (waist_top + rise) * 0.5, 0.],
            [waist, waist_top - rise, 4.2],
        );
        if female {
            let chest = Vec3::new(w, 4., 4.3);
            if shirt || plate(1).is_some() {
                m.textured(Surface::Skin, skin, [0., leg + 8., 0.], chest.to_array());
            } else {
                m.textured(Surface::Top, 0xffffff, [0., leg + 8., 0.], chest.to_array());
            }
        }
        if pants || plate(2).is_some() {
            m.textured(
                outfit(2),
                plate(2).unwrap_or(TROUSERS),
                [0., leg + 0.8, 0.],
                [w + 0.25, 3., 4.75],
            );
        }
        if shirt {
            if plate(1).is_none() {
                for side in [-1., 1.] {
                    for j in 0..3 {
                        let n = j as f32;
                        m.add(
                            shadow(cloth),
                            [side * (1.55 - 0.54 * n), leg + 9.7 - 0.52 * n, 2.57],
                            [0.7, 0.59, 0.18],
                        );
                    }
                }
                m.add(GOLD, [0., leg + 8.1, 2.59], [0.85, 0.85, 0.22]);
                m.add(INK, [0., leg + 8.1, 2.72], [0.4, 0.4, 0.1]);
                // Stitched placket, hem and belt pouch.
                m.add(shadow(cloth), [0., leg + 5.4, 2.53], [0.52, 4.65, 0.1]);
                for i in 0..3 {
                    m.add(
                        GOLD,
                        [0., leg + 4. + i as f32 * 1.35, 2.62],
                        [0.32, 0.32, 0.13],
                    );
                }
                m.add(shadow(cloth), [0., leg + 3.125, 0.], [w + 0.5, 0.5, 5.25]);
                m.add(BOOT, [w * 0.33, leg + 2.05, 2.97], [1.65, 1.9, 0.75]);
                m.add(0x966340, [w * 0.33, leg + 2.56, 3.36], [1.7, 0.75, 0.18]);
                m.add(GOLD, [w * 0.33, leg + 2.26, 3.51], [0.36, 0.36, 0.18]);
            }
            m.textured(
                Surface::Gear(Layer::Cloth, 1),
                cloth,
                [0., leg + 6., 0.],
                [w + 0.25, 8.5, 5.],
            );
        }
        if let Some(c) = plate(1) {
            m.textured(outfit(1), c, [0., leg + 6., 0.], [w + 0.45, 7.3, 5.4]);
            for side in [-1., 1.] {
                m.add(
                    shadow(c),
                    [side * (w * 0.5 - 0.44), leg + 6.18, 2.79],
                    [0.52, 6.6, 0.24],
                );
                for height in [4.1, 8.52] {
                    m.add(
                        GOLD,
                        [side * (w * 0.5 - 0.44), leg + height, 2.96],
                        [0.37, 0.37, 0.16],
                    );
                }
            }
            if gear.outer[1] == Some(Layer::Leather) {
                for side in [-1., 1.] {
                    m.add(
                        FLEECE,
                        [side * w * 0.32, leg + 9.61, 0.],
                        [w * 0.49, 1.125, 5.75],
                    );
                    m.add(
                        0xd7ae7f,
                        [side * w * 0.23, leg + 8.94, 2.77],
                        [w * 0.286, 0.8, 0.55],
                    );
                    m.add(
                        FLEECE,
                        [side * w * 0.18, leg + 8.61, 2.87],
                        [w * 0.18, 0.5, 0.52],
                    );
                }
                m.add(BOOT, [0., leg + 5.88, 2.71], [1.875, 3.55, 0.34]);
                for i in 0..3 {
                    m.add(
                        0xf8c786,
                        [0., leg + 4.75 + i as f32, 2.95],
                        [1.52, 0.36, 0.22],
                    );
                }
            } else {
                for j in 0..3 {
                    m.add(
                        BOOT,
                        [0., leg + 3.4 + j as f32 * 1.8, 2.72],
                        [w, 0.18, 0.14],
                    );
                }
            }
        }
        if shirt || plate(1).is_some() {
            m.add(BOOT, [0., leg + 2.375, 0.], [w + 0.75, 1., 5.75]);
            m.add(GOLD, [0., leg + 2.375, 2.875], [1.5, 1., 0.25]);
        }
        if let Some(b) = bag {
            backpack(
                &mut m,
                b == Block::LargeBackpack,
                leg,
                w,
                plate(1).is_some(),
            );
        }
        if part != Part::Portrait {
            return m.mesh.unwrap();
        }
        let h = leg + 14.;
        self.head(self.helmet(gear), |surface, rgb, [x, y, z], size| {
            m.textured(surface, rgb, [x, y + h, z], size)
        });
        m.mesh.unwrap()
    }
}
/// Held and dropped items share a 3/8-block model. Keep the 64 px UI
/// source independent of the 24 physical texels spanning its silhouette.
pub(crate) fn item_mesh(image: &Image) -> Mesh {
    use crate::textures::SPRITE;
    const SIDE: usize = 24;
    let src = image.data.as_ref().unwrap().as_chunks::<4>().0;
    let pixels: [[u8; 4]; SIDE * SIDE] = std::array::from_fn(|i| {
        let sample = |v| (2 * v + 1) * SPRITE / (2 * SIDE);
        src[sample(i / SIDE) * SPRITE + sample(i % SIDE)]
    });
    let step = 1. / PIXELS;
    // Extrude the silhouette only: no faces between neighbouring pixels.
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let solid = |x: i32, y: i32| {
        (0..SIDE as i32).contains(&x)
            && (0..SIDE as i32).contains(&y)
            && pixels[y as usize * SIDE + x as usize][3] >= 128
    };
    for (index, p) in pixels.iter().enumerate() {
        let (x, y) = (index % SIDE, index / SIDE);
        if p[3] < 128 {
            continue;
        }
        let c = Color::srgb_u8(p[0], p[1], p[2]).to_linear();
        let center = Vec3::new(
            (x as f32 + 0.5 - SIDE as f32 * 0.5) * step,
            (SIDE as f32 * 0.5 - y as f32 - 0.5) * step,
            0.,
        );
        for (u, v, shade) in [
            (Vec3::X, Vec3::Y, 1.),
            (-Vec3::X, Vec3::Y, 0.9),
            (Vec3::Y, Vec3::Z, 0.55),
            (-Vec3::Y, Vec3::Z, 0.68),
            (Vec3::Z, Vec3::X, 0.85),
            (-Vec3::Z, Vec3::X, 0.42),
        ] {
            let normal = u.cross(v);
            if normal.z == 0. && solid(x as i32 + normal.x as i32, y as i32 - normal.y as i32) {
                continue;
            }
            for corner in [-u - v, u - v, u + v, -u - v, u + v, -u + v] {
                positions.push(
                    (center + (corner + normal) * Vec3::new(step * 0.5, step * 0.5, step))
                        .to_array(),
                );
                normals.push(normal.to_array());
                colors.push([c.red * shade, c.green * shade, c.blue * shade, 1.]);
            }
        }
    }
    Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn held_and_dropped_items_have_one_texel_per_sixty_fourth_of_a_block() {
        let mesh = item_mesh(&crate::textures::sprite("textures/items/boar_meat"));
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        assert!(!positions.is_empty());
        for face in positions.as_chunks::<6>().0 {
            let origin = Vec3::from(face[0]);
            for corner in [face[1], face[5]] {
                let edge = (Vec3::from(corner) - origin).abs() * UNIT * 64.;
                assert!(
                    edge == Vec3::X || edge == Vec3::Y || edge == 2. * Vec3::Z,
                    "{edge:?}"
                );
            }
        }
    }

    #[test]
    fn legacy_style_and_invalid_indices() {
        let profile = Look::decode("(sex:Female,race:Elf,colors:(0,3,2,1))").unwrap();
        assert_eq!(profile.styles, [0; 4]);
        assert_eq!(profile.race, Elf);
        assert_eq!(profile.colors, [0, 3, 2, 1]);
        for (i, (_, choices)) in FEATURES.iter().enumerate() {
            let mut look = profile;
            look.cycle(i, -1);
            assert_eq!(look.styles[i], choices.len() - 1);
            look.cycle(i, 1);
            assert_eq!(look, profile);
            look.styles[i] = choices.len();
            assert!(Look::decode(&ron::to_string(&look).unwrap()).is_none());
        }
    }
    #[test]
    fn profiles_round_trip_and_reject_invalid_swatches() {
        for race in Race::ALL {
            let look = Look {
                race,
                sex: Sex::Male,
                colors: [5, 4, 3, 2],
                styles: [4, 2, 1, 3],
            };
            assert_eq!(Look::decode(&ron::to_string(&look).unwrap()), Some(look));
        }
        assert!(Look::decode("(race:Elf,colors:(6,0,0,0))").is_none());
        assert!(Look::decode("invalid").is_none());
    }
    #[test]
    fn race_catalog_contains_stats_and_appearance_palettes() {
        for race in Race::ALL {
            assert!(!race.name_key().is_empty());
            let pools = race.pools(1);
            assert!(pools.hp > 0 && pools.mp > 0);

            let look = Look { race, ..default() };
            for (_, palette) in look.palettes() {
                assert!(palette.iter().all(|&color| color <= 0x00ff_ffff));
            }
        }
    }

    #[test]
    fn elves_have_separate_light_and_dark_palettes() {
        for n in Elf.skin() {
            assert!(color(n).to_linear().red > 0.6);
        }
        for n in Dusk.skin() {
            assert!(color(n).to_linear().red < 0.2);
        }
    }
    #[test]
    fn only_the_rear_panel_curves_and_arms_mirror_each_other() {
        for race in Race::ALL {
            for sex in [Sex::Male, Sex::Female] {
                let look = Look {
                    race,
                    sex,
                    ..default()
                };
                let mut atlas = SkinAtlas::new(look);
                let torso = look.body(default(), Body::Torso, None, &mut atlas);
                let positions = torso
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                let half_depth = 2.125;
                let rear = -half_depth - 1. / PIXELS;
                assert!(positions.iter().any(|v| v[2] == rear));
                for v in positions {
                    assert!(v[1] <= look.legs() + 10.001);
                    assert!(
                        v[0].abs()
                            <= look.dimensions().0 * 0.5
                                - if sex == Sex::Female { 0.25 } else { 0. }
                                + 0.001
                    );
                    assert!((rear..=half_depth).contains(&v[2]));
                    if v[2] < -half_depth {
                        assert!(v[1] > look.legs() && v[1] < look.legs() + 4.);
                    }
                }
                let left = look.arm(default(), Segment::Forearm(Arm::Left), &mut atlas);
                let right = look.arm(default(), Segment::Forearm(Arm::Right), &mut atlas);
                let bottom = |mesh: &Mesh| {
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                        .unwrap()
                        .as_float3()
                        .unwrap()
                        .iter()
                        .map(|p| p[1])
                        .fold(f32::INFINITY, f32::min)
                };
                for (side, mesh) in [(Arm::Left, &left), (Arm::Right, &right)] {
                    assert!(
                        (bottom(mesh) + look.shoulder(side).y + ELBOW.y - bottom(&torso)).abs()
                            < 0.001
                    );
                }
                assert_eq!(left.count_vertices(), 24);
                assert_eq!(left.count_vertices(), right.count_vertices());
                let mirror = Vec3::new(-1., 1., 1.);
                assert_eq!(look.shoulder(Arm::Left) * mirror, look.shoulder(Arm::Right));
            }
        }
    }
    #[test]
    fn rear_panel_stays_inside_the_tunic_without_trousers() {
        let gear = crate::game::Gear {
            clothes: [false, true, false, false],
            ..default()
        };
        for sex in [Sex::Male, Sex::Female] {
            let look = Look { sex, ..default() };
            let torso = look.body(gear, Body::Torso, None, &mut SkinAtlas::new(look));
            let vertices = torso
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let center_y = look.legs() + if sex == Sex::Male { 2. } else { 1.75 };
            let rear = vertices
                .iter()
                .filter(|v| v[0] == 0. && v[1] == center_y)
                .map(|v| v[2])
                .fold(f32::INFINITY, f32::min);
            assert_eq!(rear, -2.375);
        }
    }

    #[test]
    fn sleeve_covers_skin_at_both_shoulders() {
        let gear = crate::game::Gear {
            clothes: [false, true, false, false],
            ..default()
        };
        for race in Race::ALL {
            for sex in [Sex::Male, Sex::Female] {
                let look = Look {
                    race,
                    sex,
                    ..default()
                };
                let mut atlas = SkinAtlas::new(look);
                for hand in [false, true] {
                    let mesh = if hand {
                        look.arm(gear, Segment::Forearm(Arm::Right), &mut atlas)
                    } else {
                        look.mesh(gear, None, &mut atlas)
                    };
                    let positions = mesh
                        .attribute(Mesh::ATTRIBUTE_POSITION)
                        .unwrap()
                        .as_float3()
                        .unwrap();
                    // Each cuboid contributes 24 vertices: arm, cuff, trim, sleeve.
                    let end = |part: usize| {
                        positions[24 * part..24 * (part + 1)]
                            .iter()
                            .map(|p| p[1])
                            .fold(f32::NEG_INFINITY, f32::max)
                    };
                    assert!(end(0) < end(3) - 0.5);
                    if !hand {
                        assert!(end(5) < end(8) - 1.);
                    }
                }
            }
        }
    }
    #[test]
    fn all_models_build_with_and_without_gear() {
        for race in Race::ALL {
            for sex in [Sex::Male, Sex::Female] {
                let look = Look {
                    race,
                    sex,
                    ..default()
                };
                for armor in [
                    default(),
                    crate::game::Gear {
                        clothes: [true; 4],
                        outer: [Some(crate::game::Layer::Iron); 4],
                        ..default()
                    },
                    crate::game::Gear {
                        clothes: [true; 4],
                        outer: [Some(crate::game::Layer::Wood); 4],
                        ..default()
                    },
                ] {
                    let mut atlas = SkinAtlas::new(look);
                    let body = look.mesh(armor, Some(Block::LargeBackpack), &mut atlas);
                    let upper = look.arm(armor, Segment::Upper(Arm::Right), &mut atlas);
                    let lower = look.arm(armor, Segment::Forearm(Arm::Right), &mut atlas);
                    // In the bind pose there is no gap between the sections.
                    let extent = |mesh: &Mesh, y: f32| {
                        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                            .unwrap()
                            .as_float3()
                            .unwrap()
                            .iter()
                            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
                                (lo.min(p[1] + y), hi.max(p[1] + y))
                            })
                    };
                    let (lo, seam) = extent(&lower, ELBOW.y);
                    let (joint, hi) = extent(&upper, 0.);
                    assert_eq!((lo, seam, joint), (-9., -4., -4.));
                    assert!((1. ..=1.25).contains(&hi));
                    if armor == crate::game::Gear::default() {
                        assert_eq!(upper.count_vertices(), 24);
                        assert_eq!(lower.count_vertices(), 24);
                    } else {
                        assert!(upper.count_vertices() > 24);
                        assert!(lower.count_vertices() > 24);
                    }
                    assert!(
                        body.count_vertices() > upper.count_vertices() + lower.count_vertices()
                    );
                    assert!(body.contains_attribute(Mesh::ATTRIBUTE_COLOR));
                }
            }
        }
        for i in 0..10 {
            let kind = if i < 5 { "stone" } else { "basic" };
            let image = crate::textures::sprite(&format!("textures/items/{kind}{}", i % 5));
            assert!(item_mesh(&image).count_vertices() > 24);
        }
    }
}
