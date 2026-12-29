use crate::graphics::Graphics;
use bevy::{
    camera::Exposure,
    core_pipeline::tonemapping::Tonemapping,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, SunDisk, light_consts::lux},
    prelude::*,
    render::view::Hdr,
};

#[derive(Resource, Clone, serde::Serialize, serde::Deserialize)]
pub struct SolarTime {
    angle: f32,
    moving: bool,
}
impl SolarTime {
    pub fn valid(&self) -> bool {
        (0.08..=3.06).contains(&self.angle)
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

fn sun_direction(angle: f32) -> Vec3 {
    Vec3::new(angle.cos() * 0.45, angle.sin(), -angle.cos()).normalize()
}

#[derive(Asset, bevy::render::render_resource::AsBindGroup, Reflect, Debug, Clone)]
pub struct SkyPaint {
    #[uniform(100)]
    pub visuals: Vec4,
    #[uniform(101)]
    pub cloud_settings: Vec4,
}
impl bevy::pbr::MaterialExtension for SkyPaint {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "shaders/sky.wgsl".into()
    }
}
pub type SkyMaterial = bevy::pbr::ExtendedMaterial<StandardMaterial, SkyPaint>;
#[derive(Resource)]
pub struct Dome(pub Handle<Mesh>, pub Handle<SkyMaterial>);
#[derive(Component)]
pub struct SkyShell;

pub fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<SkyMaterial>>,
    settings: Res<Graphics>,
) {
    commands.insert_resource(Dome(
        meshes.add(Cuboid::from_length(1600.)),
        paints.add(SkyMaterial {
            base: StandardMaterial {
                unlit: true,
                cull_mode: Some(bevy::render::render_resource::Face::Front),
                base_color_texture: Some(assets.load("textures/environment/clouds.png")),
                ..default()
            },
            extension: SkyPaint {
                visuals: settings.shader_style.sky_params(settings.clouds),
                cloud_settings: Vec4::new(settings.cloud_coverage as f32 / 100.0, 1.0, 0.0, 0.0),
            },
        }),
    ));
    commands.insert_resource(SolarTime::default());
    commands.insert_resource(DirectionalLightShadowMap { size: 2048 });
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
        cascades(settings.quality, settings.distance, settings.fov),
        Transform::from_translation(sun_direction(0.65)).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
pub fn cascades(quality: bool, distance: i32, fov: i32) -> bevy::light::CascadeShadowConfig {
    // At wide angles a fixed depth makes the outer cascade cover nearly the
    // entire loaded world. Bound its vertical half-span in performance mode.
    let reach = if quality {
        100.
    } else {
        (48. / (0.5 * (fov as f32).to_radians()).tan()).min(72.)
    };
    CascadeShadowConfigBuilder {
        num_cascades: if quality { 4 } else { 2 },
        first_cascade_far_bound: if quality {
            12.
        } else {
            (reach * 0.25).max(12.)
        },
        maximum_distance: ((distance * crate::world::CHUNK) as f32).min(reach),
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
    mut sun: Single<&mut Transform, With<DirectionalLight>>,
) {
    use crate::controls::CommandKey::*;
    if controls.tap(&keys, Sun) {
        solar.moving = !solar.moving;
    }
    let manual = f32::from(controls.down(&keys, Later)) - f32::from(controls.down(&keys, Earlier));
    let speed = if solar.moving { 0.025 } else { 0. };
    // Daytime range only: no night model until moon/stars and gameplay are added.
    let angle = (solar.angle + (speed + manual * 0.4) * time.delta_secs()).clamp(0.08, 3.06);
    if angle != solar.angle {
        solar.angle = angle;
    }
    if solar.is_changed() {
        **sun = Transform::from_translation(sun_direction(angle)).looking_at(Vec3::ZERO, Vec3::Y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sun_and_light_share_a_direction_above_horizon() {
        for angle in [0.08, 0.65, 1.57, 3.06] {
            let direction = sun_direction(angle);
            assert!(direction.y > 0.);
            assert!((direction.length() - 1.).abs() < 0.0001);
            let transform = Transform::from_translation(direction).looking_at(Vec3::ZERO, Vec3::Y);
            assert!(transform.forward().dot(-direction) > 0.9999);
        }
    }
}

#[test]
fn shadow_range_tracks_visible_terrain() {
    for (quality, distance, n, far) in
        [(false, 2, 2, 32.), (false, 24, 2, 72.), (true, 24, 4, 100.)]
    {
        let c = cascades(quality, distance, 45);
        assert_eq!(c.bounds.len(), n);
        assert!((c.bounds[n - 1] - far).abs() < 0.01);
    }
    let wide = cascades(false, 12, 100);
    assert!((40.0..41.0).contains(&wide.bounds[1]));
    assert_eq!(
        cascades(true, 12, 100).bounds,
        cascades(true, 12, 45).bounds
    );
}
