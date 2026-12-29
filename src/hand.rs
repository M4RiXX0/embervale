use crate::{
    TerrainMaterial,
    avatar::{Arm, Look, tool},
    game::Session,
    loot::Models,
    menu::{Menu, Page},
    world::Block,
};
use bevy::{
    camera::visibility::RenderLayers, prelude::*, render::render_resource::TextureFormat,
    window::CursorOptions,
};
#[derive(Component)]
pub struct Studio;
#[derive(Component)]
pub struct Actor;
#[derive(Component)]
pub struct RightArm {
    pub stride: f32,
}
#[derive(Resource)]
pub struct Stage {
    pub image: Handle<Image>,
    pub(crate) tools: [Handle<Mesh>; 10],
    pub(crate) plain: Handle<StandardMaterial>,
    blocks: Handle<StandardMaterial>,
    pub(crate) sprites: [Handle<StandardMaterial>; Block::ALL.len()],
}
#[derive(Default)]
pub struct Motion {
    swing: f32,
    switch: f32,
    item: Option<Block>,
}
// Only the menu portrait needs a separate render target.
pub fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
    terrain: Res<TerrainMaterial>,
    icons: Res<crate::menu::Icons>,
) {
    let image = images.add(Image::new_target_texture(
        384,
        576,
        TextureFormat::bevy_default(),
    ));
    let layer = RenderLayers::layer(1);
    // Shared soft contact shadow for the studio portrait and world model.
    let mut disc = Image::new_fill(
        bevy::render::render_resource::Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Rgba8UnormSrgb,
        default(),
    );
    for (i, pixel) in disc
        .data
        .as_mut()
        .unwrap()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .enumerate()
    {
        let r = (Vec2::new((i % 64) as f32, (i / 64) as f32) - Vec2::splat(31.5)).length() / 32.;
        pixel[3] = (165. * (1. - r * r).max(0.).powi(2)) as u8;
    }
    let shadow = mats.add(StandardMaterial {
        base_color_texture: Some(images.add(disc)),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(21., 4.))),
        MeshMaterial3d(shadow.clone()),
        Transform::from_xyz(0., -15.35, -8.),
        layer.clone(),
        bevy::light::NotShadowCaster,
    ));
    commands.spawn((
        crate::player::Shadow,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(1., 1.))),
        MeshMaterial3d(shadow),
        Visibility::Hidden,
        bevy::light::NotShadowCaster,
    ));
    commands.spawn((
        Studio,
        Camera3d::default(),
        Camera {
            order: -1,
            target: image.clone().into(),
            clear_color: Color::NONE.into(),
            ..default()
        },
        Projection::from(OrthographicProjection {
            scaling_mode: bevy::camera::ScalingMode::FixedVertical {
                viewport_height: 37.,
            },
            ..OrthographicProjection::default_3d()
        }),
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
    for side in [-1, 0, 1] {
        let mut part = commands.spawn((
            crate::player::Body(side),
            Mesh3d::default(),
            MeshMaterial3d(body.clone()),
            Visibility::Hidden,
            bevy::light::NotShadowCaster,
        ));
        if side == 0 {
            part.with_children(|parent| {
                for side in [Arm::Right, Arm::Left] {
                    let mut arm = parent.spawn((
                        side,
                        Mesh3d::default(),
                        MeshMaterial3d(body.clone()),
                        bevy::light::NotShadowCaster,
                    ));
                    if side == Arm::Right {
                        arm.insert(RightArm { stride: 0. });
                    }
                }
            });
        }
    }
    commands.spawn((Actor, Mesh3d::default(), MeshMaterial3d(body), layer));
    commands.insert_resource(Stage {
        image,
        plain,
        blocks: mats.add(atlas),
        sprites: std::array::from_fn(|i| {
            mats.add(StandardMaterial {
                base_color_texture: Some(icons.0[i].clone()),
                alpha_mode: AlphaMode::Mask(0.5),
                cull_mode: None,
                unlit: true,
                ..default()
            })
        }),
        tools: std::array::from_fn(|i| meshes.add(tool(i))),
    });
}
pub fn portrait(
    session: Res<Session>,
    menu: Res<Menu>,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut actor: Single<(&mut Mesh3d, &mut Transform), With<Actor>>,
    mut studio: Single<&mut Camera, With<Studio>>,
    mut model: Local<Option<(Look, crate::game::Gear)>>,
) {
    let active = matches!(menu.page, Page::Editor | Page::Home)
        || (menu.page == Page::Inventory
            && menu.chest.is_none()
            && menu.workshop.is_none()
            && (!menu.training || session.stats.creative));
    if studio.is_active != active {
        studio.is_active = active;
    }
    if !active {
        return;
    }
    let editor = menu.page == Page::Editor;
    let look = if editor { menu.preview } else { menu.look };
    // Show the selected dye in the menu without granting any gear.
    let armor = if session.menu {
        let dressed = !editor || !menu.hide_outfit;
        crate::game::Gear {
            clothes: [false, dressed, dressed, dressed],
            ..default()
        }
    } else {
        session.stats.gear
    };
    let (mesh, tf) = &mut *actor;
    if *model != Some((look, armor)) {
        mesh.0 = meshes.add(look.mesh(armor));
        *model = Some((look, armor));
    }
    tf.translation = Vec3::new(0., -15.75, 0.);
    tf.rotation = Quat::from_rotation_x(0.13)
        * Quat::from_rotation_y(if editor {
            menu.angle
        } else {
            -0.35 + (time.elapsed_secs() * 1.7).sin() * 0.12
        });
}

pub fn equip(
    mut commands: Commands,
    session: Res<Session>,
    arm: Single<Entity, With<RightArm>>,
    assets: (Res<Stage>, Res<Models>),
    mut held: Local<Option<(Option<Block>, Option<usize>)>>,
) {
    let (stage, models) = assets;
    let item = (!session.menu)
        .then(|| session.stats.at(session.stats.selected))
        .flatten();
    let tool = item
        .and_then(|_| session.stats.held())
        .map(|(i, c)| i + 5 * usize::from(c.basic));
    if *held != Some((item, tool)) {
        *held = Some((item, tool));
        let mut root = commands.entity(*arm);
        root.despawn_related::<Children>();
        // The hand is eight model units below the shoulder in the bind pose.
        let grip = Vec3::NEG_Y * 8.;
        let wrist = Quat::from_rotation_x(1.45) * Quat::from_rotation_y(std::f32::consts::PI);
        if let Some(i) = tool {
            root.with_child((
                Mesh3d(stage.tools[i].clone()),
                MeshMaterial3d(stage.plain.clone()),
                Transform::from_translation(grip + wrist * Vec3::new(-1.6, 1.75, 0.))
                    .with_rotation(
                        wrist * Quat::from_rotation_y(-0.15) * Quat::from_rotation_z(0.92),
                    )
                    .with_scale(Vec3::splat(0.49)),
                bevy::light::NotShadowCaster,
            ));
        } else if let Some(b) = item
            && !b.placeable()
        {
            root.with_child((
                Mesh3d(models.0[b as usize].clone()),
                MeshMaterial3d(stage.sprites[b as usize].clone()),
                Transform::from_translation(grip + wrist * Vec3::new(-1.5, 2.9, -0.6))
                    .with_rotation(wrist * Quat::from_rotation_y(0.4))
                    .with_scale(Vec3::splat(3.8)),
                bevy::light::NotShadowCaster,
            ));
        } else if let Some(b) = item {
            let rot = wrist * Quat::from_rotation_y(0.55);
            root.with_child((
                Mesh3d(models.0[b as usize].clone()),
                MeshMaterial3d(stage.blocks.clone()),
                Transform {
                    translation: grip + wrist * Vec3::new(-3.1, 0.75, -0.55)
                        - rot * Vec3::splat(1.35),
                    rotation: rot,
                    scale: Vec3::splat(2.7),
                },
                bevy::light::NotShadowCaster,
            ));
        }
    }
}

pub fn animate(
    session: Res<Session>,
    cursor: Single<&CursorOptions>,
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut motion: Local<Motion>,
    mut arm: Single<(&RightArm, &mut Transform)>,
    camera: Single<&Transform, (With<crate::player::Player>, Without<RightArm>)>,
) {
    if session.menu {
        return;
    }
    let item = session.stats.at(session.stats.selected);
    if item != motion.item {
        motion.item = item;
        motion.switch = 1.;
    }
    let dt = time.delta_secs().min(0.06);
    motion.switch = (motion.switch - 6. * dt).max(0.);
    motion.swing = (motion.swing - 3.8 * dt).max(0.);
    if !cursor.visible && mouse.any_just_pressed([MouseButton::Left, MouseButton::Right])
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
    let pitch = camera.rotation.to_euler(EulerRot::YXZ).1;
    let (joint, tf) = &mut *arm;
    let mut lift = if item.is_some() {
        1.43 - joint.stride * 0.09
    } else {
        1.15 - joint.stride * 0.26
    };
    lift += 0.74 * pitch.clamp(-1.54, 0.85) + 0.012 * (time.elapsed_secs() * 1.7).sin()
        - 0.35 * motion.switch
        + 0.35 * swing;
    let mut inward = -0.035 + 0.5 * swing;
    let mut roll = 0.;
    if !session.stats.creative && session.encounter.magic.pulse > 0. {
        let pulse = (session.encounter.magic.pulse / 0.6 * std::f32::consts::PI).sin();
        lift += 0.24 * pulse;
        inward += 0.23 * pulse;
        roll = 0.34 * pulse;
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
        let (sweep, tilt) = match action.blade {
            Some(3) => (0.6, 0.86),
            Some(4) => (0.26, -0.18),
            _ => (0.32, 0.12),
        };
        inward += sweep * thrust - 0.17 * windup;
        lift += 0.22 * thrust - 0.14 * windup;
        roll += tilt * thrust - 0.18 * windup;
    }
    let relaxed = if item.is_none() {
        (-pitch).clamp(0., 1.)
    } else {
        0.
    };
    tf.rotation = Quat::from_rotation_z(-0.21 * relaxed)
        * Quat::from_rotation_y(inward)
        * Quat::from_rotation_x(-lift)
        * Quat::from_rotation_y(roll);
}
