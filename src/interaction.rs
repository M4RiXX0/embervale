//! Player actions and world edits. Movement runs before these systems.
use crate::{
    Controls, Key, game, i18n, life, loot, player, target,
    world::{Block, Hitbox, World},
};
use bevy::prelude::*;

#[derive(Component)]
pub struct FallingTree(Vec<(IVec3, Block)>);

pub fn falling_trees(
    mut commands: Commands,
    session: Res<game::Session>,
    world: Res<World>,
    graphics: Res<crate::graphics::Graphics>,
    eye: Single<&Transform, With<player::Player>>,
    art: (ResMut<Assets<Mesh>>, Res<crate::TerrainMaterial>),
    mut trees: Query<
        (Entity, &mut FallingTree, &mut Transform, &mut Mesh3d),
        Without<player::Player>,
    >,
) {
    let (mut meshes, material) = art;
    let mut existing = trees.iter_mut();
    if !session.menu {
        for tree in &world.forest.down {
            let pose = tree.pose(world.settings, eye.translation);
            if pose.translation.distance_squared(eye.translation)
                > ((graphics.distance * crate::world::CHUNK + 40) as f32).powi(2)
            {
                continue;
            }
            if let Some((id, mut model, mut tf, mut mesh)) = existing.next() {
                *tf = pose;
                if model.0 != tree.parts {
                    model.0.clone_from(&tree.parts);
                    mesh.0 = meshes.add(tree.mesh());
                    commands
                        .entity(id)
                        .remove::<bevy::camera::primitives::Aabb>();
                }
            } else {
                commands.spawn((
                    Mesh3d(meshes.add(tree.mesh())),
                    MeshMaterial3d(material.1.clone()),
                    pose,
                    FallingTree(tree.parts.clone()),
                ));
            }
        }
    }
    for (id, ..) in existing {
        commands.entity(id).despawn();
    }
}

pub fn grow_trees(
    solar: Res<crate::lighting::SolarTime>,
    nearby: Res<game::server::Nearby>,
    mut world: ResMut<World>,
    camera: Single<&Transform, With<player::Player>>,
    time: Res<Time>,
) {
    world.advance_around(
        time.delta_secs() * solar.plant_growth(),
        camera.translation,
        &nearby.0,
    );
    for tree in &mut world.forest.down {
        tree.advance(time.delta_secs());
    }
}

fn fell_tree(
    stats: &mut game::Stats,
    world: &mut World,
    hit: IVec3,
    away: Vec3,
) -> Result<(), &'static str> {
    if (!stats.creative && stats.uses(1) == 0) || world.fell(hit, away).is_none() {
        return Err("hint.down_axe");
    }
    stats.wear(1);
    Ok(())
}

fn chop(
    stats: &mut game::Stats,
    world: &mut World,
    index: usize,
    level: i32,
    point: Vec3,
) -> Result<(), &'static str> {
    if stats.creative {
        world.forest.down.swap_remove(index);
        return Ok(());
    }
    if stats.uses(1) == 0 {
        return Err("hint.down_axe");
    }
    let mut next = world.forest.down[index].clone();
    let items = next.split(level);
    if !loot::scatter(stats, world, point, &items) {
        return Err("error.drop_limit");
    }
    if next.parts.is_empty() {
        world.forest.down.swap_remove(index);
    } else {
        world.forest.down[index] = next;
    }
    stats.wear(1);
    Ok(())
}

#[test]
fn creative_hand_fells_and_clears_without_drops() {
    let mut world = World::default();
    let mut stats = game::Stats {
        creative: true,
        ..default()
    };
    for x in 0..15 {
        world.set(IVec3::X * x, Some(Block::Grass));
    }
    world.plant_tree(IVec3::Y, Block::OakSapling).unwrap();
    for _ in 0..3 {
        world.advance_forest(20., Vec3::splat(18.));
    }
    let hit = IVec3::Y * 2;
    let logs = world.timber(hit).unwrap();
    assert_eq!(stats.at(0), None);
    fell_tree(&mut stats, &mut world, hit, Vec3::X).unwrap();
    assert_eq!(world.block(hit), None);
    assert_eq!(world.block(IVec3::Y), Some(Block::Wood));
    assert_eq!(world.forest.down[0].logs(), logs);
    world.forest.down[0].settle();
    let (i, y, p) = world
        .down_hit(Vec3::new(1.5, 4., 0.5), Vec3::NEG_Y, 6.)
        .unwrap();
    chop(&mut stats, &mut world, i, y, p).unwrap();
    assert!(world.forest.down.is_empty() && stats.drops.is_empty());
    world.set(hit, Some(Block::Wood));
    assert!(fell_tree(&mut stats, &mut world, hit, Vec3::X).is_err());
    assert_eq!(world.block(hit), Some(Block::Wood));
}

#[test]
fn cutting_and_chopping_are_separate_and_atomic() {
    use crate::pack::Stack;
    let mut world = World::default();
    for x in 0..15 {
        world.set(IVec3::X * x, Some(Block::Grass));
    }
    world.plant_tree(IVec3::Y, Block::BirchSapling).unwrap();
    for _ in 0..3 {
        world.advance_forest(20., Vec3::splat(18.));
    }
    let mut stats = game::Stats::default();
    stats.pack.set(0, Some(Stack::tool(1, true, 1)));
    stats.pack.insert(Block::Dirt, 5000);
    let hit = IVec3::Y * 2;
    let n = world.timber(hit).unwrap();
    let expected = world.wood_yield(hit).unwrap();
    fell_tree(&mut stats, &mut world, hit, Vec3::X).unwrap();
    assert_eq!(world.block(hit), None);
    assert_eq!(world.block(IVec3::Y), Some(Block::Birch));
    assert!(stats.drops.is_empty());
    assert_eq!(stats.pack.count(Block::Birch), 0);
    assert_eq!(stats.uses(1), 0);
    let eye = Vec3::new(1.5, 4., 0.5);
    assert!(world.down_hit(eye, Vec3::NEG_Y, 6.).is_none());
    world.forest.down[0].advance(2.);
    let (index, level, point) = world.down_hit(eye, Vec3::NEG_Y, 6.).unwrap();
    assert!(chop(&mut stats, &mut world, index, level, point).is_err());
    let barrier = IVec3::new(1, 2, 0);
    world.set(barrier, Some(Block::Stone));
    assert!(world.down_hit(eye, Vec3::NEG_Y, 6.).is_none());
    world.set(barrier, None);
    stats.pack.set(0, Some(Stack::tool(1, false, 40)));
    for _ in 0..loot::MAX_DROPS - 1 {
        assert!(loot::spill(&mut stats, &world, point, Block::Dirt));
    }
    assert_eq!(
        chop(&mut stats, &mut world, index, level, point),
        Err("error.drop_limit")
    );
    assert_eq!(stats.uses(1), 40);
    assert_eq!(world.forest.down[0].logs(), n);
    stats.drops.clear();
    while !world.forest.down.is_empty() {
        chop(&mut stats, &mut world, index, level, point).unwrap();
    }
    assert!(stats.drops.iter().all(|d| d.valid(world.settings)));
    let count = |block| {
        stats
            .drops
            .iter()
            .map(|d| d.stack())
            .filter(|s| s.block == block)
            .map(|s| s.count)
            .sum::<u8>()
    };
    assert!(expected > 0 && expected < n);
    assert_eq!(count(Block::Birch), expected);
    assert_eq!(count(Block::BirchSapling), 1);
    for b in [Block::Bark, Block::BirchLeaves, Block::Stick, Block::Branch] {
        assert!(count(b) > 0);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn edit_blocks(
    locale: Res<i18n::Locale>,
    mut aim: ResMut<target::Aim>,
    controls: Res<Controls>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    nearby: Res<game::server::Nearby>,
    mut response: ResMut<game::server::Response>,
    camera: Single<(&Transform, &player::Player)>,
    mut s: ResMut<game::Session>,
    mut world: ResMut<World>,
    time: Res<Time>,
    wheel: Res<bevy::input::mouse::AccumulatedMouseScroll>,
    mut release: Local<bool>,
    mut picking: Local<bool>,
    mut solar: ResMut<crate::lighting::SolarTime>,
    mut effects: MessageWriter<crate::impact::Feedback>,
) {
    if let Some(i) = controls.belt_key(&keys) {
        s.stats.selected = i;
    }
    if wheel.delta.y != 0. {
        s.stats.selected = (s.stats.selected as i32 - wheel.delta.y.signum() as i32)
            .rem_euclid(game::DIGITS.len() as i32) as usize;
    }
    if !s.stats.creative {
        if controls.tap(&keys, Key::Drink) {
            let msg = if world.can_drink(camera.0) {
                s.stats.drink()
            } else {
                "water.aim"
            };
            s.notify(msg);
        }
        if controls.tap(&keys, Key::Heal)
            && let Err(msg) = s.cast(camera.0)
        {
            s.notify(msg);
        }
        for key in [Key::Boards, Key::Bricks] {
            if controls.tap(&keys, key) {
                use game::workshop::Job;
                let job = if key == Key::Boards {
                    Job::boards(&s.stats)
                } else {
                    Ok(Job::Material(1))
                };
                match job.and_then(|job| job.make(&mut s.stats, None)) {
                    Ok((b, _)) => {
                        s.stats.pick(b);
                        s.notify("play.crafted");
                    }
                    Err(err) => s.notify(err),
                }
            }
        }
    }
    let last = s.mining.take();
    let was_picking = std::mem::take(&mut *picking);
    let (camera, player) = *camera;
    let previous = aim.1.take();
    let pressed = mouse.pressed(MouseButton::Left);
    if !pressed || mouse.just_pressed(MouseButton::Left) {
        *release = false;
    }
    if *release {
        aim.0 = None;
        return;
    }

    let swinging = s.encounter.strike.is_some();
    if life::interact(&mut s, &world, camera, &mouse) {
        aim.0 = None;
        return;
    }
    // A held swing must not mine the block behind a fleeing or killed animal.
    if swinging && pressed && !mouse.just_pressed(MouseButton::Left) {
        *release = true;
        aim.0 = None;
        return;
    }
    if let Some((index, level, point)) = world.down_hit(camera.translation, *camera.forward(), 6.) {
        aim.0 = None;
        aim.1 = Some((index, world.forest.down[index].wood_yield()));
        if s.stats.creative {
            if mouse.just_pressed(MouseButton::Left) {
                chop(&mut s.stats, &mut world, index, level, point).unwrap();
                aim.1 = None;
                *release = true;
            }
            return;
        }
        if !pressed || s.stats.uses(1) == 0 {
            return;
        }
        let progress = last
            .filter(|_| previous == aim.1)
            .map_or(0., |(_, fraction)| fraction)
            + time.delta_secs().min(0.1)
                * if s.stats.held().is_some_and(|(_, c)| c.basic) {
                    0.95
                } else {
                    1.65
                };
        if progress < 1. {
            s.mining = Some((point.floor().as_ivec3(), progress));
            return;
        }
        match chop(&mut s.stats, &mut world, index, level, point) {
            Err(key) => {
                s.notify(key);
                *release = true;
            }
            Ok(()) => {
                if s.stats.uses(1) == 0 {
                    s.notify(
                        locale.format("play.broken", &[("tool", &locale.text(&game::tool(1).key))]),
                    );
                    *release = true;
                }
                if world
                    .down_hit(camera.translation, *camera.forward(), 6.)
                    .is_none()
                {
                    *release = true;
                }
                aim.1 = None;
            }
        }
        return;
    }
    if previous.is_some() && pressed && !mouse.just_pressed(MouseButton::Left) {
        *release = true;
        aim.0 = None;
        return;
    }
    let ray = world.target(camera.translation, *camera.forward(), 6.);
    if mouse.just_pressed(MouseButton::Right)
        && !controls.down(&keys, Key::Crouch)
        && let Some((_, _, block)) = ray
        && let Some(kind) = game::workshop::Station::from_block(block)
        && !s.stats.creative
    {
        response.0 = Some(game::server::Open::Station(kind));
        s.message.clear();
        return;
    }
    if mouse.just_pressed(MouseButton::Right)
        && let Some((hit, _, fire)) = ray
        && fire.fire()
        && (!controls.down(&keys, Key::Crouch) || s.stats.at(s.stats.selected).is_none())
    {
        let msg = if fire == Block::Hearth && controls.down(&keys, Key::Crouch) {
            s.navigation.toggle_home(&world, hit)
        } else if player.lying()
            && let Some(message) = s.rest_by_fire(&world, hit, &mut solar)
        {
            message
        } else if !s.stats.creative
            && let Some(p) = world.settings.canonical(hit)
            && !s
                .stats
                .at(s.stats.selected)
                .is_some_and(|b| game::camp::fuel(b).is_some() || game::camp::cookable(b).is_some())
            && !s
                .hearths
                .get(&p)
                .is_some_and(|h| matches!(h.state(fire), game::camp::State::Ready(_)))
        {
            response.0 = Some(game::server::Open::Fire(p, fire));
            s.message.clear();
            return;
        } else {
            s.use_hearth(&world, hit)
        };
        s.notify(msg);
        return;
    }
    if !s.stats.creative
        && mouse.pressed(MouseButton::Right)
        && let Some((hit, _, block)) = ray
        && let Some(fruit) = block.fruit()
    {
        let same = was_picking && aim.0 == Some((hit, block));
        aim.0 = Some((hit, block));
        if s.stats.held().is_some() {
            if mouse.just_pressed(MouseButton::Right) {
                s.notify("error.free_hand");
            }
            return;
        }
        let progress = last
            .filter(|(p, _)| same && *p == hit)
            .map_or(0., |(_, v)| v)
            + time.delta_secs().min(0.1) / game::Needs::gather_seconds(true);
        if progress < 1. {
            *picking = true;
            s.mining = Some((hit, progress));
            return;
        }
        match world.pick_berries(hit, &mut s.stats.pack) {
            Ok(()) => {
                effects.write(crate::impact::Feedback::picked(hit, fruit, 3));
                aim.0 = Some((hit, Block::Bush));
                let xp = s.stats.practice(game::Discipline::Farm, 4);
                s.reward(xp, "biome.harvest");
            }
            Err(msg) => s.notify(msg),
        }
        return;
    }
    if !s.stats.creative
        && mouse.just_pressed(MouseButton::Right)
        && !ray.is_some_and(|(_, _, block)| block.chest() || block.fire() || block.hinged())
        && let Some(held) = s.stats.at(s.stats.selected)
    {
        if held.waterskin() {
            let at_water = held == Block::Waterskin && world.can_drink(camera);
            let msg = s.stats.use_skin(at_water);
            s.notify(msg);
            return;
        }
        if held.food() {
            let msg = s.stats.eat();
            s.notify(msg);
            return;
        }
    }
    let Some((hit, empty, block)) = ray else {
        aim.0 = None;
        return;
    };
    let continuing = !was_picking && aim.0 == Some((hit, block));
    aim.0 = Some((hit, block));
    if s.stats.creative && mouse.just_pressed(MouseButton::Middle) {
        s.stats.pick(block);
    }
    if mouse.just_pressed(MouseButton::Right) {
        let settings = world.settings;
        let crouch = controls.down(&keys, Key::Crouch);
        let occupied = |bounds: Hitbox| {
            bounds.touches_player(settings, camera.translation, player.lowering())
                || nearby.overlaps(settings, bounds)
        };
        if block.hinged() && !crouch {
            if !world.toggle_fixture(hit, occupied) {
                s.notify("play.hinge_blocked");
            }
            return;
        }
        if block.chest() && !crouch {
            if let Some(pos) = world.fixture_root(hit, block) {
                s.chests
                    .entry(pos)
                    .or_insert_with(|| crate::pack::Chest::new(block));
                response.0 = Some(game::server::Open::Chest(pos));
                s.message.clear();
            }
            return;
        }
        if !s.stats.creative && s.stats.at(s.stats.selected) == Some(Block::Tuft) {
            match s.stats.plant(&mut world, empty) {
                Ok(()) => s.notify("play.planted"),
                Err(msg) => s.notify(msg),
            }
            return;
        }
        let Some(item) = s.stats.at(s.stats.selected).filter(|b| {
            b.placeable() || b.sapling() || b.flora() || (s.stats.creative && b.gather())
        }) else {
            return;
        };
        // A tuft can be hit directly or be in the adjacent cell when the
        // ray misses its blades. Commit the replacement only after validation.
        let empty = if item.placeable() && block == Block::Tuft {
            hit
        } else {
            empty
        };
        let replace_grass = item.placeable() && world.block(empty) == Some(Block::Tuft);
        if world.editable(empty) && (replace_grass || world.block(empty).is_none()) {
            if world
                .settings
                .canonical(empty - IVec3::Y)
                .is_some_and(|p| s.hearths.contains_key(&p))
            {
                s.notify("camp.above");
                return;
            }
            if item.chest() || item.hinged() {
                use crate::world::fixtures::{Facing, Fixture};
                let normal = empty - hit;
                let flat = item == Block::StickWindow && crouch && normal.y != 0;
                let direction =
                    if item == Block::StickWindow && normal.y == 0 && normal != IVec3::ZERO {
                        normal.as_vec3()
                    } else {
                        -*camera.forward()
                    };
                let pose = Fixture::new(Facing::from_direction(direction), flat);
                let Some(cells) = world.place_fixture(empty, item, pose, |at, bounds| {
                    occupied(bounds) || s.hearths.contains_key(&(at - IVec3::Y))
                }) else {
                    s.notify("play.no_room");
                    return;
                };
                for p in cells.into_iter().flatten() {
                    s.stats.uproot(p);
                }
            } else if occupied(Hitbox::placed(empty, item)) {
                return;
            } else if item.sapling() {
                if let Err(msg) = world.plant_tree(empty, item) {
                    s.notify(msg);
                    return;
                }
            } else {
                if item.gather() && !world.supports_gatherable(empty, item) {
                    return;
                }
                if replace_grass {
                    s.stats.uproot(world.settings.canonical(empty).unwrap());
                }
                world.set(empty, Some(item));
            }
            let selected = s.stats.selected;
            if !s.stats.creative {
                s.stats.pack.remove(selected, 1);
            }
            aim.0 = Some((empty, item));
        }
    } else if world.editable(hit) && mouse.pressed(MouseButton::Left) {
        if !s.stats.can_mine(block) {
            if let Some(i) = game::Stats::required(block) {
                s.notify(locale.format(
                    "hint.requires",
                    &[("tool", &locale.text(&game::tool(i).key))],
                ));
            } else if block.gather() {
                if mouse.just_pressed(MouseButton::Left) {
                    s.notify("error.free_hand");
                }
            } else {
                s.notify("hint.bedrock");
            }
            return;
        }
        if block.fire()
            && world
                .settings
                .canonical(hit)
                .and_then(|pos| s.hearths.get(&pos))
                .is_some_and(|h| h.occupied())
        {
            s.notify("camp.occupied");
            return;
        }
        if block.chest()
            && let Some(pos) = world.fixture_root(hit, block)
            && s.chests.get(&pos).is_some_and(|c| c.used() > 0)
        {
            s.notify("play.chest_full");
            return;
        }
        if s.stats.creative {
            if !mouse.just_pressed(MouseButton::Left) {
                return;
            }
            if block.log()
                && !controls.down(&keys, Key::Crouch)
                && fell_tree(
                    &mut s.stats,
                    &mut world,
                    hit,
                    hit.as_vec3() + Vec3::splat(0.5) - camera.translation,
                )
                .is_ok()
            {
                aim.0 = None;
                *release = true;
                return;
            }
        } else {
            let timber = if block.log() && !controls.down(&keys, Key::Crouch) {
                world.timber(hit)
            } else {
                None
            };
            let duration = match block {
                b if b.log() || b.fallen() => 2.7,
                b if b.rock()
                    || matches!(
                        b,
                        Block::Bricks | Block::Sandstone | Block::Hearth | Block::Armorer
                    ) =>
                {
                    1.55
                }
                b if b.timber() || b == Block::ToolBench => 1.05,
                b if b.leaf() => 0.6,
                b if b.gather() => game::Needs::gather_seconds(false),
                _ => 0.52,
            };
            let tool = s.stats.tool(block);
            let speed = tool.map_or(1., |_| {
                if s.stats.held().is_some_and(|(_, c)| c.basic) {
                    1.35
                } else {
                    3.
                }
            });
            let speed = if tool.is_some() {
                speed * (1. + s.stats.rank(game::Discipline::Craft) as f32 * 0.025)
            } else {
                speed
            };
            let progress = last
                .filter(|(p, _)| continuing && *p == hit)
                .map_or(0., |(_, v)| v)
                + time.delta_secs().min(0.1) * speed / duration;
            if progress < 1. {
                s.mining = Some((hit, progress));
                return;
            }
            let canonical = world.settings.canonical(hit).unwrap();
            if timber.is_some() {
                let away = hit.as_vec3() + Vec3::splat(0.5) - camera.translation;
                match fell_tree(&mut s.stats, &mut world, hit, away) {
                    Ok(()) => {
                        let key = if s.stats.uses(1) == 0 {
                            "play.felled_broken"
                        } else {
                            "play.felled"
                        };
                        s.notify(key);
                        aim.0 = None;
                        *release = true;
                    }
                    Err(key) => s.notify(key),
                }
                return;
            }
            if block.fallen()
                && !loot::scatter(
                    &mut s.stats,
                    &world,
                    hit.as_vec3() + Vec3::splat(0.5),
                    &[(Block::Wood, 1), (Block::Branch, 1), (Block::Bark, 1)],
                )
            {
                s.notify("error.drop_limit");
                return;
            }

            let item = s.stats.mining_drop(&world, canonical, block);
            if block == Block::Tuft && s.stats.crop(canonical).is_some() {
                match s.stats.harvest(canonical) {
                    Ok(true) => {
                        effects.write(crate::impact::Feedback::picked(hit, block, 3));
                        let xp = s.stats.practice(game::Discipline::Farm, 6);
                        s.reward(xp, "play.yield");
                    }
                    Ok(false) => {
                        effects.write(crate::impact::Feedback::picked(hit, block, 1));
                        s.notify("play.seedling");
                    }
                    Err(msg) => {
                        s.notify(msg);
                        return;
                    }
                }
            } else if !block.fallen() && s.stats.pack.insert(item, 1) != 0 {
                if !loot::spill(&mut s.stats, &world, hit.as_vec3() + Vec3::splat(0.5), item) {
                    s.notify("play.full");
                    return;
                }
                s.notify("play.spilled");
            } else if !block.fallen() {
                effects.write(crate::impact::Feedback::picked(hit, item, 1));
            }
            if block == Block::Stone && tool == Some(0) && world.has_iron(canonical) {
                s.stats.gear.iron = s.stats.gear.iron.saturating_add(1);
                s.notify("gear.found");
            }
            if let Some(i) = tool {
                s.stats.wear(i);
                if s.stats.uses(i) == 0 {
                    s.notify(locale.format(
                        "play.broken",
                        &[("tool", &(locale.text(&game::tool(i).key)))],
                    ));
                }
            }
        }
        for p in world.footprint(hit, block).into_iter().flatten() {
            s.stats.uproot(p + IVec3::Y);
            if block.chest() {
                s.chests.remove(&p);
            }
        }
        if block.fire() {
            let p = world.settings.canonical(hit).unwrap();
            s.hearths.remove(&p);
            if s.navigation.home == Some(p.to_array()) {
                s.navigation.home = None;
                s.notify("map.home_clear");
            }
        }
        world.set(hit, None);
        effects.write(crate::impact::Feedback::Broken(hit, block));
        if block.gather() {
            *release = true;
        }
        aim.0 = None;
    }
}
