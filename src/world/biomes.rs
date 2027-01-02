//! Periodic climate fields and a dry starting meadow. Height denotes the
//! top solid cell; its upper face is height + 1 in world coordinates.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Deserialize)]
pub(crate) enum Biome {
    #[default]
    Meadow,
    Forest,
    Grove,
    Taiga,
    Alpine,
    Marsh,
    Hollow,
    Peaks,
    Beach,
    Lake,
    Ocean,
}
impl Biome {
    pub(super) fn grass_tint(self) -> [u8; 3] {
        match self {
            Self::Marsh => [161, 206, 153],
            Self::Hollow => [136, 205, 255],
            Self::Alpine => [219, 231, 210],
            Self::Forest => [155, 216, 218],
            Self::Grove => [229, 255, 177],
            Self::Taiga => [123, 192, 241],
            _ => [255; 3],
        }
    }
    /// Linear RGB multipliers for exposed soil and the bottom of sod blocks.
    /// Wet ground is darker, conifer litter is redder, upland soil cooler.
    pub(crate) fn soil_tint(self) -> [u8; 3] {
        match self {
            Self::Meadow => [255, 247, 232],
            Self::Forest => [164, 176, 154],
            Self::Grove => [225, 214, 154],
            Self::Taiga => [173, 135, 125],
            Self::Marsh => [114, 132, 122],
            Self::Hollow => [127, 165, 208],
            Self::Peaks | Self::Alpine => [195, 207, 240],
            Self::Beach => [255, 251, 193],
            Self::Lake | Self::Ocean => [151, 185, 203],
        }
    }

    pub(super) fn sandy(self) -> bool {
        matches!(self, Self::Beach | Self::Lake | Self::Ocean)
    }
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Alpine => "biome.alpine",
            Self::Marsh => "biome.marsh",
            Self::Hollow => "biome.hollow",
            Self::Meadow => "biome.meadow",
            Self::Forest => "biome.forest",
            Self::Grove => "biome.grove",
            Self::Taiga => "biome.taiga",
            Self::Peaks => "biome.peaks",
            Self::Beach => "biome.beach",
            Self::Lake => "biome.lake",
            Self::Ocean => "biome.ocean",
        }
    }
}

use super::relief::Relief;
pub(super) const CLIMATE_SCALE: i32 = 234;

impl World {
    pub fn biome_key(&self, pos: IVec2) -> &'static str {
        self.habitat(pos).map_or(Biome::Meadow, |(_, b)| b).key()
    }
    pub(crate) fn habitat(&self, pos: IVec2) -> Option<(i32, Biome)> {
        let p = self.settings.canonical(IVec3::new(pos.x, 0, pos.y))?.xz();
        let col = self.cached_ground(self.seed?, p);
        Some((col.height?, col.biome))
    }
    pub(super) fn ground(&self, seed: u32, p: IVec2) -> Column {
        let Relief {
            land,
            elevation,
            folds,
            grain,
            basin,
            distance,
            lake,
            exposed,
        } = self.relief(seed, p);
        let h = elevation.round() as i32;
        let biome = if h < SEA - 1 {
            if lake { Biome::Lake } else { Biome::Ocean }
        } else if h <= SEA {
            Biome::Beach
        } else if h >= 236 + (folds * 29. + basin * 22. + grain * 7.) as i32 {
            Biome::Peaks
        } else if h >= 112 + (folds * 13. + land * 25.) as i32 {
            Biome::Alpine
        } else if distance < 4.5 {
            Biome::Meadow
        } else {
            let woods = self.noise(seed, p, 164, 772) + folds * 0.075;
            let climate = self.noise(seed, p, CLIMATE_SCALE, 903);
            if h <= 3 && basin < -0.15 && woods > -0.28 {
                Biome::Marsh
            } else if h < 17 && woods > 0.4 && climate < -0.12 {
                Biome::Hollow
            } else if h >= 32 || climate < -0.46 {
                Biome::Taiga
            } else if woods < -0.05 && self.settings.radius >= 32 {
                Biome::Meadow
            } else if climate > 0.31 {
                Biome::Grove
            } else {
                Biome::Forest
            }
        };
        let drop = if h >= 16 {
            self.downhill_drop(seed, p, elevation)
        } else {
            0.
        };
        let snow = (1.7 + (elevation - 220.).max(0.) * 0.016 + grain + folds * 2.2
            - basin * 1.8
            - drop * 2.2)
            .clamp(0., 6.) as u8;
        Column {
            height: Some(h),
            biome,
            rocky: exposed
                || drop > 1.14 + 0.28 * basin
                || match biome {
                    Biome::Peaks => true,
                    Biome::Ocean => grain + folds * 0.37 > 0.32,
                    Biome::Lake => h >= -5 && grain - folds * 0.28 > 0.46,
                    _ => false,
                },
            strata: Strata {
                shift: (folds * 12. + land * 22. + basin * 9.).round() as i16,
                intrusion: if h >= 90 {
                    // Large rock bodies with weathered edges across the massif.
                    self.noise(seed, p, 105, 2630) * 86. + folds * 16. + grain * 11. + basin * 18.
                } else {
                    folds * 58. + grain * 13. + basin * 52.
                },
                snow,
            },
            ..default()
        }
    }

    pub(super) fn vegetation(&self, seed: u32, p: IVec2, c: &Column) -> Option<Block> {
        use Block::*;
        let roll = hash(seed ^ 0x3d87, p.x, p.y) % 1000;
        let kind = hash(seed ^ 0x1dfa, p.x, p.y);
        let under_tree = !c.features.is_empty();
        let meadow = c.biome == Biome::Meadow;
        let patch = if (48..if meadow { 810 } else { 380 }).contains(&roll) {
            self.noise(seed, p, 9, 2426)
        } else {
            0.
        };
        let b = match c.biome {
            Biome::Ocean | Biome::Lake
                if !c.rocky && c.height? >= SEA - 7 && roll < 235 && patch > -0.15 =>
            {
                Waterweed
            }
            Biome::Ocean | Biome::Lake => return None,
            Biome::Beach if patch < -0.22 && roll >= 48 => return None,
            Biome::Beach => match roll {
                0..=115 if c.height == Some(SEA - 1) => Reed,
                116..=140 => Pebble,
                141..=155 => Flint,
                _ => return None,
            },
            Biome::Peaks if c.block(c.height?) == Some(Snow) => return None,
            _ if c.rocky => {
                if roll < 85 {
                    Pebble
                } else if roll < 110 {
                    Flint
                } else {
                    return None;
                }
            }
            _ if roll < 24 => Pebble,
            _ if roll >= 994 => Flint,
            _ if roll < 48 && (c.biome != Biome::Alpine) || (under_tree && roll < 86) => Stick,
            // Keep tool materials and the starting kits in their old places.
            // A broad field of grass is broken up by flower drifts and short
            // turf. Most edible shrubs grow at woodland edges.
            Biome::Meadow => {
                let density = (595. + patch * 350.).clamp(235., 810.) as u32;
                match roll {
                    48..=50 if patch > 0.1 => RaspberryBush,
                    48..=104 if patch > -0.27 => {
                        let group = self.noise(seed, p, 7, 151) + (kind % 21) as f32 * 0.016 - 0.16;
                        if group > 0.28 {
                            Poppy
                        } else if group < -0.25 {
                            Cornflower
                        } else {
                            Daisy
                        }
                    }
                    _ if roll < density && roll < 810 => Tuft,
                    _ => return None,
                }
            }
            _ if patch < -0.42 => return None,
            Biome::Forest | Biome::Grove | Biome::Taiga if (170..=253).contains(&roll) => {
                match (roll, c.biome) {
                    (170..=193, Biome::Taiga) => BlueberryBush,
                    (170..=193, Biome::Grove) => RaspberryBush,
                    (170..=193, _) if kind.is_multiple_of(2) => RaspberryBush,
                    (170..=193, _) => BlueberryBush,
                    _ if patch > -0.17 => Bush,
                    _ => Fern,
                }
            }
            Biome::Grove if under_tree && roll < 170 => Fern,
            Biome::Grove if patch > 0.24 && roll < 200 => RaspberryBush,
            Biome::Taiga if !under_tree && patch < -0.1 && roll < 195 => Heather,
            Biome::Taiga if patch > 0.23 && roll < 166 => BlueberryBush,
            Biome::Forest if under_tree && patch > 0.21 && roll < 175 => Mushroom,
            Biome::Peaks => return None,
            Biome::Marsh => match roll {
                48..=202 => Reed,
                203..=286 => Fern,
                287..=345 => Tuft,
                346..=378 => Bush,
                _ => return None,
            },
            Biome::Hollow => match roll {
                48..=139 => Mushroom,
                140..=204 => Cornflower,
                205..=235 => BlueberryBush,
                236..=310 => Fern,
                _ => return None,
            },
            Biome::Alpine => match roll {
                48..=100 => Pebble,
                101..=127 => Edelweiss,
                128..=174 if patch > 0. => Heather,
                128..=214 => Tuft,
                215..=226 => BlueberryBush,
                _ => return None,
            },
            Biome::Grove => match roll {
                48..=61 => RaspberryBush,
                62..=77 => Bush,
                78..=187 => {
                    let patch = self.noise(seed, p, 7, 151) + (kind % 21) as f32 * 0.022 - 0.22;
                    if patch > 0.25 {
                        Poppy
                    } else if patch < -0.27 {
                        Cornflower
                    } else {
                        Daisy
                    }
                }
                188..=379 => Tuft,
                _ => return None,
            },
            Biome::Forest | Biome::Taiga => match roll {
                48..=119 => Fern,
                120..=141 => Mushroom,
                142..=166 => {
                    if c.biome == Biome::Taiga || kind.is_multiple_of(2) {
                        BlueberryBush
                    } else {
                        RaspberryBush
                    }
                }
                167..=195 => Bush,
                196..=310 => Tuft,
                _ => return None,
            },
        };
        Some(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn small_world_pond_leaves_the_starting_supplies_dry() {
        let w = World::generate(
            123,
            Settings {
                radius: 16,
                wrap: true,
            },
        );
        assert!(w.water_depth(IVec2::new(0, -8)) >= 2);
        for x in -3..=3 {
            for z in -3..=3 {
                assert_eq!(w.water_depth(IVec2::new(x, z)), 0);
            }
        }
    }
    #[test]
    fn dry_start_and_northern_lake() {
        for seed in [0, 1, 42, 123, 754, u32::MAX] {
            for radius in [64, 97, MAX_RADIUS] {
                let w = World::generate(seed, Settings { radius, wrap: true });
                assert_eq!(w.biome_key(IVec2::ZERO), "biome.meadow");
                assert!(w.spawn().y > 2.);
                let center = IVec2::new((seed % 13) as i32 - 6, -31);
                assert_eq!(w.biome_key(center), "biome.lake");
                assert!(w.water_depth(center) >= 3);
                assert_eq!(
                    w.water_depth(center),
                    w.water_depth(center + IVec2::X * 2 * radius)
                );
            }
        }
    }

    #[test]
    fn grasses_dominate_meadows_and_bushes_favour_woodland() {
        use Block::*;
        let w = World::generate(42, default());
        let sample = |biome| {
            let col = Column {
                biome,
                height: Some(4),
                ..default()
            };
            let (mut grass, mut flowers, mut shrubs) = (0, 0, 0);
            for z in -50..50 {
                for x in -50..50 {
                    match w.vegetation(42, IVec2::new(x, z), &col) {
                        Some(Tuft) => grass += 1,
                        Some(Poppy | Daisy | Cornflower) => flowers += 1,
                        Some(Bush | RaspberryBush | BlueberryBush) => shrubs += 1,
                        _ => {}
                    }
                }
            }
            (grass, flowers, shrubs)
        };
        let meadow = sample(Biome::Meadow);
        assert!(
            meadow.0 > 4000 && meadow.1 > 250 && meadow.2 < 100,
            "{meadow:?}"
        );
        for biome in [Biome::Forest, Biome::Taiga, Biome::Grove] {
            let wood = sample(biome);
            assert!(wood.0 < meadow.0 && wood.2 > 500, "{biome:?} {wood:?}");
        }
    }

    #[test]
    fn climate_distributes_all_habitats_and_plants() {
        let w = World::generate(42, default());
        let mut biomes = HashSet::new();
        let mut plants = Vec::new();
        for x in (-1620..1620).step_by(8) {
            for z in (-1620..1620).step_by(8) {
                let pos = IVec2::new(x, z);
                let col = w.ground(42, pos);
                biomes.insert(col.biome.key());
                if let Some(b) = w.vegetation(42, pos, &col)
                    && !plants.contains(&b)
                {
                    plants.push(b);
                }
            }
        }
        assert_eq!(biomes.len(), 11, "{biomes:?}");
        use Block::*;
        for b in [
            Flint,
            Waterweed,
            Heather,
            Edelweiss,
            Pebble,
            RaspberryBush,
            BlueberryBush,
            Bush,
            Reed,
            Poppy,
            Cornflower,
            Daisy,
            Mushroom,
            Fern,
        ] {
            assert!(plants.contains(&b), "{b:?}");
        }
    }

    #[test]
    fn lake_stays_sealed_until_a_shaft_meets_a_cave() {
        let mut w = World::generate(0, default());
        let p = IVec2::new(-12, -34);
        let (bed, biome) = w.habitat(p).unwrap();
        assert_eq!(biome, Biome::Lake);
        let at = |y| IVec3::new(p.x, y, p.y);
        let roof = (MIN_Y..bed).rev().find(|&y| !w.solid(at(y))).unwrap();
        assert!(bed - roof >= 6);
        assert!(!w.submerged(at(roof).as_vec3()));
        let floor = (MIN_Y..roof).rev().find(|&y| w.solid(at(y))).unwrap();
        for y in (roof + 1..=bed).rev() {
            assert!(w.solid(at(y)));
            assert!(!w.submerged(at(roof).as_vec3()));
            w.set(at(y), None);
        }
        let k = chunk_of(at(bed));
        let snapshot = w.mesh_snapshot(k);
        for world in [&w, &snapshot] {
            assert_eq!(world.map_surface(p).unwrap().0, floor);
            assert_eq!(world.water_depth(p), SEA - 1 - floor);
            assert!(world.submerged(at(roof).as_vec3()));
            assert!(!world.submerged(at(floor).as_vec3()));
            assert!(world.water_mesh(k).is_some());
        }
        w.set(at(roof + 1), Some(Block::Bricks));
        assert_eq!(w.water_depth(p), SEA - 2 - roof);
        assert!(!w.submerged(at(roof).as_vec3()));
        assert!(w.dirty.contains(&k) && w.map_dirty.contains(&p));
    }

    #[test]
    fn large_ocean_channels_and_inland_water_are_distinct() {
        for seed in [0, 42, 789, u32::MAX] {
            let w = World::generate(seed, default());
            let mut deepest = 0;
            let mut channel = 0;
            for x in 0..3400 {
                let p = IVec2::new(x, 0);
                let (h, b) = w.habitat(p).unwrap();
                if b == Biome::Ocean {
                    assert!(x > 500 && x < 2900);
                    deepest = deepest.min(h);
                    channel += 1;
                }
                if h < SEA - 1 && x < 500 {
                    assert_eq!(b, Biome::Lake);
                }
            }
            assert!(channel > 250 && deepest < -90);
        }
    }

    #[test]
    fn water_surface_and_displacement() {
        let mut w = World::generate(0, default());
        let p = IVec3::new(-6, -1, -31);
        let mesh = w.water_mesh(chunk_of(p)).unwrap();
        let points = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        assert!(points.iter().all(|p| p[1] == 0.));
        assert!(points.len() <= (CHUNK as usize + 1).pow(2));
        let depth = w.water_depth(p.xz());
        assert_eq!(w.block(p - IVec3::Y * depth), Some(Block::Sand));
        assert_eq!(w.block(p - IVec3::Y * (depth + 3)), Some(Block::Sandstone));
        assert!(!w.solid(p));
        assert!(w.submerged(p.as_vec3()));
        assert!(!w.submerged(p.as_vec3() + Vec3::Y));
        w.set(p, Some(Block::Planks));
        assert!(!w.submerged(p.as_vec3()));
        assert!(w.submerged(p.as_vec3() - Vec3::Y));
        assert_eq!(w.water_depth(p.xz()), 0);
        w.set(p, None);
        assert_eq!(w.water_depth(p.xz()), depth);
    }
}
