//! Fog of war lives in the save, independently of the two map textures.
//! Each sector covers 64 × 64 blocks. A bit represents one 8 × 8 patch.
use super::{Player, Session, World};
use crate::world::Settings;
use bevy::prelude::*;
use std::collections::BTreeMap;

const PATCH: i32 = 8;
const SIGHT: i32 = 88;
pub(super) type Survey = Vec<([i32; 2], u64)>;

#[derive(Default)]
pub struct Exploration {
    sectors: BTreeMap<[i32; 2], u64>,
    last: Option<IVec2>,
    pub revision: u64,
}

fn index(x: i32, z: i32) -> ([i32; 2], u64) {
    (
        [x.div_euclid(8), z.div_euclid(8)],
        1 << (x.rem_euclid(8) + 8 * z.rem_euclid(8)),
    )
}

impl Exploration {
    pub(super) fn snapshot(&self) -> Survey {
        self.sectors.iter().map(|(&k, &v)| (k, v)).collect()
    }
    pub(super) fn restore(survey: Survey) -> Self {
        Self {
            sectors: survey.into_iter().collect(),
            ..default()
        }
    }

    pub(super) fn valid(settings: Settings, survey: &Survey) -> bool {
        let start = (-settings.radius).div_euclid(PATCH);
        let end = (settings.radius - 1).div_euclid(PATCH);
        let range = start.div_euclid(8)..=end.div_euclid(8);
        let mut last = None;
        for &([x, z], mask) in survey {
            if mask == 0
                || !range.contains(&x)
                || !range.contains(&z)
                || last.is_some_and(|p| p >= [x, z])
            {
                return false;
            }
            last = Some([x, z]);
            // Edge sectors can extend outside an arbitrarily sized world.
            let mut bits = mask;
            while bits != 0 {
                let b = bits.trailing_zeros() as i32;
                if !(start..=end).contains(&(x * 8 + b % 8))
                    || !(start..=end).contains(&(z * 8 + b / 8))
                {
                    return false;
                }
                bits &= bits - 1;
            }
        }
        true
    }

    pub fn known(&self, settings: Settings, pos: IVec2) -> bool {
        let Some(p) = settings.canonical(IVec3::new(pos.x, 0, pos.y)) else {
            return false;
        };
        let (sector, mask) = index(p.x.div_euclid(PATCH), p.z.div_euclid(PATCH));
        self.sectors
            .get(&sector)
            .is_some_and(|bits| bits & mask != 0)
    }

    pub fn visit(&mut self, settings: Settings, pos: IVec2) {
        let here = pos.map(|n| n.div_euclid(PATCH));
        if self.last == Some(here) {
            return;
        }
        self.last = Some(here);
        // Wrap before dividing into patches. A small torus can cut through
        // a patch or repeat several times within the player's sight.
        let axis = |from: i32| {
            let mut patches: Vec<(i32, i32)> =
                Vec::with_capacity(2 * SIGHT as usize / PATCH as usize + 3);
            for d in -SIGHT..=SIGHT {
                let Some(p) = settings.canonical(IVec3::new(from + d, 0, 0)) else {
                    continue;
                };
                let n = p.x.div_euclid(PATCH);
                if let Some((prev, distance)) = patches.last_mut()
                    && *prev == n
                {
                    *distance = (*distance).min(d * d);
                } else {
                    patches.push((n, d * d));
                }
            }
            patches
        };
        let columns = axis(pos.x);
        let mut changed = false;
        for (z, dz) in axis(pos.y) {
            for &(x, dx) in &columns {
                if dx + dz <= SIGHT * SIGHT {
                    let (sector, mask) = index(x, z);
                    let bits = self.sectors.entry(sector).or_default();
                    changed |= *bits & mask == 0;
                    *bits |= mask;
                }
            }
        }
        if changed {
            self.revision += 1;
        }
    }
}

pub fn explore(
    world: Res<World>,
    mut s: ResMut<Session>,
    player: Single<&Transform, With<Player>>,
) {
    s.exploration
        .visit(world.settings, player.translation.floor().as_ivec3().xz());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sight_wraps_only_in_cyclic_worlds_and_survives_backtracking() {
        for wrap in [false, true] {
            let s = Settings { radius: 371, wrap };
            let mut map = Exploration::default();
            let origin = IVec2::new(369, -369);
            map.visit(s, origin);
            assert!(map.known(s, origin));
            assert_eq!(map.known(s, IVec2::new(-368, 370)), wrap);
            assert!(!map.known(s, IVec2::ZERO));
            assert!(!map.known(s, origin + IVec2::new(-76, 75)));
            map.visit(s, origin);
            assert_eq!(map.revision, 1);
            map.visit(s, IVec2::ZERO);
            assert_eq!(map.revision, 2);
            let records = map.snapshot();
            assert!(Exploration::valid(s, &records));
            let mut loaded = Exploration::restore(records);
            loaded.visit(s, origin);
            assert_eq!(loaded.revision, 0);
            assert!(loaded.known(s, IVec2::ZERO));
        }
    }

    #[test]
    fn tiny_odd_world_has_no_blind_spots_or_invalid_bits() {
        for radius in 16..=57 {
            let s = Settings { radius, wrap: true };
            let mut map = Exploration::default();
            map.visit(s, IVec2::splat(-radius));
            for x in -radius..radius {
                for z in -radius..radius {
                    assert!(map.known(s, IVec2::new(x, z)));
                }
            }
            assert!(Exploration::valid(s, &map.snapshot()));
        }
    }
}
