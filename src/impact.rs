use crate::{TerrainMaterial, game::Session, loot::Models, target::Aim, world::Block};
use bevy::{light::NotShadowCaster, prelude::*, window::CursorOptions};

#[derive(Resource)]
pub struct Cracks([Handle<StandardMaterial>; 6]);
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
    art: (Res<Cracks>, Res<Models>, Res<TerrainMaterial>),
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
    tf.translation = pos.as_vec3() + Vec3::splat(0.5);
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
