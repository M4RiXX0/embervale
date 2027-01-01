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
    let before = s.pack;
    assert_eq!(s.forge(0, true), Err("error.flint"));
    assert_eq!(s.pack, before);
    s.pack.insert(Flint, 1);
    s.forge(0, true).unwrap();
    assert_eq!(s.pack.count(Flint), 0);
    assert_eq!(s.pack.count(Pebble), 2);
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
    for (i, b) in [Stone, Wood, Dirt, Leaves, Bush].into_iter().enumerate() {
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
    assert_eq!(s.xp_progress(), (3, 125));
    assert_eq!(s.heal(), Err("error.heal_locked"));
    assert_eq!(s.mana.0, 12.);
    assert!(s.gain(125));
    assert_eq!(s.heal(), Err("error.heal_locked"));
    s.training.attributes[4..].copy_from_slice(&[2, 2]);
    assert!(s.heal().is_ok());
    assert_eq!(s.hp, 24);
    assert!(s.heal().is_err());
    assert_eq!(s.mana.0, 9.);
    s.regenerate(3.);
    let mut s: Stats = ron::from_str(&ron::to_string(&s).unwrap()).unwrap();
    assert!((s.mana.0 - 10.2).abs() < 0.001);
    assert_eq!(s.xp, 228);
    s.regenerate(40.);
    assert_eq!(s.mana.0, 20.);
    s.mana.0 = 4.;
    s.hp = 10;
    assert!(s.heal().is_err());
    assert_eq!(s.hp, 10);
    s.creative = true;
    assert!(!s.gain(100));
    assert_eq!(s.xp, 228);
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
        shared: false,
        guests: default(),
        forest: default(),
        depleted: vec![],
        version: SAVE_VERSION,
        scaling_xp: true,
        biomes: world.generator != crate::world::Generator::Legacy,
        ranges: world.generator.ranges(),
        highlands: world.generator.highlands(),
        wide_biomes: world.generator.wide_biomes(),
        lush_meadows: world.generator.lush_meadows(),
        wild_spawn: world.generator == crate::world::Generator::Wild,
        chests: vec![],
        hearths: vec![],
        navigation: default(),
        explored: default(),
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
    // Sandboxed runners can reuse a PID from an interrupted test.
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("ember-close-{}-{nonce}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let file = root.join("world.ron");
    // A directory in place of the destination forces rename to fail even as root.
    fs::create_dir(&file).unwrap();
    let mut app = App::new();
    app.add_message::<WindowCloseRequested>()
        .init_resource::<crate::client::Client>()
        .insert_resource(crate::game::server::Server::new(
            &crate::i18n::Locale::read(default()),
        ))
        .insert_resource(crate::i18n::Locale::read(default()))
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
    for (b, n) in [(Block::Stick, 1), (Block::Rope, 1), (Block::Flint, 1)] {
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
    for b in [Block::Stick, Block::Rope, Block::Flint] {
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
    assert_eq!(s.eat(), "biome.full");
    assert_eq!(s.pack, before);
    s.training.stamina = 0.;
    s.needs.hydration = 20.;
    assert_eq!(s.eat(), "biome.snack");
    assert_eq!((s.training.stamina, s.needs.hydration), (0., 32.));
    w.pick_berries(p, &mut s.pack).unwrap();
    assert_eq!(w.block(p), Some(Block::Bush));
}
#[test]
fn berry_harvest_persists_regrows_and_restores_needs() {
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
    assert_eq!(w.generator, crate::world::Generator::Wild);
    assert_eq!(w.block(p), Some(Block::Bush));
    w.advance_forest(1.1, Vec3::ZERO);
    assert_eq!(w.block(p), Some(Block::RaspberryBush));
    let s = &mut loaded.stats;
    s.selected = (0..WIDTH)
        .find(|&i| s.at(i) == Some(Block::Raspberry))
        .unwrap();
    s.hp = 10;
    s.training.stamina = 1.;
    s.needs.satiety = 50.;
    assert_eq!(s.eat(), "biome.snack");
    assert_eq!((s.hp, s.training.stamina, s.needs.satiety), (10, 1., 66.));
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
        .replace("wide_biomes:false,", "")
        .replace("lush_meadows:false,", "")
        .replace("wild_spawn:false,", "")
        .replace("hearths:[],", "")
        .replace("navigation:(home:None,flag:None,grave:None),", "")
        .replace("biomes:false,", "")
        .replace("highlands:false,", "")
        .replace("ranges:false,", "")
        .replace("berries:{},", "");
    assert!(!old.contains("biomes:"));
    assert!(!old.contains("hearths:"));
    assert!(!old.contains("navigation:"));
    fs::write(&path, old).unwrap();
    let (mut data, loaded) = Save::read(&path).unwrap();
    fs::remove_file(path).unwrap();
    assert!(data.stats.legacy_terrain);
    data.stats.metabolism(60.);
    data.stats.sprint(true, 1., 1.);
    assert_eq!(data.stats.needs, Needs::default());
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
    data.highlands = false;
    data.wide_biomes = false;
    data.lush_meadows = false;
    data.wild_spawn = false;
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
    let items = [
        RawMeat,
        Hide,
        Bone,
        Fur,
        Tusk,
        Horn,
        RawFish,
        Scales,
        FoxMeat,
        BoarMeat,
        HareMeat,
        ChamoisMeat,
        Venison,
        FoxPelt,
        HarePelt,
        BoarHide,
        DeerHide,
        ChamoisHide,
        Antler,
        RawPerch,
        RawHerring,
        WolfPelt,
        WolfMeat,
        BearHide,
        BearMeat,
        PheasantMeat,
        Feather,
    ];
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

#[test]
fn ranges_save_without_highlands_keeps_solid_underground() {
    use crate::world::Generator;
    let path = std::env::temp_dir().join(format!("ev-highlands-{}.ron", std::process::id()));
    let (mut save, _) = fixture();
    save.settings = default();
    save.stats.seed = 0;
    let mut before = World::generate(0, save.settings);
    let at = IVec3::new(548, MIN_Y + 1, -400);
    assert_eq!(before.block(at), None);
    before.generator = Generator::Ranges;
    assert_eq!(before.block(at), Some(Block::Stone));
    save.pos = before.spawn().to_array();
    save.highlands = false;
    save.wide_biomes = false;
    save.lush_meadows = false;
    save.wild_spawn = false;
    let text = ron::to_string(&save)
        .unwrap()
        .replace("highlands:false,", "");
    assert!(!text.contains("highlands:"));
    fs::write(&path, text).unwrap();
    let (loaded, old) = Save::read(&path).unwrap();
    assert!(!loaded.highlands);
    assert_eq!(old.generator, Generator::Ranges);
    for p in [at, at - IVec3::Y, IVec3::new(-825, 400, 147)] {
        assert_eq!(old.block(p), before.block(p));
        assert_eq!(old.map_surface(p.xz()), before.map_surface(p.xz()));
    }
    save.highlands = true;
    save.ranges = false;
    save.write(&path).unwrap();
    assert!(Save::read(&path).is_err());
    fs::remove_file(path).unwrap();
}

#[test]
fn bedrock_is_not_a_player_material_or_an_edit() {
    let path = std::env::temp_dir().join(format!("ev-floor-{}.ron", std::process::id()));
    let (mut save, mut world) = fixture();
    let rock = Block::Bedrock;
    let floor = IVec3::Y * MIN_Y;
    assert!(rock.solid() && !rock.placeable() && !rock.catalog() && !rock.stackable());
    for creative in [false, true] {
        save.stats.creative = creative;
        assert!(!save.stats.can_mine(rock));
        save.stats.pick(rock);
        assert_eq!(save.stats.pack.insert(rock, 4), 4);
        assert!(!crate::loot::spill(
            &mut save.stats,
            &world,
            Vec3::ZERO,
            rock
        ));
        assert!(!crate::loot::scatter(
            &mut save.stats,
            &world,
            Vec3::ZERO,
            &[(Block::Bone, 1), (rock, 1)]
        ));
        assert!(save.stats.drops.is_empty());
        assert_eq!(save.stats.pack.count(rock), 0);
        world.set(floor, None);
        world.set(floor, Some(Block::Bricks));
        world.set(floor + IVec3::Y, Some(rock));
        assert_eq!(world.block(floor), Some(rock));
        assert!(world.edits.is_empty());
        assert!(!world.has_iron(floor));
    }
    save.edits.push(([0, 30, 0], Some(rock)));
    save.write(&path).unwrap();
    assert!(Save::read(&path).is_err());
    save.edits.clear();
    save.stats.pack.set(
        0,
        Some(Stack {
            block: rock,
            count: 1,
            condition: None,
        }),
    );
    save.write(&path).unwrap();
    assert!(Save::read(&path).is_err());
    fs::remove_file(path).unwrap();
}

#[test]
fn previous_world_cabin_fits_without_landscaping_and_survives_reload() {
    let path = std::env::temp_dir().join(format!("ev-cabin-{}.ron", std::process::id()));
    let mut w = World::generate(0, default());
    w.generator = crate::world::Generator::Broad;
    let mut session = Session::default();
    session.stats.seed = 0;
    session.stats.hp = 20;
    let eye = w.spawn();
    crate::smoke::cabin(&mut w);
    assert_eq!(w.edits.len(), 17 * 11);
    assert!(w.edits.values().all(|edits| edits.keys().all(|&y| y > 3)));
    session
        .snapshot(&w, eye, &Player::default(), &SolarTime::default())
        .write(&path)
        .unwrap();
    let (_, loaded) = Save::read(&path).unwrap();
    assert_eq!(loaded.edits, w.edits);
    for &p in w.edits.keys() {
        assert_eq!(loaded.map_surface(p), w.map_surface(p));
    }
    assert_eq!(loaded.block(IVec3::new(0, 5, 10)), None);
    assert_eq!(loaded.block(IVec3::new(0, 14, 6)), Some(Block::Basalt));
    fs::remove_file(path).unwrap();
}

#[test]
fn cave_wall_and_placed_floor_roundtrip() {
    let path = std::env::temp_dir().join(format!("ev-cave-{}.ron", std::process::id()));
    let mut w = World::generate(0, default());
    let p = IVec3::new(578, -255, -401);
    assert_eq!(w.block(p), None);
    let wall = p + IVec3::Z * 11;
    assert!(w.solid(wall));
    w.set(wall, None);
    w.set(p, Some(Block::Bricks));
    let mut session = Session::default();
    session.stats.seed = 0;
    session.stats.hp = 20;
    let eye = p.as_vec3() + Vec3::new(0.5, 2.65, 0.5);
    session
        .snapshot(&w, eye, &Player::default(), &SolarTime::default())
        .write(&path)
        .unwrap();
    let (snapshot, loaded) = Save::read(&path).unwrap();
    assert!(snapshot.highlands && snapshot.wide_biomes);
    assert_eq!(loaded.edits, w.edits);
    assert_eq!(loaded.block(p), Some(Block::Bricks));
    assert_eq!(loaded.block(wall), None);
    assert_eq!(loaded.block(p - IVec3::Y), Some(Block::Bedrock));
    fs::remove_file(path).unwrap();
}

#[test]
fn needs_survive_save_accept_older_v18_and_reject_invalid_values() {
    let path = std::env::temp_dir().join(format!("ev-needs-{}.ron", std::process::id()));
    let (mut data, _) = fixture();
    data.stats.sprint(true, 1., 1.);
    data.stats.metabolism(5.);
    data.write(&path).unwrap();
    let (mut restored, _) = Save::read(&path).unwrap();
    assert_eq!(data.stats.needs, restored.stats.needs);
    restored.stats.metabolism(3.);
    assert_eq!(restored.stats.hp, 20);
    let old = ron::to_string(&data).unwrap().replace(
        &format!("needs:{},", ron::to_string(&data.stats.needs).unwrap()),
        "",
    );
    assert!(!old.contains("needs:"));
    fs::write(&path, old).unwrap();
    let (older, _) = Save::read(&path).unwrap();
    assert_eq!(older.stats.needs, Needs::default());
    for (food, water) in [(0., -1.), (101., 0.), (f64::NAN, 1.), (0., f64::INFINITY)] {
        data.stats.needs.satiety = food;
        data.stats.needs.hydration = water;
        data.write(&path).unwrap();
        assert!(Save::read(&path).is_err());
    }
    fs::remove_file(path).unwrap();
}

#[test]
fn growing_thresholds_carry_over_xp_and_allow_multiple_levels() {
    let mut s = Stats {
        hp: 20,
        ..default()
    };
    assert_eq!(s.xp_progress(), (0, 100));
    assert!(!s.gain(99));
    assert!(s.gain(2));
    assert_eq!((s.level(), s.xp_progress()), (2, (1, 125)));
    assert!(!s.gain(123));
    assert!(s.gain(152));
    assert_eq!(
        (s.level(), s.xp_progress(), s.available()),
        (4, (1, 175), 6)
    );
    for n in 0..500 {
        let cost = 100 + 25 * n;
        let floor = n * (n + 7) * 25 / 2;
        for partial in [0, 1, cost - 1] {
            s.xp = floor + partial;
            assert_eq!(s.level(), n as u32 + 1);
            assert_eq!(s.xp_progress(), (partial, cost));
        }
    }
    s.xp = u64::MAX - 1;
    s.gain(10);
    assert_eq!(s.xp, u64::MAX);
    let (progress, cost) = s.xp_progress();
    assert!(progress < cost);
}

#[test]
fn flat_xp_v18_migrates_once_before_training_and_pool_validation() {
    let path = std::env::temp_dir().join(format!("ev-flat-xp-{}.ron", std::process::id()));
    let (mut data, _) = fixture();
    data.stats.xp = 250;
    data.stats.training.attributes = [0, 0, 0, 0, 2, 2];
    data.stats.spell = crate::magic::Spell::Heal;
    data.stats.training.talent = Some(1);
    data.stats.hp = 24;
    let old = ron::to_string(&data)
        .unwrap()
        .replace("scaling_xp:true,", "");
    assert!(!old.contains("scaling_xp"));
    fs::write(&path, old).unwrap();
    let (converted, _) = Save::read(&path).unwrap();
    assert_eq!(converted.stats.level(), 3);
    assert_eq!(converted.stats.xp_progress(), (75, 150));
    assert_eq!(converted.stats.training, data.stats.training);
    assert_eq!(converted.stats.hp, 24);
    converted.write(&path).unwrap();
    let (reloaded, _) = Save::read(&path).unwrap();
    assert_eq!(reloaded.stats.xp, 300);
    fs::remove_file(path).unwrap();
    for old in [0, 99, 100, 199, 200, 299, u32::MAX] {
        let s = Stats {
            xp: Stats::migrate_flat_xp(old),
            ..default()
        };
        assert_eq!(s.level(), old / 100 + 1);
    }
}

#[test]
fn tool_stats_use_strength_talent_dexterity_and_combat_rank() {
    let mut s = Stats {
        xp: 225,
        ..default()
    };
    let base = s.attack(Some((3, true)));
    assert_eq!((base.damage, base.seconds), (4, 0.48));
    s.invest(0);
    s.invest(1);
    s.specialize(2);
    for _ in 0..5 {
        s.practice(Discipline::Combat, 2);
    }
    let improved = s.attack(Some((3, true)));
    assert_eq!(improved.damage, 6);
    assert!((improved.seconds - 0.48 / 1.03).abs() < 0.00001);
    assert_eq!(s.attack(Some((3, false))).damage, 7);
}

#[test]
fn old_highlands_preserve_climate_and_caves_across_resave() {
    use crate::world::Generator;
    let path = std::env::temp_dir().join(format!("ev-climate-{}.ron", std::process::id()));
    let (mut data, _) = fixture();
    data.settings = default();
    let mut before = World::generate(data.stats.seed, data.settings);
    before.generator = Generator::Highlands;
    data.pos = before.spawn().to_array();
    let old_text = ron::to_string(&data)
        .unwrap()
        .replace("wide_biomes:true,", "")
        .replace("lush_meadows:true,", "")
        .replace("wild_spawn:true,", "");
    assert!(!old_text.contains("wide_biomes:"));
    fs::write(&path, old_text).unwrap();
    let (saved, world) = Save::read(&path).unwrap();
    assert_eq!(world.generator, Generator::Highlands);
    let s = Session {
        stats: saved.stats,
        ..default()
    };
    let mut save = s.snapshot(
        &world,
        world.spawn(),
        &Player::default(),
        &SolarTime::default(),
    );
    save.write(&path).unwrap();
    let (_, restored) = Save::read(&path).unwrap();
    let fresh = World::generate(data.stats.seed, data.settings);
    let mut changed = 0;
    for x in (-300..300).step_by(5) {
        let q = IVec2::new(x, -87);
        assert_eq!(restored.map_surface(q), before.map_surface(q));
        assert_eq!(restored.water_depth(q), before.water_depth(q));
        changed += usize::from(restored.biome_key(q) != fresh.biome_key(q));
        let p = IVec3::new(q.x, -184, q.y);
        assert_eq!(restored.block(p), before.block(p));
    }
    assert!(changed > 0);
    save.highlands = false;
    save.wide_biomes = true;
    save.write(&path).unwrap();
    assert!(Save::read(&path).is_err());
    fs::remove_file(path).unwrap();
}

#[test]
fn old_broad_world_keeps_its_herbs_and_harvests_across_resave() {
    use crate::world::Generator;
    let path = std::env::temp_dir().join(format!("ev-herbs-{}.ron", std::process::id()));
    let (mut data, _) = fixture();
    data.settings = default();
    let mut before = World::generate(data.stats.seed, data.settings);
    before.generator = Generator::BroadOriginal;
    data.pos = before.spawn().to_array();
    let old_text = ron::to_string(&data)
        .unwrap()
        .replace("lush_meadows:true,", "")
        .replace("wild_spawn:true,", "");
    assert!(!old_text.contains("lush_meadows:"));
    fs::write(&path, old_text).unwrap();
    let (saved, mut world) = Save::read(&path).unwrap();
    assert_eq!(world.generator, Generator::BroadOriginal);
    let plant = IVec3::new(1, 50, -9);
    world.set(plant, Some(Block::BlueberryBush));
    let session = Session {
        stats: saved.stats,
        ..default()
    };
    let mut save = session.snapshot(
        &world,
        world.spawn(),
        &Player::default(),
        &SolarTime::default(),
    );
    save.write(&path).unwrap();
    let (_, restored) = Save::read(&path).unwrap();
    assert_eq!(restored.block(plant), Some(Block::BlueberryBush));
    let fresh = World::generate(data.stats.seed, data.settings);
    let mut changed = 0;
    for x in -60..60 {
        for z in (5..45).step_by(4) {
            let p = IVec3::new(x, before.map_surface(IVec2::new(x, z)).unwrap().0 + 1, z);
            assert_eq!(restored.block(p), before.block(p));
            changed += usize::from(restored.block(p) != fresh.block(p));
        }
    }
    assert!(changed > 0);
    save.wide_biomes = false;
    save.lush_meadows = true;
    save.write(&path).unwrap();
    assert!(Save::read(&path).is_err());
    fs::remove_file(path).unwrap();
}

#[test]
fn sleep_is_transactional_and_the_night_survives_reload() {
    let path = std::env::temp_dir().join(format!("ev-night-{}.ron", std::process::id()));
    let (data, mut world) = fixture();
    let mut session = Session {
        stats: data.stats,
        ..default()
    };
    let p = IVec3::new(-16, 50, 1);
    world.set(p, Some(Block::Hearth));
    session.stats.pack.insert(Block::Bark, 1);
    assert_eq!(session.use_hearth(&world, p), "camp.lit");
    let mut sun = SolarTime::at(23.5);
    session
        .snapshot(&world, world.spawn(), &Player::default(), &sun)
        .write(&path)
        .unwrap();
    let (loaded, _) = Save::read(&path).unwrap();
    fs::remove_file(path).unwrap();
    assert_eq!(loaded.sun, sun);
    assert_eq!(sun.until_morning(), Some(450.));
    session.stats.needs.hydration = 1.;
    let before = session.stats.needs;
    assert_eq!(
        session.rest_by_fire(&world, p, &mut sun),
        Some("time.provisions")
    );
    assert_eq!(session.stats.needs, before);
    assert_eq!(sun, loaded.sun);
    session.stats.needs.hydration = 75.;
    session.stats.training.stamina = 0.;
    let hp = session.stats.hp;
    assert_eq!(
        session.rest_by_fire(&world, p + IVec3::X * 32, &mut sun),
        Some("time.rested")
    );
    assert_eq!(session.stats.hp, hp);
    assert!(session.stats.needs.hydration < 75.);
    assert!(session.stats.needs.satiety < before.satiety);
    assert_eq!(session.stats.training.stamina, session.stats.max_stamina());
    assert_eq!(sun.minutes(), 420);
    assert!(!sun.moving());
    assert!(session.hearths.is_empty());
    assert!(session.rest_by_fire(&world, p, &mut sun).is_none());
}

#[test]
fn hearth_roundtrip_at_map_seam_rejects_duplicate_and_dangling_records() {
    let path = std::env::temp_dir().join(format!("ev-hearth-{}.ron", std::process::id()));
    let (data, mut w) = fixture();
    let mut session = Session {
        stats: data.stats,
        ..default()
    };
    let p = IVec3::new(-16, 50, 1);
    let seam = p + IVec3::X * 32;
    w.set(p, Some(Block::Hearth));
    session.stats.pack.insert(Block::Bark, 1);
    assert_eq!(session.use_hearth(&w, seam), "camp.lit");
    session.stats.pack.insert(Block::Venison, 1);
    assert_eq!(session.use_hearth(&w, p), "camp.started");
    let camp = p + IVec3::Z;
    w.set(camp, Some(Block::Campfire));
    session.stats.pack.insert(Block::Bark, 1);
    assert_eq!(session.use_hearth(&w, camp), "camp.lit");
    session.stats.pack.insert(Block::RawPerch, 1);
    assert_eq!(session.use_hearth(&w, camp), "camp.started");
    assert_eq!(session.hearths.len(), 2);
    session.navigation = navigation::Navigation {
        home: Some(p.to_array()),
        flag: Some([15, -16]),
        grave: Some([3, -211, 5]),
    };
    let mut data = session.snapshot(&w, w.spawn(), &Player::default(), &SolarTime::default());
    data.write(&path).unwrap();
    let (loaded, map) = Save::read(&path).unwrap();
    assert_eq!(map.block(seam), Some(Block::Hearth));
    assert_eq!(map.block(camp), Some(Block::Campfire));
    assert_eq!(loaded.hearths, data.hearths);
    assert_eq!(loaded.navigation, session.navigation);
    assert!(loaded.explored.is_empty());
    session.exploration.visit(w.settings, IVec2::ZERO);
    data.explored = session.exploration.snapshot();
    data.write(&path).unwrap();
    let (survey, _) = Save::read(&path).unwrap();
    assert_eq!(survey.explored, data.explored);
    for broken in [
        vec![([0, 0], 0)],
        vec![([0, 0], 1), ([0, 0], 1)],
        vec![([0, 0], u64::MAX)],
        vec![([i32::MIN, 0], 1)],
    ] {
        data.explored = broken;
        data.write(&path).unwrap();
        assert!(Save::read(&path).is_err());
    }
    data.explored = session.exploration.snapshot();
    for invalid in [
        navigation::Navigation {
            home: Some([1, 50, 1]),
            ..default()
        },
        navigation::Navigation {
            home: Some(camp.to_array()),
            ..default()
        },
        navigation::Navigation {
            home: Some(seam.to_array()),
            ..default()
        },
        navigation::Navigation {
            flag: Some([16, 0]),
            ..default()
        },
        navigation::Navigation {
            grave: Some([3, i32::MIN, 5]),
            ..default()
        },
    ] {
        data.navigation = invalid;
        data.write(&path).unwrap();
        assert!(Save::read(&path).is_err());
    }
    data.navigation = session.navigation;
    for (pos, item) in [(p, Block::Venison), (camp, Block::RawPerch)] {
        let (_, fire) = loaded
            .hearths
            .iter()
            .find(|(xyz, _)| *xyz == pos.to_array())
            .unwrap();
        assert_eq!(fire.item(), Some(item));
    }
    for xyz in [p.to_array(), seam.to_array(), [2, 10, 3]] {
        data.hearths.push((xyz, data.hearths[0].1));
        data.write(&path).unwrap();
        assert!(Save::read(&path).is_err());
        data.hearths.pop();
    }
    fs::remove_file(path).unwrap();
}

#[test]
fn mining_soil_hand_tools_and_shrubs_follow_the_selected_slot() {
    use Block::*;
    let world = World::generate(42, default());
    let p = IVec3::new(0, 3, 0);
    let mut s = Stats::default();
    s.pack.set(0, Some(Stack::tool(2, true, 1)));
    s.pack.set(1, Some(Stack::tool(4, false, 45)));
    s.pack.set(2, Some(Stack::tool(0, false, 25)));
    for slot in [3, 2, 1, 0] {
        s.selected = slot;
        for b in [
            Dirt, Grass, Sand, Snow, Tuft, Stick, Flint, Pebble, Reed, Poppy, Waterweed, OakSapling,
        ] {
            assert_eq!(s.can_mine(b), slot == 3 || !b.gather());
        }
        assert_eq!(
            s.mining_drop(&world, p, Grass),
            if slot == 0 { Grass } else { Dirt }
        );
        for b in [Bush, BlueberryBush, RaspberryBush] {
            assert_eq!(s.can_mine(b), slot == 1);
        }
        assert_eq!(s.can_mine(Basalt), slot == 2);
        assert!(!s.can_mine(Bedrock));
    }
    s.wear(2);
    assert_eq!(s.mining_drop(&world, p, Grass), Dirt);
}
