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
        v.colors.iter().all(|&i| i < 6).then_some(v)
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
struct Model(Option<Mesh>);
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Arm {
    Left,
    Right,
}
impl Arm {
    pub fn side(self) -> f32 {
        if self == Self::Left { 1. } else { -1. }
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Portrait,
    Torso,
    Leg(i8),
    Arm(Arm),
}
#[derive(Clone, Copy)]
enum Underwear {
    Briefs(Sex),
    Bra,
}
impl Underwear {
    // Half a face, from centre to edge, bottom row first. Digits select
    // weave rows; dots leave skin visible. Mirror for the other half.
    fn pattern(self, normal: Vec3) -> &'static [&'static [u8; 8]] {
        match self {
            Self::Briefs(Sex::Male) if normal.z > 0. => &[
                b"000.....",
                b"1110....",
                b"222310..",
                b"33324410",
                b"44424444",
                b"44434444",
                b"55555555",
                b"66666666",
            ],
            Self::Briefs(Sex::Male) if normal.z < 0. => &[
                b"000000..",
                b"11111110",
                b"22222222",
                b"33333333",
                b"44444444",
                b"44444444",
                b"55555555",
                b"66666666",
            ],
            Self::Briefs(Sex::Male) => &[
                b"........",
                b"........",
                b"00000000",
                b"33333333",
                b"44444444",
                b"44444444",
                b"55555555",
                b"66666666",
            ],
            Self::Briefs(Sex::Female) if normal.z > 0. => &[
                b"00......",
                b"111.....",
                b"2222....",
                b"333333..",
                b"44444444",
                b"55555555",
                b"66666666",
            ],
            Self::Briefs(Sex::Female) if normal.z < 0. => &[
                b"0000....",
                b"111111..",
                b"2222222.",
                b"33333333",
                b"44444444",
                b"55555555",
                b"66666666",
            ],
            Self::Briefs(Sex::Female) => &[
                b"........",
                b"........",
                b"........",
                b"........",
                b"44444444",
                b"55555555",
                b"66666666",
            ],
            Self::Bra if normal.z > 0. => &[
                b"66666666",
                b"22222222",
                b"23333333",
                b"34444443",
                b".3444442",
                b"...3332.",
                b"....33..",
                b"....33..",
            ],
            Self::Bra => {
                if normal.z < 0. {
                    &[
                        b"66666666",
                        b"22222222",
                        b"33333333",
                        b"33333333",
                        b"....33..",
                        b"....33..",
                        b"....33..",
                        b"....33..",
                    ]
                } else {
                    &[
                        b"66666666",
                        b"22222222",
                        b"33333333",
                        b"33333333",
                        b"........",
                        b"........",
                        b"........",
                        b"........",
                    ]
                }
            }
        }
    }
}
impl Model {
    fn add(&mut self, c: u32, pos: [f32; 3], size: [f32; 3]) {
        let mut cube = Mesh::from(Cuboid::from_size(size.into()))
            .transformed_by(Transform::from_translation(pos.into()));
        // Sixteen model units per world block. Project two texels per unit.
        let origin = Vec3::from_array(pos);
        let xyz = cube
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        let uv: Vec<[f32; 2]> = xyz
            .iter()
            .zip(
                cube.attribute(Mesh::ATTRIBUTE_NORMAL)
                    .unwrap()
                    .as_float3()
                    .unwrap(),
            )
            .map(|(&v, n)| {
                let q = (Vec3::from_array(v) - origin) * 2.;
                let st = if n[0] != 0. {
                    q.zy()
                } else if n[1] != 0. {
                    q.xz()
                } else {
                    q.xy()
                };
                ((st + Vec2::splat(32.)) / 64.).to_array()
            })
            .collect();
        cube.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
        let rgb = color(c).to_linear();
        let normals = cube
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .unwrap()
            .as_float3()
            .unwrap();
        let colors = normals
            .iter()
            .map(|[x, y, z]| {
                let k = 0.64 + 0.36 * y + 0.24 * z - 0.19 * x;
                [rgb.red * k, rgb.green * k, rgb.blue * k, 1.]
            })
            .collect::<Vec<_>>();
        cube.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        self.merge(cube);
    }
    // Replace the body section, never stack a clothing shell over it.
    fn underwear(&mut self, skin: u32, base: f32, size: Vec3, garment: Underwear) {
        let mut points = Vec::new();
        let mut normals = Vec::new();
        let mut colors = Vec::new();
        let mut uvs = Vec::new();
        let mut quad = |n: Vec3, origin: Vec3, u: Vec3, v: Vec3, cloth: bool, row: usize| {
            let rgb = color(if cloth { 0xffffff } else { skin }).to_linear();
            let shade = 0.64 + 0.36 * n.y + 0.24 * n.z - 0.19 * n.x;
            for (a, b) in [(0., 0.), (1., 0.), (1., 1.), (0., 0.), (1., 1.), (0., 1.)] {
                let point = origin + u * a + v * b;
                points.push((point + Vec3::Y * base).to_array());
                normals.push(n.to_array());
                colors.push([rgb.red * shade, rgb.green * shade, rgb.blue * shade, 1.]);
                let x = if n.x != 0. { point.z } else { point.x };
                let uv = if cloth {
                    Vec2::new(16. + x * 2., row as f32 + 0.5)
                } else {
                    Vec2::splat(32.) + Vec2::new(x, point.y) * 2.
                };
                uvs.push((uv / 64.).to_array());
            }
        };
        let half = size * 0.5;
        for n in [Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X] {
            let across = Vec3::Y.cross(n);
            let width = across.dot(size).abs();
            let pattern = garment.pattern(n);
            let dy = Vec3::Y * (size.y / pattern.len() as f32);
            let dx = across * (width / 16.);
            for (row, half_row) in pattern.iter().enumerate() {
                let start = n * half + dy * row as f32 - dx * 8.;
                // Merge adjacent pixels with the same material into one strip.
                let pixel = |i: usize| half_row[if i < 8 { 7 - i } else { i - 8 }];
                let mut left = 0;
                while left < 16 {
                    let value = pixel(left);
                    let mut right = left + 1;
                    while right < 16 && pixel(right) == value {
                        right += 1;
                    }
                    quad(
                        n,
                        start + dx * left as f32,
                        dx * (right - left) as f32,
                        dy,
                        value != b'.',
                        value.saturating_sub(b'0') as usize,
                    );
                    left = right;
                }
            }
        }
        for n in [Vec3::Y, Vec3::NEG_Y] {
            let u = Vec3::X * size.x;
            let v = n.cross(Vec3::X) * size.z;
            quad(
                n,
                Vec3::Y * half.y + n * half - (u + v) * 0.5,
                u,
                v,
                matches!(garment, Underwear::Briefs(_)),
                1,
            );
        }
        let normals_count = points.len() as u32;
        self.merge(
            Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, default())
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
                .with_inserted_indices(bevy::mesh::Indices::U32((0..normals_count).collect())),
        );
    }
    fn merge(&mut self, cube: Mesh) {
        if let Some(mesh) = &mut self.0 {
            mesh.merge(&cube).unwrap()
        } else {
            self.0 = Some(cube)
        }
    }
}
const GOLD: u32 = 0xffc258;
pub fn wisp() -> Mesh {
    let mut m = Model::default();
    m.add(0x563079, [0., 0., 0.], [0.83, 0.68, 0.68]);
    m.add(0x301e4e, [0., -0.05, 0.33], [0.75, 0.38, 0.12]);
    for side in [-1., 1.] {
        m.add(0xffad43, [side * 0.18, 0., 0.41], [0.17, 0.11, 0.07]);
        m.add(0xc895fa, [side * 0.34, 0.4, 0.], [0.15, 0.26, 0.19]);
        m.add(0x843d9c, [side * 0.49, -0.17, 0.], [0.17, 0.23, 0.38]);
        m.add(0xaa5cad, [side * 0.23, -0.37, 0.], [0.17, 0.19, 0.31]);
    }
    m.0.unwrap()
}
pub fn ears() -> Mesh {
    let mut m = Model::default();
    for (x, z, h) in [(-0.2, 0.05, 0.7), (0., -0.16, 0.87), (0.2, 0.12, 0.61)] {
        m.add(0xb78d32, [x, h / 2., z], [0.044, h, 0.044]);
        m.add(0xffc146, [x, h, z], [0.13, 0.26, 0.13]);
        m.add(0xffeb87, [x, h + 0.15, z], [0.07, 0.08, 0.07]);
    }
    m.0.unwrap()
}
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
            -0.22,
        )
    }
    pub fn mesh(self, gear: crate::game::Gear) -> Mesh {
        self.build(gear, Part::Portrait)
    }
    pub fn body(self, gear: crate::game::Gear, part: i8) -> Mesh {
        self.build(
            gear,
            if part == 0 {
                Part::Torso
            } else {
                Part::Leg(part)
            },
        )
    }
    pub fn arm(self, gear: crate::game::Gear, arm: Arm) -> Mesh {
        self.build(gear, Part::Arm(arm))
            .transformed_by(Transform::from_translation(-self.shoulder(arm)))
    }
    fn build(self, gear: crate::game::Gear, part: Part) -> Mesh {
        let palettes = self.palettes();
        let [skin, hair, eye, cloth] = std::array::from_fn(|i| palettes[i].1[self.colors[i]]);
        let race = self.race;
        let mut m = Model::default();
        use crate::game::Layer;
        let female = self.sex == Sex::Female;
        let [hat, shirt, pants, shoes] = gear.clothes;
        let plate =
            |i: usize| gear.outer[i].map(|l| if l == Layer::Iron { IRON } else { 0x976039 });
        let helm = hat || plate(0).is_some();
        let cap = plate(0).unwrap_or(cloth);
        let (width, leg) = self.dimensions();
        let w = width - if female { 0.5 } else { 0. };
        let arm = self.arm_width();
        let shadow = |rgb: u32| ((rgb & 0xfefefe) >> 1) + ((rgb & 0xfcfcfc) >> 2);
        for joint in [Arm::Right, Arm::Left] {
            let side = joint.side();
            if part == Part::Portrait || part == Part::Arm(joint) {
                let x = side * (w + arm) * 0.5;
                let y = leg + 1.;
                let end = 9.;
                let z = -0.22;
                // End the skin inside the cuff. A second cap at the shoulder
                // would be coplanar with the sleeve in both projections.
                let bare_end = if shirt { 3.12 } else { end };
                m.add(
                    skin,
                    [x, y + (bare_end - 1.) / 2., z],
                    [arm, bare_end + 1., 4.],
                );
                if shirt && plate(1).is_none() {
                    m.add(shadow(cloth), [x, y + 3., z], [arm + 0.24, 0.48, 4.14]);
                    m.add(GOLD, [x, y + 3.35, z], [arm + 0.23, 0.18, 4.13]);
                }
                if shirt {
                    m.add(
                        cloth,
                        [x, y + (end + 3.) / 2., z],
                        [arm + 0.12, end - 3., 4.08],
                    );
                }
                if let Some(c) = plate(1) {
                    m.add(c, [x, y + 7., z], [arm + 0.65, 3., 4.6]);
                    m.add(c, [x, y + 2.7, z], [arm + 0.4, 2., 4.2]);
                    m.add(GOLD, [x, y + 2., z], [arm + 0.5, 0.28, 4.3]);
                }
                if part == Part::Arm(joint) {
                    return m.0.unwrap();
                }
            }
            if part != Part::Portrait && part != Part::Leg(side as i8) {
                continue;
            }
            let x = side * w * 0.25;
            m.add(skin, [x, leg / 2., 0.], [w / 2. - 0.08, leg, 4.]);
            if pants {
                m.add(
                    INK,
                    [x, leg / 2. + 0.7, 0.],
                    [w / 2. - 0.04, leg - 1., 4.12],
                );
            }
            if let Some(c) = plate(2) {
                m.add(c, [x, leg * 0.65, 0.], [w / 2. - 0.05, leg * 0.63, 4.4]);
                m.add(GOLD, [x, leg * 0.46, 2.24], [w / 2. - 0.48, 0.32, 0.15]);
            }
            if shoes || plate(3).is_some() {
                let foot = plate(3).unwrap_or(BOOT);
                m.add(foot, [x, 1., 0.3], [w / 2. - 0.02, 2., 4.8]);
                m.add(INK, [x, 0.16, 0.3], [w / 2., 0.41, 5.15]);
                m.add(GOLD, [x, 2.77, 2.34], [1., 0.45, 0.16]);
                m.add(foot, [x, 2.55, 0.], [w / 2., 1.5, 4.6]);
            }
        }
        if matches!(part, Part::Leg(_)) {
            return m.0.unwrap();
        }
        let waist = w - if female { 0.5 } else { 0. };
        // Contiguous sections of the torso, not clothing shells over the skin.
        let rise = if female { 3.5 } else { 4. };
        let hips = Vec3::new(w, rise, if female { 4.3 } else { 4.2 });
        if !pants && plate(2).is_none() {
            m.underwear(skin, leg, hips, Underwear::Briefs(self.sex));
        } else {
            m.add(skin, [0., leg + rise * 0.5, 0.], hips.to_array());
        }
        let waist_top = if female { 6. } else { 10. };
        m.add(
            skin,
            [0., leg + (waist_top + rise) * 0.5, 0.],
            [waist, waist_top - rise, 4.2],
        );
        if female {
            let chest = Vec3::new(w, 4., 4.3);
            if shirt || plate(1).is_some() {
                m.add(skin, [0., leg + 8., 0.], chest.to_array());
            } else {
                m.underwear(skin, leg + 6., chest, Underwear::Bra);
            }
        }
        if pants || plate(2).is_some() {
            m.add(
                plate(2).unwrap_or(INK),
                [0., leg + 0.8, 0.],
                [w + 0.18, 2.9, 4.86],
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
                m.add(GOLD, [0., leg + 8.1, 2.59], [0.7, 0.7, 0.22]);
            }
            m.add(cloth, [0., leg + 5.9, 0.], [w + 0.22, 8.35, 5.]);
        }
        if let Some(c) = plate(1) {
            m.add(c, [0., leg + 6., 0.], [w + 0.45, 7.3, 5.4]);
            for j in 0..3 {
                m.add(
                    BOOT,
                    [0., leg + 3.4 + j as f32 * 1.8, 2.72],
                    [w, 0.18, 0.14],
                );
            }
        }
        if shirt || plate(1).is_some() {
            m.add(BOOT, [0., leg + 2.35, 0.], [w + 0.6, 1., 5.56]);
            m.add(GOLD, [0., leg + 2.35, 2.8], [1.6, 1., 0.3]);
        }
        if part != Part::Portrait {
            return m.0.unwrap();
        }
        let h = leg + 14.;
        m.add(skin, [0., h, 0.], [8., 8., 7.]);
        m.add(
            if helm { cap } else { hair },
            [0., h + 3.45, 0.],
            [8.65, 2.3, 7.8],
        );
        m.add(hair, [0., h + 0.3, -3.45], [8.3, 7.8, 1.]);
        // Broad locks read clearly even in the small inventory portrait.
        for (x, length) in [(-3., 6.5), (-1., 7.), (1., 6.), (3., 7.)] {
            m.add(
                shadow(hair),
                [x, h + 4. - length / 2., -4.],
                [2., length, 0.35],
            );
        }
        if helm {
            m.add(
                if plate(0).is_some() { EDGE } else { cloth },
                [0., h + 2.35, 0.],
                [8.9, 0.7, 8.],
            );
            m.add(GOLD, [0., h + 2., 4.], [1., 1.7, 0.5]);
        } else {
            for (x, width, bottom) in [
                (-3., 2., 1.5),
                (-1., 2., 2.),
                (0.5, 1., 1.),
                (2.5, 3., 1.75),
            ] {
                m.add(
                    hair,
                    [x, h + (bottom + 3.) / 2., 3.78],
                    [width, 3. - bottom, 0.58],
                );
            }
        }
        for s in [-1., 1.] {
            m.add(shadow(hair), [s * 2., h + 0.72, 3.55], [2., 0.36, 0.16]);
            m.add(0xfff8ee, [s * 2., h - 0.65, 3.54], [2., 1.4, 0.12]);
            m.add(eye, [s * 1.66, h - 0.65, 3.61], [1.32, 1.4, 0.1]);
            m.add(INK, [s * 2., h + 0.02, 3.65], [2., 0.34, 0.12]);
            m.add(0xffffff, [s * 1.35, h - 0.37, 3.69], [0.38, 0.38, 0.08]);
            m.add(
                if helm { cap } else { hair },
                [s * 3.86, h + 1., 0.],
                [1., 3.8, 7.4],
            );
            match race {
                Elf | Dusk => {
                    for i in 0..4 {
                        let t = i as f32;
                        m.add(
                            skin,
                            [s * (4.4 + t * 0.85), h + t * 0.8, 0.],
                            [1., 3. - 0.6 * t, 1.5],
                        );
                    }
                    m.add(GOLD, [s * 5., h - 1., 0.8], [0.6, 1.6, 0.6]);
                    m.add(hair, [s * 3.9, h - 3., -2.], [1.3, 7., 2.]);
                }
                HalfElf | HalfDusk => {
                    m.add(skin, [s * 4.65, h, 0.], [1.3, 2.4, 1.3]);
                    m.add(skin, [s * 5.45, h + 0.9, 0.], [0.8, 1., 1.]);
                    m.add(GOLD, [s * 4.8, h - 1., 0.8], [0.5, 0.9, 0.4]);
                }
                Halfling => {
                    m.add(skin, [s * 4.25, h - 0.8, 0.], [1.45, 2., 1.5]);
                    if !helm {
                        m.add(hair, [s * 3.1, h + 3.45, 2.5], [3.3, 3., 3.]);
                    }
                }
                Dwarf if !female => m.add(hair, [s * 3., h - 3., 3.6], [2., 4., 1.]),
                Dwarf => m.add(GOLD, [s * 4., h - 2., 1.], [1., 1.8, 0.9]),
                Human => {}
            }
        }
        match race {
            Dwarf if !female => {
                m.add(hair, [0., h - 4., 4.], [5., 4., 1.5]);
                m.add(GOLD, [0., h - 6., 4.], [3.5, 1., 1.8]);
                m.add(hair, [0., h - 7., 4.], [3., 1., 1.5]);
            }
            Dusk | HalfDusk => {
                for s in [-1., 1.] {
                    m.add(eye, [s * 2.7, h - 2., 3.55], [0.45, 1.2, 0.2]);
                }
            }
            _ => m.add(BOOT, [0., h - 2.6, 3.55], [1.8, 0.4, 0.2]),
        }
        for side in [-1., 1.] {
            if female {
                if !helm {
                    m.add(hair, [side * 3.85, h - 1.4, 3.48], [1.32, 6.8, 1.1]);
                    m.add(shadow(hair), [side * 3.85, h - 5.2, 3.48], [1., 0.8, 0.95]);
                }
                m.add(hair, [side * 3.86, h - 2., -2.6], [1.45, 9., 2.9]);
                m.add(GOLD, [side * 3.86, h - 5.3, -2.6], [1.6, 0.6, 3.]);
            }
            if race == Halfling {
                for i in 0..3 {
                    m.add(
                        shadow(skin),
                        [
                            side * (1.9 + i as f32 * 0.55),
                            h - 1.83 - (i % 2) as f32 * 0.34,
                            3.55,
                        ],
                        [0.35, 0.34, 0.12],
                    );
                }
            }
        }
        m.0.unwrap()
    }
}
pub fn tool(i: usize) -> Mesh {
    let kind = if i < 5 { "stone" } else { "basic" };
    let file = crate::paths::assets().join(format!("textures/items/{kind}{}.png", i % 5));
    let image = crate::paths::read_limited(&file, 4194304)
        .ok()
        .and_then(|b| crate::textures::png(&b, 512, 512).ok())
        .map(|im| {
            im.resize_exact(32, 32, image::imageops::FilterType::Nearest)
                .to_rgba8()
        })
        .unwrap_or_else(|| image::RgbaImage::from_pixel(32, 32, image::Rgba([255, 0, 255, 255])));
    // Extrude the silhouette only: no faces between neighbouring pixels.
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let solid = |x: i32, y: i32| {
        (0..32).contains(&x)
            && (0..32).contains(&y)
            && image.get_pixel(x as u32, y as u32)[3] >= 128
    };
    for (x, y, p) in image.enumerate_pixels() {
        if p[3] < 128 {
            continue;
        }
        let c = Color::srgb_u8(p[0], p[1], p[2]).to_linear();
        let center = Vec3::new(x as f32 - 4., 27. - y as f32, 0.);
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
                    ((center + (corner + normal) * Vec3::new(0.5, 0.5, 1.25)) * 0.31).to_array(),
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
    fn profiles_round_trip_and_reject_invalid_swatches() {
        for race in Race::ALL {
            let look = Look {
                race,
                sex: Sex::Male,
                colors: [5, 4, 3, 2],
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
    fn underwear_is_flush_and_arms_mirror_each_other() {
        for race in Race::ALL {
            for sex in [Sex::Male, Sex::Female] {
                let look = Look {
                    race,
                    sex,
                    ..default()
                };
                let torso = look.body(default(), 0);
                let positions = torso
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                let half_depth = if sex == Sex::Female { 2.15 } else { 2.1 };
                for v in positions {
                    assert!(v[1] <= look.legs() + 10.001);
                    assert!(
                        v[0].abs()
                            <= look.dimensions().0 * 0.5
                                - if sex == Sex::Female { 0.25 } else { 0. }
                                + 0.001
                    );
                    assert!(v[2].abs() <= half_depth + 0.001);
                }
                let left = look.arm(default(), Arm::Left);
                let right = look.arm(default(), Arm::Right);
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
                    assert!((bottom(mesh) + look.shoulder(side).y - bottom(&torso)).abs() < 0.001);
                }
                assert_eq!(left.count_vertices(), 24);
                assert_eq!(left.count_vertices(), right.count_vertices());
                let mirror = Vec3::new(-1., 1., 1.);
                assert_eq!(look.shoulder(Arm::Left) * mirror, look.shoulder(Arm::Right));
            }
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
                for hand in [false, true] {
                    let mesh = if hand {
                        look.arm(gear, Arm::Right)
                    } else {
                        look.mesh(gear)
                    };
                    let positions = mesh
                        .attribute(Mesh::ATTRIBUTE_POSITION)
                        .unwrap()
                        .as_float3()
                        .unwrap();
                    // Each cuboid contributes 24 vertices: skin, cuff, trim, sleeve.
                    let end = |part: usize| {
                        positions[24 * part..24 * (part + 1)]
                            .iter()
                            .map(|p| p[1])
                            .fold(f32::NEG_INFINITY, f32::max)
                    };
                    assert!(end(0) < end(3) - 1.);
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
                    let arm = look.arm(armor, Arm::Right);
                    let body = look.mesh(armor);
                    // The equipped arm is the portrait's right arm, relative to its shoulder.
                    let vertices = |mesh: &Mesh| {
                        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                            .unwrap()
                            .as_float3()
                            .unwrap()
                            .to_vec()
                    };
                    for (local, world) in vertices(&arm).iter().zip(vertices(&body)) {
                        assert!(
                            (Vec3::from(*local) + look.shoulder(Arm::Right))
                                .abs_diff_eq(world.into(), 0.0001)
                        );
                    }
                    if armor == crate::game::Gear::default() {
                        assert_eq!(arm.count_vertices(), 24);
                    } else {
                        assert!(arm.count_vertices() > 24);
                    }
                    assert!(body.count_vertices() > arm.count_vertices());
                    assert!(body.contains_attribute(Mesh::ATTRIBUTE_COLOR));
                }
            }
        }
        for i in 0..10 {
            assert!(tool(i).count_vertices() > 24);
        }
    }
}
