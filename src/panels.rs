//! Client presentation for doors and shutters. Static panels cost no per-frame
//! transform writes. The server only needs the two exact end poses.
use crate::{
    TerrainMaterial,
    game::Session,
    graphics::Graphics,
    player::Player,
    world::{self, Block, fixtures::Fixture},
};
use bevy::prelude::*;
use std::collections::HashMap;

struct Panel {
    id: Entity,
    block: Block,
    pose: Fixture,
    progress: f32,
    visible: bool,
}
impl Panel {
    fn transform(&self, cell: IVec3) -> Transform {
        let t = self.progress;
        let mut tr = self.pose.panel(self.block, t * t * (3. - 2. * t));
        tr.translation += cell.as_vec3();
        tr
    }
}

#[derive(Default)]
pub struct Panels {
    last: Option<(usize, IVec2, i32, u64)>,
    models: HashMap<(usize, bool), Handle<Mesh>>,
    active: HashMap<IVec3, Panel>,
    moving: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn display(
    mut commands: Commands,
    session: Res<Session>,
    world: Res<world::World>,
    eye: Single<&Transform, With<Player>>,
    graphics: Res<Graphics>,
    material: Res<TerrainMaterial>,
    mut meshes: ResMut<Assets<Mesh>>,
    time: Res<Time>,
    mut cache: Local<Panels>,
) {
    if session.menu || world.fixtures.is_empty() {
        for (_, panel) in cache.active.drain() {
            commands.entity(panel.id).despawn();
        }
        cache.last = None;
        return;
    }
    let center = world::chunk_of(eye.translation.floor().as_ivec3());
    let key = (
        session.slot,
        center,
        graphics.distance,
        world.fixture_revision,
    );
    if cache.last != Some(key) {
        cache.last = Some(key);
        for panel in cache.active.values_mut() {
            panel.visible = false;
        }
        let range = (graphics.distance + 1) * world::CHUNK;
        let width = world.settings.radius * 2;
        let copies = if world.settings.wrap {
            (range + width / 2) / width
        } else {
            0
        };
        let origin = center * world::CHUNK + world::CHUNK / 2;
        for (&root, &pose) in &world.fixtures {
            let Some(b) = world.block(root).filter(|b| b.hinged()) else {
                continue;
            };
            let delta = world.settings.delta(
                Vec3::new(origin.x as f32, 0., origin.y as f32),
                root.as_vec3(),
            );
            let near = delta.as_ivec3() + IVec3::new(origin.x, 0, origin.y);
            for x in -copies..=copies {
                for z in -copies..=copies {
                    let p = near + IVec3::new(x, 0, z) * width;
                    if (p.xz() - origin).abs().max_element() > range {
                        continue;
                    }
                    if let Some(panel) = cache.active.get_mut(&p)
                        && panel.block == b
                        && panel.pose.facing == pose.facing
                        && panel.pose.right == pose.right
                        && panel.pose.flat == pose.flat
                    {
                        panel.visible = true;
                        panel.pose = pose;
                        cache.moving |= panel.progress != f32::from(pose.open);
                        continue;
                    }
                    let model = cache
                        .models
                        .entry((b as usize, pose.right))
                        .or_insert_with(|| meshes.add(world::panel_mesh(b, pose.right, false)))
                        .clone();
                    let mut e = commands.spawn((Mesh3d(model), MeshMaterial3d(material.1.clone())));
                    let panel = Panel {
                        id: e.id(),
                        block: b,
                        pose,
                        progress: f32::from(pose.open),
                        visible: true,
                    };
                    e.insert(panel.transform(p));
                    if let Some(old) = cache.active.insert(p, panel) {
                        commands.entity(old.id).despawn();
                    }
                }
            }
        }
        cache.active.retain(|_, panel| {
            if !panel.visible {
                commands.entity(panel.id).despawn();
            }
            panel.visible
        });
    }
    if !cache.moving || session.paused {
        return;
    }
    let mut moving = false;
    for (&p, panel) in &mut cache.active {
        let goal = f32::from(panel.pose.open);
        if panel.progress == goal {
            continue;
        }
        let seconds = if panel.block.door() { 0.32 } else { 0.26 };
        let step = time.delta_secs().min(0.08) / seconds;
        panel.progress += (goal - panel.progress).clamp(-step, step);
        commands.entity(panel.id).insert(panel.transform(p));
        moving |= panel.progress != goal;
    }
    cache.moving = moving;
}
