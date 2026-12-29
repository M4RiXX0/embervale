//! Periodic climate fields and a dry starting meadow. Height denotes the
//! top solid cell; its upper face is height + 1 in world coordinates.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Biome {
    #[default]
    Legacy,
    Meadow,
    Forest,
    Grove,
    Taiga,
    Peaks,
    Beach,
    Lake,
    Ocean,
}
impl Biome {
    pub(super) fn grass_tint(self) -> [u8; 3] {
        match self {
            Self::Forest => [155, 216, 218],
            Self::Grove => [229, 255, 177],
            Self::Taiga => [123, 192, 241],
            _ => [255; 3],
        }
    }
    pub(super) fn sandy(self) -> bool {
        matches!(self, Self::Beach | Self::Lake | Self::Ocean)
    }
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Legacy => "biome.legacy",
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

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
impl World {
    pub fn biome_key(&self, pos: IVec2) -> &'static str {
        self.seed
            .map_or(Biome::Legacy, |seed| self.cached_ground(seed, pos).biome)
            .key()
    }
    pub(super) fn landform(&self, seed: u32, p: IVec2, land: f32) -> (i32, Biome) {
        let noise = |size, salt| self.noise(seed, p, size, salt);
        let folds = noise(28, 456);
        let grain = noise(10, 789);
        let distance = p.as_vec2().length();
        let upland = land.max(0.).powi(2);
        let coast =
            land * 11. + 4. + upland * 18. + folds * (2.2 + 4. * upland) + grain * (0.65 + upland);
        let basin = noise(36, 2641) + 0.16 * grain;
        let mut h = coast.min(6. + basin * 15. + land.max(0.) * 19.);
        let mut lake = coast > -1.;
        // The first few steps are level and dry for all seeds, including tiny worlds.
        h = (3. + grain * 0.9).lerp(h, smooth((distance - 8.) / 29.));
        // Scale the starter lake down to a pond on compact maps.
        let scale = (self.settings.radius as f32 / 64.).min(1.);
        let at = Vec2::new((seed % 13) as f32 - 6., -31.);
        let r =
            ((p.as_vec2() / scale - at) * Vec2::new(0.73, 1.)).length() + grain * 2.2 + folds * 2.;
        if r < 27. && p.abs().max_element() > 3 {
            let bed = (r - 13.) * 0.53;
            let shore = bed.clamp(-7. * scale.sqrt(), 4.);
            h = shore.lerp(h, smooth((r - 18.) / 9.));
            lake = true;
        }
        let h = h.round() as i32;
        let biome = if h < SEA - 1 {
            if lake { Biome::Lake } else { Biome::Ocean }
        } else if h <= SEA {
            Biome::Beach
        } else if h >= 18 + (grain * 3.) as i32 {
            Biome::Peaks
        } else if distance < 10. * scale.max(0.55) {
            Biome::Meadow
        } else {
            let woods = noise(38, 772) + grain * 0.16;
            let climate = noise(46, 903);
            if h >= 11 || climate < -0.46 {
                Biome::Taiga
            } else if woods < -0.08 && self.settings.radius >= 32 {
                Biome::Meadow
            } else if climate > 0.31 {
                Biome::Grove
            } else {
                Biome::Forest
            }
        };
        (h, biome)
    }

    pub(super) fn vegetation(&self, seed: u32, p: IVec2, c: &Column) -> Option<Block> {
        use Block::*;
        let roll = hash(seed ^ 0x3d87, p.x, p.y) % 1000;
        let kind = hash(seed ^ 0x1dfa, p.x, p.y);
        let under_tree = !c.features.is_empty();
        let b = match c.biome {
            Biome::Ocean | Biome::Lake | Biome::Legacy => return None,
            Biome::Beach => match roll {
                0..=115 if c.height == Some(SEA - 1) => Reed,
                116..=140 => Pebble,
                _ => return None,
            },
            Biome::Peaks => {
                if roll < 85 {
                    Pebble
                } else {
                    return None;
                }
            }
            _ if roll < 24 => Pebble,
            _ if roll < 48 || (under_tree && roll < 86) => Stick,
            Biome::Meadow | Biome::Grove => match roll {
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
    fn climate_distributes_all_habitats_and_plants() {
        let w = World::generate(42, default());
        let mut biomes = HashSet::new();
        let mut plants = Vec::new();
        for x in (-480..480).step_by(4) {
            for z in (-480..480).step_by(4) {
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
        assert_eq!(biomes.len(), 8);
        use Block::*;
        for b in [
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
        w.biomes = false;
        assert_eq!(w.water_depth(p.xz()), 0);
        assert_eq!(w.biome_key(p.xz()), "biome.legacy");
    }
}
