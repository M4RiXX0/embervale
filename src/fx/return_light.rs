//! Two meshes and three draws per return. Gold markings counter-rotate
//! against the blue outer ring. The light stays at the arrival point.
use crate::{
    client::Client,
    game::{RETURN_TIME, Session},
    player::Player,
};
use bevy::{light::NotShadowCaster, prelude::*};

#[derive(Resource)]
pub struct LightArt {
    band: Handle<Mesh>,
    marks: Handle<Mesh>,
    teal: Handle<StandardMaterial>,
    gold: Handle<StandardMaterial>,
}
fn dial() -> Mesh {
    let mut mesh = Mesh::from(Annulus::new(0.78, 0.795));
    for n in 0..36 {
        let angle = std::f32::consts::TAU * n as f32 / 36.;
        let rotation = Quat::from_rotation_z(angle);
        let big = n % 3 == 0;
        let size = if big { 0.081 } else { 0.028 };
        let shape = Mesh::from(Rectangle::new(size, size)).transformed_by(Transform {
            translation: rotation * (Vec3::Y * 0.88),
            rotation: rotation * Quat::from_rotation_z(std::f32::consts::FRAC_PI_4),
            ..default()
        });
        mesh.merge(&shape).unwrap();
    }
    mesh
}
pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let light = |color: Color| StandardMaterial {
        base_color: color,
        unlit: true,
        alpha_mode: AlphaMode::Add,
        cull_mode: None,
        ..default()
    };
    commands.insert_resource(LightArt {
        band: meshes.add(Annulus::new(0.965, 1.)),
        marks: meshes.add(dial()),
        teal: mats.add(light(Color::linear_rgba(0.31, 1.9, 2.4, 0.76))),
        gold: mats.add(light(Color::linear_rgba(2.5, 1.6, 0.43, 0.9))),
    });
}

#[derive(Component)]
pub struct Halo {
    id: Option<u64>,
    base: Vec3,
    layer: usize,
}

#[allow(clippy::too_many_arguments)]
pub fn lights(
    mut commands: Commands,
    s: Res<Session>,
    world: Res<crate::world::World>,
    client: Res<Client>,
    art: Res<LightArt>,
    player: Single<(&Transform, &Player)>,
    mut live: Query<(Entity, &Halo, &mut Transform), Without<Player>>,
) {
    let (tf, p) = *player;
    let active = std::iter::once((None, s.returning, tf.translation, p))
        .chain(
            client
                .avatars
                .iter()
                .map(|a| (Some(a.id), a.returning, a.eye, &a.player)),
        )
        .filter(|(_, t, _, _)| !s.menu && *t > 0.);
    for (id, remaining, eye, pawn) in active.clone() {
        if live.iter().any(|(_, h, _)| h.id == id) {
            continue;
        }
        let origin = eye - Vec3::Y * (1.60 - pawn.lowering());
        for layer in 0..3 {
            commands.spawn((
                Halo {
                    id,
                    base: origin,
                    layer,
                },
                pose(layer, origin, remaining),
                Mesh3d(if layer == 1 {
                    art.marks.clone()
                } else {
                    art.band.clone()
                }),
                MeshMaterial3d(if layer == 1 {
                    art.gold.clone()
                } else {
                    art.teal.clone()
                }),
                NotShadowCaster,
            ));
        }
    }
    for (entity, h, mut transform) in &mut live {
        if let Some((_, remaining, _, _)) = active.clone().find(|(id, ..)| *id == h.id) {
            let mut relative = h.base - tf.translation;
            world.settings.cross(&mut relative);
            *transform = pose(h.layer, tf.translation + relative, remaining);
        } else {
            commands.entity(entity).despawn();
        }
    }
}
fn pose(layer: usize, base: Vec3, remaining: f32) -> Transform {
    let t = 1. - remaining / RETURN_TIME;
    let reach = (1. - (1. - t).powi(5)) * (1. - ((t - 0.66) / 0.34).max(0.).powi(2));
    let (radius, height, rot) = match layer {
        0 => (1.38, 0.035, 0.),
        1 => (1.38, 0.041, t * 1.72),
        _ => (0.87, 0.10 + t * 2.35, -t * 1.4),
    };
    Transform::from_translation(base + Vec3::Y * height)
        .with_rotation(
            Quat::from_rotation_y(rot) * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        )
        .with_scale(Vec3::splat((radius * reach).max(0.001)))
}
