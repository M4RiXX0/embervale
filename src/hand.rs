use crate::{
    TerrainMaterial,
    avatar::{Arm, Body, Look, Segment, item_mesh},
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
mod swing;
pub(crate) use swing::{Motion, pose, turn};
#[derive(Component)]
pub struct RightHand;
#[derive(Resource)]
pub struct Stage {
    pub image: Handle<Image>,
    body: Handle<StandardMaterial>,
    pub(crate) tools: [Handle<Mesh>; 10],
    pub(crate) plain: Handle<StandardMaterial>,
    blocks: Handle<StandardMaterial>,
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
                        Segment::Upper(side),
                        Mesh3d::default(),
                        MeshMaterial3d(body.clone()),
                        bevy::light::NotShadowCaster,
                    ));
                    arm.with_children(|elbow| {
                        let mut forearm = elbow.spawn((
                            Segment::Forearm(side),
                            Mesh3d::default(),
                            MeshMaterial3d(body.clone()),
                            bevy::light::NotShadowCaster,
                        ));
                        if side == Arm::Right {
                            forearm.with_child((
                                RightHand,
                                Transform::default(),
                                Visibility::Inherited,
                            ));
                        }
                    });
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
type AvatarParts<'a> = (&'a mut Mesh3d, Option<&'a Body>, Option<&'a Segment>);
type AvatarFilter = Or<(With<Actor>, With<Body>, With<Segment>)>;

pub type SkinKey = (Look, crate::game::Gear, Option<Block>, bool);
pub fn refresh_skin(
    session: Res<Session>,
    menu: Res<Menu>,
    stage: Res<Stage>,
    (mut images, mut mats): (ResMut<Assets<Image>>, ResMut<Assets<StandardMaterial>>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut parts: Query<AvatarParts<'_>, AvatarFilter>,
    mut last: Local<Option<SkinKey>>,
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
    let bag = if session.menu || editor {
        None
    } else {
        session.stats.pack.backpack()
    };
    let key = (look, armor, bag, session.menu);
    if *last == Some(key) {
        return;
    }
    let mut atlas = crate::avatar::SkinAtlas::new(look);
    for (mut mesh, body, arm) in &mut parts {
        let model = match (body, arm) {
            (None, None) => look.mesh(armor, bag, &mut atlas),
            _ if session.menu => continue,
            (Some(part), _) => look.body(armor, *part, bag, &mut atlas),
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
    hand: Single<Entity, With<RightHand>>,
    assets: (Res<Stage>, Res<Models>),
    mut held: Local<Option<(Block, bool)>>,
) {
    let item = (!session.menu).then(|| session.stats.in_hand()).flatten();
    if *held != item {
        *held = item;
        attach(&mut commands, *hand, item, &assets.0, &assets.1);
    }
}

pub(crate) fn attach(
    commands: &mut Commands,
    hand: Entity,
    held: Option<(Block, bool)>,
    stage: &Stage,
    models: &Models,
) {
    let mut root = commands.entity(hand);
    root.despawn_related::<Children>();
    let Some((item, basic)) = held else { return };
    let tool = item.tool_index().map(|i| i + 5 * usize::from(basic));
    let wrist = Quat::from_rotation_x(1.45) * Quat::from_rotation_y(std::f32::consts::PI);
    if let Some(i) = tool {
        let turn = if item == Block::Pickaxe { 0.48 } else { 0.16 };
        let rotation = wrist * Quat::from_rotation_y(turn) * Quat::from_rotation_z(0.92);
        // The icon contains the whole hilt. Scale about its grip so a
        // longer blade stays seated in the same hand.
        let scale = match item {
            Block::Sword => 1.32,
            Block::Dagger => 1.02,
            _ => 1.18,
        };
        let pivot = Vec3::new(-2.125, -2.125, 0.) * scale;
        root.with_child((
            Mesh3d(stage.tools[i].clone()),
            MeshMaterial3d(stage.plain.clone()),
            Transform::from_translation(wrist * Vec3::new(-0.74, 0.96, 0.) - rotation * pivot)
                .with_rotation(rotation)
                .with_scale(Vec3::splat(scale)),
            bevy::light::NotShadowCaster,
        ));
    } else if !item.placeable() {
        root.with_child((
            Mesh3d(models.0[item as usize].clone()),
            MeshMaterial3d(stage.plain.clone()),
            Transform::from_translation(wrist * Vec3::new(-1.5, 2.9, -0.6))
                .with_rotation(wrist * Quat::from_rotation_y(0.4)),
            bevy::light::NotShadowCaster,
        ));
    } else {
        let rot = wrist * Quat::from_rotation_y(0.55);
        root.with_child((
            Mesh3d(models.0[item as usize].clone()),
            MeshMaterial3d(stage.blocks.clone()),
            Transform {
                translation: wrist * Vec3::new(-3.1, 0.75, -0.55) - rot * Vec3::splat(1.35),
                rotation: rot,
                scale: Vec3::splat(2.7),
            },
            bevy::light::NotShadowCaster,
        ));
    }
}

type LocalArms = (
    Or<(With<RightHand>, With<Segment>)>,
    Without<crate::player::Player>,
);

pub fn animate(
    session: Res<Session>,
    (time, pulse, gait): (Res<Time>, Res<crate::fx::Pulse>, Res<crate::player::Gait>),
    (cursor, menu, lens): (
        Single<&CursorOptions>,
        Res<Menu>,
        Single<&crate::view::Lens>,
    ),
    mouse: Res<ButtonInput<MouseButton>>,
    mut motion: Local<Motion>,
    mut joints: Query<(&mut Transform, Option<&Segment>), LocalArms>,
    camera: Single<(&Transform, &crate::player::Player)>,
) {
    if session.menu || !session.present() {
        *motion = default();
        return;
    }
    let playing = !cursor.visible && !menu.wait_release && !session.paused;
    let item = session.stats.at(session.stats.selected);
    let dt = if session.paused {
        0.
    } else {
        time.delta_secs().min(0.06)
    };
    motion.advance(
        dt,
        item,
        session.encounter.strike.map(|a| a.phase),
        playing && session.mining.is_some(),
        playing && mouse.any_just_pressed([MouseButton::Left, MouseButton::Right]),
    );
    motion.recoil = pulse.recoil();
    motion.cast = if !session.stats.creative && session.encounter.magic.pulse > 0. {
        (session.encounter.magic.pulse / 0.6 * std::f32::consts::PI).sin()
    } else {
        0.
    };
    let (tf, player) = *camera;
    let look = Look {
        race: session.stats.race,
        ..menu.look
    };
    let first = lens.active == crate::view::Perspective::Eyes;
    let left = pose(Arm::Left, &gait, player, tf, &motion, first);
    let right = pose(Arm::Right, &gait, player, tf, &motion, first);
    for (mut transform, segment) in &mut joints {
        *transform = match segment {
            Some(part) if part.side() == Arm::Left => left.segment(*part, look),
            Some(part) => right.segment(*part, look),
            None => right.grip(),
        };
    }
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
