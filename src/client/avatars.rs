//! Remote characters use the same body meshes and pose math as the local
//! character, without inheriting first-person visibility rules.
use super::*;
use crate::{
    avatar::{Arm, Body, SkinAtlas},
    player::{Gait, part_pose},
};

#[derive(Component)]
pub struct Other {
    id: u64,
    look: Look,
    gear: crate::game::Gear,
    gait: Gait,
    pose: Transform,
    parts: Vec<(Entity, Body)>,
    arms: Vec<(Entity, Arm)>,
}
impl Other {
    fn matches(&self, a: &Avatar) -> bool {
        self.id == a.id && self.look == a.look && self.gear == a.gear
    }
}
#[allow(clippy::too_many_arguments)]
pub fn display(
    mut commands: Commands,
    client: Res<Client>,
    world: Res<World>,
    time: Res<Time>,
    mut steps: MessageWriter<crate::impact::Footfall>,
    eye: Single<&Transform, With<Player>>,
    mut others: Query<(Entity, &mut Other)>,
    mut transforms: Query<&mut Transform, Without<Player>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let avatars = &client.avatars;
    for (id, other) in &others {
        if !avatars.iter().any(|a| !a.fallen && other.matches(a)) {
            commands.entity(id).despawn();
        }
    }
    let dt = time.delta_secs().min(0.1);
    for a in avatars.iter().filter(|a| !a.fallen) {
        let mut d = a.eye - eye.translation;
        world.settings.cross(&mut d);
        let target =
            Transform::from_translation(eye.translation + d).with_rotation(a.player.rotation());
        if let Some((_, mut other)) = others.iter_mut().find(|(_, o)| o.matches(a)) {
            if other.pose.translation.distance_squared(target.translation) > 9. {
                other.pose = target;
            } else {
                let blend = 1. - (-24. * dt).exp();
                other.pose.translation = other.pose.translation.lerp(target.translation, blend);
                other.pose.rotation = other.pose.rotation.slerp(target.rotation, blend);
            }
            let pose = other.pose;
            other.gait.follow(&pose, &a.player, dt);
            other.gait.returning(a.returning);
            if d.length_squared() < 32. * 32.
                && let Some(step) = other.gait.footfall(&pose, &a.player)
            {
                steps.write(step);
            }
            for &(id, part) in &other.parts {
                if let Ok(mut tf) = transforms.get_mut(id) {
                    *tf = part_pose(part, a.look, &pose, &a.player, &other.gait);
                }
            }
            for &(id, side) in &other.arms {
                if let Ok(mut tf) = transforms.get_mut(id) {
                    tf.rotation = other.gait.arm(side, &a.player, a.action);
                }
            }
            continue;
        }
        let mut other = Other {
            id: a.id,
            look: a.look,
            gear: a.gear,
            gait: default(),
            pose: target,
            parts: default(),
            arms: default(),
        };
        let mut atlas = SkinAtlas::new(a.look);
        let mat = materials.add(StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Mask(0.5),
            ..default()
        });
        let root = commands
            .spawn((Transform::default(), Visibility::Inherited))
            .id();
        for part in [
            Body::Head,
            Body::Torso,
            Body::Thigh(-1),
            Body::Thigh(1),
            Body::Shin(-1),
            Body::Shin(1),
        ] {
            let mesh = a.look.body(a.gear, part, &mut atlas);
            let id = commands
                .spawn((
                    ChildOf(root),
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(mat.clone()),
                    part_pose(part, a.look, &target, &a.player, &other.gait),
                ))
                .id();
            other.parts.push((id, part));
            if part == Body::Torso {
                for side in [Arm::Left, Arm::Right] {
                    let mesh = a.look.arm(a.gear, side, &mut atlas);
                    let tr = Transform::from_translation(a.look.shoulder(side))
                        .with_rotation(other.gait.arm(side, &a.player, a.action));
                    let arm = commands
                        .spawn((
                            ChildOf(id),
                            Mesh3d(meshes.add(mesh)),
                            MeshMaterial3d(mat.clone()),
                            tr,
                        ))
                        .id();
                    other.arms.push((arm, side));
                }
            }
        }
        materials.get_mut(&mat).unwrap().base_color_texture = Some(images.add(atlas.image()));
        commands.entity(root).insert(other);
    }
}
