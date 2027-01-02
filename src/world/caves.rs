//! All cave systems contribute to one air mask per column. Collision, meshes
//! and ambient occlusion therefore agree even at overlapping openings.
use super::*;

const BEDS: [i32; 5] = [-26, -76, -130, -184, -247];
const RAMP_PERIOD: i32 = 864;
const LOWEST: i32 = MIN_Y + 1;
const DEEP_SALT: u32 = 0x7d99;

// Only galleries near the surface rise above sea level. The final word
// covers Y=0..63, including headroom above the highest portal.
pub(super) const WORDS: usize = ((SEA - MIN_Y) as usize / 64) + 1;
pub(super) type Air = [u64; WORDS];

#[derive(Default)]
pub(super) struct Caves {
    pub air: Air,
}
impl Caves {
    pub fn contains(&self, y: i32) -> bool {
        let i = (y - MIN_Y) as usize;
        i / 64 < WORDS && self.air[i / 64] & (1 << (i % 64)) != 0
    }

    fn open(&mut self, bottom: i32, top: i32) {
        let bottom = bottom.max(LOWEST);
        if top <= bottom {
            return;
        }
        let lo = (bottom - MIN_Y) as usize;
        let hi = (top - MIN_Y) as usize;
        // A single passage is at most twelve cells tall, but can cross a word boundary.
        debug_assert!(hi - lo < 64 && hi < 64 * WORDS - 1);
        let first = u64::MAX << (lo % 64);
        let last = u64::MAX >> (63 - hi % 64);
        if lo / 64 == hi / 64 {
            self.air[lo / 64] |= first & last;
        } else {
            self.air[lo / 64] |= first;
            self.air[hi / 64] |= last;
        }
    }

    /// With no player edits, solid-to-air transitions identify individual
    /// faces in 64 layers at once. Stop before any surface or cliff cells.
    pub fn walls(&self, sides: [&Air; 4], ceiling: i32, mut emit: impl FnMut(i32, usize)) {
        for (i, &open) in self.air.iter().enumerate() {
            let base = MIN_Y + 64 * i as i32;
            let count = ceiling - base;
            if count <= 0 {
                break;
            }
            let solid = !open & (u64::MAX >> (64 - count.min(64)));
            if solid == 0 {
                continue;
            }
            let mut up = open >> 1;
            let mut down = open << 1;
            if i + 1 < WORDS {
                up |= self.air[i + 1] << 63;
            }
            if i > 0 {
                down |= self.air[i - 1] >> 63;
            }
            // Same order as mesh::FACES (+X, -X, +Y, -Y, +Z, -Z).
            let air = [sides[0][i], sides[1][i], up, down, sides[2][i], sides[3][i]];
            for (face, bits) in air.into_iter().enumerate() {
                let mut visible = bits & solid;
                while visible != 0 {
                    emit(base + visible.trailing_zeros() as i32, face);
                    visible &= visible - 1;
                }
            }
        }
    }

    /// Emit solid candidates bordering the union of adjoining voids. Scanning
    /// set bits avoids sorting duplicate wall cells and testing buried rock.
    pub fn faces(&self, sides: Air, out: &mut Vec<i32>) {
        for (i, walls) in sides.into_iter().enumerate() {
            let open = self.air[i];
            let mut exposed = walls | (open << 1) | (open >> 1);
            if i > 0 {
                exposed |= self.air[i - 1] >> 63;
            }
            if i + 1 < WORDS {
                exposed |= self.air[i + 1] << 63;
            }
            exposed &= !open;
            while exposed != 0 {
                out.push(MIN_Y + 64 * i as i32 + exposed.trailing_zeros() as i32);
                exposed &= exposed - 1;
            }
        }
    }
}

impl World {
    /// A meandering ramp changes grade gradually along its axis. Keep the
    /// period an integer divisor of the torus, even on non-chunk-sized maps.
    pub(super) fn gallery(&self, seed: u32, p: IVec2) -> Option<(i32, i32)> {
        self.passage(seed, p, false)
    }

    fn passage(&self, seed: u32, p: IVec2, deep: bool) -> Option<(i32, i32)> {
        let width = (2 * self.settings.radius) as f32;
        let spacing = width / (width / 112.).floor().max(1.);
        let period = width / (width / RAMP_PERIOD as f32).floor().max(1.);
        let q = (p + IVec2::splat(self.settings.radius)).as_vec2();
        let band = (q.y / spacing).floor() as i32;
        let offset = q.y - (band as f32 + 0.5) * spacing;
        let scale = (spacing / 112.).min(1.);
        if offset.abs() > 38. * scale + 9. {
            return None;
        }
        let bend = self.noise(seed, p, 62, 4400) * 23. + self.noise(seed, p, 21, 4401) * 6.;
        let side = (offset - bend * scale).abs();
        if side > 9. {
            return None;
        }
        let room = self.noise(seed, p, 18, 4402);
        let radius = 4.2 + 3.8 * room.max(0.) + self.noise(seed, p, 7, 4403);
        if side > radius {
            return None;
        }
        let phase = hash(seed ^ 0xace5, band, 0) as f32 / u32::MAX as f32;
        let t = ((q.x / period + phase).fract() - 0.5).abs() * 2.;
        let rise = ((t - 0.045) * 1.1).clamp(0., 1.);
        let arch = (radius * radius - side * side).max(0.).sqrt();
        // A short world cannot fit the full descent at walking grade.
        // There, make two crossing galleries with a smaller vertical range.
        let summit = (width * 0.2 - 6.).min(21.);
        let climb =
            ((summit - LOWEST as f32) * width / RAMP_PERIOD as f32).min(summit - LOWEST as f32);
        let base = if deep { LOWEST as f32 } else { summit - climb };
        let level = base + climb * rise;
        // Thin out bumps as the ramp levels off against the immutable layer.
        let variation = 3. * room + (radius - arch) * 0.45;
        let y = level + variation * ((level - LOWEST as f32) / 12.).clamp(0., 1.);
        let low = (y.round() as i32).max(LOWEST);
        Some((low, low + 2 + (arch * 1.1) as i32))
    }

    pub(super) fn carve(&self, c: &mut Column, seed: u32, p: IVec2) {
        let h = c.height.unwrap();
        // Keep water beds sealed and preserve foundations in the starting meadow.
        let roof = h - if h < 1 || p.as_vec2().length_squared() <= 55. * 55. {
            6
        } else {
            1
        };
        if let Some((lo, hi)) = self.gallery(seed, p) {
            c.caves.open(lo, hi.min(roof));
        }
        if 2 * self.settings.radius < RAMP_PERIOD
            && let Some((lo, hi)) = self.passage(seed ^ DEEP_SALT, p.yx(), true)
        {
            c.caves.open(lo, hi.min(roof));
        }
        // Each layer has its own winding fault, broken up by side chambers.
        // Overlapping runs form junctions with the descending galleries.
        let ceiling = roof.min(h - 5);
        for (i, bed) in BEDS.into_iter().enumerate() {
            // At most 12 blocks of vertical displacement plus a 3.17-block
            // arch. Skip whole layers above the deep ocean floor.
            if bed - 16 >= ceiling {
                continue;
            }
            let salt = 5110 + i as u32 * 37;
            let fault = self.noise(seed, p, 37, salt).abs();
            if fault > 0.17 {
                continue;
            }
            let room = self.noise(seed, p, 23, salt + 1);
            let section = 0.067 + 0.10 * room.max(0.) - fault;
            if section <= 0. {
                continue;
            }
            let arch = (section * 60.).sqrt();
            let level = bed as f32 + 10. * self.noise(seed, p, 42, salt + 2) + 2. * room;
            let bottom = (level - arch).round() as i32;
            let top = (level + arch * 1.85 + 1.).round() as i32;
            c.caves.open(bottom, top.min(ceiling));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[test]
    fn intersecting_tunnels_expose_only_adjacent_rock() {
        let mut c = Caves::default();
        let mut side = Caves::default();
        for boundary in [MIN_Y, -192, -128, -64, 0] {
            c.open(boundary - 3, boundary + 2);
            c.open(boundary + 1, boundary + 6);
            c.open(boundary + 9, boundary + 12);
            side.open(boundary + 3, boundary + 10);
        }
        let mut faces = Vec::new();
        c.faces(side.air, &mut faces);
        for y in MIN_Y..=MAX_Y {
            let open =
                |y| y > MIN_Y && y <= 12 && matches!((y - MIN_Y) % 64, 61..=63 | 0..=6 | 9..=12);
            assert_eq!(c.contains(y), open(y));
            assert_eq!(
                faces.contains(&y),
                !open(y) && (open(y - 1) || open(y + 1) || side.contains(y)),
                "y={y}"
            );
        }
    }

    #[test]
    fn small_worlds_have_open_passages_over_the_floor() {
        for radius in [16, 19, 32, 63, 128, 300, 512] {
            for seed in [0, 42, 137, 789, u32::MAX] {
                let w = World::generate(seed, Settings { radius, wrap: true });
                let mut open = 0;
                // Sample one full band along the axis of descent.
                for z in -radius..(-radius + 112).min(radius) {
                    let mut previous: Option<i32> = None;
                    for x in -radius..radius {
                        let p = IVec2::new(x, z);
                        let (pos, section) = if 2 * radius < RAMP_PERIOD {
                            (p.yx(), w.passage(seed ^ DEEP_SALT, p, true))
                        } else {
                            (p, w.gallery(seed, p))
                        };
                        let this = section.map(|r| r.0);
                        if let (Some(a), Some(b)) = (this, previous) {
                            assert!((a - b).abs() <= 2, "{p}, radius={radius}, seed={seed}");
                        }
                        previous = this;
                        if this == Some(LOWEST) {
                            let foot = IVec3::new(pos.x, LOWEST, pos.y);
                            assert_eq!(w.block(foot - IVec3::Y), Some(Block::Bedrock));
                            assert!(!w.solid(foot) && !w.solid(foot + IVec3::Y));
                            open += 1;
                        }
                    }
                }
                assert!(
                    open >= 8,
                    "area at bedrock={open}, radius={radius}, seed={seed}"
                );
            }
        }
    }

    #[test]
    fn descent_from_daylight_to_bedrock() {
        let w = World::generate(0, default());
        let start = IVec3::new(178, 6, -383);
        assert_eq!(w.map_surface(start.xz()).unwrap().0, start.y - 1);
        let mut visited = HashSet::from([start]);
        let mut todo = VecDeque::from([start]);
        let mut lowest = start;
        while let Some(p) = todo.pop_front() {
            if p.y < lowest.y {
                lowest = p;
            }
            if p.y == MIN_Y + 1 {
                assert_eq!(w.block(p - IVec3::Y), Some(Block::Bedrock));
                println!("descent from {start:?} to {p:?}");
                return;
            }
            for d in [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z] {
                let next = p + d;
                if (next.x - start.x).abs() > 480 || (next.z - start.z).abs() > 60 {
                    continue;
                }
                let Some((lo, _)) = w.gallery(0, next.xz()) else {
                    continue;
                };
                // Two clear cells plus headroom at a one-block step.
                for dy in [-1, 0, 1] {
                    let foot = next + dy * IVec3::Y;
                    if (foot.y - lo).abs() > 4
                        || visited.contains(&foot)
                        || !w.solid(foot - IVec3::Y)
                        || w.solid(foot)
                        || w.solid(foot + IVec3::Y)
                        || (dy != 0
                            && w.solid(if dy < 0 {
                                foot + 2 * IVec3::Y
                            } else {
                                p + 2 * IVec3::Y
                            }))
                    {
                        continue;
                    }
                    visited.insert(foot);
                    todo.push_back(foot);
                }
            }
        }
        panic!("descent from {start:?} stopped at {lowest:?}");
    }
}
