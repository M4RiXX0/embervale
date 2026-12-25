//! Player actions and world edits. Movement runs before these systems.
use crate::{
    Controls, Key, game, i18n, life, loot, menu, player, target,
    world::{Block, World},
};
use bevy::prelude::*;
#[allow(clippy::too_many_arguments)]
pub fn edit_blocks(
    locale: Res<i18n::Locale>,
    mut aim: ResMut<target::Aim>,
    controls: Res<Controls>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut cursor: Single<&mut bevy::window::CursorOptions>,
    mut menu: ResMut<menu::Menu>,
    camera: Single<(&Transform, &player::Player)>,
    mut s: ResMut<game::Session>,
    mut world: ResMut<World>,
    time: Res<Time>,
    wheel: Res<bevy::input::mouse::AccumulatedMouseScroll>,
) {
    if cursor.visible || cursor.is_changed() {
        return;
    }
    if let Some(i) = controls.belt_key(&keys) {
        s.stats.selected = i;
    }
    if wheel.delta.y != 0. {
        s.stats.selected = (s.stats.selected as i32 - wheel.delta.y.signum() as i32)
            .rem_euclid(game::DIGITS.len() as i32) as usize;
    }
    if !s.stats.creative {
        if controls.tap(&keys, Key::Heal)
            && let Err(msg) = s.cast(camera.0)
        {
            s.notify(msg);
        }
        for (i, key) in [Key::Boards, Key::Bricks].into_iter().enumerate() {
            if controls.tap(&keys, key) {
                match s.stats.pack.craft(i) {
                    Ok(b) => {
                        s.stats.pick(b);
                        s.notify("play.crafted");
                    }
                    Err(err) => s.notify(err),
                }
            }
        }
    }
    let last = s.mining.take();
    let (camera, player) = *camera;
    if life::interact(&mut s, &world, camera, &mouse) {
        aim.0 = None;
        return;
    }
    let Some((hit, empty)) = world.raycast(camera.translation, *camera.forward(), 6.) else {
        aim.0 = None;
        return;
    };
    let block = world.block(hit).unwrap();
    aim.0 = Some((hit, block));
    if mouse.just_pressed(MouseButton::Middle) {
        s.stats.pick(block);
    }
    if mouse.just_pressed(MouseButton::Right) {
        if block == Block::Chest && !controls.down(&keys, Key::Crouch) {
            if let Some(pos) = world.settings.canonical(hit) {
                menu.open_chest(pos, &mut cursor);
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
        if world.editable(empty)
            && world.block(empty).is_none()
            && !player::overlaps(camera.translation, empty, player.crouched)
        {
            let Some(item) = s.stats.at(s.stats.selected).filter(|b| b.placeable()) else {
                return;
            };
            let selected = s.stats.selected;
            if !s.stats.creative {
                s.stats.pack.remove(selected, 1);
            }
            world.set(empty, Some(item));
            aim.0 = Some((empty, item));
        }
    } else if world.editable(hit) && mouse.pressed(MouseButton::Left) {
        if !s.stats.can_mine(block) {
            s.notify(locale.format(
                "play.tool_required",
                &[("key", &(controls.label(Key::Bag, &locale)))],
            ));
            return;
        }
        if block == Block::Chest
            && let Some(pos) = world.settings.canonical(hit)
        {
            if s.chests.get(&pos).is_some_and(|c| c.used() > 0) {
                s.notify("play.chest_full");
                return;
            }
            s.chests.remove(&pos);
        }
        if s.stats.creative {
            if !mouse.just_pressed(MouseButton::Left) {
                return;
            }
        } else {
            let duration = match block {
                Block::Stone | Block::Bricks => 1.2,
                Block::Wood | Block::Planks | Block::Chest => 0.75,
                Block::Leaves => 0.5,
                b if b.gather() => 0.1,
                _ => 0.4,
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
            let progress = last.filter(|(p, _)| *p == hit).map_or(0., |(_, v)| v)
                + time.delta_secs().min(0.1) * speed / duration;
            if progress < 1. {
                s.mining = Some((hit, progress));
                return;
            }
            let canonical = world.settings.canonical(hit).unwrap();
            if block == Block::Tuft && s.stats.remaining(canonical).is_some() {
                match s.stats.harvest(canonical) {
                    Ok(true) => {
                        let xp = s.stats.practice(game::Discipline::Farm, 6);
                        s.reward(xp, "play.yield");
                    }
                    Ok(false) => s.notify("play.seedling"),
                    Err(msg) => {
                        s.notify(msg);
                        return;
                    }
                }
            } else if s.stats.pack.insert(block, 1) != 0 {
                if !loot::spill(
                    &mut s.stats,
                    &world,
                    hit.as_vec3() + Vec3::splat(0.5),
                    block,
                ) {
                    s.notify("play.full");
                    return;
                }
                s.notify("play.spilled");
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
        s.stats
            .uproot(world.settings.canonical(hit).unwrap() + IVec3::Y);
        world.set(hit, None);
        aim.0 = None;
    }
}
