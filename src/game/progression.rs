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
        let (hp, mp, health_gain, mana_gain) = match self {
            Self::Human => (20, 10, 2, 2),
            Self::Elf => (18, 18, 2, 3),
            Self::Dusk => (16, 22, 2, 4),
            Self::Dwarf => (28, 6, 3, 1),
            Self::HalfElf => (20, 14, 2, 3),
            Self::Halfling => (22, 8, 3, 1),
            Self::HalfDusk => (18, 16, 2, 3),
        };
        let steps = level.saturating_sub(1).min(9999);
        Pools {
            hp: (hp + steps * health_gain).min(9999),
            mp: (mp + steps * mana_gain).min(9999),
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
    pub fn level(&self) -> u32 {
        1 + self.xp / 100
    }
    pub(super) fn adapt(&mut self, race: Race, legacy: bool) {
        if !legacy && self.race == race {
            return;
        }
        let old = if legacy {
            Pools { hp: 20, mp: 100 }
        } else {
            self.pools()
        };
        self.race = race;
        let new = self.pools();
        self.hp = (self.hp * new.hp / old.hp).max(u32::from(self.hp > 0));
        self.mana.0 = (self.mana.0 / old.mp as f32) * new.mp as f32;
    }
    pub fn restore(&mut self) {
        let max = self.pools();
        self.training.stamina = self.max_stamina();
        self.sprinting = false;
        self.hp = max.hp;
        self.mana.0 = max.mp as f32;
    }
    pub fn gain(&mut self, points: u32) -> bool {
        if self.creative {
            return false;
        }
        let level = self.level();
        let old = self.pools();
        self.xp = self.xp.saturating_add(points);
        let new = self.pools();
        if self.hp > 0 {
            self.hp += new.hp - old.hp;
        }
        self.mana.0 += (new.mp - old.mp) as f32;
        self.level() != level
    }
    pub fn heal(&mut self) -> Result<(), &'static str> {
        if self.level() < 3 {
            return Err("error.heal_locked");
        }
        let max = self.pools().hp;
        if self.hp >= max {
            return Err("error.full_health");
        }
        if self.mana.0 < 5. {
            return Err("error.mana");
        }
        self.mana.0 -= 5.;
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
            mana: super::super::Mana(50.),
            ..Default::default()
        };
        s.adapt(Race::Dwarf, true);
        assert_eq!((s.hp, s.mana.0), (14, 3.));
        s.adapt(Race::Human, false);
        assert_eq!((s.hp, s.mana.0), (10, 5.));
        s.gain(210);
        assert_eq!((s.hp, s.mana.0), (14, 9.));
        s.restore();
        assert_eq!((s.hp, s.mana.0), (24, 14.));
    }
}
