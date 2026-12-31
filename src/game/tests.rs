use super::save::SAVE_VERSION;
use super::*;
use crate::world::MIN_Y;
use std::fs;

fn fixture() -> (Save, World) {
    let w = World::generate(
        123,
        Settings {
            radius: 16,
            wrap: true,
        },
    );
    let session = Session {
        stats: Stats {
            hp: 19,
            seed: 123,
            ..default()
        },
        ..default()
    };
    let save = session.snapshot(&w, w.spawn(), &Player::default(), &SolarTime::default());
    (save, w)
}
#[test]
fn rejects_other_versions_without_rewriting() {
    let path = std::env::temp_dir().join(format!("ev-version-{}.ron", std::process::id()));
    let (mut data, _) = fixture();
    for version in [0, 1, SAVE_VERSION - 1, SAVE_VERSION + 1] {
        data.version = version;
        data.write(&path).unwrap();
        let before = fs::read(&path).unwrap();
        assert!(Save::read(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), before);
    }
    fs::remove_file(path).unwrap();
}
#[test]
fn tool_catalog_matches_equipment_and_has_valid_durability() {
    assert_eq!(tool_count(), Block::EQUIPMENT_COUNT);
    assert_eq!(max_tool_durability(true), 12);
    assert_eq!(max_tool_durability(false), 96);
    for index in 0..tool_count() {
        assert!(!tool(index).key.is_empty());
        assert!(tool(index).head.stackable());
    }
}

#[test]
fn tools_charge_once_and_match_material() {
    let mut s = Stats::default();
    use Block::*;
    assert!(!s.can_mine(Stone) && !s.can_mine(Wood));
    s.pack.insert(Stick, 2);
    s.pack.insert(Tuft, 6);
    s.pack.insert(Pebble, 2);
    assert!(s.forge(0, true).is_err());
    assert_eq!(s.pack.count(Stick), 2);
    for _ in 0..2 {
        assert_eq!(s.pack.craft(3), Ok(Rope));
    }
    s.forge(0, true).unwrap();
    s.selected = (0..WIDTH).find(|&i| s.at(i) == Some(Pickaxe)).unwrap();
    assert!(s.can_mine(Stone) && !s.can_mine(Wood));
    assert_eq!(s.uses(0), max_tool_durability(true));
    s.wear(0);
    assert_eq!(s.uses(0), max_tool_durability(true) - 1);
    s.pack.insert(Stone, 1);
    s.pack.craft(5).unwrap();
    s.forge(0, false).unwrap();
    assert!(s.forge(0, false).is_err());
    assert_eq!(s.pack.count(Pickaxe), 2);
    assert_eq!(s.uses(0), max_tool_durability(true) - 1);
    s.selected = (0..WIDTH)
        .find(|&i| s.pack.get(i) == Some(Stack::tool(0, false, 96)))
        .unwrap();
    assert_eq!(s.tool(Block::Bricks), Some(0));
    assert_eq!(s.tool(Block::Dirt), None);
    assert_eq!(s.uses(0), 96);
}
#[test]
fn all_heads_assemble_and_wear_out() {
    use Block::*;
    let mut s = Stats::default();
    for (i, b) in [Stone, Wood, Dirt, Leaves, Tuft].into_iter().enumerate() {
        s.pack.insert(Stone, 1);
        assert_eq!(s.pack.craft(5 + i), Ok(tool(i).head));
        s.pack.insert(Stick, 1);
        let before = s.pack;
        assert!(s.forge(i, false).is_err());
        assert_eq!(s.pack, before);
        s.pack.insert(Rope, 1);
        s.forge(i, false).unwrap();
        assert_eq!(s.tool(b), Some(i));
        assert_eq!(
            s.pack.get(0),
            Some(Stack::tool(i, false, max_tool_durability(false)))
        );
        for _ in 0..max_tool_durability(false) {
            s.wear(i);
        }
        assert_eq!(s.tool(b), None);
    }
    s.creative = true;
    assert!(s.can_mine(Stone) && s.can_mine(Wood));
}
#[test]
fn wrapped_harvest_roundtrip() {
    let path = std::env::temp_dir().join(format!("ev-wrap-{}.ron", std::process::id()));
    let (mut data, mut world) = fixture();
    let p = (-10..50)
        .map(|y| IVec3::new(1, y, -1))
        .find(|&p| world.block(p) == Some(Block::Stick))
        .unwrap();
    let alias = p + IVec3::X * 32;
    assert!(!world.solid(alias));
    let eye = alias.as_vec3() + Vec3::new(0.5, 2., 0.5);
    assert_eq!(world.raycast(eye, Vec3::NEG_Y, 4.).unwrap().0, alias);
    world.set(alias, None);
    assert_eq!(world.block(p), None);
    data.edits = world
        .edits
        .iter()
        .flat_map(|(q, col)| col.iter().map(move |(&y, &b)| ([q.x, y, q.y], b)))
        .collect();
    data.stats.pack.insert(Block::Stick, 1);
    data.write(&path).unwrap();
    let (loaded, restored) = Save::read(&path).unwrap();
    assert_eq!(restored.block(alias), None);
    assert_eq!(restored.block(p), None);
    assert_eq!(loaded.stats.pack.count(Block::Stick), 1);
    fs::remove_file(path).unwrap();
}
#[test]
fn mana_and_level_progress_roundtrip() {
    let mut s = Stats {
        hp: 18,
        xp: 98,
        ..default()
    };
    assert!(s.gain(5));
    assert_eq!(s.level(), 2);
    assert_eq!(s.xp % 100, 3);
    assert_eq!(s.heal(), Err("error.heal_locked"));
    assert_eq!(s.mana.0, 12.);
    assert!(s.gain(100));
    assert_eq!(s.heal(), Err("error.heal_locked"));
    s.training.attributes[4..].copy_from_slice(&[2, 2]);
    assert!(s.heal().is_ok());
    assert_eq!(s.hp, 24);
    assert!(s.heal().is_err());
    assert_eq!(s.mana.0, 9.);
    s.regenerate(3.);
    let mut s: Stats = ron::from_str(&ron::to_string(&s).unwrap()).unwrap();
    assert!((s.mana.0 - 10.2).abs() < 0.001);
    assert_eq!(s.xp, 203);
    s.regenerate(40.);
    assert_eq!(s.mana.0, 20.);
    s.mana.0 = 4.;
    s.hp = 10;
    assert!(s.heal().is_err());
    assert_eq!(s.hp, 10);
    s.creative = true;
    assert!(!s.gain(100));
    assert_eq!(s.xp, 203);
}
#[test]
fn starting_hotbar_depends_on_mode() {
    let mut s = Stats::default();
    s.init_hotbar();
    assert_eq!(s.pack, Pack::default());
    s.creative = true;
    s.init_hotbar();
    assert_eq!(s.at(0), Some(Block::Grass));
    assert_eq!(s.at(6), Some(Block::Bricks));
    assert_eq!(s.at(7), None);
    assert_eq!(s.at(8), None);
}
#[test]
fn crop_roundtrip() {
    let path = std::env::temp_dir().join(format!("ember-crop-{}.ron", std::process::id()));
    let (mut data, mut world) = fixture();
    data.stats.xp = 115;
    data.stats.mana.0 = 6.5;
    assert!(data.stats.crops.is_empty());
    data.stats.pack.insert(Block::Tuft, 1);
    world.set(IVec3::new(16, 54, 1), Some(Block::Dirt));
    data.stats.plant(&mut world, IVec3::new(16, 55, 1)).unwrap();
    data.edits = vec![
        ([-16, 54, 1], Some(Block::Dirt)),
        ([-16, 55, 1], Some(Block::Tuft)),
    ];
    data.write(&path).unwrap();
    let (restored, _) = Save::read(&path).unwrap();
    assert_eq!(restored.stats.remaining(IVec3::new(-16, 55, 1)), Some(45));
    assert_eq!((restored.stats.xp, restored.stats.mana.0), (115, 6.5));
    fs::remove_file(path).unwrap();
}
#[test]
fn wardrobe_and_depleted_iron_roundtrip() {
    let path = std::env::temp_dir().join(format!("ember-wardrobe-{}.ron", std::process::id()));
    let (mut data, world) = fixture();
    data.stats.xp = 115;
    data.stats.mana.0 = 8.;
    data.stats.gear.outer = [Some(Layer::Wood), None, Some(Layer::Wood), None];
    assert_eq!(data.stats.gear.protection(), 20);
    data.stats.gear.iron = 4;
    data.stats.equip(4, None).unwrap();
    data.stats.tailor(Layer::Iron, 0).unwrap();
    let j = (0..SLOTS)
        .find(|&j| data.stats.at(j) == Some(Block::IronHelm))
        .unwrap();
    data.stats.equip(4, Some(j)).unwrap();
    let p = (0..15)
        .map(|x| IVec3::new(x, -12, 0))
        .find(|&p| world.has_iron(p))
        .unwrap();
    data.depleted.push(p.to_array());
    data.write(&path).unwrap();
    let (saved, map) = Save::read(&path).unwrap();
    assert_eq!(
        (saved.stats.hp, saved.stats.mana.0, saved.stats.xp),
        (19, 8., 115)
    );
    assert_eq!(saved.stats.gear.protection(), 24);
    assert!(!map.has_iron(p));
    fs::remove_file(path).unwrap();
}
#[test]
fn save_preserves_both_height_extremes() {
    let dir = std::env::temp_dir().join(format!("ev-height-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("world.ron");
    let mut s = Session {
        file: path.clone(),
        stats: Stats {
            hp: 20,
            ..default()
        },
        ..default()
    };
    let mut w = World::generate(s.stats.seed, default());
    let player = Player::default();
    let sun = SolarTime::default();
    w.set(IVec3::new(1, 256, 1), Some(Block::Bricks));
    assert!(s.save(&w, w.spawn(), &player, &sun));

    for y in [-255, -128] {
        w.set(IVec3::Y * y, None);
    }
    w.set(IVec3::Y * 512, Some(Block::Bricks));
    assert_eq!(w.spawn().y, 514.65);
    assert!(s.save(&w, w.spawn(), &player, &sun));

    let (new, restored) = Save::read(&path).unwrap();
    assert_eq!(new.version, SAVE_VERSION);

    assert_eq!(restored.edits, w.edits);
    assert!(restored.solid(IVec3::Y * -256));
    assert!(!restored.solid(IVec3::Y * -255));
    assert_eq!(restored.block(IVec3::Y * 512), Some(Block::Bricks));
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn save_roundtrip_and_reject_floor_edit() {
    let mut world = World::generate(
        123,
        Settings {
            radius: 10000,
            wrap: true,
        },
    );
    world.set(IVec3::new(-10000, -100, 100), None);
    world.set(IVec3::new(1, 30, 1), Some(Block::Bricks));
    let path = std::env::temp_dir().join(format!("blockcraft-{}.ron", std::process::id()));
    let mut data = Save {
        forest: default(),
        depleted: vec![],
        version: SAVE_VERSION,
        biomes: world.generator != crate::world::Generator::Legacy,
        ranges: world.generator == crate::world::Generator::Ranges,
        chests: vec![],
        settings: world.settings,
        stats: Stats {
            hp: 17,
            seed: 123,
            ..default()
        },
        pos: world.spawn().to_array(),
        player: Player::default(),
        sun: SolarTime::default(),
        edits: world
            .edits
            .iter()
            .flat_map(|(q, col)| col.iter().map(move |(&y, &b)| ([q.x, y, q.y], b)))
            .collect(),
    };
    data.stats.pack.insert(Block::Stone, 145);
    data.stats.pack.insert(Block::Flint, 2);
    data.stats.pack.insert(Block::Branch, 7);
    let mut chest = Chest::default();
    chest.0[2][8] = Some(Stack {
        condition: None,
        block: Block::Wood,
        count: 33,
    });
    data.edits.push(([2, 30, 1], Some(Block::Chest)));
    world.set(IVec3::new(2, 30, 1), Some(Block::Chest));
    data.chests.push(([2, 30, 1], chest));
    data.stats.pack.quick(1);
    data.stats.gear.outer[0] = Some(Layer::Wood);
    assert!(crate::loot::spill(
        &mut data.stats,
        &world,
        world.spawn(),
        Block::Grass
    ));
    data.write(&path).unwrap();
    let (save, restored) = Save::read(&path).unwrap();
    assert_eq!(save.stats.drops.len(), 1);
    assert_eq!(save.chests, data.chests);
    for pos in [[2, 30, 1], [1, 30, 1], [20002, 30, 1]] {
        data.chests.push((pos, chest));
        data.write(&path).unwrap();
        assert!(Save::read(&path).is_err());
        data.chests.pop();
    }
    assert_eq!(save.stats.pack, data.stats.pack);
    assert!(save.stats.gear.worn(Layer::Wood, 0));
    assert_eq!(save.stats.gear.protection(), 10);
    assert_eq!(restored.edits, world.edits);
    assert_eq!(restored.settings, world.settings);
    assert_eq!(save.stats.hp, 17);
    let saved = data.stats.pack;
    for count in [0, 65] {
        data.stats.pack.set(
            0,
            Some(Stack {
                condition: None,
                block: Block::Stone,
                count,
            }),
        );
        data.write(&path).unwrap();
        assert!(Save::read(&path).is_err());
    }
    data.stats.pack = saved;
    data.edits.push(([0, MIN_Y, 0], None));
    data.write(&path).unwrap();
    assert!(Save::read(&path).is_err());
    fs::remove_file(path).unwrap();
}

#[test]
fn close_retries_after_failed_save() {
    let root = std::env::temp_dir().join(format!("ember-close-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let file = root.join("world.ron");
    // A directory in place of the destination forces rename to fail even as root.
    fs::create_dir(&file).unwrap();
    let mut app = App::new();
    app.add_message::<WindowCloseRequested>()
        .insert_resource(Session {
            slot: 1,
            file: file.clone(),
            stats: Stats {
                hp: 20,
                ..default()
            },
            ..default()
        })
        .insert_resource(World::generate(0, default()))
        .init_resource::<crate::menu::Menu>()
        .init_resource::<SolarTime>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::Controls>()
        .init_resource::<Time>()
        .add_systems(Update, manage);
    app.world_mut()
        .spawn((Transform::from_xyz(0.5, 50., 0.5), Player::default()));
    let window = app.world_mut().spawn(CursorOptions::default()).id();
    app.world_mut()
        .write_message(WindowCloseRequested { window });
    app.update();
    assert!(app.should_exit().is_none());
    assert!(file.is_dir());
    fs::remove_dir(&file).unwrap();
    app.world_mut()
        .write_message(WindowCloseRequested { window });
    app.update();
    assert!(matches!(app.should_exit(), Some(AppExit::Success)));
    assert!(Save::read(&file).is_ok());
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn autosave_then_manual_save_keeps_latest_and_three_generations() {
    bevy::tasks::IoTaskPool::get_or_init(|| {
        bevy::tasks::TaskPoolBuilder::new().num_threads(1).build()
    });
    let root = std::env::temp_dir().join(format!("ev-rotation-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let file = root.join("test.ron");
    let mut s = Session {
        file: file.clone(),
        stats: Stats {
            hp: 20,
            ..default()
        },
        ..default()
    };
    let w = World::generate(0, default());
    let eye = w.spawn();
    let player = Player::default();
    let sun = SolarTime::default();
    for hp in (16..=20).rev() {
        s.stats.hp = hp;
        s.autosave(&w, eye, &player, &sun);
        assert!(s.pending_save.is_some());
        s.stats.hp = hp - 1;
        assert!(s.save(&w, eye, &player, &sun));
        assert!(s.pending_save.is_none());
    }
    assert_eq!(Save::read(&file).unwrap().0.stats.hp, 15);
    assert!(s.save(&w, eye, &player, &sun));
    for i in 1..=3 {
        assert_eq!(
            Save::read(&file.with_extension(format!("prev{i}.bak")))
                .unwrap()
                .0
                .stats
                .hp,
            15 + i
        );
    }
    assert_eq!(fs::read_dir(&root).unwrap().count(), 4);
    let blocked = file.with_extension("prev3.bak");
    fs::remove_file(&blocked).unwrap();
    fs::create_dir(&blocked).unwrap();
    s.stats.hp = 14;
    assert!(!s.save(&w, eye, &player, &sun));
    assert_eq!(Save::read(&file).unwrap().0.stats.hp, 15);
    fs::remove_dir(blocked).unwrap();
    assert!(s.save(&w, eye, &player, &sun));
    assert_eq!(Save::read(&file).unwrap().0.stats.hp, 14);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn axe_only_works_in_selected_slot_and_survives_storage() {
    let mut s = Stats::default();
    for (b, n) in [(Block::Stick, 1), (Block::Rope, 1), (Block::Pebble, 2)] {
        s.pack.insert(b, n);
    }
    s.selected = 8;
    s.forge(1, true).unwrap();
    assert!(!s.can_mine(Block::Wood));
    s.selected = 0;
    assert!(s.can_mine(Block::Wood));
    s.wear(1);
    let mut c = Chest::default();
    c.quick(&mut s.pack, 0);
    assert!(!s.can_mine(Block::Wood));
    c.sort();
    c.quick(&mut s.pack, SLOTS);
    assert_eq!(s.uses(1), 11);
    s.pack.store_item(Stack::tool(1, false, 90));
    s.pack.transfer(0, 1, 1);
    assert_eq!(s.uses(1), 90);
    assert_eq!(s.pack.get(1), Some(Stack::tool(1, true, 11)));
}
#[test]
fn full_pack_preserves_materials_on_failed_forge() {
    let mut s = Stats::default();
    for b in [Block::Stick, Block::Rope, Block::Pebble] {
        s.pack.insert(b, 64);
    }
    s.pack.insert(Block::Stone, 64 * 33);
    let old = s.pack;
    assert_eq!(s.forge(1, true), Err("error.result_space"));
    assert_eq!(s.pack, old);
}
#[test]
fn outfit_crafting_and_chest_transfer_are_lossless() {
    let mut s = Stats::default();
    for b in [Block::Leaves, Block::Rope] {
        s.pack.insert(b, 64);
    }
    s.pack.insert(Block::Stone, 64 * 34);
    let before = s.pack;
    assert_eq!(s.tailor(Layer::Cloth, 0), Err("error.result_space"));
    assert_eq!(s.pack, before);
    s.pack.set(2, None);
    s.pack.set(3, None);
    for _ in 0..2 {
        s.tailor(Layer::Cloth, 0).unwrap();
    }
    assert_eq!(s.pack.count(Block::Cap), 2);
    let mut c = Chest::default();
    c.quick(&mut s.pack, 2);
    c.quick(&mut s.pack, 3);
    c.sort();
    assert!(c.valid());
    assert_eq!(c.used(), 2);
    c.quick(&mut s.pack, SLOTS);
    s.equip(0, Some(2)).unwrap();
    assert_eq!(s.gear.equipped(0), Some(Block::Cap));
    assert!(
        !Stack {
            block: Block::Cap,
            count: 2,
            condition: None
        }
        .valid()
    );
}
#[test]
fn tools_roundtrip_and_invalid_condition_is_rejected() {
    let path = std::env::temp_dir().join(format!("ev-tools-{}.ron", std::process::id()));
    let w = World::generate(0, default());
    let mut s = Session {
        file: path.clone(),
        stats: Stats {
            hp: 20,
            ..default()
        },
        ..default()
    };
    s.stats.pack.set(0, Some(Stack::tool(1, false, 53)));
    assert!(s.save(&w, w.spawn(), &Player::default(), &SolarTime::default()));
    let (mut data, _) = Save::read(&path).unwrap();
    assert_eq!(data.version, SAVE_VERSION);
    assert_eq!(data.stats.uses(1), 53);
    for bad in [
        Stack::tool(0, true, 13),
        Stack::tool(1, false, 0),
        Stack {
            count: 2,
            ..Stack::tool(1, false, 5)
        },
        Stack {
            condition: None,
            ..Stack::tool(3, false, 7)
        },
        Stack {
            block: Block::Stone,
            ..Stack::tool(0, true, 5)
        },
    ] {
        data.stats.pack.set(0, Some(bad));
        data.write(&path).unwrap();
        assert!(Save::read(&path).is_err());
    }
    fs::remove_file(path).unwrap();
}

#[test]
fn training_preserves_xp_and_rejects_overspending() {
    let path = std::env::temp_dir().join(format!("ember-rpg-{}.ron", std::process::id()));
    let (mut data, _) = fixture();
    data.stats.xp = 235;
    data.stats.mana.0 = 8.;
    assert_eq!(data.stats.available(), 4);
    data.stats.spell = crate::magic::Spell::Ward;
    data.stats.invest(2);
    data.stats.invest(4);
    data.stats.specialize(0);
    data.stats.sprint(true, 1., 1.);
    data.stats.practice(Discipline::Combat, 30);
    data.write(&path).unwrap();
    let (restored, _) = Save::read(&path).unwrap();
    assert_eq!(restored.stats.training, data.stats.training);
    assert_eq!(restored.stats.spell, crate::magic::Spell::Ward);
    assert_eq!(
        (restored.stats.hp, restored.stats.mana.0, restored.stats.xp),
        (22, 11., 235)
    );
    assert_eq!(restored.stats.training.stamina, 9.3);
    data.stats.training.attributes[0] = 3;
    data.write(&path).unwrap();
    assert!(Save::read(&path).is_err());
    fs::remove_file(path).unwrap();
}

#[test]
fn forest_roundtrip_keeps_partial_growth_and_creative_decorations() {
    let path = std::env::temp_dir().join(format!("ev-forest-{}.ron", std::process::id()));
    let mut s = Session {
        file: path.clone(),
        stats: Stats {
            creative: true,
            hp: 20,
            ..default()
        },
        ..default()
    };
    let mut w = World::generate(0, default());
    let p = IVec3::new(8, 80, 0);
    w.set(p - IVec3::Y, Some(Block::Grass));
    w.plant_tree(p, Block::BirchSapling).unwrap();
    w.set(p + IVec3::X - IVec3::Y, Some(Block::Stone));
    w.set(p + IVec3::X, Some(Block::Stick));
    let eye = w.spawn();
    for (dt, logs) in [(12., 0), (8., 2), (20., 3), (20., 8)] {
        w.advance_forest(dt, eye);
        assert!(s.save(&w, eye, &Player::default(), &SolarTime::default()));
        let (_, loaded) = Save::read(&path).unwrap();
        w = loaded;
        assert_eq!(w.block(p + IVec3::X), Some(Block::Stick));
        if logs < 8 {
            assert_eq!(w.timber(p).unwrap_or_default(), logs)
        } else {
            assert!(w.timber(p).unwrap() >= logs)
        }
    }
    assert!(w.fell(p, Vec3::X).is_some());
    let tree = &mut w.forest.down[0];
    let logs = tree.logs();
    tree.split(0);
    let parts = tree.parts.clone();
    assert!(s.save(&w, eye, &Player::default(), &SolarTime::default()));
    let (_, loaded) = Save::read(&path).unwrap();
    assert_eq!(loaded.forest.down[0].parts, parts);
    assert!(loaded.forest.down[0].logs() < logs);
    assert_eq!(loaded.block(p), None);
    fs::remove_file(path).unwrap();
}

#[test]
fn berries_require_space_and_are_kept_when_full() {
    use crate::pack::{LIMIT, SLOTS};
    let (save, mut w) = fixture();
    let mut s = save.stats;
    let p = IVec3::new(1, 51, -1);
    w.set(p - IVec3::Y, Some(Block::Grass));
    w.set(p, Some(Block::BlueberryBush));
    s.pack
        .insert(Block::Blueberry, (SLOTS as u32 * LIMIT as u32) - 2);
    let before = s.pack;
    assert_eq!(w.pick_berries(p, &mut s.pack), Err("crop.space"));
    assert_eq!(s.pack, before);
    assert_eq!(w.block(p), Some(Block::BlueberryBush));
    s.hp = s.pools().hp;
    s.training.stamina = s.max_stamina();
    assert_eq!(s.eat_berries(), "biome.full");
    assert_eq!(s.pack, before);
    s.training.stamina = 0.;
    assert_eq!(s.eat_berries(), "biome.snack");
    assert_eq!(s.training.stamina, 5.);
    w.pick_berries(p, &mut s.pack).unwrap();
    assert_eq!(w.block(p), Some(Block::Bush));
}
#[test]
fn berry_harvest_persists_regrows_and_restores_pools() {
    let path = std::env::temp_dir().join(format!("ev-berries-{}.ron", std::process::id()));
    let (save, mut w) = fixture();
    let mut session = Session {
        stats: save.stats,
        ..default()
    };
    let p = IVec3::new(1, 51, -1);
    w.set(p - IVec3::Y, Some(Block::Grass));
    w.set(p, Some(Block::RaspberryBush));
    w.pick_berries(p, &mut session.stats.pack).unwrap();
    assert!(w.pick_berries(p, &mut session.stats.pack).is_err());
    assert_eq!(session.stats.pack.count(Block::Raspberry), 3);
    w.advance_forest(74., Vec3::ZERO);
    session
        .snapshot(&w, w.spawn(), &Player::default(), &SolarTime::default())
        .write(&path)
        .unwrap();
    let (mut loaded, mut w) = Save::read(&path).unwrap();
    fs::remove_file(path).unwrap();
    assert_eq!(w.generator, crate::world::Generator::Ranges);
    assert_eq!(w.block(p), Some(Block::Bush));
    w.advance_forest(1.1, Vec3::ZERO);
    assert_eq!(w.block(p), Some(Block::RaspberryBush));
    let s = &mut loaded.stats;
    s.selected = (0..WIDTH)
        .find(|&i| s.at(i) == Some(Block::Raspberry))
        .unwrap();
    s.hp = 10;
    s.training.stamina = 1.;
    assert_eq!(s.eat_berries(), "biome.snack");
    assert_eq!((s.hp, s.training.stamina), (13, 3.));
    assert_eq!(s.pack.count(Block::Raspberry), 2);
    w.pick_berries(p, &mut s.pack).unwrap();
    w.set(p - IVec3::Y, None);
    w.advance_forest(80., Vec3::ZERO);
    assert_eq!(w.block(p), None);
}
#[test]
fn old_world_without_biome_fields_keeps_its_generator() {
    let path = std::env::temp_dir().join(format!("ev-oldgen-{}.ron", std::process::id()));
    let (save, mut w) = fixture();
    w.generator = crate::world::Generator::Legacy;
    let s = Session {
        stats: save.stats,
        ..default()
    };
    let snapshot = s.snapshot(&w, w.spawn(), &Player::default(), &SolarTime::default());
    let old = ron::to_string(&snapshot)
        .unwrap()
        .replace("biomes:false,", "")
        .replace("ranges:false,", "")
        .replace("berries:{},", "");
    assert!(!old.contains("biomes:"));
    fs::write(&path, old).unwrap();
    let (_, loaded) = Save::read(&path).unwrap();
    fs::remove_file(path).unwrap();
    assert_eq!(loaded.generator, crate::world::Generator::Legacy);
    assert_eq!(loaded.spawn(), w.spawn());
}

#[test]
fn biome_save_without_ranges_retains_terrain_and_rejects_conflicting_flags() {
    use crate::world::Generator;
    let path = std::env::temp_dir().join(format!("ev-ranges-{}.ron", std::process::id()));
    let (mut data, _) = fixture();
    let mut old = World::generate(data.stats.seed, default());
    old.generator = Generator::Biomes;
    data.settings = old.settings;
    data.pos = old.spawn().to_array();
    data.ranges = false;
    let text = ron::to_string(&data).unwrap().replace("ranges:false,", "");
    assert!(!text.contains("ranges:"));
    fs::write(&path, text).unwrap();
    let (restored, world) = Save::read(&path).unwrap();
    assert_eq!(world.generator, Generator::Biomes);
    assert!(!restored.ranges);
    let new = World::generate(data.stats.seed, default());
    let mut different = false;
    for x in (-512..512).step_by(7) {
        let q = IVec2::new(x, -x);
        let before = old.map_surface(q);
        different |= new.map_surface(q) != before;
        assert_eq!(world.map_surface(q), before);
        assert_eq!(world.water_depth(q), old.water_depth(q));
    }
    assert!(different);
    data.ranges = true;
    data.biomes = false;
    data.write(&path).unwrap();
    assert!(Save::read(&path).is_err());
    fs::remove_file(path).unwrap();
}

#[test]
fn excavated_lake_bed_stays_wet_after_planting_and_reloading() {
    let path = std::env::temp_dir().join(format!("ev-bed-{}.ron", std::process::id()));
    let (data, mut w) = fixture();
    let q = IVec2::new(0, -8);
    let depth = w.water_depth(q);
    let bed = IVec3::new(q.x, crate::world::SEA - 1 - depth, q.y);
    assert!(depth > 0 && w.solid(bed));
    w.set(bed, None);
    assert!(w.supports_gatherable(bed, Block::Waterweed));
    w.set(bed, Some(Block::Waterweed));
    assert_eq!(w.water_depth(q), depth + 1);
    let session = Session {
        stats: data.stats,
        ..default()
    };
    session
        .snapshot(&w, w.spawn(), &Player::default(), &SolarTime::default())
        .write(&path)
        .unwrap();
    let (_, mut loaded) = Save::read(&path).unwrap();
    assert_eq!(loaded.block(bed), Some(Block::Waterweed));
    assert!(loaded.submerged(bed.as_vec3()));
    assert_eq!(loaded.water_depth(q), depth + 1);
    loaded.set(bed, Some(Block::Slate));
    assert_eq!(loaded.water_depth(q), depth);
    assert!(!loaded.submerged(bed.as_vec3()));
    fs::remove_file(path).unwrap();
}

#[test]
fn rocks_and_aquatic_plant_roundtrip_rejects_dry_or_floating_weed() {
    let path = std::env::temp_dir().join(format!("ev-weed-{}.ron", std::process::id()));
    let (mut data, w) = fixture();
    let q = IVec2::new(0, -8);
    let plant = IVec3::new(q.x, -1, q.y);
    assert!(w.water_depth(q) >= 2);
    data.edits.push((plant.to_array(), Some(Block::Waterweed)));
    data.write(&path).unwrap();
    assert!(Save::read(&path).is_err());
    data.edits
        .push(((plant - IVec3::Y).to_array(), Some(Block::Granite)));
    for b in [
        Block::Limestone,
        Block::Granite,
        Block::Slate,
        Block::Basalt,
        Block::Heather,
        Block::Edelweiss,
        Block::Waterweed,
    ] {
        assert_eq!(data.stats.pack.insert(b, 1), 0);
    }
    data.write(&path).unwrap();
    let (loaded, mut restored) = Save::read(&path).unwrap();
    assert_eq!(loaded.stats.pack, data.stats.pack);
    assert_eq!(restored.block(plant), Some(Block::Waterweed));
    assert!(restored.submerged(plant.as_vec3()));
    assert_eq!(restored.water_depth(q), 1);
    assert!(!restored.supports_gatherable(plant, Block::Heather));
    restored.set(plant - IVec3::Y, None);
    assert_eq!(restored.block(plant), None);
    let dry = IVec3::Y * 4;
    assert!(w.supports_gatherable(dry, Block::Heather));
    data.edits[0].0 = dry.to_array();
    data.write(&path).unwrap();
    assert!(Save::read(&path).is_err());
    fs::remove_file(path).unwrap();
}

#[test]
fn hunting_materials_survive_in_pack_and_as_uncollected_drops() {
    use Block::*;
    let path = std::env::temp_dir().join(format!("ev-hunt-{}.ron", std::process::id()));
    let (mut data, w) = fixture();
    let items = [RawMeat, Hide, Bone, Fur, Tusk, Horn, RawFish, Scales];
    for item in items {
        assert!(item.stackable() && !item.placeable() && !item.gather());
        assert_eq!(data.stats.pack.insert(item, 3), 0);
    }
    assert!(crate::loot::scatter(
        &mut data.stats,
        &w,
        w.spawn(),
        &items.map(|b| (b, 2))
    ));
    data.write(&path).unwrap();
    let (restored, _) = Save::read(&path).unwrap();
    assert_eq!(restored.stats.pack, data.stats.pack);
    assert_eq!(restored.stats.drops.len(), items.len());
    for (drop, item) in restored.stats.drops.iter().zip(items) {
        assert_eq!((drop.stack().block, drop.stack().count), (item, 2));
    }
    data.edits.push(([0, 6, 0], Some(RawMeat)));
    data.write(&path).unwrap();
    assert!(Save::read(&path).is_err());
    fs::remove_file(path).unwrap();
}
