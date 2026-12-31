use super::*;
use crate::world::{Block, Settings};

#[test]
fn spell_catalog_contains_every_spell_with_valid_ui_data() {
    for spell in Spell::ALL {
        assert!(!spell.key().is_empty());
        assert!(spell.cost() > 0);
        assert!(spell.level() > 0);
        let _ = spell.color();
    }
}

#[test]
fn switching_spells_keeps_independent_cooldowns() {
    let mut s = Session::default();
    s.stats.xp = 225;
    s.stats.training.attributes = [0, 0, 0, 0, 2, 2];
    let camera = Transform::default();

    s.stats.spell = Spell::Ward;
    s.cast(&camera).unwrap();
    s.stats.spell = Spell::Lantern;
    s.cast(&camera).unwrap();
    let world = World::generate(42, default());
    s.tick_magic(&world, 1.);
    assert_eq!(s.cast(&camera), Err("magic.active"));
    s.stats.spell = Spell::Ward;
    assert_eq!(s.cast(&camera), Err("magic.wait"));
    s.tick_magic(&world, 3.);
    assert_eq!(s.cast(&camera), Err("magic.active"));
    assert_eq!(s.stats.mana.0, 4.);
}
#[test]
fn bolt_hits_once_and_cannot_cross_wall() {
    let mut s = Session::default();
    s.stats.xp = 225;
    s.stats.training.attributes = [0, 0, 0, 0, 2, 2];
    let mut w = World::generate(42, default());
    let cam = Transform::from_xyz(0.5, 60.5, 4.5);
    s.encounter
        .preview_wildlife(&[(crate::life::Species::Deer, IVec3::new(0, 60, 0), 0)]);
    let wall = IVec3::new(0, 60, 2);
    w.set(wall, Some(Block::Stone));
    s.cast(&cam).unwrap();
    assert_eq!(s.stats.mana.0, 7.);
    assert_eq!(s.cast(&cam), Err("magic.wait"));
    s.tick_magic(&w, 1.);
    assert!(s.stats.drops.is_empty());
    w.set(wall, None);
    s.cast(&cam).unwrap();
    s.tick_magic(&w, 1.);
    s.tick_magic(&w, 1.);
    assert!(s.stats.drops.is_empty());
    assert_eq!(s.stats.mana.0, 4.);
    s.cast(&cam).unwrap();
    s.tick_magic(&w, 1.);
    assert_eq!(s.stats.drops.len(), 4);
    assert_eq!(s.stats.mana.0, 1.);
}
#[test]
fn seam_only_transmits_bolts_when_looping() {
    for wrap in [true, false] {
        let mut s = Session::default();
        s.stats.xp = 225;
        s.stats.training.attributes = [0, 0, 0, 0, 2, 2];
        let world = World::generate(42, Settings { radius: 16, wrap });
        s.encounter
            .preview_wildlife(&[(crate::life::Species::Fox, IVec3::new(0, 60, 14), 0)]);
        s.cast(&Transform::from_xyz(0.5, 60.5, -14.5)).unwrap();
        s.tick_magic(&world, 0.25);
        assert_eq!(!s.stats.drops.is_empty(), wrap);
    }
}
#[test]
fn locks_mana_and_effect_expiry() {
    let mut s = Session::default();
    s.stats.xp = 225;
    s.stats.training.attributes = [0, 0, 0, 0, 2, 2];
    let w = World::generate(42, default());
    let cam = Transform::default();
    s.stats.spell = Spell::Ward;
    s.stats.training.attributes[5] = 1;
    assert_eq!(s.cast(&cam), Err("magic.locked"));
    s.stats.training.attributes[5] = 2;

    s.cast(&cam).unwrap();
    s.tick_magic(&w, 1.);
    assert_eq!(s.cast(&cam), Err("magic.wait"));
    s.stats.spell = Spell::Lantern;
    s.cast(&cam).unwrap();
    s.tick_magic(&w, 12.);
    assert_eq!((s.encounter.magic.light, s.encounter.magic.ward), (33., 0.));
    assert_eq!(s.stats.mana.0, 4.);
    s.stats.spell = Spell::Heal;
    s.stats.hp = 5;
    assert!(s.cast(&cam).is_err());
    assert_eq!(s.stats.hp, 5);
    s.tick_magic(&w, 33.);
    assert_eq!(s.encounter.magic.light, 0.);
    s.stats.mana.0 = 5.;
    s.cast(&cam).unwrap();
    assert_eq!((s.stats.hp, s.stats.mana.0), (11, 0.));
}
#[test]
fn ward_absorbs_only_the_first_attack() {
    let mut s = Session::default();
    s.stats.xp = 225;
    s.stats.training.attributes = [0, 0, 0, 0, 2, 2];
    s.stats.hp = 20;

    s.stats.spell = Spell::Ward;
    s.cast(&Transform::default()).unwrap();
    s.charge_hit(2);
    assert_eq!(s.stats.hp, 20);
    s.charge_hit(2);
    assert_eq!(s.stats.hp, 18);
}

#[test]
fn each_spell_requires_both_attributes_before_consuming_mana() {
    for spell in Spell::ALL {
        let d = spell.definition();
        let mut s = Session::default();
        s.stats.spell = spell;
        s.stats.hp = 1;
        s.stats.xp = 225;
        for (int, mag) in [(d.intellect - 1, d.magic), (d.intellect, d.magic - 1)] {
            s.stats.training.attributes[4] = int as u8;
            s.stats.training.attributes[5] = mag as u8;
            assert_eq!(s.cast(&Transform::default()), Err("magic.locked"));
            assert_eq!(s.stats.mana.0, 10.);
            assert_eq!(s.encounter.magic.cooldowns[spell as usize], 0.);
        }
        s.stats.training.attributes[4] = d.intellect as u8;
        s.stats.training.attributes[5] = d.magic as u8;
        assert!(s.cast(&Transform::default()).is_ok());
    }
}
