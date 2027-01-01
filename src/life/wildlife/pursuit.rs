//! A predator can approach the last place it saw the player. The wind-up
//! tracks its target, but the rush that follows has a fixed heading.
use super::*;

const TRACK_TICKS: u8 = 32;

#[derive(Default, serde::Serialize, serde::Deserialize, Clone)]
pub(super) struct Pursuit {
    last_seen: Vec3,
    memory: u8,
    rest: u8,
}

impl Species {
    pub(super) fn warning(self) -> &'static str {
        match self {
            Self::Bear => "reward.bear_warning",
            Self::Wolf => "reward.wolf_warning",
            Self::Chamois => "reward.chamois_warning",
            _ => "reward.warning",
        }
    }

    pub(super) fn ready(self) -> u8 {
        RUSH_TICKS + if self == Self::Bear { 8 } else { WINDUP_TICKS }
    }

    pub(super) fn eye_height(self) -> f32 {
        match self {
            Self::Bear => 0.89,
            Self::Wolf => 0.68,
            _ => 0.55,
        }
    }
}

impl Animal {
    pub(super) fn follow(&mut self, eye: Vec3) {
        self.pursuit.last_seen = eye;
        self.pursuit.memory = TRACK_TICKS;
        self.pause = 0;
        self.flee = 0;
    }

    pub(super) fn trail(&self, w: &World, pos: Vec3) -> Option<Vec3> {
        (self.pursuit.memory > 0).then(|| delta(w, pos, self.pursuit.last_seen))
    }

    pub(super) fn recovering(&self) -> bool {
        self.pursuit.rest > 0
    }

    pub(super) fn end_charge(&mut self) {
        if self.charge > 0 && self.species.predator() {
            self.pursuit.rest = if self.species == Species::Bear {
                21
            } else {
                13
            };
        }
        self.charge = 0;
    }

    pub(super) fn countdown(&mut self) {
        self.pursuit.memory = self.pursuit.memory.saturating_sub(1);
        self.pursuit.rest = self.pursuit.rest.saturating_sub(1);
        // Do not continue running many metres past a missed pounce.
        if self.species.predator() && self.charge <= RUSH_TICKS - 7 {
            self.end_charge();
        } else {
            self.charge = self.charge.saturating_sub(1);
        }
    }
}

impl Wildlife {
    pub(crate) fn challenge(
        &mut self,
        w: &World,
        eye: Vec3,
        crouched: bool,
    ) -> Option<&'static str> {
        let mut announcement = None;
        let mut busy = self.animals.iter().any(|a| a.charge > 0 || a.recovering());
        for a in &mut self.animals {
            let species = a.species;
            let predator = species.predator();
            if a.charge > 0
                || !predator && (species != Species::Boar || a.flee > 0 || crouched || busy)
            {
                continue;
            }
            let tracking = a.pursuit.memory > 0;
            let reach = species.profile().alert
                * if tracking {
                    1.38
                } else if crouched {
                    0.52
                } else {
                    1.
                };
            let shoulder =
                a.motion(self.elapsed).position(w, species) + Vec3::Y * species.eye_height();
            let d = delta(w, eye, shoulder);
            if d.length_squared() > reach * reach
                || d.y.abs() > if predator { 3.15 } else { 2.2 }
                || !clear(w, eye, d)
            {
                continue;
            }
            if predator {
                a.follow(eye);
                let striking_distance = if species == Species::Bear {
                    3.0_f32
                } else {
                    3.55
                };
                if busy || d.xz().length_squared() > striking_distance.powi(2) || d.y.abs() > 1.68 {
                    if !tracking && !busy {
                        announcement = Some(if species == Species::Bear {
                            "reward.bear_track"
                        } else {
                            "reward.wolf_track"
                        });
                    }
                    continue;
                }
            } else {
                a.flee = 15;
                a.pause = 0;
            }
            // Only one animal may announce and deliver a hit at a time.
            a.charge = species.ready();
            busy = true;
            announcement = Some(species.warning());
        }
        announcement
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Species::*;

    fn trail(w: &World, species: Species) -> IVec3 {
        (-140..140)
            .find_map(|x| {
                (-140..140).find_map(|z| {
                    let p = habitat_cell(w, IVec2::new(x, z), species)?;
                    (1..=8)
                        .all(|dz| {
                            habitat_cell(w, p.xz() + IVec2::Y * dz, species)
                                == Some(p + IVec3::Z * dz)
                        })
                        .then_some(p)
                })
            })
            .expect("natural trail")
    }

    #[test]
    fn predators_stalk_warn_hit_once_and_recover() {
        let w = World::generate(0, default());
        for s in [Wolf, Bear] {
            let p = trail(&w, s);
            let mut wildlife = Wildlife::default();
            let position = center(p) + Vec3::Y * 1.6;
            let eye = position + Vec3::Z * 6.;
            let cam = Transform::from_translation(eye);
            wildlife.animals.push(Animal::new(s, 1, p, 0));
            assert_eq!(wildlife.challenge(&w, eye, true), None);
            assert!(wildlife.animals[0].trail(&w, center(p)).is_none());
            assert!(wildlife.challenge(&w, eye, false).is_some());
            assert_eq!(wildlife.animals[0].charge, 0);
            let mut warning = None;
            let mut hits = Vec::new();
            for tick in 0..45 {
                if let Some(msg) = wildlife.challenge(&w, eye, false) {
                    assert_eq!(msg, s.warning());
                    assert!(warning.replace(tick).is_none());
                }
                wildlife.tick(&w, 0, &cam, false, STEP);
                wildlife.animals.truncate(1);
                let a = &wildlife.animals[0];
                assert_eq!(a.flee, 0);
                if let Some(dmg) = wildlife.charge_contact(&w, eye) {
                    assert!(tick >= warning.unwrap() + (s.ready() - RUSH_TICKS) as i32 - 1);
                    hits.push(dmg);
                    for _ in 0..9 {
                        assert!(wildlife.animals[0].recovering());
                        assert_eq!(wildlife.challenge(&w, eye, false), None);
                        assert_eq!(wildlife.charge_contact(&w, eye), None);
                        wildlife.tick(&w, 0, &cam, false, STEP);
                    }
                    break;
                }
            }
            assert_eq!(hits, [s.profile().damage], "{s:?}");
        }
    }

    #[test]
    fn cover_breaks_tracking_and_the_pack_cannot_chain_hits() {
        let mut w = World::default();
        let p = IVec3::new(0, 10, 0);
        let mut pack = Wildlife::default();
        for (i, s) in [Wolf, Bear].into_iter().enumerate() {
            pack.animals
                .push(Animal::new(s, i as u32, p + IVec3::X * i as i32, 0));
        }
        let eye = center(p) + Vec3::Z * 6. + Vec3::Y * 1.6;
        assert!(pack.challenge(&w, eye, false).is_some());
        for x in -2..=2 {
            for y in 0..=2 {
                w.set(p + IVec3::new(x, y, 1), Some(Block::Bricks));
            }
        }
        let close = eye - Vec3::Z * 4.;
        assert_eq!(pack.challenge(&w, close, false), None);
        for a in &mut pack.animals {
            assert_eq!(a.pursuit.last_seen, eye);
            for _ in 0..TRACK_TICKS {
                a.countdown();
            }
            assert!(a.trail(&w, center(p)).is_none());
        }
        let open = World::default();
        assert_eq!(pack.challenge(&open, close, false), Some(Wolf.warning()));
        assert_eq!(pack.animals[1].charge, 0);
        pack.animals[0].charge = RUSH_TICKS;
        assert_eq!(pack.charge_contact(&w, close - Vec3::Z), None);
        assert_eq!(pack.charge_contact(&open, close - Vec3::Z), Some(3));
        assert_eq!(pack.challenge(&open, close, false), None);
        assert_eq!(pack.animals[1].charge, 0);
    }

    #[test]
    fn hunters_are_stronger_than_a_boar_and_can_be_dodged() {
        let w = World::generate(0, default());
        for (small, large) in [(Boar, Wolf), (Wolf, Bear)] {
            let (a, b) = (small.profile(), large.profile());
            assert!(a.hp < b.hp && a.damage < b.damage && a.combat_xp < b.combat_xp);
            let p = trail(&w, large);
            let mut wildlife = Wildlife::default();
            let eye = center(p) + Vec3::Z * 2.7 + Vec3::Y * 1.6;
            wildlife.animals.push(Animal::new(large, 1, p, 0));
            assert_eq!(wildlife.challenge(&w, eye, false), Some(large.warning()));
            let cam = Transform::from_translation(eye);
            for _ in 0..=large.ready() - RUSH_TICKS {
                wildlife.tick(&w, 0, &cam, false, STEP);
                assert_eq!(wildlife.charge_contact(&w, eye), None);
            }
            let aside = eye + Vec3::X * 2.5;
            for _ in 0..9 {
                wildlife.tick(&w, 0, &Transform::from_translation(aside), false, STEP);
                assert_eq!(wildlife.charge_contact(&w, aside), None);
            }
            assert!(wildlife.animals[0].recovering());
        }
    }
}
