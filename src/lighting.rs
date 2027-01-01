pub mod shadows;

use crate::graphics::Graphics;
use bevy::{
    camera::Exposure,
    core_pipeline::tonemapping::Tonemapping,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, SunDisk, light_consts::lux},
    prelude::*,
    render::view::Hdr,
};

use std::f64::consts::{PI, TAU};

/// One second of play advances the sky by one in-game minute.
const DAY_SECONDS: f64 = 24. * 60.;
const DAWN_HOUR: f64 = 7.;

#[derive(Resource, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SolarTime {
    angle: f64,
    moving: bool,
}
impl SolarTime {
    pub fn valid(&self) -> bool {
        (0.0..TAU).contains(&self.angle)
    }

    pub fn running() -> Self {
        Self {
            moving: true,
            ..default()
        }
    }

    pub(crate) fn at(hour: f64) -> Self {
        Self {
            angle: Self::phase((hour - 6.) / 24. * TAU),
            moving: false,
        }
    }

    fn phase(angle: f64) -> f64 {
        // A tiny negative input can round to exactly one revolution.
        let a = angle.rem_euclid(TAU);
        if a >= TAU { 0. } else { a }
    }

    fn advance(&mut self, dt: f64, manual: f64) {
        let speed = if self.moving { TAU / DAY_SECONDS } else { 0. };
        self.angle = Self::phase(self.angle + (speed + manual * 0.4) * dt);
    }

    pub fn minutes(&self) -> u16 {
        ((self.angle * 1440. / TAU + 360. + 1e-8).floor() as u16) % 1440
    }

    pub fn moving(&self) -> bool {
        self.moving
    }

    pub fn night(&self) -> bool {
        self.angle >= PI
    }

    pub fn until_morning(&self) -> Option<f32> {
        self.night()
            .then(|| ((TAU + Self::at(DAWN_HOUR).angle - self.angle) * (DAY_SECONDS / TAU)) as f32)
    }

    pub fn wake(&mut self) {
        self.angle = Self::at(DAWN_HOUR).angle;
    }

    /// The primary light is always above the horizon. Only the sign and
    /// reference illuminance are static material data, never the moving angle.
    pub fn orbit(&self) -> Vec2 {
        Vec2::new(if self.night() { -1. } else { 1. }, lux::RAW_SUNLIGHT)
    }
}

impl Default for SolarTime {
    fn default() -> Self {
        Self {
            angle: 0.65,
            moving: false,
        }
    }
}

// This axis is perpendicular to the entire orbit. World up would flip
// the shadow basis by half a turn as the light passed through the zenith.
fn body_transform(direction: Vec3) -> Transform {
    let north = Vec3::new(1., 0., 0.45).normalize();
    Transform::from_translation(direction).looking_at(Vec3::ZERO, north)
}

fn sun_direction(angle: f32) -> Vec3 {
    Vec3::new(angle.cos() * 0.45, angle.sin(), -angle.cos()).normalize()
}

#[derive(Asset, bevy::render::render_resource::AsBindGroup, Reflect, Debug, Clone)]
pub struct SkyMaterial {
    #[uniform(107)]
    pub orbit: Vec2,
    #[uniform(105)]
    pub sky_style: Vec4,
    #[uniform(102)]
    pub cloud_settings: Vec4,
    #[texture(103, dimension = "3d")]
    #[sampler(104)]
    pub volume: Handle<Image>,
}
impl Material for SkyMaterial {
    // A fully opaque result queued first in the transparent pass lets the
    // terrain depth buffer reject hidden sky rays before the fragment shader.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn depth_bias(&self) -> f32 {
        // Sort before water, including the translated copies on torus seams.
        -4. * crate::world::MAX_RADIUS as f32
    }
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "shaders/sky.wgsl".into()
    }
}
#[derive(Resource)]
pub struct Dome(pub Handle<Mesh>, pub Handle<SkyMaterial>);
#[derive(Component)]
pub struct SkyShell;

pub fn setup(
    mut commands: Commands,
    volume: Res<crate::clouds::Volume>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<SkyMaterial>>,
    settings: Res<Graphics>,
) {
    let solar = crate::smoke::hour().map_or_else(SolarTime::default, SolarTime::at);
    commands.insert_resource(Dome(
        meshes.add(
            Mesh::from(Cuboid::from_length(1600.))
                .with_inverted_winding()
                .expect("indexed sky cube"),
        ),
        paints.add(SkyMaterial {
            orbit: solar.orbit(),
            sky_style: settings.sky_style(),
            cloud_settings: settings.cloud_params(),
            volume: volume.0.clone(),
        }),
    ));
    commands.insert_resource(solar);
    commands.insert_resource(DirectionalLightShadowMap {
        size: settings.shadow_size(),
    });
    commands.spawn((
        DirectionalLight {
            illuminance: lux::RAW_SUNLIGHT,
            shadows_enabled: true,
            shadow_depth_bias: 0.035,
            // Offset receivers by shadow texels to avoid self-shadow stripes on flat ground.
            shadow_normal_bias: 1.8,
            ..default()
        },
        // Deliberately enlarged from Earth's angular size to make testing easy.
        SunDisk {
            angular_size: 0.025,
            intensity: 1.,
        },
        cascades(*settings),
        body_transform(sun_direction(0.65)),
    ));
}
pub fn cascades(settings: Graphics) -> bevy::light::CascadeShadowConfig {
    // All fields of view get the requested reach. Reserve texels for the
    // foreground, then use logarithmically spaced, overlapping cascades.
    let reach = settings.shadow_reach();
    CascadeShadowConfigBuilder {
        num_cascades: if settings.quality { 4 } else { 3 },
        first_cascade_far_bound: (reach * 0.24).min(if settings.quality { 12. } else { 18. }),
        maximum_distance: reach,
        overlap_proportion: 0.18,
        ..default()
    }
    .build()
}

pub fn camera() -> impl Bundle {
    (
        Hdr,
        // Lift exposure slightly so the pixel art remains readable in tree shadows.
        Exposure {
            ev100: Exposure::SUNLIGHT.ev100 - 1.5,
        },
        Tonemapping::AcesFitted,
    )
}

pub fn update(
    controls: Res<crate::controls::Controls>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut solar: ResMut<SolarTime>,
    mut session: ResMut<crate::game::Session>,
) {
    use crate::controls::CommandKey::*;
    if controls.tap(&keys, Sun) {
        solar.moving = !solar.moving;
        session.notify(if solar.moving {
            "time.running"
        } else {
            "time.stopped"
        });
    }
    let manual = f64::from(controls.down(&keys, Later)) - f64::from(controls.down(&keys, Earlier));
    if solar.moving || manual != 0. {
        solar.advance(time.delta_secs_f64(), manual);
    }
}

// One shadow map set is shared by sun and moon. Direct illumination goes
// to zero as they swap at the horizon, so shadows cannot flip abruptly.
pub fn sync(
    solar: Res<SolarTime>,
    mut ambient: ResMut<AmbientLight>,
    mut light: Single<(&mut Transform, &mut DirectionalLight)>,
) {
    if !solar.is_changed() {
        return;
    }
    let sun = sun_direction(solar.angle as f32);
    let primary = sun * solar.orbit().x;
    let (tf, body) = &mut *light;
    **tf = body_transform(primary);
    let noon = ((sun.y + 0.18) / 0.52).clamp(0., 1.);
    let dawn = (primary.y / 0.18).clamp(0., 1.).powi(2);
    let day = noon * noon * (3. - 2. * noon);
    ambient.brightness = 2450. + 8550. * day;
    body.illuminance = lux::RAW_SUNLIGHT * dawn * if solar.night() { 0.17 } else { 1. };
    body.color = if solar.night() {
        Color::linear_rgb(0.42, 0.61, 1.)
    } else {
        Color::linear_rgb(1., 0.52 + 0.48 * day, 0.3 + 0.7 * day)
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn solar_clock_wraps_both_ways_and_does_not_move_when_paused() {
        for (h, m) in [
            (0., 0),
            (5.5, 330),
            (6., 360),
            (12., 720),
            (18., 1080),
            (23.75, 1425),
        ] {
            let solar = SolarTime::at(h);
            assert!(solar.valid());
            assert_eq!(solar.minutes(), m);
            assert_eq!(solar.night(), !(6. ..18.).contains(&h));
            assert_eq!(solar.until_morning().is_some(), solar.night());
            let mut paused = solar.clone();
            paused.advance(98., 0.);
            assert_eq!(paused, solar);
            let mut live = solar.clone();
            live.moving = true;
            live.advance(DAY_SECONDS, 0.);
            assert_eq!(live.minutes(), m);
            live.advance(1., 0.);
            assert_eq!(live.minutes(), m + 1);
        }
        let mut time = SolarTime::at(6.);
        time.advance(0.01, -1.);
        assert!(time.night());
        time.advance(0.02, 1.);
        assert!(!time.night());
        for angle in [f64::NAN, f64::INFINITY, TAU, -1.] {
            assert!(
                !SolarTime {
                    angle,
                    moving: false
                }
                .valid()
            );
        }
    }

    #[test]
    fn daylight_sync_hands_the_same_shadow_maps_to_the_moon() {
        let mut app = App::new();
        app.insert_resource(SolarTime::default())
            .init_resource::<AmbientLight>()
            .add_systems(Update, sync);
        let id = app
            .world_mut()
            .spawn((DirectionalLight::default(), Transform::default()))
            .id();
        for hour in [6., 12., 17.9999, 18., 18.0001, 23., 0., 5.9999] {
            let clock = SolarTime::at(hour);
            *app.world_mut().resource_mut::<SolarTime>() = clock.clone();
            app.update();
            let tf = app.world().get::<Transform>(id).unwrap();
            let light = app.world().get::<DirectionalLight>(id).unwrap();
            assert!(tf.rotation.is_finite());
            assert!(tf.back().y >= -0.00001);
            assert!(
                (tf.back().as_vec3() * clock.orbit().x).distance(sun_direction(clock.angle as f32))
                    < 0.0001
            );
            if (hour - 18.).abs() < 0.001 || (hour - 6.).abs() < 0.001 {
                assert!(light.illuminance < 0.01);
            }
        }
    }

    #[test]
    fn noon_does_not_invert_the_shadow_map() {
        let noon = std::f32::consts::FRAC_PI_2;
        let before = body_transform(sun_direction(noon - 0.0001));
        let after = body_transform(sun_direction(noon + 0.0001));
        assert!(before.right().dot(*after.right()) > 0.99999);
        assert!(before.up().dot(*after.up()) > 0.99999);
    }

    #[test]
    fn sun_and_light_share_a_direction_above_horizon() {
        for angle in [0.08, 0.65, 1.57, 3.06] {
            let direction = sun_direction(angle);
            assert!(direction.y > 0.);
            assert!((direction.length() - 1.).abs() < 0.0001);
            let transform = body_transform(direction);
            assert!(transform.forward().dot(-direction) > 0.9999);
        }
    }
}

#[test]
fn shadow_range_tracks_visible_terrain() {
    for quality in [true, false] {
        for distance in [2, 8, 16, 24] {
            for shadow_distance in [20, 80, 100] {
                let settings = Graphics {
                    quality,
                    distance,
                    shadow_distance,
                    fov: 100,
                    ..default()
                };
                let c = cascades(settings);
                assert_eq!(c.bounds.len(), if quality { 4 } else { 3 });
                assert!(c.bounds.windows(2).all(|p| p[0] < p[1]));
                assert!((*c.bounds.last().unwrap() - settings.shadow_reach()).abs() < 0.01);
                assert!(c.overlap_proportion > 0.);
            }
        }
    }
    assert_eq!(Graphics::default().shadow_reach(), 256.);
}
