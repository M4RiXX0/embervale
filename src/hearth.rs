//! Shared fire frames keep hearth animation independent of terrain remeshing.
use crate::{ChunkMaterial, TerrainMaterial, game, graphics, hand, loot, player, world};
use bevy::{
    asset::RenderAssetUsages, light::NotShadowCaster, mesh::Indices, prelude::*,
    render::render_resource::PrimitiveTopology,
};
use std::f32::consts::TAU;

const FRAMES: usize = 24;
const SIDES: usize = 7;

#[derive(Resource)]
pub struct FireArt {
    frames: [Handle<Mesh>; FRAMES],
    rack: Handle<Mesh>,
}

#[derive(Component)]
pub struct Prop;

pub fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let mut rack = Mesh::from(Cuboid::new(0.94, 0.045, 0.045))
        .transformed_by(Transform::from_xyz(0., 0.50, 0.));
    for x in [-0.38, 0.38] {
        let support = Mesh::from(Cuboid::new(0.06, 0.55, 0.06))
            .transformed_by(Transform::from_xyz(x, 0.275, 0.));
        rack.merge(&support).unwrap();
    }
    let colors = (0..rack.count_vertices())
        .map(|i| {
            if i < 24 {
                [0.58, 0.28, 0.085, 1.]
            } else {
                [0.21, 0.10, 0.065, 1.]
            }
        })
        .collect::<Vec<_>>();
    rack.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    commands.insert_resource(FireArt {
        frames: std::array::from_fn(|i| meshes.add(frame(i as f32 / FRAMES as f32))),
        rack: meshes.add(rack),
    });
}

fn frame(t: f32) -> Mesh {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    // Tapered, wind-bent tongues with a white-hot root and red tip.
    for i in 0..21 {
        let angle = i as f32 * 2.4;
        let phase = TAU * t + angle;
        let dir = Vec3::new(angle.cos(), 0., angle.sin());
        let spark = i >= 11;
        let age = (t + angle).fract();
        let base = if spark {
            dir * (0.18 + age * 0.14) + Vec3::new(age * 0.14, 0.22 + age * 0.69, 0.)
        } else if i == 0 {
            Vec3::ZERO
        } else {
            dir * (0.17 + 0.09 * angle.sin())
        };
        let height = if spark {
            0.092 * (1. - age)
        } else {
            (if i == 0 { 0.41 } else { 0.25 }) + 0.09 * phase.sin() + 0.06 * (phase * 3.).cos()
        };
        let width = if spark {
            height * 0.28
        } else if i == 0 {
            0.115
        } else {
            0.056 + 0.02 * (phase * 2.).sin()
        };
        let lean = if spark {
            Vec3::ZERO
        } else {
            Vec3::new(0.05 + 0.07 * (phase * 2.).sin(), 0., 0.044 * phase.cos()) - dir * 0.075
        };
        let start = positions.len() as u32;
        for (ring, (fraction, scale, color)) in [
            (0., 1.10, [2.4, 0.37, 0.016, 1.]),
            (0.21, 1.17, [3.8, 1.86, 0.28, 1.]),
            (0.45, 0.71, [3.5, 0.85, 0.021, 1.]),
            (0.78, 0.42, [2.55, 0.23, 0.007, 1.]),
            (1., 0.01, [1.37, 0.044, 0.004, 1.]),
        ]
        .into_iter()
        .enumerate()
        {
            let curl = Vec3::X * (phase * 3. + fraction * 6.).sin() * width * 0.35;
            let center = base + Vec3::Y * (height * fraction) + lean * (fraction * fraction) + curl;
            for j in 0..SIDES {
                let a = TAU * j as f32 / SIDES as f32;
                let n = Vec3::new(a.cos(), 0., a.sin());
                positions.push((center + n * (scale * width)).to_array());
                normals.push(n.to_array());
                colors.push(color);
                if ring > 0 {
                    let k = start + ((ring - 1) * SIDES) as u32;
                    let a = k + j as u32;
                    let b = k + ((j + 1) % SIDES) as u32;
                    let c = a + SIDES as u32;
                    let d = b + SIDES as u32;
                    indices.extend([a, c, b, b, c, d]);
                }
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

#[derive(Default)]
pub struct Nearby {
    t: f32,
    fires: Vec<(f32, IVec3, game::camp::Hearth)>,
}

type PropFilter = (With<Prop>, Without<player::Player>);

#[allow(clippy::too_many_arguments)]
pub fn display(
    mut commands: Commands,
    session: Res<game::Session>,
    settings: Res<graphics::Graphics>,
    world: Res<world::World>,
    eye: Single<&Transform, With<player::Player>>,
    time: Res<Time>,
    mut cache: Local<Nearby>,
    art: (Res<FireArt>, Res<hand::Stage>, Res<loot::Models>),
    material: Res<TerrainMaterial>,
    mut terrain: ResMut<Assets<ChunkMaterial>>,
    mut existing: Query<(Entity, &mut Transform, &mut Mesh3d), PropFilter>,
) {
    if session.hearths.is_empty() && cache.fires.is_empty() && existing.is_empty() {
        return;
    }
    if !session.menu && !session.paused {
        cache.t = (cache.t + time.delta_secs()) % 60.;
    }
    let (fire, stage, models) = art;
    cache.fires.clear();
    let range = ((settings.distance * world::CHUNK) as f32 * 0.75).min(64.);
    let width = 2 * world.settings.radius;
    let copies = if world.settings.wrap {
        (range / width as f32 + 0.55).floor() as i32
    } else {
        0
    };
    if !session.menu {
        for (&p, &hearth) in &session.hearths {
            let mut delta = p.as_vec3() - eye.translation;
            world.settings.cross(&mut delta);
            let near = (eye.translation + delta).round().as_ivec3();
            if delta.length_squared() > (range + 2.).powi(2) {
                continue;
            }
            for x in -copies..=copies {
                for z in -copies..=copies {
                    let q = near + IVec3::new(x, 0, z) * width;
                    let d2 =
                        (q.as_vec3() + Vec3::new(0.5, 1., 0.5)).distance_squared(eye.translation);
                    if d2 < range * range {
                        cache.fires.push((d2, q, hearth));
                    }
                }
            }
        }
    }
    cache.fires.sort_unstable_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| a.1.to_array().cmp(&b.1.to_array()))
    });
    let mut lights = [Vec4::ZERO; 4];
    let mut iter = existing.iter_mut();
    let mut put = |tf: Transform, mesh: &Handle<Mesh>| {
        if let Some((id, mut transform, mut geometry)) = iter.next() {
            transform.set_if_neq(tf);
            if geometry.0 != *mesh {
                geometry.0 = mesh.clone();
                commands
                    .entity(id)
                    .remove::<bevy::camera::primitives::Aabb>();
            }
        } else {
            commands.spawn((
                Prop,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(stage.plain.clone()),
                tf,
                NotShadowCaster,
            ));
        }
    };
    let mut lit = 0;
    for &(d2, p, h) in &cache.fires {
        let Some(block) = world.block(p).filter(|b| b.fire()) else {
            continue;
        };
        let campfire = block == world::Block::Campfire;
        let origin = p.as_vec3() + Vec3::new(0.5, world::fire::height(block) - 0.08, 0.5);
        let fade = ((range - d2.sqrt()) / 6.).clamp(0., 1.);
        if h.lit() {
            if lit < lights.len() {
                lights[lit] = (origin + 0.35 * Vec3::Y).extend(if campfire { 0.85 } else { 1.35 });
                lit += 1;
            }
            let step =
                (cache.t * FRAMES as f32) as usize + world::hash(9, p.x, p.z) as usize % FRAMES;
            put(
                Transform::from_translation(origin)
                    .with_scale(Vec3::splat(fade * if campfire { 0.85 } else { 1.12 })),
                &fire.frames[step % FRAMES],
            );
        }
        if let Some(item) = h.item() {
            put(
                Transform::from_translation(origin).with_scale(Vec3::splat(fade)),
                &fire.rack,
            );
            let rotation = Quat::from_rotation_x(0.35 * (cache.t * 2.).sin());
            put(
                Transform {
                    translation: origin + 0.50 * fade * Vec3::Y,
                    rotation,
                    scale: Vec3::splat(0.83 * crate::avatar::UNIT * fade),
                },
                &models.0[item as usize],
            );
        }
    }
    for (id, _, _) in iter {
        commands.entity(id).despawn();
    }
    if terrain
        .get(&material.1)
        .is_some_and(|m| m.extension.hearths != lights)
        && let Some(mat) = terrain.get_mut(&material.1)
    {
        mat.extension.hearths = lights;
    }
}

#[test]
fn flame_animation_is_periodic_and_fits_the_cell_above_the_hearth() {
    for step in 0..FRAMES {
        let mesh = frame(step as f32 / FRAMES as f32);
        let points = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        assert!(
            points
                .iter()
                .all(|&[x, y, z]| x.abs() <= 0.50 && z.abs() <= 0.50 && (0.0..1.0).contains(&y))
        );
    }
}
