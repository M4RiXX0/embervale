use crate::{
    TerrainMaterial,
    avatar::{Look, tool},
    game::Session,
    loot::Models,
    menu::{Menu, Page},
    world::Block,
};
use bevy::{
    camera::visibility::RenderLayers, prelude::*, render::render_resource::TextureFormat,
    ui::FocusPolicy, window::CursorOptions,
};
#[derive(Component)]
pub struct Studio;
#[derive(Component)]
pub struct Actor;
#[derive(Component)]
pub struct Overlay;
#[derive(Resource)]
pub struct Stage {
    pub image: Handle<Image>,
    pub(crate) tools: [Handle<Mesh>; 10],
    pub(crate) plain: Handle<StandardMaterial>,
    blocks: Handle<StandardMaterial>,
}
#[derive(Default)]
pub struct Motion {
    swing: f32,
    stride: f32,
    bob: f32,
    switch: f32,
    item: Option<Block>,
    model: Option<(Look, crate::game::Gear, bool)>,
}
fn projection(hand: bool) -> Projection {
    if hand {
        Projection::Perspective(PerspectiveProjection {
            fov: 63_f32.to_radians(),
            near: 0.2,
            far: 100.,
            ..default()
        })
    } else {
        Projection::from(OrthographicProjection {
            scaling_mode: bevy::camera::ScalingMode::FixedVertical {
                viewport_height: 37.,
            },
            ..OrthographicProjection::default_3d()
        })
    }
}
// One transparent 3D pass shared by the paper doll and first-person view.
pub fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
    terrain: Res<TerrainMaterial>,
) {
    let image = images.add(Image::new_target_texture(
        384,
        576,
        TextureFormat::bevy_default(),
    ));
    let layer = RenderLayers::layer(1);
    commands.spawn((
        Studio,
        Camera3d::default(),
        Camera {
            order: -1,
            target: image.clone().into(),
            clear_color: Color::NONE.into(),
            ..default()
        },
        projection(false),
        Transform::from_xyz(0., 0., 50.),
        layer.clone(),
        bevy::core_pipeline::tonemapping::Tonemapping::None,
        Msaa::Off,
    ));
    let plain = mats.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    let body = mats.add(StandardMaterial {
        unlit: true,
        base_color_texture: Some(assets.load_with_settings(
            "textures/characters/weave.png",
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::nearest();
            },
        )),
        ..default()
    });
    let mut atlas = mats.get(&terrain.0).unwrap().clone();
    atlas.unlit = true;
    commands.spawn((Actor, Mesh3d::default(), MeshMaterial3d(body), layer));
    commands.spawn((
        Overlay,
        Visibility::Hidden,
        GlobalZIndex(-1),
        FocusPolicy::Pass,
        ImageNode::new(image.clone()),
        Node {
            position_type: PositionType::Absolute,
            width: vh(68.),
            height: vh(102.),
            right: vw(1.),
            bottom: vh(-22.),
            ..default()
        },
    ));
    commands.insert_resource(Stage {
        image,
        plain,
        blocks: mats.add(atlas),
        tools: std::array::from_fn(|i| meshes.add(tool(i))),
    });
}
#[allow(clippy::too_many_arguments)]
pub fn animate(
    mut commands: Commands,
    session: Res<Session>,
    menu: Res<Menu>,
    cursor: Single<&CursorOptions>,
    assets: (Res<Stage>, Res<Models>),
    input: (Res<Time>, Res<ButtonInput<MouseButton>>),
    mut motion: Local<Motion>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut actor: Single<(Entity, &mut Mesh3d, &mut Transform), With<Actor>>,
    mut overlay: Single<&mut Visibility, With<Overlay>>,
    mut studio: Single<(&mut Camera, &mut Projection), With<Studio>>,
    movement: (Res<crate::controls::Controls>, Res<ButtonInput<KeyCode>>),
    mut held: Local<Option<(Option<Block>, Option<usize>)>>,
) {
    let hand =
        !session.menu && ((session.slot == 0 && menu.page != Page::Inventory) || !cursor.visible);
    let active = hand
        || matches!(menu.page, Page::Editor | Page::Home)
        || (menu.page == Page::Inventory
            && menu.chest.is_none()
            && menu.workshop.is_none()
            && ((!menu.training && !menu.spellbook) || session.stats.creative));
    let (cam, lens) = &mut *studio;
    if matches!(**lens, Projection::Perspective(_)) != hand {
        **lens = projection(hand);
    }
    if cam.is_active != active {
        cam.is_active = active;
    }
    overlay.set_if_neq(if hand {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if !active {
        return;
    }
    let editor = menu.page == Page::Editor;
    let look = if editor { menu.preview } else { menu.look };
    let armor = if session.menu {
        default()
    } else {
        session.stats.gear
    };
    let (entity, mesh, tf) = &mut *actor;
    if motion.model != Some((look, armor, hand)) {
        mesh.0 = meshes.add(look.mesh(armor, hand));
        motion.model = Some((look, armor, hand));
    }
    let (stage, models) = assets;
    let item = hand
        .then(|| session.stats.at(session.stats.selected))
        .flatten();
    let tool = item
        .and_then(|_| session.stats.held())
        .map(|(i, c)| i + 5 * usize::from(c.basic));
    if *held != Some((item, tool)) {
        *held = Some((item, tool));
        let mut root = commands.entity(*entity);
        root.despawn_related::<Children>();
        let layer = RenderLayers::layer(1);
        if let Some(i) = tool {
            root.with_child((
                Mesh3d(stage.tools[i].clone()),
                MeshMaterial3d(stage.plain.clone()),
                Transform::from_xyz(-0.65, 3.25, 0.65)
                    .with_rotation(Quat::from_rotation_z(-0.26) * Quat::from_rotation_x(0.39))
                    .with_scale(Vec3::splat(1.12)),
                layer,
            ));
        } else if let Some(b) = item {
            let rot = Quat::from_rotation_y(0.55);
            root.with_child((
                Mesh3d(models.0[b as usize].clone()),
                MeshMaterial3d(stage.blocks.clone()),
                Transform {
                    translation: Vec3::new(-1., 3.7, 0.) - rot * Vec3::splat(2.4),
                    rotation: rot,
                    scale: Vec3::splat(4.8),
                },
                layer,
            ));
        }
    }
    let (time, mouse) = input;
    let wave = (time.elapsed_secs() * 1.7).sin();
    if !hand {
        motion.swing = 0.;
        tf.translation = Vec3::new(0., -15.75, 0.);
        tf.rotation = Quat::from_rotation_x(0.13)
            * Quat::from_rotation_y(if editor {
                menu.angle
            } else {
                -0.35 + wave * 0.12
            });
        return;
    }
    if item != motion.item {
        motion.item = item;
        motion.switch = 1.;
    }
    let dt = time.delta_secs().min(0.06);
    motion.switch = (motion.switch - 6. * dt).max(0.);
    motion.swing = (motion.swing - 3.8 * dt).max(0.);
    if mouse.any_just_pressed([MouseButton::Left, MouseButton::Right])
        || (motion.swing == 0. && session.mining.is_some())
    {
        motion.swing = 1.;
    }
    let strike = session.encounter.strike;
    let swing = if strike.is_some() {
        motion.swing = 0.;
        0.
    } else {
        (motion.swing * std::f32::consts::PI).sin()
    };
    use crate::controls::CommandKey::*;
    let (controls, keys) = movement;
    let down = |key| controls.down(&keys, key);
    let walking = down(Forward) != down(Back) || down(Left) != down(Right);
    let sprint = session.stats.sprinting;
    let amplitude = if !walking {
        0.
    } else if sprint {
        0.36
    } else {
        0.2
    };
    motion.bob += (amplitude - motion.bob) * (dt * 11.).min(1.);
    motion.stride = (motion.stride + dt * if sprint { 11. } else { 7.5 }) % std::f32::consts::TAU;
    let empty = item.is_none();
    // The camera is at z=50. Keep the fist farther away than the elbow.
    let (roll, pitch, yaw, x, y, depth) = if empty {
        (0.23, -0.54, -0.94, -1.35, -3.1, 21.)
    } else {
        (0.52, -0.55, -0.32, 0.7, -2.3, 30.)
    };
    tf.translation = Vec3::new(
        x + motion.bob * motion.stride.sin() - 3.3 * swing,
        y + wave * 0.1 + motion.bob * (motion.stride * 2.).cos() + 2.1 * swing - 5. * motion.switch,
        50. - depth - 3.5 * swing,
    );
    tf.rotation = Quat::from_rotation_z(roll + 0.16 * swing)
        * Quat::from_rotation_x(pitch - 0.31 * swing)
        * Quat::from_rotation_y(yaw);
    if !session.stats.creative && session.encounter.magic.cooldown > 0. {
        let pulse = (session.encounter.magic.cooldown / 0.6 * std::f32::consts::PI).sin();
        tf.translation += Vec3::new(-1.6, 2.4, -2.) * pulse;
        tf.rotation = Quat::from_rotation_z(0.34 * pulse) * tf.rotation;
    }
    if let Some(action) = strike {
        let t = action.phase;
        let contact = crate::life::Strike::CONTACT;
        let progress = if t < contact {
            t / contact
        } else {
            (1. - t) / (1. - contact)
        };
        let thrust = progress * progress * (3. - 2. * progress);
        let windup = (t / contact * std::f32::consts::PI).sin().max(0.) * f32::from(t < contact);
        let (offset, tilt) = match action.blade {
            Some(3) => (Vec3::new(-5.4, 1.8, -3.6), 0.86),
            Some(4) => (Vec3::new(-1.9, 1.1, -7.), -0.18),
            _ => (Vec3::new(-2.2, 1.5, -4.), 0.12),
        };
        tf.translation += offset * thrust + Vec3::new(1.1, 0.6, 1.8) * windup;
        tf.rotation = Quat::from_rotation_z(tilt * thrust - 0.18 * windup) * tf.rotation;
    }
}
