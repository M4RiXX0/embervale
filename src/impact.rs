use crate::{game::Session, loot::Models, target::Aim, world::Block};
use bevy::{light::NotShadowCaster, prelude::*, window::CursorOptions};

#[derive(Resource)]
pub struct Cracks([Handle<StandardMaterial>; 6]);
#[derive(Resource)]
pub struct ChipPaint(pub Handle<StandardMaterial>);
#[derive(Component)]
pub struct Shell;
#[derive(Component)]
pub struct Chip {
    velocity: Vec3,
    life: f32,
    target: IVec3,
}

pub fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let cracks = Cracks(std::array::from_fn(|i| {
        mats.add(StandardMaterial {
            base_color_texture: Some(assets.load(format!("textures/effects/cracks/crack{i}.png"))),
            alpha_mode: AlphaMode::Mask(0.5),
            unlit: true,
            ..default()
        })
    }));
    commands.spawn((
        Shell,
        Mesh3d(meshes.add(Cuboid::from_length(1.003))),
        MeshMaterial3d(cracks.0[0].clone()),
        Visibility::Hidden,
        NotShadowCaster,
    ));
    commands.insert_resource(cracks);
}

type ShellView<'a> = (
    &'a mut Transform,
    &'a mut Visibility,
    &'a mut MeshMaterial3d<StandardMaterial>,
);
pub fn update(
    mut commands: Commands,
    state: (Res<Session>, Res<Aim>, Single<&CursorOptions>),
    art: (Res<Cracks>, Res<Models>, Res<ChipPaint>),
    time: Res<Time>,
    mut last: Local<Option<(IVec3, usize)>>,
    mut shell: Single<ShellView, With<Shell>>,
    mut chips: Query<(Entity, &mut Transform, &mut Chip), Without<Shell>>,
) {
    let (session, aim, cursor) = state;
    let (cracks, models, terrain) = art;
    let active = session
        .mining
        .filter(|_| !session.menu && !cursor.visible)
        .zip(aim.0)
        .filter(|((p, _), (hit, b))| p == hit && b.placeable());
    let dt = time.delta_secs();
    for (entity, mut tf, mut chip) in &mut chips {
        chip.life -= dt;
        if chip.life <= 0. || !active.is_some_and(|((p, _), _)| p == chip.target) {
            commands.entity(entity).despawn();
            continue;
        }
        chip.velocity.y -= 11. * dt;
        tf.translation += chip.velocity * dt;
        tf.rotate_local_z(7. * dt);
    }
    let (tf, vis, mat) = &mut *shell;
    let Some(((pos, progress), (_, block))) = active else {
        vis.set_if_neq(Visibility::Hidden);
        *last = None;
        return;
    };
    let stage = ((progress * 6.) as usize).min(5);
    if *last == Some((pos, stage)) {
        return;
    }
    *last = Some((pos, stage));
    vis.set_if_neq(Visibility::Inherited);
    tf.scale.y = if block.fire() {
        crate::world::fire::height(block)
    } else {
        1.
    };
    tf.translation = pos.as_vec3() + tf.scale * 0.5;
    mat.0 = cracks.0[stage].clone();
    let size = match block {
        b if b.log() || b.fallen() || matches!(b, Block::Planks | Block::Chest) => {
            Vec3::new(0.04, 0.13, 0.04)
        }
        b if b.leaf() || b == Block::Grass => Vec3::new(0.09, 0.025, 0.07),
        _ => Vec3::splat(0.07),
    };
    for i in 0..6 {
        let angle = i as f32 * std::f32::consts::FRAC_PI_3 + stage as f32 * 0.73;
        let out = Vec3::new(angle.cos(), 0., angle.sin());
        let origin = tf.translation + out * 0.72 + Vec3::Y * (0.1 + 0.16 * (i % 3) as f32);
        commands.spawn((
            Chip {
                velocity: out * 1.45 + Vec3::Y * 2.4,
                life: 0.25,
                target: pos,
            },
            Mesh3d(models.0[block as usize].clone()),
            MeshMaterial3d(terrain.0.clone()),
            Transform::from_translation(origin).with_scale(size),
            NotShadowCaster,
        ));
    }
}

/// Gameplay reports only committed operations. Visuals can be interrupted,
/// skipped, or hidden without changing inventory contents.
#[derive(Message, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub enum Feedback {
    Hurt(u32),
    Broken(IVec3, Block),
    Collected(Vec3, crate::pack::Stack),
}
impl Feedback {
    pub fn picked(p: IVec3, block: Block, count: u8) -> Self {
        Self::Collected(
            p.as_vec3() + Vec3::splat(0.5),
            crate::pack::Stack {
                block,
                count,
                condition: None,
            },
        )
    }
}

#[derive(Component)]
pub struct Fragment {
    velocity: Vec3,
    spin: Vec3,
    size: Vec3,
    remaining: f32,
}
/// Visual contacts are derived on each client from the same stride that
/// drives the knees. No extra network messages or per-avatar particle pools.
#[derive(Message)]
pub struct Footfall {
    pub position: Vec3,
    pub drift: Vec3,
    pub wide: bool,
    pub splash: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn debris(
    mut commands: Commands,
    mut events: MessageReader<Feedback>,
    mut steps: MessageReader<Footfall>,
    time: Res<Time>,
    world: Res<crate::world::World>,
    session: Res<Session>,
    art: (Res<Models>, Res<ChipPaint>),
    mut fragments: Query<(Entity, &mut Fragment, &mut Transform)>,
) {
    let (models, material) = art;
    let dt = if session.paused {
        0.
    } else {
        time.delta_secs().min(0.08)
    };
    for (id, mut chip, mut tf) in &mut fragments {
        chip.remaining -= dt;
        if session.menu || chip.remaining <= 0. {
            commands.entity(id).despawn();
            continue;
        }
        if dt == 0. {
            continue;
        }
        chip.velocity.y -= 15. * dt;
        let mut next = tf.translation + chip.velocity * dt;
        if chip.velocity.y < 0.
            && let Some(solid) = world.solid_at(next)
        {
            next.y = solid.max.y + chip.size.y * 0.35;
            chip.velocity *= Vec3::new(0.64, -0.28, 0.64);
            chip.spin *= 0.52;
        }
        world.settings.cross(&mut next);
        tf.translation = next;
        tf.rotate_local_x(chip.spin.x * dt);
        tf.rotate_local_z(chip.spin.z * dt);
        tf.scale = chip.size * (chip.remaining * 6.).min(1.);
    }

    let mut budget = 120usize.saturating_sub(fragments.iter().len());
    for &event in events.read() {
        let Feedback::Broken(pos, block) = event else {
            continue;
        };
        if session.menu || budget == 0 {
            continue;
        }
        let plant = block.gather() || block.leaf();
        let timber = block.log() || matches!(block, Block::Chest | Block::Planks);
        let size = if timber {
            Vec3::new(0.055, 0.18, 0.045)
        } else if plant {
            Vec3::new(0.11, 0.026, 0.056)
        } else {
            Vec3::new(0.12, 0.095, 0.12)
        };
        let origin = pos.as_vec3() + Vec3::new(0.5, if plant { 0.15 } else { 0.45 }, 0.5);
        let n = if plant { 8 } else { 18 }.min(budget);
        budget -= n;
        for i in 0..n {
            let hash = crate::world::hash(i as u32 ^ pos.y as u32, pos.x, pos.z);
            let unit = |shift: u32| ((hash >> shift) & 255) as f32 / 255.;
            let theta = i as f32 * 2.3999631 + unit(3);
            let outward = Vec3::new(theta.cos(), 0., theta.sin());
            let speed = if plant { 0.72 } else { 1. };
            let velocity =
                (outward * (0.62 + unit(0) * 1.6) + Vec3::Y * (1.9 + unit(11) * 2.6)) * speed;
            let position =
                origin + outward * (0.08 + unit(18) * 0.27) + Vec3::Y * (unit(21) * 0.22);
            let size = size * (0.52 + unit(6) * 0.82);
            let rotation = Quat::from_euler(EulerRot::YXZ, theta, unit(7) * 3., unit(13) * 2.);
            let tile = match block {
                Block::Grass if i % 3 != 0 => Block::Dirt,
                Block::Pebble | Block::Flint => Block::Stone,
                Block::Stick => Block::Wood,
                _ if plant => Block::Leaves,
                _ => block,
            };
            commands.spawn((
                Fragment {
                    size,
                    remaining: 0.41 + unit(12) * 0.32,
                    velocity,
                    spin: Vec3::new(16. * unit(11) - 8., 0., 19. * unit(4) - 9.),
                },
                Mesh3d(models.0[tile as usize].clone()),
                MeshMaterial3d(material.0.clone()),
                Transform {
                    translation: position,
                    rotation,
                    scale: size,
                },
                NotShadowCaster,
            ));
        }
    }
    for step in steps.read() {
        if dt == 0. || session.menu || budget == 0 {
            continue;
        }
        let mut origin = step.position;
        let p = (origin - Vec3::Y * 0.09).floor().as_ivec3();
        let tile = if step.splash {
            origin.y = crate::world::SEA as f32;
            Block::Snow
        } else {
            match world.block(p) {
                Some(Block::Grass | Block::Dirt) => Block::Dirt,
                Some(b @ (Block::Sand | Block::Snow)) => b,
                Some(b) if b.solid() && step.wide => Block::Stone,
                _ => continue,
            }
        };
        let count = budget.min(if step.wide { 9 } else { 3 });
        budget -= count;
        let angle = (crate::world::hash(9, p.x, p.z) & 255) as f32 * 0.0245;
        for i in 0..count {
            let a = angle + i as f32 * 2.4;
            let radial = Vec3::new(a.cos(), 0., a.sin());
            let lift = if step.splash {
                3.4
            } else if step.wide {
                2.35
            } else {
                1.65
            };
            let size = Vec3::new(0.055, if step.splash { 0.09 } else { 0.043 }, 0.048)
                * (0.9 + 0.27 * (a * 3.).sin());
            commands.spawn((
                Fragment {
                    size,
                    velocity: radial * 0.8 + step.drift * 1.4 + Vec3::Y * (lift + 0.3 * a.sin()),
                    spin: Vec3::new(7., 0., 4.),
                    remaining: if step.wide { 0.38 } else { 0.26 },
                },
                Mesh3d(models.0[tile as usize].clone()),
                MeshMaterial3d(material.0.clone()),
                Transform::from_translation(origin + radial * 0.12 + Vec3::Y * 0.06)
                    .with_scale(size),
                NotShadowCaster,
            ));
        }
    }
}

#[derive(Component)]
pub struct Flight {
    start: Vec2,
    slot: Option<usize>,
    elapsed: f32,
}

impl Flight {
    fn layout(&self, size: Vec2, node: &mut Node) {
        let t = (self.elapsed / 0.55).clamp(0., 1.);
        let middle = (crate::pack::WIDTH - 1) as f32 * 0.5;
        let target = Vec2::new(
            size.x * 0.5 + self.slot.map_or(0., |i| (i as f32 - middle) * 60.),
            size.y - 48.,
        );
        let path = t * t * (3. - 2. * t);
        let arc = 4. * t * (1. - t);
        let point = (self.start * size).lerp(target, path) + Vec2::new(48., -100.) * arc;
        let side = (34. + arc * 10.) * (1. - t.powi(5));
        node.width = px(side);
        node.height = px(side);
        node.left = px(point.x - side * 0.5);
        node.top = px(point.y - side * 0.5);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn pickups(
    mut commands: Commands,
    mut events: MessageReader<Feedback>,
    session: Res<Session>,
    menu: Res<crate::menu::Menu>,
    camera: Single<(&Camera, &GlobalTransform), With<crate::view::Lens>>,
    window: Single<&Window>,
    art: (Res<crate::menu::Icons>, Res<AssetServer>),
    scale: Res<UiScale>,
    time: Res<Time>,
    mut icons: Query<(Entity, &mut Flight, &mut Node)>,
) {
    let (sprites, assets) = art;
    let size = window.size() / scale.0;
    let hide = session.menu
        || menu.hide_hud
        || menu.page != crate::menu::Page::Play
        || size.min_element() < 1.;
    for (entity, mut flight, mut node) in &mut icons {
        flight.elapsed += time.delta_secs();
        if hide || flight.elapsed >= 0.55 {
            commands.entity(entity).despawn();
        } else {
            flight.layout(size, &mut node);
        }
    }
    let mut budget = 10usize.saturating_sub(icons.iter().len());
    let (cam, tf) = *camera;
    for &event in events.read() {
        let Feedback::Collected(point, stack) = event else {
            continue;
        };
        if hide || budget == 0 {
            continue;
        }
        budget -= 1;
        let start = cam
            .world_to_viewport(tf, point)
            .map(|px| (px / window.size()).clamp(Vec2::splat(0.10), Vec2::new(0.90, 0.78)))
            .unwrap_or(Vec2::new(0.55, 0.75));
        let slot = session.stats.pack.0[0]
            .iter()
            .position(|s| s.is_some_and(|s| s.block == stack.block));
        let flight = Flight {
            start,
            slot,
            elapsed: 0.,
        };
        let mut node = Node {
            position_type: PositionType::Absolute,
            ..default()
        };
        flight.layout(size, &mut node);
        commands
            .spawn((
                flight,
                node,
                GlobalZIndex(22),
                bevy::ui::FocusPolicy::Pass,
                ImageNode::new(sprites.item(stack.block, stack.condition.is_some_and(|c| c.basic))),
            ))
            .with_children(|p| {
                if stack.count > 1 {
                    p.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            right: px(-9.),
                            bottom: px(-3.),
                            ..default()
                        },
                        Text::new(format!("+{}", stack.count)),
                        TextFont {
                            font: assets.load("ui/menu/Lato-Bold.ttf"),
                            font_size: 17.,
                            ..default()
                        },
                        TextColor(crate::hud::GOLD),
                        TextShadow::default(),
                    ));
                }
            });
    }
}
