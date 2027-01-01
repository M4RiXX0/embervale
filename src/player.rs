use crate::{
    avatar::{Body, UNIT},
    controls::{CommandKey::*, Controls},
    game::Session,
    world::{Hitbox, MAX_Y, MIN_Y, World},
};
#[cfg(test)]
use bevy::window::CursorOptions;
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};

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
    let mut ground: Option<f32> = None;
    if !session.menu
        && session.present()
        && (!menu.hide_hud || menu.perspective != crate::view::Perspective::Eyes)
    {
        for n in 0..=3 {
            world.solid_boxes(start - IVec3::Y * n, |shape| {
                if foot.xz().cmpge(shape.min.xz()).all()
                    && foot.xz().cmplt(shape.max.xz()).all()
                    && shape.max.y <= foot.y + 0.06
                {
                    ground = Some(ground.map_or(shape.max.y, |y| y.max(shape.max.y)));
                }
            });
            if ground.is_some() {
                break;
            }
        }
    }
    let Some(y) = ground else {
        vis.set_if_neq(Visibility::Hidden);
        return;
    };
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
const SPRINT: f32 = 7.;
const FLIGHT: f32 = 16.;
const FAST_FLIGHT: f32 = 40.;

#[derive(Component, Default, Clone, serde::Serialize, serde::Deserialize)]
#[require(Visibility)]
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
    #[serde(skip)]
    pub(crate) swim: Swim,
    #[serde(skip)]
    running: f32,
}

#[derive(Clone, Copy, Default, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Swim {
    drift: Vec2,
    phase: f32,
    blend: f32,
    splash: f32,
}

impl Swim {
    pub(crate) fn valid(self) -> bool {
        self.drift.length_squared() <= 4.21 * 4.21
            && (0.0..=std::f32::consts::TAU).contains(&self.phase)
            && (0.0..=1.).contains(&self.blend)
            && (0.0..=1.).contains(&self.splash)
    }

    fn steer(&mut self, target: Vec2, dt: f32) -> Vec2 {
        // Exponential drag gives the same glide at different frame rates.
        let rate = if target == Vec2::ZERO { 5.5 } else { 10. };
        let response = 1. - (-rate * dt).exp();
        let initial = self.drift;
        self.drift = initial.lerp(target, response);
        if self.drift.length_squared() < 0.0001 && target == Vec2::ZERO {
            self.drift = Vec2::ZERO;
        }
        // Mean speed over the frame, including the acceleration phase.
        target + (initial - target) * (response / (rate * dt).max(f32::EPSILON))
    }

    fn power(self) -> f32 {
        (self.drift.length() / 4.2).min(1.)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
enum Rest {
    #[default]
    None,
    Sitting,
    Lying,
}
impl Player {
    pub fn lying(&self) -> bool {
        self.grounded && self.rest == Rest::Lying
    }

    pub(crate) fn feet(&self, tf: &Transform) -> Vec3 {
        let forward = -(Quat::from_rotation_y(tf.rotation.to_euler(EulerRot::YXZ).0) * Vec3::Z);
        tf.translation
            - Vec3::Y * (EYE - self.lowering())
            - forward
                * if self.rest == Rest::None {
                    // Leave space around the reticle when the knees move forward.
                    let lean = if self.crouched { 0.43 } else { 0.29 };
                    0.02 + lean * (-tf.forward().y).clamp(0., 1.).powi(3)
                } else {
                    0.24
                }
    }
    pub fn swimming(&self, world: &World, eye: Vec3) -> bool {
        !self.flying && world.submerged(eye - Vec3::Y * (1.15 - self.stature))
    }
    pub(crate) fn wake(&self, eye: Vec3) -> Vec4 {
        let surface = (1. - (eye.y - crate::world::SEA as f32 - 0.4).abs()).max(0.);
        let strength = self.swim.blend * surface;
        if strength <= 0. {
            return Vec4::ZERO;
        }
        let v = self.swim.drift / 4.2;
        Vec4::new(
            v.x,
            v.y,
            self.swim.phase,
            strength * (0.25 + 0.75 * self.swim.power() + self.swim.splash),
        )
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
    pub(crate) fn turn(&mut self, delta: Vec2) {
        self.yaw = (self.yaw - delta.x * 0.0025) % std::f32::consts::TAU;
        self.pitch = (self.pitch - delta.y * 0.0025).clamp(-1.54, 1.54);
    }
    pub fn rotation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.pitch)
    }
}

pub fn look(
    motion: Res<AccumulatedMouseMotion>,
    mut player: Single<(&mut Transform, &mut Player)>,
) {
    let (transform, state) = &mut *player;
    state.turn(motion.delta);
    transform.rotation = state.rotation();
}

fn bounds(eye: Vec3, lowering: f32) -> (Vec3, Vec3) {
    (
        eye + Vec3::new(-HALF_WIDTH, -EYE + lowering, -HALF_WIDTH),
        eye + Vec3::new(HALF_WIDTH, BODY_HEIGHT - EYE, HALF_WIDTH),
    )
}

// Permit contact with a face without treating floating-point noise as overlap.
pub(crate) fn body_at(eye: Vec3, lowering: f32) -> Hitbox {
    let (min, max) = bounds(eye, lowering);
    let margin = Vec3::splat(0.0001);
    Hitbox {
        min: min + margin,
        max: max - margin,
    }
}

pub fn overlaps(eye: Vec3, block: IVec3, lowering: f32) -> bool {
    body_at(eye, lowering).overlaps(Hitbox::cube(block))
}

fn obstacles(world: &World, area: Hitbox, mut emit: impl FnMut(Hitbox)) {
    let lo = area.min.floor().as_ivec3();
    let hi = area.max.ceil().as_ivec3() - IVec3::ONE;
    for x in lo.x..=hi.x {
        for z in lo.z..=hi.z {
            let outside =
                !world.settings.wrap && world.settings.canonical(IVec3::new(x, 0, z)).is_none();
            for y in lo.y..=hi.y {
                let p = IVec3::new(x, y, z);
                if outside {
                    emit(Hitbox::cube(p));
                } else {
                    world.solid_boxes(p, &mut emit);
                }
            }
        }
    }
}

/// Keep the newcomer within sight of the original spawn. Prefer space
/// behind it so that their initial view faces other arrivals.
pub(crate) fn guest_spawn(world: &World, occupied: &[Vec3]) -> Vec3 {
    let origin = world.spawn();
    for (x, z) in [
        (0, 4),
        (1, 4),
        (-1, 4),
        (0, 3),
        (2, 3),
        (-2, 3),
        (0, 2),
        (2, 0),
        (-2, 0),
        (0, -3),
    ] {
        for dy in [0., 1., -1., 2., -2.] {
            let eye = origin + Vec3::new(x as f32, dy, z as f32);
            if occupied.iter().all(|p| p.distance_squared(eye) > 1.)
                && !collides(world, eye, 0.)
                && collides(world, eye - Vec3::Y * 0.1, 0.)
                && !world.submerged(eye - Vec3::Y)
                && !world.obstructed(eye, origin - eye)
            {
                return eye;
            }
        }
    }
    origin
}

/// Prefer the nearest open cell on the hearth's floor, then the adjacent
/// levels. Reject partial logs, leaf canopies, water and blocked headroom.
pub(crate) fn near_hearth(world: &World, hearth: IVec3) -> Option<Vec3> {
    for dy in [0, 1, -1] {
        for ring in [1i32, 2] {
            for z in -ring..=ring {
                for x in -ring..=ring {
                    if x.abs().max(z.abs()) != ring {
                        continue;
                    }
                    let Some(cell) = world.settings.canonical(hearth + IVec3::new(x, dy, z)) else {
                        continue;
                    };
                    let floor = cell - IVec3::Y;
                    let supported = world.block(floor).is_some_and(|b| {
                        b.solid()
                            && !b.leaf()
                            && !b.fallen()
                            && b != crate::Block::Hearth
                            && !world.shaped(floor, b)
                    });
                    let eye = cell.as_vec3() + Vec3::new(0.5, EYE + 0.03, 0.5);
                    if supported
                        && !world.submerged(cell.as_vec3() + 0.5)
                        && !collides(world, eye, 0.)
                    {
                        return Some(eye);
                    }
                }
            }
        }
    }
    None
}

pub fn collides(world: &World, eye: Vec3, lowering: f32) -> bool {
    let body = body_at(eye, lowering);
    let mut hit = false;
    obstacles(world, body, |shape| hit |= body.overlaps(shape));
    hit
}

fn stop_at_face(
    shapes: &[Hitbox],
    start: Vec3,
    next: &mut Vec3,
    axis: usize,
    lowering: f32,
) -> bool {
    let body = body_at(*next, lowering);
    let (min, max) = bounds(Vec3::ZERO, lowering);
    let forward = next[axis] > start[axis];
    let mut blocked = false;
    for &shape in shapes {
        if body.overlaps(shape) {
            blocked = true;
            next[axis] = if forward {
                (shape.min[axis] - max[axis]).clamp(start[axis], next[axis])
            } else {
                (shape.max[axis] - min[axis]).clamp(next[axis], start[axis])
            };
        }
    }
    blocked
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
    (controls, time): (Res<Controls>, Res<Time>),
    mut nearby: Local<Vec<Hitbox>>,
    keys: Res<ButtonInput<KeyCode>>,
    world: Res<World>,
    mut session: ResMut<Session>,
    mut player: Single<(&mut Transform, &mut Player)>,
) {
    let (transform, state) = &mut *player;
    let attacked = session.stats.hp == 0;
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
    let on_foot = !swimming && !state.flying;
    let running = state.run_speed(boost && on_foot, dt);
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
        (false, true) => running,
        (true, false) => FLIGHT,
        (true, true) => FAST_FLIGHT,
    };
    // Sprint + forward follows the view underwater. Explicit vertical controls
    // take priority, and releasing sprint restores the usual buoyancy.
    let directed =
        swimming && boost && down(Forward) && !down(Back) && !down(Jump) && !down(Crouch);
    if directed {
        let pitch = state.pitch;
        let forward = Quat::from_rotation_y(state.yaw) * Vec3::NEG_Z;
        wish += forward * (pitch.cos() - 1.) + Vec3::Y * pitch.sin();
    }
    wish = wish.normalize_or_zero() * speed;
    let dive_speed = wish.y;
    wish.y = 0.;
    if swimming {
        let drift = state.swim.steer(wish.xz(), dt);
        wish.x = drift.x;
        wish.z = drift.y;
        let entering = state.velocity < -5.;
        let swim = &mut state.swim;
        swim.blend = (swim.blend + dt * 5.).min(1.);
        swim.phase = (swim.phase + dt * (2.6 + 5.2 * swim.power())) % std::f32::consts::TAU;
        swim.splash = if entering {
            1.
        } else {
            (swim.splash - dt * 1.8).max(0.)
        };
    } else {
        state.swim.drift = Vec2::ZERO;
        state.swim.blend = (state.swim.blend - dt * 6.).max(0.);
        state.swim.splash = 0.;
    }
    // Small substeps avoid tunnelling through voxels on slower frames.
    let steps = ((dt / 0.005).ceil() as usize).max(1);
    let step = dt / steps as f32;
    let vertical = speed * axis(Jump, Crouch);
    // Fetch each voxel in this frame's swept volume once. Keep the unwrapped
    // coordinates through all substeps so the boxes agree across a world seam.
    let lowering = state.lowering();
    let (min, max) = bounds(transform.translation, lowering);
    let (down_speed, up_speed) = if state.flying {
        (vertical, vertical)
    } else if swimming {
        (-4.2, 8.)
    } else {
        (state.velocity.min(0.) - 24. * dt, state.velocity)
    };
    // Include residual movement at the largest world coordinates, plus the
    // support probe used to keep crouched players from walking off an edge.
    let pad = Vec3::splat(1. / 64.);
    let probe = if state.crouched { 0.25 } else { 0. };
    let area = Hitbox {
        min: min + (wish + Vec3::Y * down_speed).min(Vec3::ZERO) * dt - pad - Vec3::Y * probe,
        max: max + (wish + Vec3::Y * up_speed).max(Vec3::ZERO) * dt + pad,
    };
    nearby.clear();
    obstacles(&world, area, |shape| nearby.push(shape));
    for _ in 0..steps {
        state.velocity = if state.flying {
            vertical
        } else if swimming {
            let surface = crate::world::SEA as f32 + 0.55 - state.stature;
            let target = if down(Jump) {
                8.
            } else if down(Crouch) {
                -3.4
            } else if directed {
                dive_speed
            } else {
                ((surface - transform.translation.y) * 5.).clamp(-1.5, 2.4)
            };
            state.velocity.clamp(-4.2, 8.).lerp(target, step * 12.)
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
            let blocked = stop_at_face(&nearby, transform.translation, &mut next, axis, lowering);
            let edge = axis != 1
                && state.crouched
                && state.grounded
                && !state.flying
                && !nearby
                    .iter()
                    .any(|&shape| body_at(next - Vec3::Y * 0.25, lowering).overlaps(shape));
            let rejected = edge || next.y > MAX_Y as f32 + 4.;
            if !rejected {
                transform.translation = next;
            }
            if blocked || rejected {
                state.residual[axis] = 0.;
                if swimming && axis != 1 {
                    state.swim.drift[axis / 2] = 0.;
                }
                if axis == 1 {
                    if !session.stats.creative && state.velocity < -13. {
                        session.hit(((-state.velocity - 12.) * 0.8).ceil() as u8);
                    }
                    state.grounded = amount < 0.;
                    state.velocity = 0.;
                }
            } else if axis == 1 {
                state.grounded = false;
            }
        }
    }
    world.settings.cross(&mut transform.translation);
    if session.navigation.grave.is_some() {
        session
            .navigation
            .check_return(world.settings, transform.translation);
    }
    if transform.translation.y < MIN_Y as f32 || session.stats.hp == 0 {
        use crate::game::Death;
        session.death = Some(if transform.translation.y < MIN_Y as f32 {
            Death::Void
        } else if attacked {
            Death::Attack
        } else {
            Death::Fall
        });
        session.returning = 0.;
        session.mining = None;
        transform.translation = session
            .navigation
            .record_death(&world, transform.translation);
        **state = Player::default();
        transform.rotation = Quat::IDENTITY;
        session.stats.restore();
        // Wildlife is shared across all pawns. Only reset personal actions.
        session.encounter.strike = None;
        session.encounter.magic = default();
        session.message.clear();
    }
}

impl Player {
    /// Accelerate into a sprint for a fraction of a stride. Releasing the
    /// movement key still stops immediately. Integrate the ramp over dt.
    fn run_speed(&mut self, boost: bool, dt: f32) -> f32 {
        if !boost {
            self.running = 0.;
            return WALK;
        }
        let duration = 0.18;
        let before = self.running;
        self.running = (before + dt / duration).min(1.);
        let ramp = (self.running - before) * duration;
        let mean = 1. - (1. - (before + self.running) * 0.5) * ramp / dt.max(f32::EPSILON);
        WALK.lerp(SPRINT, mean)
    }
}

#[derive(Resource, Default)]
pub struct Gait {
    previous: Option<Vec3>,
    phase: f32,
    swing: Vec2,
    breath: f32,
    run: f32,
    landing: f32,
    bow: f32,
    pub(crate) spread: f32,
    falling_speed: f32,
    stride_buffer: Vec3,
    contact: bool,
    splash: bool,
}

impl Gait {
    /// Reassemble from a bowed stance. Blend back into locomotion as soon
    /// as the player moves, with no change to the physical capsule or reach.
    pub(crate) fn returning(&mut self, time: f32) {
        let weight = (1. - 2. * self.swing.length()).max(0.);
        let t = time / crate::game::RETURN_TIME;
        self.bow = 0.30 * t.powi(3) * weight;
        self.spread = (std::f32::consts::PI * t).sin().max(0.) * 0.75 * weight;
    }

    fn step(&mut self, local: Vec3, dt: f32, walking: bool, crouched: bool) {
        self.breath = (self.breath + dt * 1.7) % std::f32::consts::TAU;
        let delta = local.xz();
        let distance = delta.length();
        // Ignore teleports. Cap cadence at sprint speed so the feet stay readable.
        let moving = walking && distance > 0.0001 && distance <= SPRINT * dt + 0.02;
        let run = if moving {
            ((distance / dt.max(0.001) - WALK) / (SPRINT - WALK)).clamp(0., 1.)
        } else {
            0.
        };
        self.run = self.run.lerp(run, 1. - (-12. * dt).exp());
        let target = if moving {
            let cadence = if crouched {
                3.8
            } else {
                2.31_f32.lerp(1.82, run)
            };
            self.phase = (self.phase + (distance * cadence).min(dt * 14.)) % std::f32::consts::TAU;
            let reach = if crouched { 0.24 } else { 0.44 + run * 0.16 };
            delta / distance * reach
        } else {
            Vec2::ZERO
        };
        self.swing = self.swing.lerp(target, 1. - (-19. * dt).exp());
    }

    pub fn camera_offset(&self) -> (Vec3, f32) {
        let amount = self.swing.length().min(0.65);
        let contact = (2. * self.phase).cos();
        let lift = -contact - 0.20 * (4. * self.phase).cos();
        let side = self.phase.sin() * amount;
        (
            Vec3::new(
                side * 0.030,
                lift * amount * (0.043 + 0.013 * self.run) - self.landing * 0.063,
                0.,
            ),
            -side * (0.010 + 0.006 * self.run),
        )
    }

    fn sample(&mut self, local: Vec3, p: &Player, dt: f32) {
        let landed = p.grounded && self.falling_speed > 3.;
        let splash = p.swim.splash > 0.65 && self.falling_speed > 3.;
        if landed {
            self.landing = ((self.falling_speed - 3.) / 12.).clamp(0., 1.);
        } else {
            self.landing *= (-12. * dt).exp();
        }
        self.falling_speed = if p.flying || p.swim.blend > 0. {
            0.
        } else {
            -p.velocity
        };
        let side = self.phase.sin().is_sign_positive();
        self.step(
            local,
            dt,
            p.grounded && !p.flying && p.rest == Rest::None && p.swim.blend < 0.25,
            p.crouched,
        );
        self.splash = splash;
        self.contact = splash
            || (landed && self.landing >= 0.24)
            || (self.run > 0.36 && side != self.phase.sin().is_sign_positive());
    }

    pub(crate) fn footfall(&self, tf: &Transform, p: &Player) -> Option<crate::impact::Footfall> {
        if !self.contact || p.flying || p.crouched {
            return None;
        }
        let side = self.phase.sin().signum();
        let right = Quat::from_rotation_y(p.yaw) * Vec3::X;
        let drift = self.swing.x * right + self.swing.y * right.cross(Vec3::Y);
        Some(crate::impact::Footfall {
            position: p.feet(tf) + right * 0.15 * side,
            drift,
            wide: self.landing > 0.22 || self.splash,
            splash: self.splash,
        })
    }
}

/// One phase drives feet, arms and the camera. Never derive bob from keys.
pub fn gait(
    session: Res<Session>,
    world: Res<World>,
    time: Res<Time>,
    camera: Single<(&Transform, &Player)>,
    mut gait: ResMut<Gait>,
    mut steps: MessageWriter<crate::impact::Footfall>,
) {
    let (tf, player) = *camera;
    if session.menu || !session.present() {
        *gait = default();
        return;
    }
    let previous = gait
        .previous
        .replace(tf.translation)
        .unwrap_or(tf.translation);
    if session.paused {
        return;
    }
    let dt = time.delta_secs().min(0.1);
    let mut delta = tf.translation - previous;
    world.settings.cross(&mut delta);
    if session.remote {
        // A 20 Hz snapshot may cover several display frames.
        if player.flying || !player.grounded || delta.length_squared() > 2.25 {
            gait.stride_buffer = Vec3::ZERO;
        } else {
            gait.stride_buffer += delta.with_y(0.);
        }
        let speed = if session.stats.sprinting {
            SPRINT
        } else {
            WALK
        };
        delta = gait.stride_buffer.clamp_length_max(speed * dt);
        gait.stride_buffer -= delta;
    }
    let facing = Quat::from_rotation_y(player.yaw + std::f32::consts::PI);
    gait.sample(facing.inverse() * delta, player, dt);
    gait.returning(session.returning);
    if let Some(step) = gait.footfall(tf, player) {
        steps.write(step);
    }
}
type OutsideAvatar = (Without<Body>, Without<crate::avatar::Arm>);
type ArmPose<'a> = (
    &'a mut Transform,
    &'a crate::avatar::Arm,
    Option<&'a mut crate::hand::RightArm>,
);
pub fn pose_body(
    camera: Single<(&Transform, &Player), OutsideAvatar>,
    mut arms: Query<ArmPose<'_>, Without<Body>>,
    (session, menu, lens): (
        Res<Session>,
        Res<crate::menu::Menu>,
        Query<&crate::view::Lens>,
    ),
    gait: Res<Gait>,
    mut parts: Query<(&Body, &mut Transform, &mut Visibility)>,
) {
    let (tf, player) = *camera;
    let look = crate::avatar::Look {
        race: session.stats.race,
        ..menu.look
    };
    let swing = gait.swing * gait.phase.sin();
    let stride = swing.y;
    let lateral = swing.x * 0.22;
    let breath = gait.breath.sin();
    let swim = player.swim;
    let pull = swim.phase.sin();
    let reach = 0.17 + 0.42 * swim.power();
    let lean = swim.blend * (0.08 + 0.42 * swim.power());
    // Arm angles are relative to the leaning torso.
    let lift = 1.38 + lean + 0.30 * tf.rotation.to_euler(EulerRot::YXZ).1.min(0.);
    for (mut tr, &side, right) in &mut arms {
        if session.menu {
            continue;
        }
        tr.translation = look.shoulder(side);
        if let Some(mut right) = right {
            right.stride = stride;
            right.breath = breath;
            right.stroke = Vec3::new(
                swim.blend,
                lift + pull * reach,
                0.04 + 0.23 * swim.phase.cos(),
            );
        } else {
            let spread = 0.21 + 0.014 * breath - lateral + gait.spread;
            let swing = -0.56 * stride - 0.12 + 0.022 * breath;
            let relaxed = Quat::from_rotation_z(spread) * Quat::from_rotation_x(swing);
            let paddle = Quat::from_rotation_y(0.04 - 0.23 * swim.phase.cos())
                * Quat::from_rotation_x(-(lift - pull * reach));
            tr.rotation = relaxed.slerp(paddle, swim.blend);
        }
    }
    let first = lens
        .single()
        .ok()
        .is_none_or(|lens| lens.active == crate::view::Perspective::Eyes);
    for (part, mut tr, mut visibility) in &mut parts {
        visibility.set_if_neq(
            if session.menu
                || !session.present()
                || (first && (menu.hide_hud || *part == Body::Head))
            {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
        );
        if session.menu {
            continue;
        }
        *tr = part_pose(*part, look, tf, player, &gait);
    }
}

pub(crate) fn part_pose(
    part: Body,
    look: crate::avatar::Look,
    tf: &Transform,
    player: &Player,
    gait: &Gait,
) -> Transform {
    let facing =
        Quat::from_rotation_y(tf.rotation.to_euler(EulerRot::YXZ).0 + std::f32::consts::PI);
    let hip = look.legs() * UNIT;
    let forward = facing * Vec3::Z;
    let feet = player.feet(tf);
    let swing = gait.swing * gait.phase.sin();
    let stride = swing.y;
    let lateral = swing.x * 0.22;
    let swim = player.swim;
    let lean = swim.blend * (0.08 + 0.42 * swim.power());
    let side = match part {
        Body::Head | Body::Torso => 0.,
        Body::Thigh(side) | Body::Shin(side) => side as f32,
    };
    let (height, angle, stance, bend) = match player.rest {
        Rest::Lying => (0.2, -std::f32::consts::FRAC_PI_2, 0., 0.),
        Rest::Sitting => (0.13, -side.abs() * std::f32::consts::FRAC_PI_2, 0., 0.),
        Rest::None => {
            let height = (hip - player.pose_drop() - gait.bow).max(0.1);
            // Equal-length segments project to hip * cos(bend). Lift only
            // the recovering foot while the supporting leg stays extended.
            let recovery = (-side * gait.swing.y * gait.phase.cos()).max(0.);
            let bend =
                (height / hip).acos() + recovery * (0.55 + 0.23 * gait.run) + gait.landing * 0.26;
            (height, side * stride, side * (0.085 + lateral), bend)
        }
    };
    // Lean from the shoulders, keeping the head clear of the camera.
    let kick = side * (swim.phase * 2.).sin() * swim.blend;
    let angle = angle
        + lean
        + kick * 0.32
        + if side == 0. {
            gait.run * 0.12 + gait.bow
        } else {
            0.
        };
    let bend = bend + kick.max(0.) * 0.29;
    let pivot = feet
        + Vec3::Y * (height - gait.landing * 0.025)
        + forward
            * if player.rest == Rest::Lying {
                1.05
            } else {
                -0.61 * lean.sin()
            };
    let base = facing * Quat::from_rotation_z(stance) * Quat::from_rotation_x(angle);
    let mut tr = body_transform(part, pivot, base, hip, bend);
    if part == Body::Head {
        let pitch = tf.rotation.to_euler(EulerRot::YXZ).1;
        tr.rotation *= Quat::from_rotation_x((-0.75 * pitch - 0.6 * lean).clamp(-0.88, 0.82));
    }
    tr
}
impl Gait {
    pub(crate) fn follow(&mut self, tf: &Transform, p: &Player, dt: f32) {
        let previous = self
            .previous
            .replace(tf.translation)
            .unwrap_or(tf.translation);
        let facing = Quat::from_rotation_y(p.yaw + std::f32::consts::PI);
        let delta = tf.translation - previous;
        let stride = if delta.length_squared() > 2.25 {
            Vec3::ZERO
        } else {
            delta.with_y(0.).clamp_length_max(SPRINT * dt)
        };
        self.sample(facing.inverse() * stride, p, dt);
    }
    pub(crate) fn arm(&self, side: crate::avatar::Arm, p: &Player, action: f32) -> Quat {
        let d = side.side();
        let swing = self.swing.y * self.phase.sin();
        let reach = if d < 0. { action } else { 0. };
        let relaxed = Quat::from_rotation_z(d * (0.21 + 0.014 * self.breath.sin() + self.spread))
            * Quat::from_rotation_y(0.35 * reach)
            * Quat::from_rotation_x(-0.56 * d * swing - 0.12 - 1.65 * reach);
        let swim = p.swim;
        let lift = 1.38 + swim.blend * (0.08 + 0.42 * swim.power()) + 0.30 * p.pitch.min(0.);
        let pull = d * swim.phase.sin() * (0.17 + 0.42 * swim.power());
        let paddle = Quat::from_rotation_y(d * 0.04 - 0.23 * swim.phase.cos())
            * Quat::from_rotation_x(pull - lift);
        relaxed.slerp(paddle, swim.blend * (1. - reach))
    }
}

fn body_transform(part: Body, pivot: Vec3, base: Quat, hip: f32, bend: f32) -> Transform {
    let thigh = base * Quat::from_rotation_x(-bend);
    let half = Vec3::Y * (hip * 0.5);
    let (rotation, offset) = match part {
        Body::Head => (base, -(base * Vec3::Y) * (14. * UNIT)),
        Body::Torso => (base, base * (half * 2.)),
        Body::Thigh(_) => (thigh, thigh * (half * 2.)),
        Body::Shin(_) => {
            let shin = base * Quat::from_rotation_x(bend);
            (shin, thigh * half + shin * half)
        }
    };
    Transform::from_translation(pivot - offset)
        .with_rotation(rotation)
        .with_scale(Vec3::splat(UNIT))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crouch_keeps_knees_connected_and_boot_scale_constant() {
        for race in crate::avatar::Race::ALL {
            let leg = crate::avatar::Look { race, ..default() }.legs();
            let hip = leg * UNIT;
            let height = hip - DUCK;
            let joint = Vec3::Y * height;
            let bend = (height / hip).acos();
            let thigh = body_transform(Body::Thigh(1), joint, Quat::IDENTITY, hip, bend);
            let shin = body_transform(Body::Shin(1), joint, Quat::IDENTITY, hip, bend);
            let knee = Vec3::Y * (leg * 0.5);
            assert!(
                thigh
                    .transform_point(knee)
                    .abs_diff_eq(shin.transform_point(knee), 0.0001)
            );
            assert!(shin.translation.abs_diff_eq(Vec3::ZERO, 0.0001));
            assert_eq!(shin.scale, Vec3::splat(UNIT));
        }
    }

    #[test]
    fn sprint_accelerates_and_stops_without_sliding_at_any_frame_rate() {
        for fps in [20, 30, 60, 120, 144] {
            let mut player = Player::default();
            let dt = 1. / fps as f32;
            let mut distance = 0.;
            for step in 0..fps {
                let speed = player.run_speed(true, dt);
                assert!((WALK..=SPRINT).contains(&speed));
                if step == 0 {
                    assert!(speed < 5.);
                }
                distance += speed * dt;
            }
            assert!((distance - 6.775).abs() < 0.0001);
            assert_eq!(player.run_speed(false, dt), WALK);
            assert!(player.run_speed(true, dt) < 5.);
        }
    }
    #[test]
    fn gait_tracks_direction_and_settles_at_the_same_rate_across_frame_rates() {
        let simulate = |fps: i32, direction: Vec3| {
            let mut gait = Gait::default();
            let dt = 1. / fps as f32;
            for _ in 0..fps {
                gait.step(direction * WALK * dt, dt, true, false);
            }
            let swing = gait.swing * gait.phase.sin();
            for _ in 0..fps / 10 {
                gait.step(Vec3::ZERO, dt, true, false);
            }
            (swing, gait.swing)
        };
        let (forward, rest) = simulate(30, Vec3::Z);
        let (back, slow) = simulate(120, Vec3::NEG_Z);
        assert!(forward.y.abs() > 0.1 && forward.abs_diff_eq(-back, 0.0001));
        assert!(rest.length() < 0.1 && rest.abs_diff_eq(-slow, 0.0001));
        assert!(simulate(60, Vec3::X).0.abs_diff_eq(forward.yx(), 0.0001));
        let mut gait = Gait::default();
        gait.step(Vec3::Z * 5., 0.05, true, false);
        assert_eq!(gait.swing, Vec2::ZERO);
    }

    #[test]
    #[ignore = "manual release benchmark: movement over a fixed floor"]
    fn movement_benchmark() {
        let mut world = World::default();
        for x in -2..=2 {
            for z in -2..=2 {
                world.set(IVec3::new(x, 0, z), Some(crate::world::Block::Stone));
            }
        }
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyD);
        keys.press(KeyCode::KeyW);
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
        let start = Vec3::new(0.9, 1. + EYE, 0.1);
        let id = app
            .world_mut()
            .spawn((Transform::from_translation(start), Player::default()))
            .id();
        for _ in 0..7 {
            let t = std::time::Instant::now();
            for frame in 0..10000 {
                if frame % 20 == 0 {
                    app.world_mut()
                        .get_mut::<Transform>(id)
                        .unwrap()
                        .translation = start;
                }
                app.world_mut().run_schedule(Update);
            }
            let elapsed = t.elapsed().as_micros();
            let end = app.world().get::<Transform>(id).unwrap().translation;
            assert!((end.x - 1.91823).abs() < 0.001 && (end.y - start.y).abs() < 0.001);
            println!("movement_us {elapsed}");
        }
    }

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
    fn swim_glide_is_independent_of_frame_rate() {
        let travel = |fps| {
            let dt = 1. / fps as f32;
            let mut swim = Swim::default();
            let mut distance = 0.;
            for _ in 0..fps {
                distance += swim.steer(Vec2::X * 2.6, dt).x * dt;
            }
            let speed = swim.drift.x;
            let mut glide = 0.;
            for _ in 0..fps {
                glide += swim.steer(Vec2::ZERO, dt).x * dt;
            }
            assert!(speed > 2.59 && swim.drift.x < 0.02);
            assert!((0.4..0.5).contains(&glide));
            distance + glide
        };
        assert!((travel(30) - travel(144)).abs() < 0.0001);
    }

    #[test]
    fn swim_sprint_follows_pitch_and_jump_overrides_it() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyW);
        keys.press(KeyCode::ControlLeft);
        app.init_resource::<Controls>()
            .insert_resource(time)
            .insert_resource(keys)
            .insert_resource(World::generate(0, default()))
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
        let start = Vec3::new(-6., 0.55, -30.);
        let id = app
            .world_mut()
            .spawn((
                Transform::from_translation(start),
                Player {
                    pitch: -0.75,
                    ..default()
                },
            ))
            .id();
        for _ in 0..20 {
            app.update();
        }
        let pos = |app: &App| app.world().get::<Transform>(id).unwrap().translation;
        let deep = pos(&app);
        assert!(deep.y < 0. && deep.z < -30.5, "{deep:?}");
        let player = app.world().get::<Player>(id).unwrap();
        assert!(player.wake(start).w > 0. && player.wake(start).y < 0.);
        assert_eq!(player.wake(start - Vec3::Y * 2.), Vec4::ZERO);
        assert!(app.world().resource::<Session>().stats.sprinting);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Space);
        for _ in 0..10 {
            app.update();
        }
        assert!(pos(&app).y > deep.y);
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
            (
                false,
                &[KeyD, ControlLeft],
                WALK + (SPRINT - WALK) * 0.025 / 0.18,
            ),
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
        assert_eq!(0.5 + delta.x + HALF_WIDTH, 1., "delta={delta:?}");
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
    fn landing_and_placement_agree_on_top_of_a_log() {
        let mut world = World::default();
        for log in [crate::world::Block::FallenX, crate::world::Block::FallenZ] {
            world.set(IVec3::ZERO, Some(log));
            let start = Vec3::new(0.5, 0.75 + EYE, 0.5);
            let mut next = start - Vec3::Y * 0.2;
            let mut shapes = Vec::new();
            world.solid_boxes(IVec3::ZERO, |b| shapes.push(b));
            assert!(collides(&world, next, 0.));
            assert!(stop_at_face(&shapes, start, &mut next, 1, 0.));
            assert!((next.y - EYE - 0.66).abs() < 0.0001);
            assert!(!collides(&world, next, 0.));
            assert!(!body_at(next, 0.).overlaps(Hitbox::placed(IVec3::ZERO, log)));
            assert!(overlaps(next, IVec3::ZERO, 0.));
        }
    }

    #[test]
    fn standing_on_surface_is_not_penetration() {
        let mut world = World::default();
        world.set(IVec3::ZERO, Some(crate::world::Block::Stone));
        assert!(!collides(&world, Vec3::new(0.5, 1. + EYE, 0.5), 0.));
        assert!(collides(&world, Vec3::new(0.5, 0.95 + EYE, 0.5), 0.));
    }
}
