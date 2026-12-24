use crate::{
    controls::{CommandKey::*, Controls},
    game::Session,
    world::{MAX_Y, MIN_Y, World},
};
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*, window::CursorOptions};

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
    #[serde(default)]
    pub crouched: bool,
    #[serde(skip)]
    residual: Vec3,
}

impl Player {
    pub fn valid(&self) -> bool {
        let limits = if self.flying {
            -FAST_FLIGHT..=FAST_FLIGHT
        } else {
            -40.0..=8.0
        };
        self.yaw.is_finite() && self.pitch.abs() <= 1.54 && limits.contains(&self.velocity)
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

fn bounds(eye: Vec3, crouched: bool) -> (Vec3, Vec3) {
    (
        eye + Vec3::new(
            -HALF_WIDTH,
            -EYE + if crouched { DUCK } else { 0. },
            -HALF_WIDTH,
        ),
        eye + Vec3::new(HALF_WIDTH, BODY_HEIGHT - EYE, HALF_WIDTH),
    )
}

pub fn overlaps(eye: Vec3, block: IVec3, crouched: bool) -> bool {
    let (min, max) = bounds(eye, crouched);
    let b = block.as_vec3();
    min.x < b.x + 1.
        && max.x > b.x
        && min.y < b.y + 1.
        && max.y > b.y
        && min.z < b.z + 1.
        && max.z > b.z
}

pub fn collides(world: &World, eye: Vec3, crouched: bool) -> bool {
    let (min, max) = bounds(eye, crouched);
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

fn posture(world: &World, eye: &mut Vec3, state: &mut Player, duck: bool) {
    if state.crouched == duck {
        return;
    }
    let next = *eye + Vec3::Y * if duck { -DUCK } else { DUCK };
    if next.y <= MAX_Y as f32 + 4. && !collides(world, next, duck) {
        *eye = next;
        state.crouched = duck;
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
    if session.stats.creative && controls.tap(&keys, Fly) {
        state.flying = !state.flying;
        state.velocity = 0.;
    }
    let dt = time.delta_secs().min(0.05);
    let down = |action| controls.down(&keys, action);
    let duck = down(Crouch) && !state.flying;
    posture(&world, &mut transform.translation, state, duck);
    let axis = |a, b| f32::from(down(a)) - f32::from(down(b));
    let mut wish =
        Quat::from_rotation_y(state.yaw) * Vec3::new(axis(Right, Left), 0., axis(Back, Forward));
    if !state.flying && controls.tap(&keys, Jump) && state.grounded {
        state.velocity = 8.;
        state.grounded = false;
    }
    let boost = session.stats.sprint(
        down(Sprint) && !state.crouched && (state.flying || wish != Vec3::ZERO),
        dt,
    );
    let speed = match (state.flying, boost) {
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
                && !collides(&world, next - Vec3::Y * 0.25, true);
            if next.y > MAX_Y as f32 + 4. || edge || collides(&world, next, state.crouched) {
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
        posture(&world, &mut eye, &mut player, true);
        assert!(player.crouched);
        assert!((bounds(eye, true).0.y - 1.3).abs() < 0.001);
        world.set(IVec3::new(0, 3, 0), Some(crate::world::Block::Stone));
        posture(&world, &mut eye, &mut player, false);
        assert!(player.crouched);
        world.set(IVec3::new(0, 3, 0), None);
        posture(&world, &mut eye, &mut player, false);
        assert!(!player.crouched);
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
        assert!(collides(&w, eye, false));
        w.settings.wrap = true;
        assert!(!collides(&w, eye, false));
        w.set(IVec3::new(-32, 99, 0), Some(crate::world::Block::Stone));
        assert!(collides(&w, eye, false));
    }
    #[test]
    fn player_cannot_place_block_inside_body() {
        assert!(overlaps(
            Vec3::new(0.5, 2.62, 0.5),
            IVec3::new(0, 1, 0),
            false
        ));
        assert!(!overlaps(
            Vec3::new(0.5, 2.62, 0.5),
            IVec3::new(2, 1, 0),
            false
        ));
    }
    #[test]
    fn standing_on_surface_is_not_penetration() {
        let mut world = World::default();
        world.set(IVec3::ZERO, Some(crate::world::Block::Stone));
        assert!(!collides(&world, Vec3::new(0.5, 1. + EYE, 0.5), false));
        assert!(collides(&world, Vec3::new(0.5, 0.95 + EYE, 0.5), false));
    }
}
