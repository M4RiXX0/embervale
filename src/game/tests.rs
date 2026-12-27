use super::save::backup;
use super::*;
use crate::world::MIN_Y;
use std::{fs, path::Path};

#[test]
#[ignore = "requires BLOCKCRAFT_LEGACY pointing to a v1 save"]
fn read_legacy_fixture() {
    let file = std::env::var("BLOCKCRAFT_LEGACY").unwrap();
    let (save, world) = Save::read(Path::new(&file)).unwrap();
    assert_eq!(save.version, 1);
    assert_eq!(
        world.settings,
        Settings {
            radius: 32,
            wrap: false
        }
    );
    assert!(world.solid(IVec3::Y * MIN_Y));
    let original: Save = ron::from_str(&fs::read_to_string(file).unwrap()).unwrap();
    for (xyz, b) in original.blocks {
        assert_eq!(world.block(IVec3::from_array(xyz)), Some(b));
    }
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
fn migrate_survival_and_preserve_excess() {
    let mut s:Stats=ron::from_str("(belt:((Stone,Dirt,Grass,Wood,Leaves,Planks,Bricks)),creative:false,hp:20,selected:0,bag:(1,2,3000,4,5,6,7),seed:123)").unwrap();
    s.migrate();
    assert_eq!(s.at(0), Some(Block::Stone));
    assert_eq!(s.at(2), Some(Block::Grass));
    assert!(s.pack.valid());
    let total = |s: &Stats| s.pack.count(Block::Stone) + s.bag[Block::Stone as usize];
    assert_eq!(total(&s), 3000);
    s.pack.remove(0, 64);
    s.refill();
    assert_eq!(total(&s), 2936);
    assert_eq!(s.at(0), Some(Block::Stone));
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
    s.pack.craft(4).unwrap();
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
        assert_eq!(s.pack.craft(4 + i), Ok(tool(i).head));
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
fn v4_tools_and_wrapped_harvest_survive_upgrade() {
    let path = std::env::temp_dir().join(format!("embervale-v4-{}.ron", std::process::id()));
    let fixture = "(version:4,stats:(tools:(42,2,0),creative:false,hp:20,selected:0,bag:(0,0,0,0,0,0,0),seed:123),pos:(0.5,50.,0.5),player:(velocity:0.,grounded:false,yaw:0.,pitch:0.,flying:false,crouched:false),sun:(angle:0.65,moving:false),settings:Some((radius:16,wrap:true)))";
    fs::write(&path, fixture).unwrap();
    let (mut data, mut world) = Save::read(&path).unwrap();
    assert_eq!(data.stats.tools, [0; 3]);
    assert_eq!(data.stats.pack.get(0), Some(Stack::tool(0, false, 42)));
    assert_eq!(data.stats.pack.get(1), Some(Stack::tool(1, false, 2)));
    assert_eq!(data.stats.level(), 1);
    assert_eq!(data.stats.mana.0, 100.);
    assert_eq!(data.stats.blades, [0; 2]);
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
    data.version = 5;
    data.edits = world
        .edits
        .iter()
        .flat_map(|(q, col)| col.iter().map(move |(&y, &b)| ([q.x, y, q.y], b)))
        .collect();
    data.stats.pack.insert(Block::Stick, 1);
    data.stats.blades[1] = 8;
    data.stats.crude[4] = true;
    data.write(&path).unwrap();
    let (loaded, restored) = Save::read(&path).unwrap();
    assert_eq!(restored.block(alias), None);
    assert_eq!(restored.block(p), None);
    assert_eq!(loaded.stats.pack.count(Block::Stick), 1);
    assert_eq!(loaded.stats.pack.get(3), Some(Stack::tool(4, true, 8)));
    data.stats.blades[1] = max_tool_durability(true) + 1;
    data.write(&path).unwrap();
    assert!(Save::read(&path).is_err());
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
    assert!(s.heal().is_ok());
    assert_eq!(s.hp, 24);
    assert!(s.heal().is_err());
    assert_eq!(s.mana.0, 9.);
    s.regenerate(3.);
    let mut s: Stats = ron::from_str(&ron::to_string(&s).unwrap()).unwrap();
    assert_eq!(s.mana.0, 10.);
    assert_eq!(s.xp, 203);
    s.regenerate(40.);
    assert_eq!(s.mana.0, 14.);
    s.mana.0 = 4.;
    s.hp = 10;
    assert!(s.heal().is_err());
    assert_eq!(s.hp, 10);
    s.creative = true;
    assert!(!s.gain(100));
    assert_eq!(s.xp, 203);
}
#[test]
fn creative_migration_keeps_gaps() {
    let mut s = Stats {
        creative: true,
        gaps: Gaps([0, 5]),
        ..default()
    };
    s.migrate();
    assert_eq!(s.at(0), None);
    assert_eq!(s.at(1), Some(Block::Grass));
    assert_eq!(s.at(8), Some(Block::Bricks));
}
#[test]
fn upgrade_v6_then_restore_crop() {
    let path = std::env::temp_dir().join(format!("ember-crop-{}.ron", std::process::id()));
    let old = "(version:6,stats:(tools:(0,0,0),creative:false,hp:20,xp:115,mana:53.,selected:0,bag:(0,0,0,0,0,0,0),seed:123),pos:(0.5,50.,0.5),player:(velocity:0.,grounded:false,yaw:0.,pitch:0.,flying:false,crouched:false),sun:(angle:0.65,moving:false),settings:Some((radius:16,wrap:true)))";
    fs::write(&path, old).unwrap();
    let (mut data, mut world) = Save::read(&path).unwrap();
    assert!(data.stats.crops.is_empty());
    data.stats.pack.insert(Block::Tuft, 1);
    world.set(IVec3::new(16, 54, 1), Some(Block::Dirt));
    data.stats.plant(&mut world, IVec3::new(16, 55, 1)).unwrap();
    data.edits = vec![
        ([-16, 54, 1], Some(Block::Dirt)),
        ([-16, 55, 1], Some(Block::Tuft)),
    ];
    data.stats.adapt(crate::avatar::Race::Human, true);
    data.version = SAVE_VERSION;
    data.write(&path).unwrap();
    let (restored, _) = Save::read(&path).unwrap();
    assert_eq!(restored.stats.remaining(IVec3::new(-16, 55, 1)), Some(45));
    assert_eq!(
        (restored.stats.xp, restored.stats.mana.0),
        (115, 53.0_f32 / 100. * 12.)
    );
    fs::remove_file(path).unwrap();
}
#[test]
fn upgraded_wardrobe_and_depleted_iron_roundtrip() {
    let path = std::env::temp_dir().join(format!("ember-wardrobe-{}.ron", std::process::id()));
    fs::write(&path,"(version:8,stats:(armor:(true,false,true,false),race:Gnome,creative:false,hp:19,xp:115,mana:18.,selected:0,bag:(0,0,0,0,0,0,0),seed:42),pos:(0.5,50.,0.5),player:(velocity:0.,grounded:false,yaw:0.,pitch:0.,flying:false,crouched:false),sun:(angle:0.65,moving:false),settings:Some((radius:16,wrap:true)))").unwrap();
    let (mut data, world) = Save::read(&path).unwrap();
    assert_eq!(data.stats.race, crate::avatar::Race::HalfDusk);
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
    data.version = SAVE_VERSION;
    data.write(&path).unwrap();
    let (saved, map) = Save::read(&path).unwrap();
    assert_eq!(
        (saved.stats.hp, saved.stats.mana.0, saved.stats.xp),
        (19, 18., 115)
    );
    assert_eq!(saved.stats.gear.protection(), 24);
    assert!(!map.has_iron(p));
    fs::remove_file(path).unwrap();
}
#[test]
fn height_upgrade_backs_up_v14_and_preserves_both_extremes() {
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
    let (mut old, _) = Save::read(&path).unwrap();
    old.version = 14;
    old.edits.push(([0, -128, 0], None));
    old.write(&path).unwrap();
    assert!(Save::read(&path).is_err());
    old.edits.pop();
    old.write(&path).unwrap();
    let bytes = fs::read(&path).unwrap();
    let (old, mut w) = Save::read(&path).unwrap();
    s.original_version = Some(old.version);
    for y in [-255, -128] {
        w.set(IVec3::Y * y, None);
    }
    w.set(IVec3::Y * 512, Some(Block::Bricks));
    assert_eq!(w.spawn().y, 514.65);
    assert!(s.save(&w, w.spawn(), &player, &sun));
    let (new, restored) = Save::read(&path).unwrap();
    assert_eq!(new.version, SAVE_VERSION);
    assert_eq!(fs::read(path.with_extension("v14-0.bak")).unwrap(), bytes);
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
        depleted: vec![],
        version: 4,
        chests: vec![],
        settings: Some(world.settings),
        blocks: vec![],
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
    data.stats.armor[0] = true;
    assert!(crate::loot::spill(
        &mut data.stats,
        &world,
        world.spawn(),
        Block::Grass
    ));
    data.write(&path).unwrap();
    backup(&path, 2).unwrap();
    let copy = path.with_extension("v2-0.bak");
    assert_eq!(fs::read(&path).unwrap(), fs::read(&copy).unwrap());
    fs::remove_file(copy).unwrap();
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
fn full_pack_preserves_materials_and_legacy_tool() {
    let mut s = Stats::default();
    for b in [Block::Stick, Block::Rope, Block::Pebble] {
        s.pack.insert(b, 64);
    }
    s.pack.insert(Block::Stone, 64 * 33);
    let old = s.pack;
    assert_eq!(s.forge(1, true), Err("error.result_space"));
    assert_eq!(s.pack, old);
    s.tools[1] = 7;
    s.refill_tools();
    assert_eq!(s.tools[1], 7);
    s.pack.set(4, None);
    s.refill_tools();
    s.refill_tools();
    assert_eq!(s.pack.get(4), Some(Stack::tool(1, false, 7)));
    assert_eq!(s.tools[1], 0);
}
#[test]
fn wardrobe_v10_overflow_is_recovered_exactly_once() {
    let path = std::env::temp_dir().join(format!("ev-outfit-{}.ron", std::process::id()));
    let w = World::generate(0, default());
    let mut s = Session {
        file: path.clone(),
        stats: Stats {
            hp: 20,
            ..default()
        },
        ..default()
    };
    s.stats.pack.insert(Block::Stone, 64 * SLOTS as u32);
    assert!(s.save(&w, w.spawn(), &Player::default(), &SolarTime::default()));
    let (mut data, _) = Save::read(&path).unwrap();
    data.version = 10;
    data.stats.gear.owned[0][1] = true;
    data.stats.gear.clothes[1] = true;
    data.stats.gear.owned[1][2] = true;
    data.write(&path).unwrap();
    let (mut data, _) = Save::read(&path).unwrap();
    assert_eq!(data.stats.gear.equipped(1), Some(Block::Tunic));
    assert_eq!(data.stats.equip(1, None), Err("error.result_space"));
    assert_eq!(data.stats.gear.protection(), 3);
    data.version = SAVE_VERSION;
    data.stats.pack.set(4, None);
    data.stats.pack.set(5, None);
    data.write(&path).unwrap();
    let (mut data, _) = Save::read(&path).unwrap();
    data.stats.refill_gear();
    assert_eq!(data.stats.pack.count(Block::Tunic), 0);
    assert_eq!(data.stats.pack.count(Block::WoodLegs), 1);
    data.stats.equip(1, None).unwrap();
    assert_eq!(data.stats.pack.count(Block::Tunic), 1);
    fs::remove_file(path).unwrap();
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
fn v12_training_upgrade_preserves_xp_and_rejects_overspending() {
    let path = std::env::temp_dir().join(format!("ember-rpg-{}.ron", std::process::id()));
    let old = "(version:12,stats:(creative:false,hp:19,xp:235,mana:8.,selected:0,bag:(0,0,0,0,0,0,0),seed:123),pos:(0.5,50.,0.5),player:(velocity:0.,grounded:false,yaw:0.,pitch:0.,flying:false,crouched:false),sun:(angle:0.65,moving:false),settings:Some((radius:16,wrap:true)))";
    fs::write(&path, old).unwrap();
    let (mut data, _) = Save::read(&path).unwrap();
    assert_eq!(data.stats.available(), 4);
    assert_eq!(data.stats.spell, crate::magic::Spell::Heal);
    data.stats.spell = crate::magic::Spell::Ward;
    data.version = SAVE_VERSION;
    data.stats.invest(2);
    data.stats.invest(4);
    data.stats.specialize(0);
    data.stats.sprint(true, 1.);
    data.stats.practice(Discipline::Combat, 30);
    data.write(&path).unwrap();
    let (restored, _) = Save::read(&path).unwrap();
    assert_eq!(restored.stats.training, data.stats.training);
    assert_eq!(restored.stats.spell, crate::magic::Spell::Ward);
    assert_eq!(
        (restored.stats.hp, restored.stats.mana.0, restored.stats.xp),
        (22, 11., 235)
    );
    assert_eq!(restored.stats.training.stamina, 88.);
    data.stats.training.attributes[0] = 3;
    data.write(&path).unwrap();
    assert!(Save::read(&path).is_err());
    fs::remove_file(path).unwrap();
}
