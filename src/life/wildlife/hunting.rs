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
    fn bounds(self, pose: Pose) -> (f32, Hitbox, Option<Hitbox>) {
        let Some(shape) = self.body(pose) else {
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
                let (height, body, head) = species.bounds(frame);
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
        let mut warning = false;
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
            let busy = animals.iter().any(|a| a.charge > 0 || a.recovering());
            let a = &mut animals[target.index];
            a.hp -= damage;
            a.flash = 2;
            if a.species.profile().damage > 0 && target.hp == target.max && !busy {
                a.charge = a.species.ready();
                warning = true;
            }
        }
        for a in animals.iter_mut().filter(|a| a.group == group) {
            if !a.species.predator() {
                a.flee = 15;
            }
            a.pause = 0;
        }
        if warning {
            self.notify(target.species.warning());
        } else if damage >= target.hp && !self.stats.creative {
            let xp = self.stats.practice(
                crate::game::Discipline::Combat,
                target.species.profile().combat_xp.into(),
            );
            self.reward(xp, target.species.key());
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
        assert_eq!((group[0].hp, group[1].hp), (5, 10));
        assert!(group.iter().all(|a| a.flee > 0));
        assert_eq!(s.stats.uses(3), 2);
        assert!(s.stats.drops.is_empty());
        for _ in 0..loot::MAX_DROPS - 3 {
            assert!(loot::spill(&mut s.stats, &w, center(p), Block::Stick));
        }
        swing(&mut s, &w, &cam);
        assert_eq!(s.stats.drops.len(), loot::MAX_DROPS - 3);
        assert_eq!(s.stats.xp, 0);
        assert_eq!(s.stats.training.practice, [0; 3]);
        assert_eq!(s.stats.uses(3), 2);
        assert_eq!(s.encounter.wildlife.animals[0].hp, 5);
        s.stats.drops.clear();
        s.stats.pack.insert(Block::Dirt, 3000);
        swing(&mut s, &w, &cam);
        assert!(!interact(&mut s, &w, &cam, &default()));
        assert_eq!(s.encounter.wildlife.animals.len(), 1);
        assert_eq!(s.stats.uses(3), 1);
        assert_eq!(s.stats.drops.len(), 4);
        assert_eq!(s.stats.xp, 8);
        assert!(s.stats.drops.iter().all(|d| d.valid(w.settings)));
        assert_eq!(
            s.stats
                .drops
                .iter()
                .map(|d| (d.stack().block, d.stack().count))
                .collect::<Vec<_>>(),
            [
                (Block::BoarMeat, 4),
                (Block::BoarHide, 2),
                (Block::Bone, 2),
                (Block::Tusk, 2)
            ]
        );
    }

    #[test]
    fn boar_tucks_the_head_instead_of_extending_its_neck() {
        let upright = Species::Boar.body(Pose::Step(0)).unwrap();
        for n in 1..=Pose::BEND {
            let b = Species::Boar.body(Pose::Graze(n)).unwrap();
            assert!(b.face.z <= upright.face.z);
            assert!(b.face.y < upright.face.y);
            assert!(b.face.z - b.head * 0.455 < b.length * 0.5);
            assert!(b.face.y + b.head * 0.44 > b.belly);
        }
    }

    #[test]
    fn only_a_visible_unstartled_boar_challenges_without_a_hit() {
        let mut w = World::generate(0, default());
        let p = IVec3::new(0, 4, 0);
        let eye = center(p) + Vec3::Z * 3. + Vec3::Y * 1.6;
        let mut wildlife = Wildlife::default();
        wildlife
            .animals
            .push(Animal::new(Species::Chamois, 1, p, 0));
        assert!(wildlife.challenge(&w, eye, false).is_none());
        wildlife.animals.push(Animal::new(Species::Boar, 2, p, 0));
        assert!(wildlife.challenge(&w, eye - Vec3::Z * 6., true).is_none());
        assert!(wildlife.challenge(&w, eye + 5. * Vec3::Z, false).is_none());
        let wall = p + IVec3::Z;
        w.set(wall, Some(Block::Bricks));
        w.set(wall + IVec3::Y, Some(Block::Bricks));
        assert!(wildlife.challenge(&w, eye, false).is_none());
        w.set(wall, None);
        w.set(wall + IVec3::Y, None);
        assert_eq!(wildlife.challenge(&w, eye, true), Some("reward.warning"));
        assert!(wildlife.challenge(&w, eye, false).is_none());
        assert_eq!(wildlife.animals[1].charge, WINDUP_TICKS + RUSH_TICKS);
        wildlife.animals[1].charge = 0;
        assert!(wildlife.challenge(&w, eye, false).is_none());
    }

    #[test]
    fn chamois_retaliates_after_a_hit_and_a_deer_flees() {
        let w = World::generate(0, default());
        let p = IVec3::new(0, 4, 0);
        for species in [Species::Chamois, Species::Deer] {
            let mut s = Session::default();
            s.encounter.preview_wildlife(&[(species, p, 0)]);
            let eye = center(p) + Vec3::Z * 2.5 + Vec3::Y * 1.6;
            swing(
                &mut s,
                &w,
                &Transform::from_translation(eye).looking_at(center(p) + Vec3::Y * 0.68, Vec3::Y),
            );
            let a = &s.encounter.wildlife.animals[0];
            assert_eq!(a.charge > 0, species == Species::Chamois);
            assert!(a.flee > 0);
        }
    }

    #[test]
    fn wounded_boar_warns_closes_in_then_flees_after_a_single_hit() {
        let w = World::generate(0, default());
        // Find an open trail in a real boar habitat.
        let p = (-90..90)
            .find_map(|x| {
                (-90..90).find_map(|z| {
                    let p = habitat_cell(&w, IVec2::new(x, z), Species::Boar)?;
                    (1..=4)
                        .all(|i| {
                            habitat_cell(&w, p.xz() + IVec2::Y * i, Species::Boar)
                                == Some(p + IVec3::Z * i)
                        })
                        .then_some(p)
                })
            })
            .unwrap();
        let mut s = Session::default();
        s.encounter.preview_wildlife(&[(Species::Boar, p, 4)]);
        let eye = center(p) + Vec3::Z * 3. + Vec3::Y * 1.6;
        let cam = Transform::from_translation(eye).looking_at(center(p) + Vec3::Y * 0.52, Vec3::Y);
        swing(&mut s, &w, &cam);
        let wildlife = &mut s.encounter.wildlife;
        assert_eq!(wildlife.charge_contact(&w, center(p)), None);
        for _ in 1..WINDUP_TICKS {
            wildlife.tick(&w, 0, &cam, false, STEP);
            assert_eq!(wildlife.animals[0].path.to, p);
            assert_eq!(wildlife.animals[0].path.heading, 0);
            assert_eq!(wildlife.charge_contact(&w, eye), None);
        }
        let mut hits = Vec::new();
        for _ in 0..RUSH_TICKS + 4 {
            wildlife.tick(&w, 0, &cam, false, STEP);
            if let Some(hit) = wildlife.charge_contact(&w, eye) {
                hits.push(hit);
            }
        }
        assert_eq!(hits, [2]);
        assert_eq!(wildlife.animals[0].charge, 0);
        assert!(wildlife.animals[0].flee > 0);
        assert_eq!(s.stats.xp, 0);
    }

    #[test]
    fn sidestepping_a_charge_does_not_make_it_follow_the_player() {
        let w = World::generate(0, default());
        let p = (-90..90)
            .find_map(|x| {
                (-90..90).find_map(|z| {
                    let from = habitat_cell(&w, IVec2::new(x, z), Species::Boar)?;
                    (step_to(&w, from, IVec2::Y, Species::Boar) == Some(from + IVec3::Z)
                        && clear(&w, center(from) + Vec3::Y * 0.4, Vec3::X * 2. + Vec3::Y))
                    .then_some(from)
                })
            })
            .unwrap();
        let mut a = Animal::new(Species::Boar, 1, p, 0);
        a.charge = RUSH_TICKS;
        a.flee = 15;
        let mut wildlife = Wildlife::default();
        wildlife.animals.push(a);
        let eye = center(p) + Vec3::X * 2. + Vec3::Y * 1.4;
        wildlife.decide(&w, 0, eye, false, 1);
        let path = wildlife.animals[0].path;
        assert_eq!(path.to, p + IVec3::Z);
        assert!(path.speed > Species::Boar.profile().speed);
        assert_eq!(wildlife.charge_contact(&w, eye), None);
    }

    #[test]
    fn wall_blocks_a_charge_at_close_range() {
        let mut w = World::default();
        let mut wildlife = Wildlife::default();
        let mut boar = Animal::new(Species::Boar, 1, IVec3::ZERO, 0);
        boar.charge = RUSH_TICKS;
        wildlife.animals.push(boar);
        // The player and animal stand in diagonally opposite free cells.
        let eye = Vec3::new(1.51, 1.65, 1.10);
        let wall = IVec3::X;
        w.set(wall, Some(Block::Stone));
        w.set(wall + IVec3::Y, Some(Block::Stone));
        assert_eq!(wildlife.charge_contact(&w, eye), None);
        w.set(wall, None);
        w.set(wall + IVec3::Y, None);
        assert_eq!(wildlife.charge_contact(&w, eye), Some(2));
        assert_eq!(wildlife.charge_contact(&w, eye), None);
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
        assert!(s.stats.drops.is_empty());
        swing(&mut s, &w, &cam);
        assert_eq!(s.stats.uses(4), 1);
        assert!(
            s.stats
                .drops
                .iter()
                .any(|d| d.stack().block == Block::HarePelt)
        );
    }

    #[test]
    fn each_tool_hits_for_the_advertised_damage_and_uses_one_charge() {
        let w = World::generate(0, default());
        let p = IVec3::new(0, 4, 0);
        let cam = Transform::from_xyz(0.5, 4.52, 2.5);
        for i in 0..crate::game::tool_count() {
            for basic in [true, false] {
                let mut s = Session::default();
                s.stats.pack.set(0, Some(Stack::tool(i, basic, 2)));
                s.encounter.preview_wildlife(&[(Species::Boar, p, 0)]);
                let attack = s.stats.attack(Some((i, basic)));
                assert!(attack.damage > s.stats.attack(None).damage);
                swing(&mut s, &w, &cam);
                let a = &s.encounter.wildlife.animals[0];
                assert_eq!(a.hp, Species::Boar.profile().hp - attack.damage);
                assert_eq!(s.encounter.strike.unwrap().attack, attack);
                assert_eq!(s.stats.uses(i), 1);
                assert_eq!(s.stats.xp, 0);
                swing(&mut s, &w, &cam);
                assert_eq!(s.stats.held(), None);
            }
        }
    }

    #[test]
    fn every_species_survives_the_first_basic_sword_hit_then_rewards_once() {
        let w = World::generate(0, default());
        let p = IVec3::new(0, 4, 0);
        for species in Species::ALL {
            let mut s = Session::default();
            s.stats.pack.set(0, Some(Stack::tool(3, true, 12)));
            s.encounter.preview_wildlife(&[(species, p, 0)]);
            let eye = center(p) + Vec3::Y * species.bounds(Pose::Step(0)).0 + Vec3::Z * 2.;
            let cam = Transform::from_translation(eye);
            swing(&mut s, &w, &cam);
            assert_eq!(s.encounter.wildlife.animals.len(), 1, "{species:?}");
            assert_eq!(s.stats.xp, 0);
            let reward = species.profile().combat_xp;
            assert!((1..=26).contains(&reward));
            assert_eq!(
                reward > Species::Boar.profile().combat_xp,
                species.predator()
            );
            let hits = species.profile().hp.div_ceil(4);
            for _ in 1..hits {
                swing(&mut s, &w, &cam);
            }
            assert!(s.encounter.wildlife.animals.is_empty());
            assert_eq!(s.stats.training.practice, [0, 0, 1]);
            assert_eq!(s.stats.xp, u64::from(reward));
            assert_eq!(s.stats.uses(3), 12 - hits);
        }
    }

    #[test]
    fn swapping_material_during_a_swing_cancels_the_old_hit() {
        let mut s = Session::default();
        let w = World::generate(0, default());
        s.encounter
            .preview_wildlife(&[(Species::Boar, IVec3::new(0, 4, 0), 0)]);
        let cam = Transform::from_xyz(0.5, 4.52, 2.5);
        s.stats.pack.set(0, Some(Stack::tool(3, true, 5)));
        let mut mouse = ButtonInput::default();
        mouse.press(MouseButton::Left);
        interact(&mut s, &w, &cam, &mouse);
        s.encounter.strike.as_mut().unwrap().phase = Strike::CONTACT;
        s.stats.pack.set(0, Some(Stack::tool(3, false, 96)));
        interact(&mut s, &w, &cam, &mouse);
        assert_eq!(s.encounter.wildlife.animals[0].hp, 10);
        assert_eq!(s.stats.uses(3), 96);
        assert_eq!(s.encounter.strike.unwrap().phase, 0.);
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
            let eye = center(p) + Vec3::Y * species.bounds(Pose::Step(0)).0 + Vec3::Z * 2.;
            swing(&mut s, &w, &Transform::from_translation(eye));
            assert_eq!(s.stats.uses(3), 5);
            assert_eq!(s.stats.xp, 0);
            assert!(s.encounter.wildlife.animals.is_empty());
            assert!(s.stats.drops.iter().all(|d| d.valid(w.settings)));
            let has = |b| s.stats.drops.iter().any(|d| d.stack().block == b);
            use Block::*;
            let (meat, skin) = match species {
                Species::Fox => (FoxMeat, FoxPelt),
                Species::Pheasant => (PheasantMeat, Feather),
                Species::Hare => (HareMeat, HarePelt),
                Species::Boar => (BoarMeat, BoarHide),
                Species::Wolf => (WolfMeat, WolfPelt),
                Species::Bear => (BearMeat, BearHide),
                Species::Chamois => (ChamoisMeat, ChamoisHide),
                Species::Deer => (Venison, DeerHide),
                Species::Perch => (RawPerch, Scales),
                Species::Herring => (RawHerring, Scales),
            };
            assert!(has(meat) && has(skin));
            assert_eq!(has(Bone), !species.swims());
            assert_eq!(has(Antler), species == Species::Deer);
            assert_eq!(has(Block::Horn), species == Species::Chamois);
            assert_eq!(has(Block::Tusk), species == Species::Boar);
        }
    }

    #[test]
    fn spark_hits_first_fish_only_and_stops_at_stone() {
        let mut w = World::generate(0, default());
        let mut s = Session::default();
        s.stats.xp = 225;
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
        assert_eq!(s.stats.xp, 226);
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
        for _ in 0..Species::Hare.profile().hp {
            swing(&mut s, &w, &cam);
        }
        assert!(s.encounter.wildlife.animals.is_empty());
        assert_eq!(s.stats.drops.len(), 3);
        assert!(s.stats.drops.iter().all(|d| d.valid(w.settings)));
    }
}
