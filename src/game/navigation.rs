//! Positions are stored in canonical world coordinates. Display and respawn
//! both use the nearest copy of each position in a wrapping world.
use crate::{
    player,
    world::{Block, MAX_Y, MIN_Y, Settings, World},
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Navigation {
    pub home: Option<[i32; 3]>,
    pub flag: Option<[i32; 2]>,
    pub grave: Option<[i32; 3]>,
}

pub fn offset(settings: Settings, from: IVec2, to: IVec2) -> IVec2 {
    let d = to - from;
    if settings.wrap {
        let r = settings.radius;
        d.map(|n| (n + r).rem_euclid(2 * r) - r)
    } else {
        d
    }
}

impl Navigation {
    pub(super) fn valid(self, world: &World) -> bool {
        let canonical = |p| world.settings.canonical(p) == Some(p);
        self.home.map(IVec3::from_array).is_none_or(|p| {
            world.settings.editable_cell(p) == Some(p) && world.block(p) == Some(Block::Hearth)
        }) && self
            .flag
            .is_none_or(|[x, z]| canonical(IVec3::new(x, 0, z)))
            && self
                .grave
                .map(IVec3::from_array)
                .is_none_or(|p| canonical(p) && (MIN_Y..=MAX_Y + 4).contains(&p.y))
    }

    pub fn toggle_home(&mut self, world: &World, hit: IVec3) -> &'static str {
        let Some(p) = world.settings.canonical(hit) else {
            return "map.home_unsafe";
        };
        if self.home == Some(p.to_array()) {
            self.home = None;
            "map.home_clear"
        } else if world.block(p) != Some(Block::Hearth) || player::near_hearth(world, p).is_none() {
            "map.home_unsafe"
        } else {
            self.home = Some(p.to_array());
            "map.home_set"
        }
    }

    pub fn record_death(&mut self, world: &World, eye: Vec3) -> Vec3 {
        let mut cell = eye.floor().as_ivec3();
        cell.y = cell.y.clamp(MIN_Y, MAX_Y + 4);
        self.grave = world.settings.canonical(cell).map(|p| p.to_array());
        self.respawn(world)
    }
    pub fn respawn(&self, world: &World) -> Vec3 {
        self.home
            .map(IVec3::from_array)
            .filter(|&p| world.block(p) == Some(Block::Hearth))
            .and_then(|p| player::near_hearth(world, p))
            .unwrap_or_else(|| world.spawn())
    }

    pub fn check_return(&mut self, settings: Settings, eye: Vec3) {
        if let Some(p) = self.grave.map(IVec3::from_array) {
            let from = eye.floor().as_ivec3();
            let d = offset(settings, from.xz(), p.xz()).as_vec2();
            if (from.y - p.y).abs() <= 2 && d.length_squared() <= 4. {
                self.grave = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shorter_path_across_world_and_return_on_the_same_floor() {
        let s = Settings {
            radius: 65536,
            wrap: true,
        };
        let from = IVec2::new(65535, -65535);
        let to = IVec2::new(-65536, 65535);
        assert_eq!(offset(s, from, to), IVec2::new(1, -2));
        assert_eq!(offset(Settings { wrap: false, ..s }, from, to), to - from);
        let mut nav = Navigation {
            grave: Some([-65536, -192, 65535]),
            ..default()
        };
        nav.check_return(s, Vec3::new(65535., 12., 65535.));
        assert!(nav.grave.is_some());
        nav.check_return(s, Vec3::new(65535., -192., 65535.));
        assert!(nav.grave.is_none());
    }

    #[test]
    fn hearth_respawn_stays_on_dry_ground_and_recovers_if_obstructed() {
        let mut w = World::generate(
            123,
            Settings {
                radius: 16,
                wrap: true,
            },
        );
        let p = IVec3::new(-16, 40, 2);
        w.set(p, Some(Block::Hearth));
        let mut nav = Navigation::default();
        assert_eq!(nav.toggle_home(&w, p), "map.home_unsafe");
        w.set(p - IVec3::X - IVec3::Y, Some(Block::Bricks));
        assert_eq!(nav.toggle_home(&w, p + IVec3::X * 32), "map.home_set");
        assert!(nav.valid(&w));
        let eye = Vec3::new(0.5, 110., -3.);
        let respawn = nav.record_death(&w, eye);
        assert_eq!(respawn.floor().as_ivec3(), IVec3::new(15, 41, 2));
        assert!(!player::collides(&w, respawn, 0.));
        for dy in 0..=2 {
            w.set(p - IVec3::X + IVec3::Y * dy, Some(Block::Bricks));
        }
        assert_eq!(nav.record_death(&w, eye), w.spawn());
        assert_eq!(nav.toggle_home(&w, p), "map.home_clear");
        assert_eq!(nav.home, None);
    }
}
