use crate::{
    TerrainMaterial,
    avatar::{Arm, Body, Look, item_mesh},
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
    pub breath: f32,
    pub stroke: Vec3,
}
#[derive(Resource)]
pub struct Stage {
    pub image: Handle<Image>,
    body: Handle<StandardMaterial>,
    pub(crate) tools: [Handle<Mesh>; 10],
    pub(crate) plain: Handle<StandardMaterial>,
    blocks: Handle<StandardMaterial>,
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
        ..default()
    });
    let mut atlas = mats.get(&terrain.0).unwrap().clone();
    atlas.unlit = true;
    for part in [
        Body::Head,
        Body::Torso,
        Body::Thigh(-1),
        Body::Thigh(1),
        Body::Shin(-1),
        Body::Shin(1),
    ] {
        let mut entity = commands.spawn((
            part,
            Mesh3d::default(),
            MeshMaterial3d(body.clone()),
            Visibility::Hidden,
            bevy::light::NotShadowCaster,
        ));
        if part == Body::Torso {
            entity.with_children(|parent| {
                for side in [Arm::Right, Arm::Left] {
                    let mut arm = parent.spawn((
                        side,
                        Mesh3d::default(),
                        MeshMaterial3d(body.clone()),
                        bevy::light::NotShadowCaster,
                    ));
                    if side == Arm::Right {
                        arm.insert(RightArm {
                            stride: 0.,
                            breath: 0.,
                            stroke: Vec3::ZERO,
                        });
                    }
                }
            });
        }
    }
    commands.spawn((
        Actor,
        Mesh3d::default(),
        MeshMaterial3d(body.clone()),
        layer,
    ));
    commands.insert_resource(crate::loot::models(&mut meshes, &images, &icons));
    commands.insert_resource(Stage {
        body,
        image,
        plain,
        blocks: mats.add(atlas),
        tools: std::array::from_fn(|i| {
            let handle = icons.item(crate::game::tool(i % 5).item, i >= 5);
            meshes.add(item_mesh(images.get(&handle).unwrap()))
        }),
    });
}
type AvatarParts<'a> = (&'a mut Mesh3d, Option<&'a Body>, Option<&'a Arm>);
type AvatarFilter = Or<(With<Actor>, With<Body>, With<Arm>)>;

pub fn refresh_skin(
    session: Res<Session>,
    menu: Res<Menu>,
    stage: Res<Stage>,
    (mut images, mut mats): (ResMut<Assets<Image>>, ResMut<Assets<StandardMaterial>>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut parts: Query<AvatarParts<'_>, AvatarFilter>,
    mut last: Local<Option<(Look, crate::game::Gear, bool)>>,
) {
    let editor = menu.page == Page::Editor;
    let look = if editor {
        menu.preview
    } else if session.menu {
        menu.look
    } else {
        Look {
            race: session.stats.race,
            ..menu.look
        }
    };
    // Show the selected dye in the menu without granting any gear.
    let armor = if session.menu || editor {
        let dressed = !editor || !menu.hide_outfit;
        crate::game::Gear {
            clothes: [false, dressed, dressed, dressed],
            ..default()
        }
    } else {
        crate::game::Gear {
            iron: 0,
            ..session.stats.gear
        }
    };
    let key = (look, armor, session.menu);
    if *last == Some(key) {
        return;
    }
    let mut atlas = crate::avatar::SkinAtlas::new(look);
    for (mut mesh, body, arm) in &mut parts {
        let model = match (body, arm) {
            (None, None) => look.mesh(armor, &mut atlas),
            _ if session.menu => continue,
            (Some(part), _) => look.body(armor, *part, &mut atlas),
            (_, Some(side)) => look.arm(armor, *side, &mut atlas),
        };
        mesh.0 = meshes.add(model);
    }
    // A new mesh can pack the same surfaces at different UVs. Rebind the
    // material so the renderer cannot keep sampling the previous GPU image.
    let material = mats.get_mut(&stage.body).unwrap();
    material.base_color_texture = Some(images.add(atlas.image()));
    *last = Some(key);
}

pub fn portrait(
    session: Res<Session>,
    menu: Res<Menu>,
    time: Res<Time>,
    mut tf: Single<&mut Transform, With<Actor>>,
    mut studio: Single<&mut Camera, With<Studio>>,
) {
    let active = matches!(menu.page, Page::Editor | Page::Home)
        || (menu.page == Page::Inventory
            && menu.chest.is_none()
            && menu.fire.is_none()
            && menu.workshop.is_none()
            && (!menu.training || session.stats.creative));
    if studio.is_active != active {
        studio.is_active = active;
    }
    if !active {
        return;
    }
    let editor = menu.page == Page::Editor;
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
            let turn = if item == Some(Block::Pickaxe) {
                0.48
            } else {
                0.16
            };
            let rotation = wrist * Quat::from_rotation_y(turn) * Quat::from_rotation_z(0.92);
            let pivot = Vec3::new(-2.125, -2.125, 0.);
            root.with_child((
                Mesh3d(stage.tools[i].clone()),
                MeshMaterial3d(stage.plain.clone()),
                Transform::from_translation(
                    grip + wrist * Vec3::new(-1.75, 1.75, 0.) - rotation * pivot,
                )
                .with_rotation(rotation),
                bevy::light::NotShadowCaster,
            ));
        } else if let Some(b) = item
            && !b.placeable()
        {
            root.with_child((
                Mesh3d(models.0[b as usize].clone()),
                MeshMaterial3d(stage.plain.clone()),
                Transform::from_translation(grip + wrist * Vec3::new(-1.5, 2.9, -0.6))
                    .with_rotation(wrist * Quat::from_rotation_y(0.4)),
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
    (time, pulse, gait): (Res<Time>, Res<crate::fx::Pulse>, Res<crate::player::Gait>),
    (cursor, menu): (Single<&CursorOptions>, Res<Menu>),
    mouse: Res<ButtonInput<MouseButton>>,
    mut motion: Local<Motion>,
    mut arm: Single<(&RightArm, &mut Transform)>,
    camera: Single<&Transform, (With<crate::player::Player>, Without<RightArm>)>,
) {
    if session.menu || !session.present() {
        *motion = default();
        return;
    }
    let playing = !cursor.visible && !menu.wait_release;
    let item = session.stats.at(session.stats.selected);
    if item != motion.item {
        motion.item = item;
        motion.switch = 1.;
    }
    let dt = if !session.paused {
        time.delta_secs().min(0.06)
    } else {
        0.
    };
    motion.switch = (motion.switch - 6. * dt).max(0.);
    motion.swing = (motion.swing - 3.8 * dt).max(0.);
    if playing
        && (mouse.any_just_pressed([MouseButton::Left, MouseButton::Right])
            || (motion.swing == 0. && session.mining.is_some()))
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
    // Keep the edge of the tool below the reticle without shrinking the model.
    let mut lift = match item {
        Some(Block::Pickaxe | Block::Axe | Block::Shovel) => 1.21 - joint.stride * 0.09,
        Some(b) if !b.placeable() => 1.32 - joint.stride * 0.09,
        Some(_) => 1.43 - joint.stride * 0.09,
        None => 1.65 - joint.stride * 0.16 + 0.22 * pitch.min(0.),
    };
    lift += 0.74 * pitch.clamp(-1.54, 0.85) + 0.012 * joint.breath - 0.35 * motion.switch
        + 0.35 * swing;
    if menu.perspective != crate::view::Perspective::Eyes && strike.is_none() {
        let rest = if item.is_some() { 0.72 } else { 0.13 };
        lift = (rest - 0.53 * joint.stride + 0.018 * joint.breath).lerp(lift, swing);
    }
    let mut inward = if item.is_none() { 0.12 } else { -0.035 };
    inward += 0.5 * swing;
    if item.is_none() && strike.is_none() {
        let blend = joint.stroke.x * (1. - swing);
        lift = lift.lerp(joint.stroke.y, blend);
        inward = inward.lerp(-joint.stroke.z, blend);
    } else {
        // Keep the tool in view and leave room for the player's attack.
        lift += (joint.stroke.y - 1.) * 0.18 * joint.stroke.x;
    }
    let kick = pulse.recoil();
    lift += kick.x * 6. - session.returning.powi(2) * 0.16;
    let mut roll = kick.y * 4.;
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
        let (sweep, tilt) = match action.weapon.map(|(i, _)| i) {
            Some(0 | 1) => (0.43, 0.62),
            Some(2) => (0.36, 0.32),
            Some(3) => (0.6, 0.86),
            Some(4) => (0.26, -0.18),
            _ => (0.32, 0.12),
        };
        inward += sweep * thrust - 0.17 * windup;
        lift += 0.22 * thrust - 0.14 * windup;
        roll += tilt * thrust - 0.18 * windup;
    }
    let spread = if menu.perspective != crate::view::Perspective::Eyes {
        (0.21 + gait.spread) * (1. - swing)
    } else if item.is_none() {
        0.21 * (-pitch).clamp(0., 1.)
    } else {
        0.
    };
    tf.rotation = Quat::from_rotation_z(-spread)
        * Quat::from_rotation_y(inward)
        * Quat::from_rotation_x(-lift)
        * Quat::from_rotation_y(roll);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_appearance_rebinds_the_atlas_only_when_needed() {
        let mut app = App::new();
        let mut materials = Assets::<StandardMaterial>::default();
        let body = materials.add(StandardMaterial::default());
        app.insert_resource(Stage {
            body: body.clone(),
            image: default(),
            tools: default(),
            plain: default(),
            blocks: default(),
        })
        .insert_resource(materials)
        .init_resource::<Assets<Image>>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Session>()
        .init_resource::<Menu>()
        .add_systems(Update, refresh_skin);
        app.world_mut().spawn((Actor, Mesh3d::default()));
        let mut frame = |change: fn(&mut Menu)| {
            change(&mut app.world_mut().resource_mut::<Menu>());
            app.update();
            app.world()
                .resource::<Assets<StandardMaterial>>()
                .get(&body)
                .unwrap()
                .base_color_texture
                .as_ref()
                .unwrap()
                .id()
        };
        let human = frame(|m| m.page = Page::Editor);
        assert_eq!(frame(|m| m.angle += 0.3), human);
        let elf = frame(|m| m.preview.race = crate::avatar::Race::Elf);
        assert_ne!(elf, human);
        let bare = frame(|m| m.hide_outfit = true);
        assert_ne!(bare, elf);
        assert_ne!(frame(|m| m.preview.colors[2] = 2), bare);
    }
}
