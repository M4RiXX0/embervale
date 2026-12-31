//! Aim, health and physical drops for the local population.
use super::*;
use crate::world::Hitbox;

/// Valid only until the next population update. Each attack checks the current
/// pose again at contact instead of keeping a vector index across frames.
pub(crate) struct AnimalTarget {
    index: usize,
    pub species: Species,
    pub pos: Vec3,
    pub distance: f32,
    pub hp: u8,
    pub max: u8,
}

impl Species {
    // Two local boxes keep the space above the back clear while following
    // the lowered head of a grazing animal. Small targets get a little leeway.
    fn bounds(self, grazing: bool) -> (f32, Hitbox, Option<Hitbox>) {
        let Some(shape) = self.body(grazing) else {
            return (
                0.5,
                Hitbox {
                    min: Vec3::new(-0.15, 0.34, -0.36),
                    max: Vec3::new(0.15, 0.68, 0.33),
                },
                None,
            );
        };
        let half_width = shape.width * 0.5 + 0.06;
        let half_length = shape.length * 0.5 + 0.04;
        let body = Hitbox {
            min: Vec3::new(-half_width, 0.03, -half_length),
            max: Vec3::new(half_width, shape.belly + shape.depth + 0.06, half_length),
        };
        let head = Hitbox {
            min: shape.face - Vec3::new(0.7, 0.65, 0.9) * shape.head,
            max: shape.face + Vec3::new(0.7, 1., 0.9) * shape.head,
        };
        (shape.belly + shape.depth * 0.5, body, Some(head))
    }
}

impl Encounter {
    pub(crate) fn animal_target(
        &self,
        w: &World,
        eye: Vec3,
        dir: Vec3,
        reach: f32,
    ) -> Option<AnimalTarget> {
        self.wildlife
            .poses(w, eye)
            .enumerate()
            .filter_map(|(index, (species, tf, frame))| {
                // Reject distant bodies before transforming the ray into model space.
                if tf.translation.distance_squared(eye) > (reach + 2.).powi(2) {
                    return None;
                }
                let (height, body, head) = species.bounds(frame == 8);
                let inv = tf.rotation.inverse();
                let origin = inv * (eye - tf.translation);
                let local = inv * dir;
                let distance = [Some(body), head]
                    .into_iter()
                    .flatten()
                    .filter_map(|b| b.clip(origin, local, reach).map(|h| h.0))
                    .min_by(f32::total_cmp)?;
                let pos = tf.translation + Vec3::Y * height;
                if !clear(w, eye, dir * distance) || !clear(w, eye, pos - eye) {
                    return None;
                }
                Some(AnimalTarget {
                    index,
                    species,
                    pos,
                    distance,
                    hp: self.wildlife.animals[index].hp,
                    max: species.profile().hp,
                })
            })
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
    }
}

impl Session {
    pub(crate) fn hit_animal(&mut self, w: &World, target: AnimalTarget, damage: u8) -> bool {
        let animals = &mut self.encounter.wildlife.animals;
        let group = animals[target.index].group;
        if damage >= target.hp || self.stats.creative {
            if !crate::loot::scatter(
                &mut self.stats,
                w,
                target.pos,
                &target.species.profile().loot,
            ) {
                self.notify("error.drop_limit");
                return false;
            }
            animals.remove(target.index);
        } else {
            let a = &mut animals[target.index];
            a.hp -= damage;
            a.flash = 2;
        }
        for a in animals.iter_mut().filter(|a| a.group == group) {
            a.flee = 15;
            a.pause = 0;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{loot, pack::Stack, world::Settings};

    fn swing(s: &mut Session, w: &World, camera: &Transform) {
        let mut mouse = ButtonInput::default();
        mouse.press(MouseButton::Left);
        s.encounter.strike = None;
        assert!(interact(s, w, camera, &mouse));
        s.encounter.strike.as_mut().unwrap().phase = Strike::CONTACT;
        assert!(interact(s, w, camera, &mouse));
    }

    #[test]
    fn melee_resolves_once_scares_the_group_and_scatter_is_atomic() {
        let w = World::generate(0, default());
        let mut s = Session::default();
        let p = IVec3::new(0, 4, 0);
        s.encounter
            .preview_wildlife(&[(Species::Boar, p, 0), (Species::Boar, p + 2 * IVec3::X, 0)]);
        s.stats.pack.set(0, Some(Stack::tool(3, false, 3)));
        let cam = Transform::from_xyz(0.5, 5.6, 3.5).looking_at(center(p) + Vec3::Y * 0.5, Vec3::Y);
        swing(&mut s, &w, &cam);
        assert!(interact(&mut s, &w, &cam, &default()));
        let group = &s.encounter.wildlife.animals;
        assert_eq!((group[0].hp, group[1].hp), (4, 10));
        assert!(group.iter().all(|a| a.flee > 0));
        assert_eq!(s.stats.uses(3), 2);
        assert!(s.stats.drops.is_empty());
        for _ in 0..loot::MAX_DROPS - 3 {
            assert!(loot::spill(&mut s.stats, &w, center(p), Block::Stick));
        }
        swing(&mut s, &w, &cam);
        assert_eq!(s.stats.drops.len(), loot::MAX_DROPS - 3);
        assert_eq!(s.stats.uses(3), 2);
        assert_eq!(s.encounter.wildlife.animals[0].hp, 4);
        s.stats.drops.clear();
        s.stats.pack.insert(Block::Dirt, 3000);
        swing(&mut s, &w, &cam);
        assert!(!interact(&mut s, &w, &cam, &default()));
        assert_eq!(s.encounter.wildlife.animals.len(), 1);
        assert_eq!(s.stats.uses(3), 1);
        assert_eq!(s.stats.drops.len(), 4);
        assert!(s.stats.drops.iter().all(|d| d.valid(w.settings)));
        assert_eq!(
            s.stats
                .drops
                .iter()
                .map(|d| (d.stack().block, d.stack().count))
                .collect::<Vec<_>>(),
            [
                (Block::RawMeat, 4),
                (Block::Hide, 2),
                (Block::Bone, 2),
                (Block::Tusk, 2)
            ]
        );
    }

    #[test]
    fn missed_swing_and_occlusion_cost_nothing() {
        let mut w = World::generate(0, default());
        let mut s = Session::default();
        let p = IVec3::new(0, 4, 0);
        s.encounter.preview_wildlife(&[(Species::Hare, p, 0)]);
        s.stats.pack.set(0, Some(Stack::tool(4, false, 3)));
        let mut mouse = ButtonInput::default();
        mouse.press(MouseButton::Left);
        let mut cam = Transform::from_xyz(0.5, 4.25, 4.6);
        assert!(!interact(&mut s, &w, &cam, &mouse));
        cam.translation.z = 3.5;
        assert!(interact(&mut s, &w, &cam, &mouse));
        assert!(s.stats.drops.is_empty());
        s.encounter.strike.as_mut().unwrap().phase = Strike::CONTACT;
        w.set(p + IVec3::Z, Some(Block::Stone));
        assert!(!interact(&mut s, &w, &cam, &mouse));
        w.set(p + IVec3::Z, None);
        assert!(interact(&mut s, &w, &cam, &mouse));
        assert_eq!(s.stats.uses(4), 3);
        assert!(s.stats.drops.is_empty());
        swing(&mut s, &w, &cam);
        assert_eq!(s.stats.uses(4), 2);
        assert!(s.stats.drops.iter().any(|d| d.stack().block == Block::Fur));
    }

    #[test]
    fn every_species_has_valid_yield_and_creative_never_wears_the_blade() {
        let w = World::generate(0, default());
        for species in Species::ALL {
            let mut s = Session::default();
            s.stats.creative = true;
            s.stats.pack.set(0, Some(Stack::tool(3, false, 5)));
            let p = IVec3::new(0, 4, 0);
            s.encounter.preview_wildlife(&[(species, p, 2)]);
            let eye = center(p) + Vec3::Y * species.bounds(false).0 + Vec3::Z * 2.;
            swing(&mut s, &w, &Transform::from_translation(eye));
            assert_eq!(s.stats.uses(3), 5);
            assert!(s.encounter.wildlife.animals.is_empty());
            assert!(s.stats.drops.iter().all(|d| d.valid(w.settings)));
            let has = |b| s.stats.drops.iter().any(|d| d.stack().block == b);
            assert_eq!(has(Block::RawFish) && has(Block::Scales), species.swims());
            assert_eq!(has(Block::RawMeat) && has(Block::Bone), !species.swims());
            assert_eq!(has(Block::Horn), species == Species::Chamois);
            assert_eq!(has(Block::Tusk), species == Species::Boar);
        }
    }

    #[test]
    fn spark_hits_first_fish_only_and_stops_at_stone() {
        let mut w = World::generate(0, default());
        let mut s = Session::default();
        s.stats.xp = 200;
        s.stats.training.attributes = [0, 0, 0, 0, 2, 2];
        let p = IVec3::new(-6, -3, -31);
        let near = p + IVec3::Z;
        assert!(w.submerged(center(near)));
        s.encounter
            .preview_wildlife(&[(Species::Perch, p, 2), (Species::Perch, near, 2)]);
        let cam = Transform::from_translation(center(p) + Vec3::Y * 0.5 + Vec3::Z * 4.);
        assert!(w.submerged(cam.translation));
        w.set(p + 2 * IVec3::Z, Some(Block::Stone));
        s.cast(&cam).unwrap();
        s.tick_magic(&w, 1.);
        assert!(s.stats.drops.is_empty());
        w.set(p + 2 * IVec3::Z, None);
        s.cast(&cam).unwrap();
        s.tick_magic(&w, 1.);
        assert_eq!(s.encounter.wildlife.animals.len(), 1);
        assert_eq!(s.encounter.wildlife.animals[0].path.to, p);
        assert_eq!(s.stats.drops.len(), 2);
        assert_eq!(s.stats.xp, 200);
    }

    #[test]
    fn fist_kill_across_the_seam_leaves_valid_drops() {
        let mut s = Session::default();
        let w = World::generate(
            0,
            Settings {
                radius: 16,
                wrap: true,
            },
        );
        let p = IVec3::new(0, 30, 15);
        s.encounter.preview_wildlife(&[(Species::Hare, p, 2)]);
        let cam = Transform::from_xyz(0.5, 30.23, -14.5);
        swing(&mut s, &w, &cam);
        assert!(s.encounter.wildlife.animals.is_empty());
        assert_eq!(s.stats.drops.len(), 3);
        assert!(s.stats.drops.iter().all(|d| d.valid(w.settings)));
    }
}
