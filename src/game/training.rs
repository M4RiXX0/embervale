//! Persistent progress. Point budgets derive from XP.
use super::Stats;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Training {
    pub attributes: [u8; 6],
    pub practice: [u32; 3],
    pub talent: Option<u8>,
    pub stamina: f32,
    pub exhaustion: f32,
}
impl Default for Training {
    fn default() -> Self {
        Self {
            attributes: [0; 6],
            practice: [0; 3],
            talent: None,
            stamina: 10.,
            exhaustion: 0.,
        }
    }
}
#[derive(Clone, Copy)]
pub enum Discipline {
    Craft,
    Farm,
    Combat,
}
impl Stats {
    pub fn attribute(&self, i: usize) -> u32 {
        self.training.attributes[i] as u32
    }
    fn budget(&self) -> u32 {
        (self.level() - 1).min(60) * 2
    }
    fn spent(&self) -> u32 {
        self.training.attributes.iter().map(|&v| v as u32).sum()
    }
    pub fn available(&self) -> u32 {
        self.budget().saturating_sub(self.spent())
    }
    pub(super) fn valid_training(&self) -> bool {
        self.spent() <= self.budget()
            && self.training.attributes.iter().all(|&a| a <= 20)
            && self
                .training
                .talent
                .is_none_or(|t| t < 3 && self.level() >= 3)
            && (0.0..=self.max_stamina()).contains(&self.training.stamina)
            && (0.0..=3.0).contains(&self.training.exhaustion)
    }
    pub fn invest(&mut self, i: usize) {
        if self.creative || i >= 6 || self.available() == 0 || self.attribute(i) >= 20 {
            return;
        }
        let old = self.pools();
        self.training.attributes[i] += 1;
        let new = self.pools();
        self.hp += new.hp - old.hp;
        self.mana.0 += (new.mp - old.mp) as f32;
        if i == 3 {
            self.training.stamina += 0.5;
        }
    }
    pub fn specialize(&mut self, t: u8) {
        if !self.creative && self.level() >= 3 && t < 3 {
            self.training.talent = Some(t);
        }
    }
    pub fn max_stamina(&self) -> f32 {
        10. + 0.5 * self.attribute(3) as f32
    }
    pub fn sprint(&mut self, wants: bool, dt: f32, recovery: f32) -> bool {
        if self.creative {
            self.sprinting = wants;
            return wants;
        }
        let reserve = self.needs.lowest();
        let recovery = if reserve < f64::from(super::Needs::LOW) {
            recovery * 0.5
        } else {
            recovery
        };
        let paused = self.training.exhaustion.min(dt);
        self.training.exhaustion -= paused;
        // Hysteresis prevents flickering between walking and sprinting at zero.
        self.sprinting = paused == 0.
            && reserve > 0.
            && wants
            && (self.sprinting || self.training.stamina >= 2.)
            && self.training.stamina > 0.;
        if self.sprinting {
            let before = self.training.stamina;
            self.training.stamina = (self.training.stamina
                - dt * if self.training.talent == Some(0) {
                    0.7
                } else {
                    1.
                })
            .max(0.);
            if !self.legacy_terrain {
                self.needs.exert(before - self.training.stamina);
            }
        } else {
            self.training.stamina =
                (self.training.stamina + (dt - paused) * 1.2 * recovery).min(self.max_stamina());
        }
        if self.sprinting && self.training.stamina == 0. {
            self.training.exhaustion = 3.;
            self.sprinting = false;
        }
        self.sprinting
    }
    pub fn rank(&self, d: Discipline) -> u32 {
        (self.training.practice[d as usize] / 5).min(10)
    }
    pub fn practice(&mut self, d: Discipline, base: u32) -> u32 {
        if self.creative {
            return 0;
        }
        let rank = self.rank(d);
        let n = &mut self.training.practice[d as usize];
        *n = n.saturating_add(1);
        match d {
            Discipline::Farm => (base / (1 + rank)).max(1),
            Discipline::Craft => (base / (1 + rank / 2)).max(2),
            Discipline::Combat => base,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn progression_budget_and_limits() {
        let mut s = Stats {
            hp: 20,
            xp: 225,
            ..Default::default()
        };
        for i in [2, 3, 4, 5, 0] {
            s.invest(i);
        }
        assert_eq!(
            (s.available(), s.hp, s.pools().mp, s.max_stamina()),
            (0, 23, 17, 10.5)
        );
        s.specialize(1);
        assert!(s.valid_training());
        s.training.attributes[0] = 1;
        assert!(!s.valid_training());
        s.training.attributes[0] = 0;
        s.training.stamina = f32::NAN;
        assert!(!s.valid_training());
    }
    #[test]
    fn energy_round_trips() {
        let t = Training {
            stamina: 6.5,
            exhaustion: 1.25,
            ..Default::default()
        };
        assert_eq!(
            ron::from_str::<Training>(&ron::to_string(&t).unwrap()).unwrap(),
            t
        );
    }
    #[test]
    fn sprint_needs_recovery_and_never_charges_creative() {
        let mut s = Stats::default();
        assert!(s.sprint(true, 6., 1.));
        assert_eq!(s.training.stamina, 4.);
        assert!(!s.sprint(true, 4., 1.));
        assert_eq!(s.training.exhaustion, 3.);
        assert!(!s.sprint(true, 2.5, 1.5));
        assert_eq!(s.training.stamina, 0.);
        assert!(!s.sprint(true, 1., 1.5));
        assert!((s.training.stamina - 0.9).abs() < 0.001);
        assert!(!s.sprint(true, 1., 1.));
        assert!(s.sprint(true, 0.1, 1.));
        s.creative = true;
        let old = s.training;
        assert!(s.sprint(true, 100., 1.));
        assert_eq!(s.training, old);
    }
    #[test]
    fn crops_have_diminishing_returns() {
        let mut s = Stats::default();
        let xp: u32 = (0..256).map(|_| s.practice(Discipline::Farm, 6)).sum();
        assert_eq!(xp, 296);
        assert_eq!(s.rank(Discipline::Farm), 10);
    }
}
