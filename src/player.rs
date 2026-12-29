use crate::{
    controls::{CommandKey::*, Controls},
    game::Session,
    world::{MAX_Y, MIN_Y, World},
};
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*, window::CursorOptions};

#[derive(Component)]
pub struct Shadow;

pub fn contact_shadow(
    camera: Single<(&Transform, &Player), Without<Shadow>>,
    mut shadow: Single<(&mut Transform, &mut Visibility), With<Shadow>>,
    world: Res<World>,
    session: Res<Session>,
    menu: Res<crate::menu::Menu>,
) {
    let (tf, player) = *camera;
    let (tr, vis) = &mut *shadow;
    let foot = player.feet(tf);
    let start = (foot - Vec3::Y * 0.06).floor().as_ivec3();
    let ground = (!session.menu && !menu.hide_hud)
        .then(|| {
            (0..=3)
                .map(|n| start - IVec3::Y * n)
                .find(|p| world.solid(*p))
        })
        .flatten();
    let Some(block) = ground else {
        vis.set_if_neq(Visibility::Hidden);
        return;
    };
    let y = block.y as f32 + 1.;
    let size = (1. - (foot.y - y) * 0.25).clamp(0.25, 1.);
    tr.translation = Vec3::new(foot.x, y + 0.006, foot.z);
    tr.scale = Vec3::new(size, 1., size);
    vis.set_if_neq(Visibility::Inherited);
}

const EYE: f32 = 1.62;
const BODY_HEIGHT: f32 = 1.8;
const DUCK: f32 = 0.4;
const HALF_WIDTH: f32 = 0.28;
const WALK: f32 = 4.5;
const SPRINT: f32 = 12.;
const FLIGHT: f32 = 16.;
const FAST_FLIGHT: f32 = 40.;

#[derive(Component, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Player {
    velocity: f32,
    grounded: bool,
    yaw: f32,
    pitch: f32,
    pub flying: bool,
    pub crouched: bool,
    rest: Rest,
    stature: f32,
    #[serde(skip)]
    residual: Vec3,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
enum Rest {
    #[default]
    None,
    Sitting,
    Lying,
}
impl Player {
    fn feet(&self, tf: &Transform) -> Vec3 {
        let forward = -(Quat::from_rotation_y(tf.rotation.to_euler(EulerRot::YXZ).0) * Vec3::Z);
        tf.translation
            - Vec3::Y * (EYE - self.lowering())
            - forward
                * if self.rest == Rest::None {
                    0.02 + 0.40 * (-tf.forward().y).clamp(0., 1.).powi(3)
                } else {
                    0.24
                }
    }
    pub fn swimming(&self, world: &World, eye: Vec3) -> bool {
        !self.flying && world.submerged(eye - Vec3::Y * (1.15 - self.stature))
    }
    pub fn lowering(&self) -> f32 {
        self.stature + self.pose_drop()
    }
    fn pose_drop(&self) -> f32 {
        match self.rest {
            Rest::Sitting => 0.78,
            Rest::Lying => 1.27,
            Rest::None if self.crouched => DUCK,
            _ => 0.,
        }
    }
    fn recovery(&self) -> f32 {
        match self.rest {
            Rest::Sitting => 1.25,
            Rest::Lying => 1.5,
            Rest::None if self.crouched => 1.1,
            _ => 1.,
        }
    }
    pub fn valid(&self) -> bool {
        let limits = if self.flying {
            -FAST_FLIGHT..=FAST_FLIGHT
        } else {
            -40.0..=8.0
        };
        (self.rest == Rest::None || (!self.flying && !self.crouched))
            && (-0.07..=0.26).contains(&self.stature)
            && self.yaw.is_finite()
            && self.pitch.abs() <= 1.54
            && limits.contains(&self.velocity)
    }
    pub fn rotation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.pitch)
    }
}

pub fn look(
    motion: Res<AccumulatedMouseMotion>,
    options: Single<&CursorOptions>,
    mut player: Single<(&mut Transform, &mut Player)>,
) {
    if options.visible {
        return;
    }
    let (transform, state) = &mut *player;
    state.yaw -= motion.delta.x * 0.0025;
    state.pitch = (state.pitch - motion.delta.y * 0.0025).clamp(-1.54, 1.54);
    transform.rotation = state.rotation();
}

fn bounds(eye: Vec3, lowering: f32) -> (Vec3, Vec3) {
    (
        eye + Vec3::new(-HALF_WIDTH, -EYE + lowering, -HALF_WIDTH),
        eye + Vec3::new(HALF_WIDTH, BODY_HEIGHT - EYE, HALF_WIDTH),
    )
}

pub fn overlaps(eye: Vec3, block: IVec3, lowering: f32) -> bool {
    let (min, max) = bounds(eye, lowering);
    let b = block.as_vec3();
    min.x < b.x + 1.
        && max.x > b.x
        && min.y < b.y + 1.
        && max.y > b.y
        && min.z < b.z + 1.
        && max.z > b.z
}

pub fn collides(world: &World, eye: Vec3, lowering: f32) -> bool {
    let (min, max) = bounds(eye, lowering);
    let min = (min + Vec3::splat(0.0001)).floor().as_ivec3();
    let max = (max - Vec3::splat(0.0001)).floor().as_ivec3();
    for x in min.x..=max.x {
        for y in min.y..=max.y {
            for z in min.z..=max.z {
                if world.settings.canonical(IVec3::new(x, y, z)).is_none()
                    || world.solid(IVec3::new(x, y, z))
                {
                    return true;
                }
            }
        }
    }
    false
}

// Carry rounding errors forward, so even very small inputs accumulate at ±65536.
fn advance(position: f32, amount: f32, residual: &mut f32) -> f32 {
    let intended = amount + *residual;
    let next = position + intended;
    *residual = intended - (next - position);
    next
}

fn posture(world: &World, eye: &mut Vec3, state: &mut Player, duck: bool, rest: Rest) {
    if state.crouched == duck && state.rest == rest {
        return;
    }
    let mut target = state.clone();
    target.rest = rest;
    target.crouched = duck;
    let next = *eye + Vec3::Y * (state.lowering() - target.lowering());
    if next.y <= MAX_Y as f32 + 4. && !collides(world, next, target.lowering()) {
        *eye = next;
        *state = target;
    }
}

pub fn movement(
    controls: Res<Controls>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    options: Single<&CursorOptions>,
    world: Res<World>,
    mut session: ResMut<Session>,
    mut player: Single<(&mut Transform, &mut Player)>,
) {
    let (transform, state) = &mut *player;
    if options.visible {
        return;
    }
    let look = crate::avatar::Look {
        race: session.stats.race,
        ..default()
    };
    let stature = (12. - look.legs()) * UNIT;
    if state.stature != stature {
        let next = transform.translation + Vec3::Y * (state.stature - stature);
        if !collides(&world, next, stature + state.pose_drop()) {
            transform.translation = next;
            state.stature = stature;
        }
    }
    if session.stats.creative && state.rest == Rest::None && controls.tap(&keys, Fly) {
        state.flying = !state.flying;
        state.velocity = 0.;
    }
    let dt = time.delta_secs().min(0.05);
    let down = |action| controls.down(&keys, action);
    let swimming = state.swimming(&world, transform.translation);
    let duck = down(Crouch) && !state.flying && !swimming;

    let axis = |a, b| f32::from(down(a)) - f32::from(down(b));
    let mut wish =
        Quat::from_rotation_y(state.yaw) * Vec3::new(axis(Right, Left), 0., axis(Back, Forward));
    let jump = controls.tap(&keys, Jump);
    let mut rest = state.rest;
    if swimming || state.flying || !state.grounded || duck || jump || wish != Vec3::ZERO {
        rest = Rest::None;
    } else {
        for (key, pose) in [(Sit, Rest::Sitting), (Lie, Rest::Lying)] {
            if controls.tap(&keys, key) {
                rest = if rest == pose { Rest::None } else { pose };
                break;
            }
        }
    }
    posture(&world, &mut transform.translation, state, duck, rest);
    if state.rest != Rest::None {
        wish = Vec3::ZERO;
    }
    if !swimming && !state.flying && jump && state.grounded && state.rest == Rest::None {
        state.velocity = 8.;
        state.grounded = false;
    }
    let boost = session.stats.sprint(
        down(Sprint) && !state.crouched && (state.flying || wish != Vec3::ZERO),
        dt,
        state.recovery(),
    );
    let speed = match (state.flying, boost) {
        (false, _) if swimming => {
            if boost {
                4.2
            } else {
                2.6
            }
        }
        (false, _) if state.crouched => 1.8,
        (false, false) => WALK,
        (false, true) => SPRINT,
        (true, false) => FLIGHT,
        (true, true) => FAST_FLIGHT,
    };
    wish = wish.normalize_or_zero() * speed;
    // Small substeps avoid tunnelling through voxels on slower frames.
    let steps = ((dt / 0.005).ceil() as usize).max(1);
    let step = dt / steps as f32;
    let vertical = speed * axis(Jump, Crouch);
    for _ in 0..steps {
        state.velocity = if state.flying {
            vertical
        } else if swimming {
            let surface = crate::world::SEA as f32 + 0.55 - state.stature;
            let target = if down(Jump) {
                8.
            } else if down(Crouch) {
                -3.4
            } else {
                ((surface - transform.translation.y) * 5.).clamp(-1.5, 2.4)
            };
            state.velocity.clamp(-4., 8.).lerp(target, step * 12.)
        } else {
            (state.velocity - 24. * step).max(-40.)
        };
        for (axis, amount) in [
            (0, wish.x * step),
            (2, wish.z * step),
            (1, state.velocity * step),
        ] {
            let mut next = transform.translation;
            if amount == 0. && (axis != 1 || state.flying) {
                continue;
            }
            next[axis] = advance(next[axis], amount, &mut state.residual[axis]);
            world.settings.cross(&mut next);
            let edge = axis != 1
                && state.crouched
                && state.grounded
                && !state.flying
                && !collides(&world, next - Vec3::Y * 0.25, state.lowering());
            if next.y > MAX_Y as f32 + 4. || edge || collides(&world, next, state.lowering()) {
                state.residual[axis] = 0.;
                if axis == 1 {
                    if !session.stats.creative && state.velocity < -13. {
                        session
                            .stats
                            .take_damage(((-state.velocity - 12.) * 0.8).ceil() as u8);
                    }
                    state.grounded = amount < 0.;
                    state.velocity = 0.;
                }
            } else {
                transform.translation = next;
                if axis == 1 {
                    state.grounded = false;
                }
            }
        }
    }
    if transform.translation.y < MIN_Y as f32 || session.stats.hp == 0 {
        transform.translation = world.spawn();
        **state = Player::default();
        transform.rotation = Quat::IDENTITY;
        session.stats.restore();
        session.encounter = crate::life::Encounter::fresh();
        session.notify("play.respawn");
    }
}

// Human eyes are at model row 12 + 14 - 0.65. Keep the human eye height.
const UNIT: f32 = EYE / 25.35;
#[derive(Component)]
pub struct Body(pub i8);
#[derive(Default)]
pub struct Gait {
    model: Option<(crate::avatar::Look, crate::game::Gear)>,
    previous: Option<Vec3>,
    phase: f32,
    amplitude: f32,
}
type OutsideAvatar = (Without<Body>, Without<crate::avatar::Arm>);
type ArmPose<'a> = (
    &'a mut Mesh3d,
    &'a mut Transform,
    &'a crate::avatar::Arm,
    Option<&'a mut crate::hand::RightArm>,
);
pub fn pose_body(
    camera: Single<(&Transform, &Player), OutsideAvatar>,
    mut arms: Query<ArmPose<'_>, Without<Body>>,
    time: Res<Time>,
    (session, menu): (Res<Session>, Res<crate::menu::Menu>),
    mut gait: Local<Gait>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut parts: Query<(&Body, &mut Mesh3d, &mut Transform, &mut Visibility)>,
) {
    let (tf, player) = *camera;
    let look = crate::avatar::Look {
        race: session.stats.race,
        ..menu.look
    };
    let gear = session.stats.gear;
    let distance = gait
        .previous
        .replace(tf.translation)
        .map_or(0., |p| p.xz().distance(tf.translation.xz()))
        .min(0.3);
    gait.phase = (gait.phase + distance * 3.6) % std::f32::consts::TAU;
    gait.amplitude += (if player.grounded && distance > 0.0001 {
        0.44
    } else {
        0.
    } - gait.amplitude)
        * 0.22;
    let facing =
        Quat::from_rotation_y(tf.rotation.to_euler(EulerRot::YXZ).0 + std::f32::consts::PI);
    let hip = look.legs() * UNIT;
    let forward = facing * Vec3::Z;
    let feet = player.feet(tf);
    let stride = gait.phase.sin() * gait.amplitude;
    for (mut mesh, mut tr, &side, right) in &mut arms {
        if session.menu {
            continue;
        }
        if gait.model != Some((look, gear)) {
            mesh.0 = meshes.add(look.arm(gear, side));
            tr.translation = look.shoulder(side);
        }
        if let Some(mut right) = right {
            right.stride = stride;
        } else {
            let breath = (time.elapsed_secs() * 1.7).sin();
            let spread = 0.21 + 0.014 * breath;
            let swing = -0.56 * stride - 0.12 + 0.022 * breath;
            tr.rotation = Quat::from_rotation_z(spread) * Quat::from_rotation_x(swing);
        }
    }
    for (part, mut mesh, mut tr, mut visibility) in &mut parts {
        visibility.set_if_neq(if session.menu || menu.hide_hud {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        if session.menu {
            continue;
        }
        if gait.model != Some((look, gear)) {
            mesh.0 = meshes.add(look.body(gear, part.0));
        }
        let leg = part.0 != 0;
        let (height, angle) = match player.rest {
            Rest::Lying => (0.2, -std::f32::consts::FRAC_PI_2),
            Rest::Sitting => (
                0.13,
                if leg {
                    -std::f32::consts::FRAC_PI_2
                } else {
                    0.
                },
            ),
            Rest::None => (
                (hip - player.pose_drop()).max(0.1),
                if leg { part.0 as f32 * stride } else { 0. },
            ),
        };

        let pivot =
            feet + Vec3::Y * height + forward * if player.rest == Rest::Lying { 1.05 } else { 0. };
        let stance = if leg && player.rest == Rest::None {
            0.085 * part.0 as f32
        } else {
            0.
        };
        tr.rotation = facing * Quat::from_rotation_z(stance) * Quat::from_rotation_x(angle);
        tr.scale = Vec3::splat(UNIT);
        if leg && player.crouched {
            tr.scale.y *= height / hip;
        }
        tr.translation = pivot - tr.rotation * (Vec3::Y * look.legs() * tr.scale.y);
    }
    if !session.menu {
        gait.model = Some((look, gear));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn move_frame(flying: bool, pressed: &[KeyCode], wall: bool) -> (Vec3, Player) {
        let mut app = App::new();
        app.init_resource::<Controls>();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(50));
        let mut keys = ButtonInput::default();
        for &key in pressed {
            keys.press(key);
        }
        let mut world = World::generate(123, default());
        if wall {
            world.set(IVec3::new(1, 99, 0), Some(crate::world::Block::Stone));
        }
        let start = Vec3::new(0.5, 100., 0.5);
        app.insert_resource(time)
            .insert_resource(keys)
            .insert_resource(world)
            .insert_resource(Session {
                stats: crate::game::Stats {
                    hp: 20,
                    creative: flying,
                    ..default()
                },
                ..default()
            })
            .add_systems(Update, movement);
        app.world_mut().spawn(CursorOptions {
            visible: false,
            ..default()
        });
        let id = app
            .world_mut()
            .spawn((
                Transform::from_translation(start),
                Player {
                    flying,
                    ..default()
                },
            ))
            .id();
        app.update();
        let entity = app.world().entity(id);
        (
            entity.get::<Transform>().unwrap().translation - start,
            entity.get::<Player>().unwrap().clone(),
        )
    }

    #[test]
    fn dive_float_and_climb_onto_shore() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::ShiftLeft);
        let mut world = World::generate(0, default());
        for x in -5..=0 {
            world.set(IVec3::new(x, -1, -31), Some(crate::world::Block::Sand));
        }
        app.init_resource::<Controls>()
            .insert_resource(time)
            .insert_resource(keys)
            .insert_resource(world)
            .insert_resource(Session {
                stats: crate::game::Stats {
                    hp: 20,
                    ..default()
                },
                ..default()
            })
            .add_systems(Update, movement);
        app.world_mut().spawn(CursorOptions {
            visible: false,
            ..default()
        });
        let id = app
            .world_mut()
            .spawn((Transform::from_xyz(-5.5, 0.55, -30.5), Player::default()))
            .id();
        let pos = |app: &App| {
            app.world()
                .entity(id)
                .get::<Transform>()
                .unwrap()
                .translation
        };
        for _ in 0..40 {
            app.update();
        }
        assert!(pos(&app).y < -0.5);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::ShiftLeft);
        for _ in 0..120 {
            app.update();
        }
        assert!((pos(&app).y - 0.55).abs() < 0.1);
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::Space);
        keys.press(KeyCode::KeyD);
        for _ in 0..40 {
            app.update();
        }
        assert!(
            pos(&app).x > -4.7 && pos(&app).y >= EYE - 0.01,
            "{:?}",
            pos(&app)
        );
    }

    #[test]
    fn crouch_stops_at_edge_until_released() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(50));
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::ShiftLeft);
        keys.press(KeyCode::KeyD);
        let mut world = World::default();
        world.set(IVec3::ZERO, Some(crate::world::Block::Stone));
        app.init_resource::<Controls>()
            .insert_resource(time)
            .insert_resource(keys)
            .insert_resource(world)
            .insert_resource(Session {
                stats: crate::game::Stats {
                    hp: 20,
                    ..default()
                },
                ..default()
            })
            .add_systems(Update, movement);
        app.world_mut().spawn(CursorOptions {
            visible: false,
            ..default()
        });
        let id = app
            .world_mut()
            .spawn((
                Transform::from_xyz(0.5, 1. + EYE, 0.5),
                Player {
                    grounded: true,
                    ..default()
                },
            ))
            .id();
        for _ in 0..20 {
            app.update();
        }
        let edge = app.world().get::<Transform>(id).unwrap().translation;
        assert!(edge.x > 1. && edge.x < 1. + HALF_WIDTH);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::ShiftLeft);
        for _ in 0..5 {
            app.update();
        }
        assert!(app.world().get::<Transform>(id).unwrap().translation.x > 2.);
    }
    #[test]
    fn crouch_keeps_feet_and_cannot_stand_inside_ceiling() {
        let mut world = World::default();
        let mut player = Player::default();
        let mut eye = Vec3::new(0.5, 1.3 + EYE, 0.5);
        posture(&world, &mut eye, &mut player, true, Rest::None);
        assert!(player.crouched);
        assert!((bounds(eye, DUCK).0.y - 1.3).abs() < 0.001);
        world.set(IVec3::new(0, 3, 0), Some(crate::world::Block::Stone));
        posture(&world, &mut eye, &mut player, false, Rest::None);
        assert!(player.crouched);
        world.set(IVec3::new(0, 3, 0), None);
        posture(&world, &mut eye, &mut player, false, Rest::None);
        assert!(!player.crouched);
    }
    #[test]
    fn resting_keeps_feet_fixed_and_respects_ceiling() {
        let mut world = World::default();
        let mut player = Player::default();
        let mut eye = Vec3::new(0.5, 1. + EYE, 0.5);
        for (duck, rest, factor) in [
            (false, Rest::None, 1.),
            (true, Rest::None, 1.1),
            (false, Rest::Sitting, 1.25),
            (false, Rest::Lying, 1.5),
        ] {
            posture(&world, &mut eye, &mut player, duck, rest);
            assert_eq!(player.recovery(), factor);
            assert!((bounds(eye, player.lowering()).0.y - 1.).abs() < 0.001);
        }
        world.set(IVec3::new(0, 2, 0), Some(crate::world::Block::Stone));
        posture(&world, &mut eye, &mut player, false, Rest::None);
        assert_eq!(player.rest, Rest::Lying);
    }
    #[test]
    fn sprint_and_flight_speeds() {
        use KeyCode::*;
        for (flying, keys, speed) in [
            (false, &[KeyD][..], 4.5),
            (false, &[KeyD, ControlLeft], 12.),
            (false, &[KeyD, ShiftLeft], 1.8),
            (true, &[KeyD], 16.),
            (true, &[KeyD, ControlRight], 40.),
        ] {
            let (delta, _) = move_frame(flying, keys, false);
            assert!((delta.x - speed * 0.05).abs() < 0.001);
        }
    }

    #[test]
    fn fast_vertical_flight_survives_save_validation() {
        for (key, dy) in [(KeyCode::Space, 2.), (KeyCode::ShiftRight, -2.)] {
            let (delta, player) = move_frame(true, &[KeyCode::ControlLeft, key], false);
            assert!((delta.y - dy).abs() < 0.001);
            let saved = ron::to_string(&player).unwrap();
            assert!(ron::from_str::<Player>(&saved).unwrap().valid());
        }
        assert!(
            !Player {
                velocity: FAST_FLIGHT,
                ..default()
            }
            .valid()
        );
    }

    #[test]
    fn fast_flight_stops_before_single_block_wall() {
        let (delta, _) = move_frame(true, &[KeyCode::KeyD, KeyCode::ControlLeft], true);
        assert!(delta.x > 0. && delta.x <= 0.5 - HALF_WIDTH);
    }
    #[test]
    fn small_steps_accumulate_far_from_origin() {
        let mut x = 65000.;
        let mut error = 0.;
        for _ in 0..1000 {
            x = advance(x, 0.001, &mut error);
        }
        assert_eq!(x, 65001.);
    }
    #[test]
    fn barrier_stops_body_but_loop_checks_opposite_side() {
        let mut w = World::generate(
            123,
            crate::world::Settings {
                radius: 32,
                wrap: false,
            },
        );
        let eye = Vec3::new(31.9, 100., 0.5);
        assert!(collides(&w, eye, 0.));
        w.settings.wrap = true;
        assert!(!collides(&w, eye, 0.));
        w.set(IVec3::new(-32, 99, 0), Some(crate::world::Block::Stone));
        assert!(collides(&w, eye, 0.));
    }
    #[test]
    fn player_cannot_place_block_inside_body() {
        assert!(overlaps(Vec3::new(0.5, 2.62, 0.5), IVec3::new(0, 1, 0), 0.));
        assert!(!overlaps(
            Vec3::new(0.5, 2.62, 0.5),
            IVec3::new(2, 1, 0),
            0.
        ));
    }
    #[test]
    fn standing_on_surface_is_not_penetration() {
        let mut world = World::default();
        world.set(IVec3::ZERO, Some(crate::world::Block::Stone));
        assert!(!collides(&world, Vec3::new(0.5, 1. + EYE, 0.5), 0.));
        assert!(collides(&world, Vec3::new(0.5, 0.95 + EYE, 0.5), 0.));
    }
}
