//! Survival resources use game time. Keep fractional costs across frames and saves.
use super::{Block, Stats};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Balance {
    idle_minutes: (f64, f64),
    sleep_rate: f64,
    per_stamina: (f64, f64),
    per_mana: (f64, f64),
    per_hp: (f64, f64),
    raspberry: (f64, f64),
    blueberry: (f64, f64),
    roast: (f64, f64),
    grilled_fish: (f64, f64),
    trail_meal: (f64, f64),
    drink: f64,
    heal_interval: f64,
    hunger_interval: f64,
    gather_seconds: f32,
    berry_seconds: f32,
}

fn balance() -> &'static Balance {
    static DATA: OnceLock<Balance> = OnceLock::new();
    DATA.get_or_init(|| {
        let b: Balance = crate::data::load_ron("survival.ron").expect("survival.ron");
        assert!(
            [
                b.per_stamina,
                b.per_mana,
                b.per_hp,
                b.raspberry,
                b.blueberry
            ]
            .into_iter()
            .flat_map(|(a, b)| [a, b])
            .chain([b.drink])
            .all(|n| n > 0. && n <= 100.)
                && [b.gather_seconds, b.berry_seconds]
                    .into_iter()
                    .all(|n| (0.1..=10.).contains(&n))
                && (0.0..=1.0).contains(&b.sleep_rate)
                && [b.roast, b.grilled_fish, b.trail_meal]
                    .into_iter()
                    .all(|(food, water)| {
                        (1.0..=100.0).contains(&food) && (0.0..=100.0).contains(&water)
                    })
                && [
                    b.idle_minutes.0,
                    b.idle_minutes.1,
                    b.heal_interval,
                    b.hunger_interval
                ]
                .iter()
                .all(|v| (1.0..=3600.).contains(v)),
            "Invalid survival balance"
        );
        b
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Needs {
    pub satiety: f64,
    pub hydration: f64,
    // Progress is a fraction so changing the balance cannot invalidate a save.
    healing: f64,
    starving: f64,
}
impl Default for Needs {
    fn default() -> Self {
        Self {
            satiety: 100.,
            hydration: 100.,
            healing: 0.,
            starving: 0.,
        }
    }
}
impl Needs {
    pub fn gather_seconds(berries: bool) -> f32 {
        if berries {
            balance().berry_seconds
        } else {
            balance().gather_seconds
        }
    }
    pub const LOW: u32 = 20;
    const HEAL_AT: f64 = 40.;
    pub const FULL: f64 = 99.5;
    // Keep the displayed percentages on the same side of each gameplay threshold.
    pub fn percent(value: f64) -> u32 {
        if value == 0. {
            0
        } else if value >= Self::FULL {
            100
        } else {
            value.floor().max(1.) as u32
        }
    }
    pub(super) fn valid(self) -> bool {
        (0.0..=100.).contains(&self.satiety)
            && (0.0..=100.).contains(&self.hydration)
            && (0.0..1.).contains(&self.healing)
            && (0.0..1.).contains(&self.starving)
    }
    pub(super) fn lowest(self) -> f64 {
        self.satiety.min(self.hydration)
    }
    fn spend(&mut self, (food, water): (f64, f64), amount: f64) {
        self.satiety = (self.satiety - food * amount).max(0.);
        self.hydration = (self.hydration - water * amount).max(0.);
    }
    pub(super) fn rest(&mut self, seconds: f32) -> bool {
        let idle = balance().idle_minutes;
        let minutes = f64::from(seconds) / 60. * balance().sleep_rate;
        let (food, water) = (100. / idle.0 * minutes, 100. / idle.1 * minutes);
        if self.satiety <= food || self.hydration <= water {
            return false;
        }
        self.spend((food, water), 1.);
        true
    }
    pub(super) fn exert(&mut self, spent: f32) {
        self.spend(balance().per_stamina, spent.into());
    }
}

impl Stats {
    pub(crate) fn metabolism(&mut self, dt: f32) {
        if self.creative || self.hp == 0 {
            return;
        }
        let mp = self.mana.0;
        self.regenerate(dt);
        if self.legacy_terrain {
            return;
        }
        let b = balance();
        let recovered = (self.mana.0 - mp).max(0.);
        let max_hp = self.pools().hp;
        let n = &mut self.needs;
        let dt = f64::from(dt);
        n.spend((100. / b.idle_minutes.0, 100. / b.idle_minutes.1), dt / 60.);
        n.spend(b.per_mana, recovered.into());
        if n.lowest() >= Needs::HEAL_AT && self.hp < max_hp {
            n.healing += dt / b.heal_interval;
            while n.healing >= 1. && n.lowest() >= Needs::HEAL_AT && self.hp < max_hp {
                n.healing -= 1.;
                self.hp += 1;
                n.spend(b.per_hp, 1.);
            }
        }
        if n.lowest() < Needs::HEAL_AT || self.hp == max_hp {
            n.healing = 0.;
        }
        if n.lowest() == 0. {
            n.starving += dt / b.hunger_interval;
            self.hp = self.hp.saturating_sub(n.starving.floor() as u32).max(1);
            n.starving = n.starving.fract();
        } else {
            n.starving = 0.;
        }
    }

    pub fn nutrition(block: Block) -> Option<(f64, f64)> {
        let b = balance();
        Some(match block {
            Block::Raspberry => b.raspberry,
            Block::Blueberry => b.blueberry,
            Block::Roast => b.roast,
            Block::GrilledFish => b.grilled_fish,
            Block::TrailMeal => b.trail_meal,
            Block::FullWaterskin => (0., b.drink),
            _ => return None,
        })
    }

    pub fn eat(&mut self) -> &'static str {
        let Some(item) = self.at(self.selected).filter(|b| b.food()) else {
            return "crop.select";
        };
        let (food, water) = Self::nutrition(item).expect("food has nutrition");
        if self.creative
            || (self.needs.satiety >= Needs::FULL
                && (water == 0. || self.needs.hydration >= Needs::FULL))
        {
            return if water == 0. {
                "camp.full"
            } else {
                "biome.full"
            };
        }
        self.pack.remove(self.selected, 1);
        self.needs.satiety = (self.needs.satiety + food).min(100.);
        self.needs.hydration = (self.needs.hydration + water).min(100.);
        if matches!(item, Block::Blueberry | Block::Raspberry) {
            "biome.snack"
        } else {
            "camp.ate"
        }
    }

    pub fn drink(&mut self) -> &'static str {
        if self.creative || self.needs.hydration >= Needs::FULL {
            return "water.full";
        }
        self.needs.hydration = (self.needs.hydration + balance().drink).min(100.);
        "water.drank"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn player() -> Stats {
        Stats {
            hp: 20,
            ..Default::default()
        }
    }

    #[test]
    fn display_preserves_empty_warning_healing_and_full_thresholds() {
        assert_eq!(
            [0., 0.1, 19.99, 20., 39.99, 40., 99.4, 99.5, 100.].map(Needs::percent),
            [0, 1, 19, 20, 39, 40, 99, 100, 100]
        );
    }
    #[test]
    fn idle_drain_does_not_depend_on_frame_rate() {
        let mut a = player();
        let mut b = player();
        a.metabolism(60.);
        for _ in 0..3600 {
            b.metabolism(1. / 60.);
        }
        assert!((a.needs.satiety - b.needs.satiety).abs() < 0.00001);
        assert!((a.needs.hydration - b.needs.hydration).abs() < 0.00001);
        assert!((a.needs.hydration - 95.).abs() < 0.00001);
        assert!(a.needs.satiety > a.needs.hydration);
    }
    #[test]
    fn sprint_and_recovery_only_charge_for_resources_used() {
        let mut idle = player();
        let mut runner = player();
        let mut injured = player();
        injured.hp -= 1;
        let mut caster = player();
        caster.mana.0 -= 1.;
        for _ in 0..10 {
            idle.metabolism(1.);
            injured.metabolism(1.);
            caster.metabolism(1.);
            runner.sprint(true, 1., 1.);
            runner.metabolism(1.);
        }
        assert_eq!(injured.hp, 20);
        for active in [&runner, &injured, &caster] {
            assert!(active.needs.satiety < idle.needs.satiety);
            assert!(active.needs.hydration < idle.needs.hydration);
        }
        assert!((idle.needs.hydration - runner.needs.hydration - 2.6).abs() < 0.00001);
        assert!((idle.needs.satiety - injured.needs.satiety - 1.5).abs() < 0.00001);
        assert!((idle.needs.hydration - caster.needs.hydration - 0.09).abs() < 0.00001);
        let after = runner.needs;
        runner.sprint(true, 2., 1.);
        assert_eq!(runner.needs, after);
    }

    #[test]
    fn thirst_limits_sprint_and_recovery_until_drinking() {
        let mut s = player();
        s.hp = 12;
        s.needs.hydration = 18.;
        s.training.stamina = 0.;
        s.sprint(false, 1., 1.);
        assert_eq!(s.training.stamina, 0.6);
        s.metabolism(12.);
        assert_eq!(s.hp, 12);
        s.needs.hydration = 0.;
        s.training.stamina = 10.;
        assert!(!s.sprint(true, 1., 1.));
        s.metabolism(10.);
        assert_eq!(s.hp, 11);
        let food = s.needs.satiety;
        assert_eq!(s.drink(), "water.drank");
        assert_eq!((s.needs.satiety, s.needs.hydration, s.hp), (food, 45., 11));
        s.metabolism(8.);
        assert_eq!(s.hp, 12);
        assert!(s.sprint(true, 1., 1.));
        s.drink();
        s.drink();
        assert_eq!(s.needs.hydration, 100.);
        assert_eq!(s.drink(), "water.full");
        s.needs.satiety = 0.;
        s.metabolism(140.);
        assert_eq!(s.hp, 1);
        s.restore();
        assert_eq!(s.needs, Needs::default());
        s.creative = true;
        s.metabolism(100.);
        s.sprint(true, 4., 1.);
        assert_eq!(s.needs, Needs::default());
    }
}
