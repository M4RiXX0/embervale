//! Remote characters use the same body meshes and pose math as the local
//! character, without inheriting first-person visibility rules.
use super::*;
use crate::{
    avatar::{Arm, Body, Segment, SkinAtlas},
    hand::{self, Motion, Stage},
    loot::Models,
    player::{Gait, part_pose},
};

#[derive(Component)]
pub struct Other {
    id: u64,
    look: Look,
    gear: crate::game::Gear,
    backpack: Option<crate::Block>,
    gait: Gait,
    pose: Transform,
    parts: Vec<(Entity, Body)>,
    arms: Vec<(Entity, Segment)>,
    hand: Entity,
    held: Option<(crate::Block, bool)>,
    motion: Motion,
}
impl Other {
    fn matches(&self, a: &Avatar) -> bool {
        self.id == a.id && self.look == a.look && self.gear == a.gear && self.backpack == a.backpack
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
    (stage, models): (Res<Stage>, Res<Models>),
) {
    let avatars = &client.avatars;
    for (id, other) in &others {
        if !avatars.iter().any(|a| !a.fallen && other.matches(a)) {
            commands.entity(id).despawn();
        }
    }
    let dt = time.delta_secs().min(0.1);
    for a in avatars.iter().filter(|a| !a.fallen) {
        let d = world.settings.delta(eye.translation, a.eye);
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
            let item = a.held.map(|(b, _)| b);
            other.gait.twist = hand::turn(item, a.strike);
            other.motion.advance(dt, item, a.strike, a.mining, false);
            if other.held != a.held {
                hand::attach(&mut commands, other.hand, a.held, &stage, &models);
                other.held = a.held;
            }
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
            let left = hand::pose(
                Arm::Left,
                &other.gait,
                &a.player,
                &pose,
                &other.motion,
                false,
            );
            let right = hand::pose(
                Arm::Right,
                &other.gait,
                &a.player,
                &pose,
                &other.motion,
                false,
            );
            for &(id, part) in &other.arms {
                if let Ok(mut tf) = transforms.get_mut(id) {
                    let arm = if part.side() == Arm::Left {
                        &left
                    } else {
                        &right
                    };
                    *tf = arm.segment(part, a.look);
                }
            }
            if let Ok(mut grip) = transforms.get_mut(other.hand) {
                *grip = right.grip();
            }
            continue;
        }
        let mut other = Other {
            id: a.id,
            look: a.look,
            gear: a.gear,
            backpack: a.backpack,
            gait: default(),
            pose: target,
            parts: default(),
            arms: default(),
            hand: Entity::PLACEHOLDER,
            held: a.held,
            motion: Motion::default(),
        };
        other.motion.item = a.held.map(|(b, _)| b);
        other
            .motion
            .advance(0., other.motion.item, a.strike, a.mining, false);
        other.gait.twist = hand::turn(other.motion.item, a.strike);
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
            let mesh = a.look.body(a.gear, part, a.backpack, &mut atlas);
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
                    let pose =
                        hand::pose(side, &other.gait, &a.player, &target, &other.motion, false);
                    let mut parent = id;
                    for segment in [Segment::Upper(side), Segment::Forearm(side)] {
                        let mesh = a.look.arm(a.gear, segment, &mut atlas);
                        parent = commands
                            .spawn((
                                ChildOf(parent),
                                Mesh3d(meshes.add(mesh)),
                                MeshMaterial3d(mat.clone()),
                                pose.segment(segment, a.look),
                            ))
                            .id();
                        other.arms.push((parent, segment));
                    }
                    if side == Arm::Right {
                        other.hand = commands
                            .spawn((ChildOf(parent), pose.grip(), Visibility::Inherited))
                            .id();
                        hand::attach(&mut commands, other.hand, a.held, &stage, &models);
                    }
                }
            }
        }
        materials.get_mut(&mat).unwrap().base_color_texture = Some(images.add(atlas.image()));
        commands.entity(root).insert(other);
    }
}
