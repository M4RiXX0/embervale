//! Periodic climate fields and a dry starting meadow. Height denotes the
//! top solid cell; its upper face is height + 1 in world coordinates.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Deserialize)]
pub(crate) enum Biome {
    #[default]
    Legacy,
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
            Self::Meadow | Self::Legacy => [255, 247, 232],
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

// Continuous elevations let adjacent columns agree on soil and snow cover
// even when the slope crosses an integer voxel height every other step.
#[derive(Clone, Copy)]
pub(super) struct Relief {
    land: f32,
    pub(super) elevation: f32,
    folds: f32,
    grain: f32,
    basin: f32,
    distance: f32,
    lake: bool,
    exposed: bool,
}

struct CachedRelief {
    key: (Generator, Settings, u32, IVec2),
    relief: Relief,
}

thread_local! {
    // Neighbouring slope tests need the continuous height, before rounding to blocks.
    static RELIEF: std::cell::RefCell<[Option<CachedRelief>; GROUND_SIZE]> = const {
        std::cell::RefCell::new([const {None}; GROUND_SIZE])
    };
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
impl World {
    pub fn biome_key(&self, pos: IVec2) -> &'static str {
        self.habitat(pos).map_or(Biome::Legacy, |(_, b)| b).key()
    }
    pub(crate) fn habitat(&self, pos: IVec2) -> Option<(i32, Biome)> {
        let p = self.settings.canonical(IVec3::new(pos.x, 0, pos.y))?.xz();
        let col = self.cached_ground(self.seed?, p);
        Some((col.height?, col.biome))
    }
    pub(super) fn relief(&self, seed: u32, p: IVec2) -> Relief {
        RELIEF.with_borrow_mut(|table| {
            let slot = &mut table[ground_index(p)];
            let key = (self.generator, self.settings, seed, p);
            if let Some(hit) = slot
                && hit.key == key
            {
                return hit.relief;
            }
            let relief = self.sample_relief(seed, p);
            *slot = Some(CachedRelief { key, relief });
            relief
        })
    }

    fn sample_relief(&self, seed: u32, p: IVec2) -> Relief {
        let noise = |size, salt| self.noise(seed, p, size, salt);
        let land = noise(96, 123);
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
        let ranges = self.generator.ranges();
        let highlands = self.generator.highlands();
        let mut exposed = false;
        if ranges {
            let radius = self.settings.radius as f32;
            let scale = (radius / 128.).min(1.);
            // Reserve a flat core and ease into the coastal plain. The lake
            // has its own smaller footprint on pocket-sized maps.
            let clearing = if self.generator == Generator::Wild {
                4.5
            } else {
                (radius * 0.25).clamp(4., 10.)
            };
            if highlands && h > 1. {
                // Coherent lowland basins blend into broad grassy benches. Preserve
                // beaches, marshes and the natural approach to each mountain belt.
                let plain = smooth((noise(85, 1737) + 0.34) * 1.9)
                    * smooth((h - 1.) / 3.)
                    * smooth((20. - h) / 8.)
                    * smooth((distance - 45.) / 38.);
                h = h.lerp(6. + 1.3 * land + 0.32 * folds, plain);
            }
            let mut transition = smooth((distance - clearing) / (radius * 0.55).min(31.));
            if highlands && radius >= 64. && self.generator != Generator::Wild {
                transition *= smooth((distance - 18.) / 13.);
            }
            h = 3_f32.lerp(h, transition);
            // Lower the ocean floor away from the sand shelf.
            h -= 38. * smooth((-land - 0.48) * 2.) * smooth((distance - 24.) / 48.) * scale;
            // Keep the entire starter lake clear of the mountain envelope.
            let inland = smooth((distance - 55.) / 115.) * scale;
            if inland > 0. {
                // A mountain belt spans several climate cells. A broad base
                // lets ridges continue across valleys instead of forming spikes.
                let province = noise(287, 9346);
                let belt = smooth((province - 0.15) / 0.81) * smooth((distance - 55.) / 240.);
                let belt = if highlands {
                    belt * (0.25 + 0.75 * belt)
                } else {
                    belt
                };
                let uplift = if highlands {
                    smooth((land - 0.34) / 0.61)
                } else {
                    smooth((land - 0.19) / 0.76)
                };
                if belt > 0. {
                    let spine = (noise(144, 4035) + folds * 0.085).abs();
                    let crest = smooth(1. - spine);
                    let ridge = 1. - (folds + 0.13 * grain).abs().min(1.);
                    let base = 0.47 + 0.53 * smooth((land + 0.8) / 1.6);
                    let lift = if highlands { 298. } else { 255. };
                    h += inland * belt * base * (62. + lift * crest + 41. * ridge + grain * 4.);
                }
                // Displaced layers break out in narrow scarps and isolated tors.
                let relief = inland * uplift.max(belt * 0.55);
                if relief > 0. {
                    let fault = noise(43, 1821) + grain * 0.065;
                    let ledge = smooth((fault + 0.04) / 0.08);
                    let tor = smooth((grain + folds * 0.26 - 0.52) * 3.8);
                    h += relief * (14. + ledge * 23. + tor * 20.) * (1. - belt * 0.65);
                    exposed = relief > 0.12 && (fault.abs() < 0.065 || tor > 0.2);
                }
                exposed |= h > 72. + folds * 27.;
            }
        } else {
            h = (3. + grain * 0.9).lerp(h, smooth((distance - 8.) / 29.));
        }
        // Scale the starter lake down to a pond on compact maps.
        let scale = (self.settings.radius as f32 / 64.).min(1.);
        let at = Vec2::new((seed % 13) as f32 - 6., -31.);
        let r =
            ((p.as_vec2() / scale - at) * Vec2::new(0.73, 1.)).length() + grain * 2.2 + folds * 2.;
        if r < 27. && p.abs().max_element() > 3 {
            let bed = (r - 13.) * 0.53;
            let shore = bed.clamp(-7. * scale.sqrt(), 4.);
            let blend = smooth((r - 18.) / 9.);
            h = if ranges {
                let shore_weight = if highlands && scale == 1. {
                    smooth((p.abs().max_element() as f32 - 11.) / 6.)
                } else {
                    smooth((distance / scale - 9.) / 6.)
                };
                h.lerp(shore, (1. - blend) * shore_weight)
            } else {
                shore.lerp(h, blend)
            };
            lake = true;
        }
        if highlands {
            // Compress the highest ridges before the cap so only tips reach 400.
            if h > 350. {
                let t = ((h - 350.) / 64.).min(1.);
                h = 350. + 50. * t * (1.28 + 0.44 * t - 0.72 * t * t);
            }
            if (3.0..36.).contains(&h)
                && distance > 55.
                && let Some((floor, roof)) = self.gallery(seed, p)
                && floor >= 2
                && floor <= h.round() as i32
                && roof >= h.round() as i32
            {
                h = floor as f32 - 1.;
                exposed = true;
            }
        }
        Relief {
            land,
            elevation: h,
            folds,
            grain,
            basin,
            distance,
            lake,
            exposed,
        }
    }

    pub(super) fn landform(&self, seed: u32, p: IVec2) -> Column {
        let noise = |size, salt| self.noise(seed, p, size, salt);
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
        let ranges = self.generator.ranges();
        let scale = (self.settings.radius as f32 / 64.).min(1.);
        let meadow = self.generator != Generator::Wild
            && self.generator.highlands()
            && self.settings.radius >= 64
            && distance <= 18.;
        let biome = if h < SEA - 1 {
            if lake { Biome::Lake } else { Biome::Ocean }
        } else if h <= SEA {
            Biome::Beach
        } else if ranges && h >= 108 + (folds * 24. + grain * 9.) as i32 {
            Biome::Peaks
        } else if ranges && h >= 36 + (folds * 10.) as i32 {
            Biome::Alpine
        } else if !ranges && h >= 18 + (grain * 3.) as i32 {
            Biome::Peaks
        } else if meadow
            || distance
                < if self.generator == Generator::Wild {
                    4.5
                } else {
                    10. * scale.max(0.55)
                }
        {
            Biome::Meadow
        } else {
            // Broader temperature and woodland fields, with the same periodic
            // sampling as the terrain. Shorelines, passes and caves stay put.
            let woods = if self.generator.wide_biomes() {
                noise(54, 772) + grain * 0.11
            } else {
                noise(38, 772) + grain * 0.16
            };
            let climate = noise(self.generator.climate_scale(), 903);
            if ranges && h <= 2 && basin < -0.15 && woods > -0.28 {
                Biome::Marsh
            } else if ranges && h < 14 && woods > 0.43 && climate < -0.14 {
                Biome::Hollow
            } else if h >= (if ranges { 15 } else { 11 }) || climate < -0.46 {
                Biome::Taiga
            } else if woods < -0.08 && self.settings.radius >= 32 {
                Biome::Meadow
            } else if climate > 0.31 {
                Biome::Grove
            } else {
                Biome::Forest
            }
        };
        // Below the foothills or on bare rock there is no need to sample
        // adjacent elevations. Above the snow line steep slopes shed snow.
        let drop = if ranges && h >= 16 && (!exposed || biome == Biome::Peaks) {
            self.downhill_drop(seed, p, elevation)
        } else {
            0.
        };
        Column {
            height: Some(h),
            biome,
            rocky: exposed
                || drop > if biome == Biome::Alpine { 1.5 } else { 2.2 }
                || biome == Biome::Peaks
                || (ranges
                    && match biome {
                        Biome::Ocean => grain + folds * 0.37 > 0.32,
                        Biome::Lake => h >= -5 && grain - folds * 0.28 > 0.46,
                        _ => false,
                    }),
            strata: ranges.then(|| Strata {
                shift: (folds * 12. + land * 22. + basin * 9.).round() as i16,
                intrusion: (folds * 0.85 + grain * 0.15 + basin * 0.27) * 100.,
                // Wind-scoured ribs alternate with drifts in sheltered gullies.
                snow: (1.6 + (h as f32 - 96.).max(0.) * 0.008 + grain * 2. + folds * 3.8
                    - basin * 1.8)
                    .min((4.5 - drop) * 2.)
                    .clamp(0., 6.) as u8,
            }),
            ..default()
        }
    }

    fn downhill_drop(&self, seed: u32, p: IVec2, elevation: f32) -> f32 {
        let mut drop = 0_f32;
        for dir in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            let q = p + dir;
            if let Some(q) = self.settings.canonical(IVec3::new(q.x, 0, q.y)) {
                let q = q.xz();
                drop = drop.max(elevation - self.relief(seed, q).elevation);
                if drop > 4. {
                    break;
                }
            }
        }
        drop
    }

    pub(super) fn vegetation(&self, seed: u32, p: IVec2, c: &Column) -> Option<Block> {
        use Block::*;
        let roll = hash(seed ^ 0x3d87, p.x, p.y) % 1000;
        let kind = hash(seed ^ 0x1dfa, p.x, p.y);
        let under_tree = !c.features.is_empty();
        let ranges = self.generator.ranges();
        // Thin out the herb layer in coherent patches without affecting
        // the rolls of starter resources or the geography of earlier saves.
        let lush = self.generator.lush_meadows();
        let meadow = lush && c.biome == Biome::Meadow;
        let patch = if ranges && (48..if meadow { 810 } else { 380 }).contains(&roll) {
            self.noise(seed, p, 9, 2426)
        } else {
            0.
        };
        let b = match c.biome {
            Biome::Ocean | Biome::Lake
                if ranges && !c.rocky && c.height? >= SEA - 7 && roll < 235 && patch > -0.15 =>
            {
                Waterweed
            }
            Biome::Ocean | Biome::Lake | Biome::Legacy => return None,
            Biome::Beach if ranges && patch < -0.22 && roll >= 48 => return None,
            Biome::Beach => match roll {
                0..=115 if c.height == Some(SEA - 1) => Reed,
                116..=140 => Pebble,
                141..=155 => Flint,
                _ => return None,
            },
            Biome::Peaks if ranges && c.block(c.height?) == Some(Snow) => return None,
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
            Biome::Meadow if lush => {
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
            Biome::Forest | Biome::Grove | Biome::Taiga if lush && (170..=253).contains(&roll) => {
                match (roll, c.biome) {
                    (170..=193, Biome::Taiga) => BlueberryBush,
                    (170..=193, Biome::Grove) => RaspberryBush,
                    (170..=193, _) if kind.is_multiple_of(2) => RaspberryBush,
                    (170..=193, _) => BlueberryBush,
                    _ if patch > -0.17 => Bush,
                    _ => Fern,
                }
            }
            Biome::Grove if ranges && under_tree && roll < 170 => Fern,
            Biome::Grove if ranges && patch > 0.24 && roll < 200 => RaspberryBush,
            Biome::Taiga if ranges && !under_tree && patch < -0.1 && roll < 195 => Heather,
            Biome::Taiga if ranges && patch > 0.23 && roll < 166 => BlueberryBush,
            Biome::Forest if ranges && under_tree && patch > 0.21 && roll < 175 => Mushroom,
            Biome::Meadow if ranges && patch > 0.35 && roll < 95 => Tuft,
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
        w.generator = Generator::Legacy;
        assert_eq!(w.water_depth(p.xz()), 0);
        assert_eq!(w.biome_key(p.xz()), "biome.legacy");
    }
}

#[test]
fn broad_climate_reduces_lowland_boundaries_without_moving_landforms() {
    let (mut old, mut new) = (0, 0);
    for seed in [0, 42, 123, 789] {
        let mut original = World::generate(seed, default());
        original.generator = Generator::Highlands;
        let mut wide = World::generate(seed, default());
        wide.generator = Generator::Broad;
        let woodland = |b| {
            matches!(
                b,
                Biome::Meadow | Biome::Grove | Biome::Forest | Biome::Taiga | Biome::Hollow
            )
        };
        for z in (-512..512).step_by(53) {
            let mut last = None;
            for x in (-512..512).step_by(3) {
                let p = IVec2::new(x, z);
                let (h, a) = original.habitat(p).unwrap();
                let (e, b) = wide.habitat(p).unwrap();
                assert_eq!(h, e);
                if woodland(a) && woodland(b) {
                    if let Some((prev_a, prev_b)) = last {
                        old += usize::from(a != prev_a);
                        new += usize::from(b != prev_b);
                    }
                    last = Some((a, b));
                } else {
                    last = None;
                }
            }
        }
    }
    println!("woodland boundaries: {old} -> {new}");
    assert!(new * 10 < old * 9);
}
