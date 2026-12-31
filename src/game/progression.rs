//! Race and level determine resource pools. Saves store the last race so a
//! profile switch can preserve the fraction remaining instead of healing.
use super::Stats;
use crate::avatar::Race;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pools {
    pub hp: u32,
    pub mp: u32,
}
impl Race {
    pub fn pools(self, level: u32) -> Pools {
        let definition = self.definition();
        let steps = level.saturating_sub(1).min(9999);
        Pools {
            hp: definition
                .hp
                .saturating_add(steps.saturating_mul(definition.hp_per_level))
                .min(9999),
            mp: definition
                .mp
                .saturating_add(steps.saturating_mul(definition.mp_per_level))
                .min(9999),
        }
    }
}
impl Stats {
    pub fn pools(&self) -> Pools {
        let mut pools = self.race.pools(self.level());
        pools.hp = (pools.hp + 3 * self.attribute(2)).min(9999);
        pools.mp = (pools.mp + 3 * self.attribute(4)).min(9999);
        pools
    }
    // After n promotions the accumulated cost is 25 * n * (n + 7) / 2.
    // Divide first so even u64::MAX can be inverted exactly with integer sqrt.
    pub fn level(&self) -> u32 {
        let n = ((8 * (self.xp / 25) + 49).isqrt() - 7) / 2;
        1 + n as u32
    }
    fn xp_floor(promotions: u64) -> u64 {
        promotions * (promotions + 7) / 2 * 25
    }
    pub fn xp_progress(&self) -> (u64, u64) {
        let n = u64::from(self.level() - 1);
        (self.xp - Self::xp_floor(n), 100 + 25 * n)
    }
    pub(super) fn migrate_flat_xp(old: u32) -> u64 {
        let n = u64::from(old / 100);
        Self::xp_floor(n) + u64::from(old % 100) * (100 + 25 * n) / 100
    }
    pub(super) fn adapt(&mut self, race: Race) {
        if self.race == race {
            return;
        }
        let old = self.pools();
        self.race = race;
        let new = self.pools();
        self.hp = (self.hp * new.hp / old.hp).max(u32::from(self.hp > 0));
        self.mana.0 = (self.mana.0 / old.mp as f32) * new.mp as f32;
    }
    pub fn restore(&mut self) {
        let max = self.pools();
        self.training.stamina = self.max_stamina();
        self.training.exhaustion = 0.;
        self.sprinting = false;
        self.needs = Default::default();
        self.hp = max.hp;
        self.mana.0 = max.mp as f32;
    }
    pub fn gain(&mut self, points: u32) -> bool {
        if self.creative {
            return false;
        }
        let level = self.level();
        let old = self.pools();
        self.xp = self.xp.saturating_add(u64::from(points));
        let new = self.pools();
        if self.hp > 0 {
            self.hp += new.hp - old.hp;
        }
        self.mana.0 += (new.mp - old.mp) as f32;
        self.level() != level
    }
    pub fn heal(&mut self) -> Result<(), &'static str> {
        if !crate::magic::Spell::Heal.unlocked(self) {
            return Err("error.heal_locked");
        }
        let max = self.pools().hp;
        if self.hp >= max {
            return Err("error.full_health");
        }
        let cost = crate::magic::Spell::Heal.cost() as f32;
        if self.mana.0 < cost {
            return Err("error.mana");
        }
        self.mana.0 -= cost;
        self.hp =
            (self.hp + 5 + self.attribute(4) / 2 + 3 * u32::from(self.training.talent == Some(1)))
                .min(max);
        Ok(())
    }
    pub(super) fn regenerate(&mut self, dt: f32) {
        self.mana.0 = (self.mana.0 + dt * (1. + self.attribute(5) as f32 * 0.1) / 3.)
            .min(self.pools().mp as f32);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn races_scale_and_remain_playable() {
        let human = Race::Human.pools(1);
        assert_eq!(human, Pools { hp: 20, mp: 10 });
        for race in Race::ALL {
            let a = race.pools(1);
            let b = race.pools(2);
            assert!(a.hp < b.hp && a.mp < b.mp && a.mp >= 5);
            assert!(race.pools(u32::MAX).mp <= 9999);
        }
        assert!(Race::Elf.pools(1).mp > human.mp && Race::Dusk.pools(1).mp > human.mp);
        let dwarf = Race::Dwarf.pools(1);
        assert!(dwarf.hp > human.hp && dwarf.mp < human.mp);
    }
    #[test]
    fn changing_profile_preserves_damage() {
        let mut s = Stats {
            hp: 10,
            mana: super::super::Mana(5.),
            ..Default::default()
        };
        s.adapt(Race::Dwarf);
        assert_eq!((s.hp, s.mana.0), (14, 3.));
        s.adapt(Race::Human);
        assert_eq!((s.hp, s.mana.0), (10, 5.));
        s.gain(235);
        assert_eq!((s.hp, s.mana.0), (14, 9.));
        s.restore();
        assert_eq!((s.hp, s.mana.0), (24, 14.));
    }
}
