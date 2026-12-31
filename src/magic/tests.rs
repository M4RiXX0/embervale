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
    s.stats.xp = 200;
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
    s.stats.xp = 200;
    s.stats.training.attributes = [0, 0, 0, 0, 2, 2];
    let mut w = World::generate(42, default());
    let cam = Transform::from_xyz(0.5, 60.5, 4.5);
    s.encounter.pos = Vec3::new(0.5, 60.5, 0.5);
    s.encounter.hp = 6;
    let wall = IVec3::new(0, 60, 2);
    w.set(wall, Some(Block::Stone));
    s.cast(&cam).unwrap();
    assert_eq!(s.stats.mana.0, 7.);
    assert_eq!(s.cast(&cam), Err("magic.wait"));
    s.tick_magic(&w, 1.);
    assert_eq!(s.encounter.hp, 6);
    w.set(wall, None);
    s.cast(&cam).unwrap();
    s.tick_magic(&w, 1.);
    s.tick_magic(&w, 1.);
    assert_eq!((s.encounter.hp, s.stats.xp), (0, 230));
    assert_eq!(s.stats.mana.0, 4.);
}
#[test]
fn seam_only_transmits_bolts_when_looping() {
    for wrap in [true, false] {
        let mut s = Session::default();
        s.stats.xp = 200;
        s.stats.training.attributes = [0, 0, 0, 0, 2, 2];
        let world = World::generate(42, Settings { radius: 16, wrap });
        s.encounter.pos = Vec3::new(0.5, 60.5, 14.5);
        s.encounter.hp = 12;
        s.cast(&Transform::from_xyz(0.5, 60.5, -14.5)).unwrap();
        s.tick_magic(&world, 0.25);
        assert_eq!(s.encounter.hp, if wrap { 5 } else { 12 });
    }
}
#[test]
fn locks_mana_and_effect_expiry() {
    let mut s = Session::default();
    s.stats.xp = 200;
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
    let mut app = App::new();
    let mut clock = Time::<()>::default();
    clock.advance_by(std::time::Duration::from_secs_f32(2.6));
    let mut s = Session::default();
    s.stats.xp = 200;
    s.stats.training.attributes = [0, 0, 0, 0, 2, 2];
    s.stats.hp = 20;

    s.stats.spell = Spell::Ward;
    let world = World::generate(42, default());
    let eye = (-256..256)
        .find_map(|x| {
            (-256..256).find_map(|z| {
                let q = IVec2::new(x, z);
                let (h, b) = world.habitat(q)?;
                if b != crate::world::Biome::Hollow || world.habitat(q - IVec2::Y)? != (h, b) {
                    return None;
                }
                let eye = Vec3::new(x as f32 + 0.5, h as f32 + 2.5, z as f32 + 0.5);
                crate::life::clear(&world, eye, -Vec3::Z * 1.2).then_some(eye)
            })
        })
        .unwrap();
    let camera = Transform::from_translation(eye);
    s.cast(&camera).unwrap();
    s.encounter.pos = eye - Vec3::Z * 1.2;
    s.encounter.hp = 12;
    app.insert_resource(s)
        .insert_resource(clock)
        .insert_resource(world)
        .add_systems(Update, crate::life::tick);
    app.world_mut()
        .spawn((crate::player::Player::default(), camera));
    app.update();
    assert_eq!(app.world().resource::<Session>().stats.hp, 20);
    app.update();
    assert_eq!(app.world().resource::<Session>().stats.hp, 18);
}

#[test]
fn each_spell_requires_both_attributes_before_consuming_mana() {
    for spell in Spell::ALL {
        let d = spell.definition();
        let mut s = Session::default();
        s.stats.spell = spell;
        s.stats.hp = 1;
        s.stats.xp = 200;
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
