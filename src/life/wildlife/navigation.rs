//! Spawning needs the species' habitat. Movement only needs a safe path.
//! Reserve cells in canonical coordinates, even when crossing a map edge.
use super::*;

fn supported(w: &World, p: IVec3) -> bool {
    w.block(p - IVec3::Y).is_some_and(|b| {
        b.solid() && !b.leaf() && !b.log() && !b.fallen() && !b.fire() && !b.hinged()
    }) && !w.solid(p)
        && !w.solid(p + IVec3::Y)
        && !w.submerged(center(p))
}

pub(super) fn occupied_cell(w: &World, p: IVec3, species: Species) -> bool {
    if species.swims() {
        habitat_cell(w, p.xz(), species) == Some(p)
    } else {
        supported(w, p)
    }
}

pub(super) fn step_to(w: &World, from: IVec3, step: IVec2, species: Species) -> Option<IVec3> {
    let at = w.settings.canonical(from + IVec3::new(step.x, 0, step.y))?;
    let to = if species.swims() {
        habitat_cell(w, at.xz(), species)?
    } else {
        [at, at + IVec3::Y, at - IVec3::Y]
            .into_iter()
            .find(|&p| supported(w, p))?
    };
    let climb = (to.y - from.y).abs();
    let lower = if to.y > from.y { from } else { to };
    if climb > 1 || (climb != 0 && !species.swims() && w.solid(lower + IVec3::Y * 2)) {
        return None;
    }
    if step.x != 0 && step.y != 0 {
        if climb != 0 {
            return None;
        }
        for side in [IVec3::X * step.x, IVec3::Z * step.y] {
            if !occupied_cell(w, w.settings.canonical(from + side)?, species) {
                return None;
            }
        }
    }
    Some(to)
}

impl Wildlife {
    pub(super) fn reserved(&self, to: IVec3) -> bool {
        self.animals
            .iter()
            .any(|b| b.path.to == to || b.path.from == to)
    }

    /// Replan only at a blocked approach. Bounded breadth-first search
    /// allows a short retreat around corners without scanning a whole chunk.
    pub(super) fn detour(
        &self,
        w: &World,
        from: IVec3,
        species: Species,
        target: Vec3,
        heading: i32,
    ) -> Option<i32> {
        let start = w.settings.delta(center(from), target).xz().length_squared();
        let mut queue = [(from, heading); 48];
        let mut len = 1;
        let mut best = (start, None);
        for i in 0..queue.len() {
            if i == len {
                break;
            }
            let (cell, first) = queue[i];
            for turn in [0, 1, -1, 2, -2, 3, -3, 4] {
                let dir = (heading + turn).rem_euclid(8);
                let step = DIRECTIONS[dir as usize];
                let Some(to) = step_to(w, cell, step, species) else {
                    continue;
                };
                if queue[..len].iter().any(|&(p, _)| p == to) || self.reserved(to) {
                    continue;
                }
                let first = if i == 0 { dir } else { first };
                let distance = w.settings.delta(center(to), target).xz().length_squared();
                if distance < best.0 {
                    best = (distance, Some(first));
                    if distance < 1. || distance + 2. < start {
                        return best.1;
                    }
                }
                queue[len] = (to, first);
                len += 1;
                if len == queue.len() {
                    return best.1;
                }
            }
        }
        best.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Species::*;

    fn arena() -> World {
        let mut w = World::default();
        for x in -5..=5 {
            for z in -5..=5 {
                w.set(IVec3::new(x, -1, z), Some(Block::Grass));
            }
        }
        w
    }

    #[test]
    fn loose_stones_steps_low_ceilings_and_diagonal_corners() {
        let mut w = arena();
        let p = IVec3::ZERO;
        w.set(IVec3::X, Some(Block::Pebble));
        assert_eq!(step_to(&w, p, IVec2::X, Deer), Some(IVec3::X));
        w.set(IVec3::X, Some(Block::Stone));
        let high = IVec3::X + IVec3::Y;
        assert_eq!(step_to(&w, p, IVec2::X, Bear), Some(high));
        assert_eq!(step_to(&w, high, IVec2::NEG_X, Bear), Some(p));
        assert_eq!(step_to(&w, p, IVec2::ONE, Bear), None);
        w.set(IVec3::Y * 2, Some(Block::Planks));
        assert_eq!(step_to(&w, p, IVec2::X, Bear), None);
        w.set(IVec3::Y * 2, None);
        w.set(high, Some(Block::Stone));
        assert_eq!(step_to(&w, p, IVec2::X, Hare), None);
    }

    #[test]
    fn feet_clear_a_full_step_in_both_directions() {
        let mut w = arena();
        let low = IVec3::ZERO;
        let high = IVec3::X + IVec3::Y;
        w.set(IVec3::X, Some(Block::Stone));
        let obstacle = crate::world::Hitbox::cube(IVec3::X);
        for (from, to) in [(low, high), (high, low)] {
            let mut travel = Travel::rest(from, 0);
            travel.to = to;
            for step in 0..=100 {
                travel.progress = step as f32 * 0.01;
                let feet = travel.position(&w, Bear);
                let half = Bear.body(Pose::Step(0)).unwrap().width * 0.5;
                let occupied = crate::world::Hitbox {
                    min: feet - Vec3::new(half, 0., half),
                    max: feet + Vec3::new(half, 1., half),
                };
                assert!(!occupied.overlaps(obstacle), "{from:?} {feet:?}");
                if step == 0 {
                    assert_eq!(feet, center(from));
                }
                if step == 100 {
                    assert_eq!(feet, center(to));
                }
            }
        }
    }

    #[test]
    fn bites_reach_over_a_step_but_not_through_a_wall() {
        for species in [Wolf, Bear, Boar, Chamois] {
            let mut w = arena();
            let mut a = Animal::new(species, 0, IVec3::ZERO, 0);
            a.charge = RUSH_TICKS;
            let mut pack = Wildlife::default();
            pack.animals.push(a);
            w.set(IVec3::Z, Some(Block::Bricks));
            let eye = center(IVec3::Z) + Vec3::Y * 2.62;
            assert_eq!(
                pack.charge_contact(&w, eye),
                Some(species.profile().damage),
                "{species:?}"
            );
            pack.animals[0].charge = RUSH_TICKS;
            w.set(IVec3::Z + IVec3::Y, Some(Block::Bricks));
            let a = &mut pack.animals[0];
            a.path.to = IVec3::Z;
            a.path.progress = 0.44;
            let hidden = center(IVec3::ZERO) + Vec3::Z * 1.82 + Vec3::Y * 1.62;
            assert!(!crate::player::collides(&w, hidden, 0.));
            assert_eq!(pack.charge_contact(&w, hidden), None, "{species:?}");
        }
    }

    #[test]
    fn a_rush_crossing_multiple_ticks_cannot_skip_a_stationary_player() {
        let w = arena();
        for species in [Wolf, Bear] {
            for dt in [1. / 90., 0.05, 0.16, 0.3] {
                for degrees in [0_f32, 22., 45., 68., 90., 135., 180., 240., 325.] {
                    let distance = species.profile().hunt.as_ref().unwrap().range - 0.03;
                    let (x, z) = degrees.to_radians().sin_cos();
                    let eye = center(IVec3::ZERO) + Vec3::new(distance * x, 1.62, distance * z);
                    let camera = Transform::from_translation(eye);
                    let mut pack = Wildlife::default();
                    pack.animals.push(Animal::new(species, 0, IVec3::ZERO, 0));
                    assert_eq!(pack.challenge(&w, eye, false), Some(species.warning()));
                    let mut damage = 0;
                    for _ in 0..(2. / dt) as usize {
                        pack.tick(&w, 0, &camera, false, dt);
                        damage += pack.charge_contact(&w, eye).unwrap_or_default();
                    }
                    assert_eq!(
                        damage,
                        species.profile().damage,
                        "{species:?}, dt={dt}, heading={degrees}"
                    );
                }
            }
        }
    }

    #[test]
    fn predator_walks_around_a_wall_to_its_last_sighting() {
        let mut w = arena();
        for x in -1..=1 {
            for y in 0..=1 {
                w.set(IVec3::new(x, y, 1), Some(Block::Bricks));
            }
        }
        let target = center(IVec3::Z * 4) + Vec3::Y * 1.6;
        let mut wolf = Animal::new(Wolf, 1, IVec3::ZERO, 0);
        wolf.follow(target);
        let mut pack = Wildlife::default();
        pack.animals.push(wolf);
        for _ in 0..30 {
            pack.step(&w, 0, &Transform::from_translation(target), false);
            pack.animals.truncate(1);
            let path = pack.animals[0].path;
            assert!(occupied_cell(&w, path.to, Wolf));
            if path.to.z >= 3 {
                return;
            }
        }
        panic!("predator did not get around the wall");
    }
}
