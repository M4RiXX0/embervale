use crate::{
    TerrainMaterial,
    controls::{CommandKey, Controls},
    game::{Session, Stats},
    pack::Stack,
    player::Player,
    world::{Block, MAX_Y, MIN_Y, Settings, World},
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub const MAX_DROPS: usize = 256;
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct DropItem {
    item: Stack,
    pos: [f32; 3],
    velocity: [f32; 3],
    delay: f32,
    #[serde(skip)]
    resting: bool,
}
impl DropItem {
    #[cfg(test)]
    pub fn stack(&self) -> Stack {
        self.item
    }
    pub fn valid(&self, s: Settings) -> bool {
        let p = Vec3::from_array(self.pos);
        let r = s.radius as f32;
        self.item.valid()
            && (-r..r).contains(&p.x)
            && (-r..r).contains(&p.z)
            && (MIN_Y as f32 - 1. ..=MAX_Y as f32 + 8.).contains(&p.y)
            && self.velocity.iter().all(|v| v.abs() <= 32.)
            && (0. ..=2.).contains(&self.delay)
    }
    fn advance(&mut self, w: &World, dt: f32) {
        self.delay = (self.delay - dt).max(0.);
        if self.resting && w.dirty.is_empty() {
            return;
        }
        self.resting = false;
        let mut p = Vec3::from_array(self.pos);
        let mut v = Vec3::from_array(self.velocity);
        let n = (dt * 120.).ceil().max(1.) as usize;
        let step = dt / n as f32;
        for _ in 0..n {
            v.y = if w.submerged(p) {
                (v.y + 24. * step).clamp(-2., 1.3)
            } else {
                (v.y - 20. * step).max(-24.)
            };
            for axis in [0, 2, 1] {
                if v[axis] == 0. {
                    continue;
                }
                let mut next = p;
                next[axis] += v[axis] * step;
                w.settings.cross(&mut next);
                let probe = if axis == 1 && v.y < 0. {
                    next - Vec3::Y * 0.15
                } else {
                    next
                };
                let cell = probe.floor().as_ivec3();
                let contact = w.solid_at(probe);
                if w.settings.canonical(cell).is_none()
                    || contact.is_some()
                    || probe.y < MIN_Y as f32
                {
                    if axis == 1 && v.y < 0. {
                        self.resting = true;
                        p.y = contact.map_or(cell.y as f32 + 1., |shape| shape.max.y) + 0.15;
                        v = Vec3::ZERO;
                    } else {
                        v[axis] = 0.;
                    }
                } else {
                    p = next;
                }
            }
            if v == Vec3::ZERO {
                break;
            }
        }
        self.pos = p.to_array();
        self.velocity = v.to_array();
    }
}
pub fn spill(stats: &mut Stats, w: &World, mut p: Vec3, b: Block) -> bool {
    if b == Block::Bedrock || stats.drops.len() >= MAX_DROPS {
        return false;
    }
    w.settings.cross(&mut p);
    stats.drops.push(DropItem {
        item: Stack {
            condition: None,
            block: b,
            count: 1,
        },
        pos: p.to_array(),
        velocity: [0.; 3],
        delay: 0.2,
        resting: false,
    });
    true
}
/// Reserve the whole yield before removing the source or wearing a tool.
pub fn scatter(stats: &mut Stats, world: &World, mut p: Vec3, items: &[(Block, u8)]) -> bool {
    if stats.drops.len() + items.len() > MAX_DROPS
        || items.iter().any(|&(b, _)| b == Block::Bedrock)
    {
        return false;
    }
    world.settings.cross(&mut p);
    let angle = std::f32::consts::TAU / items.len().max(1) as f32;
    for (i, &(block, count)) in items.iter().enumerate() {
        let (x, z) = (angle * i as f32).sin_cos();
        stats.drops.push(DropItem {
            item: Stack {
                block,
                count,
                condition: None,
            },
            pos: p.to_array(),
            velocity: [x * 1.35, 2.4 + (i % 2) as f32 * 0.55, z * 1.35],
            delay: 0.65,
            resting: false,
        });
    }
    true
}
fn merge(drops: &mut Vec<DropItem>, world: &World) {
    for i in 1..drops.len() {
        let (before, tail) = drops.split_at_mut(i);
        let src = &mut tail[0];
        if !src.item.block.stackable() || !src.resting || src.delay > 0. {
            continue;
        }
        for dst in before.iter_mut().filter(|d| {
            d.resting
                && d.delay == 0.
                && d.item.block == src.item.block
                && d.item.count > 0
                && d.item.count < crate::pack::LIMIT
        }) {
            let p = Vec3::from_array(dst.pos);
            let offset = world.settings.delta(p, Vec3::from_array(src.pos));
            if offset.length_squared() > 0.65 * 0.65 || world.obstructed(p, offset) {
                continue;
            }
            let n = src.item.count.min(crate::pack::LIMIT - dst.item.count);
            dst.item.count += n;
            src.item.count -= n;
            if src.item.count == 0 {
                break;
            }
        }
    }
    drops.retain(|d| d.item.count > 0);
}
#[cfg(test)]
fn tick(stats: &mut Stats, w: &World, eye: Vec3, dt: f32) {
    collect(stats, w, eye, dt, |_, _| {});
}

fn collect(stats: &mut Stats, w: &World, eye: Vec3, dt: f32, mut picked: impl FnMut(Vec3, Stack)) {
    let pack = &mut stats.pack;
    stats.drops.retain_mut(|d| {
        if dt > 0. {
            d.advance(w, dt);
        }
        let offset = w.settings.delta(eye, Vec3::from_array(d.pos));
        if d.delay == 0.
            && offset.xz().length_squared() < 1.25 * 1.25
            && (-2.0..1.).contains(&offset.y)
            && !w.obstructed(eye, offset)
        {
            let left = pack.store_item(d.item);
            let accepted = d.item.count - left as u8;
            if accepted > 0 {
                picked(
                    eye + offset,
                    Stack {
                        count: accepted,
                        ..d.item
                    },
                );
            }
            if left == 0 {
                return false;
            }
            d.item.count = left as u8;
            d.delay = 0.4;
        }
        true
    });
}
#[allow(clippy::too_many_arguments)]
pub fn simulate(
    mode: Res<crate::game::server::Mode>,
    mut cooldown: Local<f32>,
    mut s: ResMut<Session>,
    world: Res<World>,
    camera: Single<&Transform, With<Player>>,
    controls: Res<Controls>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut effects: MessageWriter<crate::impact::Feedback>,
) {
    let eye = camera.translation;
    if s.present() && controls.tap(&keys, CommandKey::Throw) {
        let i = s.stats.selected;
        if s.stats.drops.len() >= MAX_DROPS {
            s.notify("error.drop_limit");
        } else if let Some(mut item) = s.stats.pack.get(i) {
            if !mode.ctrl {
                item.count = 1;
            }
            s.stats.pack.remove(i, item.count);
            let v = *camera.forward() * 5.5 + Vec3::Y * 2.;
            s.stats.drops.push(DropItem {
                item,
                pos: eye.to_array(),
                velocity: v.to_array(),
                delay: 1.,
                resting: false,
            });
        }
    }
    if !s.stats.drops.is_empty() {
        let dt = if !mode.primary {
            0.
        } else {
            time.delta_secs().min(0.1)
        };
        if s.present() {
            collect(&mut s.stats, &world, eye, dt, |p, item| {
                effects.write(crate::impact::Feedback::Collected(p, item));
            });
        } else if mode.primary {
            for drop in &mut s.stats.drops {
                drop.advance(&world, dt);
            }
        }
        *cooldown -= time.delta_secs();
        if mode.primary && *cooldown <= 0. && s.stats.drops.len() > 1 {
            merge(&mut s.stats.drops, &world);
            *cooldown = 0.5;
        }
    }
}

#[derive(Resource)]
pub struct Models(pub [Handle<Mesh>; Block::ALL.len()]);
pub fn models(
    meshes: &mut Assets<Mesh>,
    images: &Assets<Image>,
    icons: &crate::menu::Icons,
) -> Models {
    Models(Block::ALL.map(|b| {
        if b.tool_index().is_some() || b == Block::Bedrock {
            return default();
        }
        if !b.placeable() {
            return meshes.add(crate::avatar::item_mesh(
                images.get(&icons.0[b as usize]).unwrap(),
            ));
        }
        if b.hinged() {
            return meshes.add(crate::world::panel_mesh(b, false, true));
        }
        let mut map = World::default();
        if b == Block::LargeChest {
            map.place_fixture(IVec3::ZERO, b, default(), |_, _| false)
                .unwrap();
            let mut mesh = map.mesh(IVec2::ZERO);
            if let Some(bevy::mesh::VertexAttributeValues::Float32x3(points)) =
                mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
            {
                for p in points {
                    *p = (Vec3::from_array(*p) * 0.55 + Vec3::new(-0.05, 0.225, 0.225)).to_array();
                }
            }
            return meshes.add(mesh);
        }
        map.set(IVec3::ZERO, Some(b));
        meshes.add(map.mesh(IVec2::ZERO))
    }))
}
#[derive(Component)]
pub struct LootModel;
type GroundFilter = (With<LootModel>, Without<Player>);
pub fn display(
    mut commands: Commands,
    session: Res<Session>,
    world: Res<World>,
    camera: Single<&Transform, With<Player>>,
    assets: (Res<Models>, Res<TerrainMaterial>, Res<crate::hand::Stage>),
    time: Res<Time>,
    mut existing: Query<
        (
            Entity,
            &mut Transform,
            &mut Mesh3d,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        GroundFilter,
    >,
) {
    let (models, material, stage) = assets;
    let mut iter = existing.iter_mut();
    if !session.menu {
        for (i, d) in session.stats.drops.iter().enumerate() {
            let offset = world
                .settings
                .delta(camera.translation, Vec3::from_array(d.pos));
            if offset.length_squared() > 64. * 64. {
                continue;
            }
            let t = time.elapsed_secs() * 2. + i as f32;
            let rotation = Quat::from_rotation_y(t);
            let center = camera.translation + offset + Vec3::Y * (0.1 + 0.055 * t.sin());
            let tr = Transform {
                translation: center - rotation * Vec3::splat(0.15),
                rotation,
                scale: Vec3::splat(0.3),
            };
            let mesh = &models.0[d.item.block as usize];
            let (tr, mesh, mat) = if !d.item.block.placeable() {
                let mesh = if let Some(c) = d.item.condition {
                    let i = d.item.block.tool_index().unwrap() + 5 * usize::from(c.basic);
                    &stage.tools[i]
                } else {
                    mesh
                };
                (
                    Transform {
                        translation: center,
                        rotation,
                        scale: Vec3::splat(crate::avatar::UNIT),
                    },
                    mesh,
                    &stage.plain,
                )
            } else {
                (tr, mesh, &material.0)
            };
            if let Some((_, mut tf, mut m, mut paint)) = iter.next() {
                if paint.0 != *mat {
                    paint.0 = mat.clone();
                }
                *tf = tr;
                if m.0 != *mesh {
                    m.0 = mesh.clone();
                }
            } else {
                commands.spawn((
                    LootModel,
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(mat.clone()),
                    tr,
                ));
            }
        }
    }
    for (id, _, _, _) in iter {
        commands.entity(id).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hunting_a_moving_hare_uses_real_swing_timing_and_delayed_pickup() {
        use crate::life;
        let mut session = Session::default();
        session.stats.pack.set(0, Some(Stack::tool(3, false, 96)));
        session
            .encounter
            .preview_wildlife(&[(life::Species::Hare, IVec3::new(0, 4, 0), 0)]);
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(0.02));
        let mut app = App::new();
        app.insert_resource(World::generate(0, default()))
            .insert_resource(session)
            .insert_resource(time)
            .init_resource::<crate::lighting::SolarTime>()
            .init_resource::<crate::game::server::Nearby>()
            .add_systems(Update, (life::population, life::tick).chain());
        let cam =
            Transform::from_xyz(0.5, 5.65, 2.5).looking_at(Vec3::new(0.5, 4.36, 0.5), Vec3::Y);
        app.world_mut().spawn((Player::default(), cam));
        let mut mouse = ButtonInput::default();
        mouse.press(MouseButton::Left);
        for frame in 0..15 {
            app.update();
            app.world_mut()
                .resource_scope(|ecs, mut session: Mut<Session>| {
                    // Follow the hare's first hop through the slower sword windup.
                    let aim = if frame < 6 {
                        cam
                    } else {
                        cam.looking_at(Vec3::new(0.5, 4.35, -0.05), Vec3::Y)
                    };
                    life::interact(&mut session, ecs.resource::<World>(), &aim, &mouse);
                    if frame < 10 {
                        assert!(session.stats.drops.is_empty());
                    }
                });
        }
        let mut stats = app.world_mut().remove_resource::<Session>().unwrap().stats;
        let w = app.world().resource::<World>();
        assert_eq!(stats.drops.len(), 3);
        let eye = Vec3::from_array(stats.drops[0].pos).with_y(5.65);
        for _ in 0..6 {
            tick(&mut stats, w, eye, 0.1);
        }
        assert_eq!(stats.drops.len(), 3);
        tick(&mut stats, w, eye, 0.1);
        assert!(stats.drops.is_empty());
        for item in [Block::HareMeat, Block::HarePelt, Block::Bone] {
            assert_eq!(stats.pack.count(item), 1);
        }
    }

    #[test]
    fn dropped_axes_keep_individual_condition() {
        let w = World::default();
        let mut s = Stats::default();
        for left in [4, 9] {
            s.drops.push(DropItem {
                item: Stack::tool(1, true, left),
                pos: [0.5, 1., 0.5],
                velocity: [0.; 3],
                delay: 0.,
                resting: true,
            });
        }
        merge(&mut s.drops, &w);
        assert_eq!(s.drops.len(), 2);
        tick(&mut s, &w, Vec3::new(0.5, 2., 0.5), 0.01);
        assert!(s.drops.is_empty());
        assert_eq!(s.pack.get(0), Some(Stack::tool(1, true, 4)));
        assert_eq!(s.pack.get(1), Some(Stack::tool(1, true, 9)));
    }
    #[test]
    fn resting_items_merge_and_fall_after_support_removed() {
        let mut s = Stats::default();
        let mut w = World::default();
        w.set(IVec3::ZERO, Some(Block::Stone));
        for _ in 0..3 {
            spill(&mut s, &w, Vec3::new(0.5, 1.3, 0.5), Block::Dirt);
        }
        for _ in 0..10 {
            tick(&mut s, &w, Vec3::splat(10.), 0.05);
        }
        merge(&mut s.drops, &w);
        assert_eq!(s.drops.len(), 1);
        assert_eq!(s.drops[0].item.count, 3);
        w.set(IVec3::ZERO, None);
        tick(&mut s, &w, Vec3::splat(10.), 0.1);
        assert!(s.drops[0].pos[1] < 1.1);
    }
    #[test]
    fn dropped_item_rests_on_low_log() {
        let mut w = World::default();
        w.set(IVec3::ZERO, Some(Block::FallenX));
        let mut item = DropItem {
            item: Stack::tool(1, true, 4),
            pos: [0.5, 1.3, 0.5],
            velocity: [0.; 3],
            delay: 0.,
            resting: false,
        };
        for _ in 0..10 {
            item.advance(&w, 0.05);
        }
        assert!(item.resting);
        assert!((item.pos[1] - 0.81).abs() < 0.0001);
    }

    #[test]
    fn no_pickup_through_wall() {
        let mut s = Stats::default();
        let mut w = World::default();
        w.set(IVec3::ZERO, Some(Block::Stone));
        spill(&mut s, &w, Vec3::new(1.05, 0.5, 0.5), Block::Dirt);
        s.drops[0].delay = 0.;
        tick(&mut s, &w, Vec3::new(-0.05, 0.5, 0.5), 0.01);
        assert_eq!(s.drops.len(), 1);
    }
    #[test]
    fn pickup_across_seam_after_delay() {
        let mut s = Stats::default();
        let mut w = World::default();
        w.settings = Settings {
            radius: 16,
            wrap: true,
        };
        spill(&mut s, &w, Vec3::new(15.8, 5., 0.), Block::Stone);
        let eye = Vec3::new(-15.8, 5., 0.);
        tick(&mut s, &w, eye, 0.1);
        assert_eq!(s.drops.len(), 1);
        tick(&mut s, &w, eye, 0.11);
        assert!(s.drops.is_empty());
        assert_eq!(s.pack.count(Block::Stone), 1);
    }
    #[test]
    fn partial_pickup_and_gravity() {
        let mut s = Stats::default();
        let mut w = World::default();
        w.set(IVec3::ZERO, Some(Block::Stone));
        s.pack.insert(Block::Dirt, 2300);
        spill(&mut s, &w, Vec3::new(0.5, 4., 0.5), Block::Dirt);
        s.drops[0].item.count = 10;
        for _ in 0..30 {
            tick(&mut s, &w, Vec3::new(0., 2., 0.), 0.05);
        }
        assert_eq!(s.drops[0].item.count, 6);
        assert_eq!(s.pack.count(Block::Dirt), 2304);
        assert!((1.14..1.25).contains(&s.drops[0].pos[1]));
    }
}
