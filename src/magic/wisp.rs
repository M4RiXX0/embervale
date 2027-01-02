//! A lantern is a world-space companion. The same transform drives the
//! emissive orb, lighting of regular meshes and the custom terrain shader.
use super::{Session, Spell, World};
use crate::{ChunkMaterial, TerrainMaterial, client::Client, player::Player};
use bevy::{light::NotShadowCaster, prelude::*};

pub const MAX_LIGHTS: usize = 8;
const INTENSITY: f32 = 24000.;

#[derive(Resource)]
pub struct Art {
    sphere: Handle<Mesh>,
    crystal: Handle<Mesh>,
    core: Handle<StandardMaterial>,
    halo: Handle<StandardMaterial>,
}
impl Art {
    pub(super) fn new(meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) -> Self {
        let color = Spell::Lantern.color();
        let core = mats.add(StandardMaterial {
            base_color: Color::srgb(1., 0.93, 0.61),
            emissive: LinearRgba::from(color) * 5.,
            unlit: true,
            ..default()
        });
        let halo = mats.add(StandardMaterial {
            base_color: color.with_alpha(0.18),
            alpha_mode: AlphaMode::Add,
            unlit: true,
            emissive: LinearRgba::from(color) * 0.45,
            ..default()
        });
        Self {
            sphere: meshes.add(Sphere::new(1.).mesh().ico(2).unwrap()),
            crystal: meshes.add(Cuboid::from_length(1.)),
            core,
            halo,
        }
    }
}

#[derive(Component)]
pub struct Wisp(Option<u64>);

fn orbit(world: &World, eye: Vec3, remaining: f32) -> Vec3 {
    let time = 45. - remaining;
    let a = time * 0.91;
    let mut desired = Vec3::new(
        -a.cos() * 0.79,
        0.22 + 0.12 * (time * 2.7).sin(),
        -a.sin() * 0.72 - 0.16,
    );
    // Keep the core off walls, even when the owner stands in a corner.
    for _ in 0..4 {
        let clearance = crate::view::clearance(world, eye, desired);
        if clearance > 0.36 {
            return eye + desired.clamp_length_max(clearance);
        }
        desired = Vec3::new(-desired.z, -0.10, desired.x);
    }
    eye + Vec3::Y * 0.16
}

fn pose(point: Vec3, t: f32) -> Transform {
    Transform::from_translation(point).with_rotation(Quat::from_euler(
        EulerRot::YXZ,
        t * 3.,
        0.28 * (t * 2.).cos(),
        t * 1.6,
    ))
}

#[allow(clippy::too_many_arguments)]
pub fn lanterns(
    mut commands: Commands,
    s: Res<Session>,
    world: Res<World>,
    client: Res<Client>,
    eye: Single<&Transform, With<Player>>,
    time: Res<Time>,
    art: Res<Art>,
    terrain: Res<TerrainMaterial>,
    mut materials: ResMut<Assets<ChunkMaterial>>,
    mut live: Query<(Entity, &Wisp, &mut Transform, &mut PointLight), Without<Player>>,
) {
    let owners = std::iter::once((None, eye.translation, s.encounter.magic.light, !s.present()))
        .chain(
            client
                .avatars
                .iter()
                .map(|a| (Some(a.id), a.eye, a.lantern, a.fallen)),
        )
        .filter(|&(_, _, seconds, fallen)| !s.menu && !fallen && seconds > 0.);
    for (entity, wisp, _, _) in &mut live {
        if !owners.clone().any(|(id, ..)| wisp.0 == id) {
            commands.entity(entity).despawn();
        }
    }
    let mut lights = [Vec4::ZERO; MAX_LIGHTS];
    for (slot, (id, at, seconds, _)) in lights.iter_mut().zip(owners) {
        let delta = world.settings.delta(eye.translation, at);
        let origin = eye.translation + delta;
        let target = orbit(&world, origin, seconds);
        let power = (seconds * 3.).min(1.) * (0.97 + 0.03 * (seconds * 5.).sin());
        if let Some((_, _, mut tf, mut light)) = live.iter_mut().find(|(_, w, ..)| w.0 == id) {
            // Dampen LAN snapshots without interpolating across a seam or a wall.
            let mut point = target;
            if tf.translation.distance_squared(target) < 2.25 {
                let smooth = tf
                    .translation
                    .lerp(target, 1. - (-20. * time.delta_secs()).exp());
                if !world.obstructed(origin, smooth - origin) {
                    point = smooth;
                }
            }
            *tf = pose(point, seconds);
            light.intensity = INTENSITY * power;
            *slot = point.extend(power);
        } else {
            *slot = target.extend(power);
            commands
                .spawn((
                    Wisp(id),
                    pose(target, seconds),
                    PointLight {
                        color: Spell::Lantern.color(),
                        intensity: INTENSITY * power,
                        range: 8.,
                        radius: 0.10,
                        shadows_enabled: false,
                        ..default()
                    },
                ))
                .with_children(|c| {
                    for (radius, mat) in
                        [(0.064, &art.core), (0.115, &art.halo), (0.155, &art.halo)]
                    {
                        c.spawn((
                            Mesh3d(art.sphere.clone()),
                            MeshMaterial3d(mat.clone()),
                            Transform::from_scale(Vec3::splat(radius)),
                            NotShadowCaster,
                        ));
                    }
                    for i in 0..4 {
                        let a = i as f32 * std::f32::consts::FRAC_PI_2;
                        let p = Vec3::new(0.154 * a.sin(), 0.059 * (2. * a).cos(), 0.154 * a.cos());
                        c.spawn((
                            Mesh3d(art.crystal.clone()),
                            MeshMaterial3d(art.core.clone()),
                            Transform::from_translation(p)
                                .with_scale(Vec3::splat(0.014 + 0.003 * i as f32)),
                            NotShadowCaster,
                        ));
                    }
                });
        }
    }
    if materials
        .get(&terrain.1)
        .is_some_and(|m| m.extension.lanterns != lights)
        && let Some(mat) = materials.get_mut(&terrain.1)
    {
        mat.extension.lanterns = lights;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wisp_follows_the_owner_and_avoids_voxels_along_the_orbit() {
        let mut world = World::default();
        let eye = Vec3::new(0.5, 50.5, 0.5);
        let p = orbit(&world, eye, 45.);
        assert!(p.x < 0.);
        assert!(orbit(&world, eye + Vec3::X * 4., 45.).distance(p + Vec3::X * 4.) < 0.00001);
        assert!(orbit(&world, eye, 42.).distance(p) > 1.);
        world.set(IVec3::new(-1, 50, 0), Some(crate::world::Block::Stone));
        for n in 0..450 {
            let at = orbit(&world, eye, n as f32 * 0.1);
            assert!(world.solid_at(at).is_none());
            assert!(!world.obstructed(eye, at - eye));
            assert!(at.distance(eye) < 1.2);
        }
    }
}
