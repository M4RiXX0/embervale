use bevy::winit::{UpdateMode, WinitSettings};
use bevy::{
    pbr::{DistanceFog, FogFalloff},
    prelude::*,
    window::{Monitor, MonitorSelection, PresentMode, PrimaryMonitor, WindowMode},
};
use serde::{Deserialize, Serialize};
use std::{
    io,
    time::{Duration, Instant},
};

pub(crate) const FPS_LIMITS: [u16; 11] = [0, 30, 40, 45, 60, 75, 90, 120, 144, 165, 240];

const FILE: &str = "graphics.ron";
pub const MAX_DISTANCE: i32 = 32;

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Screen {
    #[default]
    Window,
    #[serde(alias = "Borderless", alias = "Exclusive")]
    Fullscreen,
}
pub const SIZES: [(u32, u32); 10] = [
    (960, 540),
    (1024, 576),
    (1280, 720),
    (1366, 768),
    (1440, 900),
    (1600, 900),
    (1920, 1080),
    (1920, 1200),
    (2560, 1440),
    (3840, 2160),
];
impl Screen {
    // At window creation no output owns the surface yet. On Wayland a missing
    // primary monitor lets the compositor choose an appropriate output.
    pub fn initial_mode(self) -> WindowMode {
        match self {
            Self::Window => WindowMode::Windowed,
            Self::Fullscreen => WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Self::Window => Self::Fullscreen,
            Self::Fullscreen => Self::Window,
        }
    }

    pub fn choices(self, monitor: Option<&Monitor>) -> Vec<(u32, u32)> {
        if self == Self::Fullscreen {
            return Vec::new();
        }
        SIZES
            .into_iter()
            .filter(|&(w, h)| {
                monitor.is_none_or(|m| w <= m.physical_width && h <= m.physical_height)
            })
            .collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Antialiasing {
    #[default]
    Auto,
    Off,
    Msaa4,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum CloudDetail {
    Low,
    #[default]
    Medium,
    High,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum ShaderStyle {
    Natural,
    #[default]
    Vibrant,
    Cinematic,
}
impl ShaderStyle {
    pub fn terrain_params(self) -> Vec4 {
        match self {
            Self::Natural => Vec4::new(1.0, 1.0, 0.0, 1.0),
            Self::Vibrant => Vec4::new(1.22, 1.08, 0.08, 1.06),
            Self::Cinematic => Vec4::new(0.90, 1.14, 0.20, 0.96),
        }
    }

    pub fn sky_params(self, cloud_shadows: bool) -> Vec4 {
        let (saturation, contrast, warmth) = match self {
            Self::Natural => (1.0, 1.0, 0.0),
            Self::Vibrant => (1.18, 1.08, 0.12),
            Self::Cinematic => (0.94, 1.14, 0.28),
        };
        Vec4::new(
            if cloud_shadows { 1.0 } else { 0.0 },
            saturation,
            contrast,
            warmth,
        )
    }
}

#[derive(Resource, Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Graphics {
    pub distance: i32,
    pub hud_percent: i32,
    pub motion_percent: i32,
    pub adaptive: bool,
    pub shadows: bool,
    pub shadow_distance: i32,
    pub shadow_resolution: u32,
    pub plant_distance: i32,
    pub wind_strength: i32,
    pub ground_cover: bool,
    pub plant_shadows: bool,
    pub antialiasing: Antialiasing,
    pub quality: bool,
    pub light_fx: bool,
    pub clouds: bool,
    pub cloud_coverage: i32,
    pub cloud_detail: CloudDetail,
    pub cloud_speed: i32,
    pub cloud_height: i32,
    pub cloud_shadows: bool,
    pub bloom: bool,
    pub fog: bool,
    pub shader_style: ShaderStyle,
    pub vsync: bool,
    pub fps_limit: u16,
    pub fov: i32,
    pub screen: Screen,
    pub size: (u32, u32),
}
impl Default for Graphics {
    fn default() -> Self {
        Self {
            distance: 16,
            hud_percent: 100,
            motion_percent: 100,
            adaptive: true,
            shadows: true,
            shadow_distance: 100,
            shadow_resolution: 0,
            plant_distance: 100,
            wind_strength: 100,
            ground_cover: true,
            plant_shadows: true,
            antialiasing: Antialiasing::Auto,
            quality: false,
            light_fx: true,
            clouds: true,
            cloud_coverage: 65,
            cloud_detail: CloudDetail::Medium,
            cloud_speed: 100,
            cloud_height: 120,
            cloud_shadows: true,
            bloom: false,
            fog: true,
            shader_style: ShaderStyle::Vibrant,
            vsync: true,
            fps_limit: 0,
            fov: 45,
            screen: Screen::Window,
            size: (1280, 720),
        }
    }
}
pub(crate) const SHADOW_SIZES: [u32; 4] = [0, 1024, 2048, 4096];

impl Graphics {
    /// Reserve enough logical space for the five meters, target and minimap
    /// even when the OS changes DPI or the player resizes a window.
    pub fn hud_scale(self, viewport: Vec2) -> f32 {
        (self.hud_percent as f32 * 0.01)
            .min(viewport.x / 1000.)
            .min(viewport.y / 600.)
            .max(0.1)
    }

    pub fn cloud_params(self) -> Vec4 {
        let steps = match self.cloud_detail {
            CloudDetail::Low => 10.,
            CloudDetail::Medium => 18.,
            CloudDetail::High => 36.,
        };
        Vec4::new(
            if self.clouds {
                self.cloud_coverage as f32 * 0.01
            } else {
                0.
            },
            self.cloud_height as f32,
            self.cloud_speed as f32 * 0.01,
            steps,
        )
    }

    pub fn sky_style(self) -> Vec4 {
        self.shader_style.sky_params(self.cloud_shadows)
    }

    pub fn plant_reach(self) -> f32 {
        (self.distance * crate::world::CHUNK * self.plant_distance) as f32 * 0.01
    }
    pub fn foliage_params(self) -> Vec4 {
        Vec4::new(
            self.wind_strength as f32 / 100.,
            self.plant_reach(),
            f32::from(self.ground_cover),
            f32::from(self.plant_shadows),
        )
    }

    pub fn shadow_reach(self) -> f32 {
        (self.distance * crate::world::CHUNK * self.shadow_distance) as f32 * 0.01
    }
    pub fn shadow_size(self) -> usize {
        match self.shadow_resolution {
            0 if self.quality => 2048,
            0 => 1024,
            px => px as usize,
        }
    }
    pub fn change_shadow_size(&mut self, step: i32) {
        let i = SHADOW_SIZES
            .iter()
            .position(|&s| s == self.shadow_resolution)
            .unwrap_or(0);
        self.shadow_resolution =
            SHADOW_SIZES[(i as i32 + step).rem_euclid(SHADOW_SIZES.len() as i32) as usize];
    }
    pub fn msaa(self) -> Msaa {
        match self.antialiasing {
            Antialiasing::Auto if self.quality => Msaa::Sample4,
            Antialiasing::Msaa4 => Msaa::Sample4,
            _ => Msaa::Off,
        }
    }
    pub fn bounded(mut self) -> Self {
        if !(960..=16384).contains(&self.size.0) || !(540..=8640).contains(&self.size.1) {
            self.size = (1280, 720);
        }
        self.distance = self.distance.clamp(2, MAX_DISTANCE);
        self.hud_percent = self.hud_percent.clamp(70, 160);
        self.motion_percent = self.motion_percent.clamp(0, 100);
        if !FPS_LIMITS.contains(&self.fps_limit) {
            self.fps_limit = 0;
        }
        self.fov = self.fov.clamp(40, 100);
        self.cloud_coverage = self.cloud_coverage.clamp(0, 100);
        // Whole repeats when Bevy's shader clock wraps after one hour.
        self.cloud_speed = (self.cloud_speed.clamp(0, 300) + 12) / 25 * 25;
        self.cloud_height = self.cloud_height.clamp(60, 320);
        self.shadow_distance = self.shadow_distance.clamp(20, 100);
        self.plant_distance = self.plant_distance.clamp(25, 100);
        self.wind_strength = self.wind_strength.clamp(0, 200);
        if !SHADOW_SIZES.contains(&self.shadow_resolution) {
            self.shadow_resolution = 0;
        }
        self
    }
    pub fn change_limit(&mut self, step: i32) {
        let i = FPS_LIMITS
            .iter()
            .position(|&fps| fps == self.fps_limit)
            .unwrap_or(0);
        self.fps_limit = FPS_LIMITS[(i as i32 + step).rem_euclid(FPS_LIMITS.len() as i32) as usize];
    }
    pub fn load() -> Self {
        match crate::paths::read_config(crate::paths::data().join(FILE))
            .and_then(|s| ron::from_str::<Self>(&s).map_err(io::Error::other))
        {
            Ok(value) => value.bounded(),
            Err(error) => {
                if error.kind() != io::ErrorKind::NotFound {
                    warn!("Ustawienia grafiki: {error}");
                }
                Self::default()
            }
        }
    }
    pub fn save(self) -> io::Result<()> {
        crate::paths::settings(FILE, ron::to_string(&self).map_err(io::Error::other)?)
    }
}

/// Let the native event loop sleep in menus. Window input still wakes it
/// immediately, and loading is continuous so workers can submit their meshes.
pub fn pacing(
    menu: Res<crate::menu::Menu>,
    session: Res<crate::game::Session>,
    mut winit: ResMut<WinitSettings>,
) {
    use crate::menu::Page;
    let networking = !session.menu && (session.shared || session.remote);
    let active = networking
        || session.slot == 0
        || !session.menu && !session.paused
        || menu.page == Page::Loading;
    let focused = if active {
        UpdateMode::Continuous
    } else {
        UpdateMode::reactive_low_power(Duration::from_secs_f64(1. / 30.))
    };
    // Slot zero runs bounded smoke scenes. The normal background delay
    // would otherwise dominate their frame timings on unfocused desktops.
    let unfocused = if session.slot == 0 || menu.page == Page::Loading {
        UpdateMode::Continuous
    } else if networking || !session.menu && !session.paused {
        UpdateMode::reactive_low_power(Duration::from_secs_f64(1. / 30.))
    } else {
        UpdateMode::reactive_low_power(Duration::from_millis(125))
    };
    if winit.focused_mode != focused || winit.unfocused_mode != unfocused {
        *winit = WinitSettings {
            focused_mode: focused,
            unfocused_mode: unfocused,
        };
    }
}

// Input can wake a reactive loop at mouse polling frequency. For an explicit
// in-game cap, wait only the remaining time since the last frame started.
pub fn limit_fps(
    settings: Res<Graphics>,
    menu: Res<crate::menu::Menu>,
    session: Res<crate::game::Session>,
    mut last: Local<Option<Instant>>,
) {
    if settings.fps_limit == 0
        || (session.slot != 0 && (session.menu || menu.page == crate::menu::Page::Loading))
    {
        *last = None;
        return;
    }
    if let Some(start) = *last {
        let interval = Duration::from_secs_f64(1. / settings.fps_limit as f64);
        if let Some(remaining) = interval.checked_sub(start.elapsed()) {
            std::thread::sleep(remaining);
        }
    }
    *last = Some(Instant::now());
}

/// Override the visibility range only while the camera is below the waterline.
pub fn underwater(
    mut commands: Commands,
    world: Res<crate::World>,
    settings: Res<Graphics>,
    camera: Query<(Entity, &GlobalTransform), With<crate::view::Lens>>,
    mut last: Local<Option<(Entity, bool)>>,
) {
    let Ok((id, tf)) = camera.single() else {
        *last = None;
        return;
    };
    let wet = world.submerged(tf.translation());
    if *last == Some((id, wet)) && !settings.is_changed() {
        return;
    }
    *last = Some((id, wet));
    if wet {
        commands.entity(id).insert(DistanceFog {
            color: Color::linear_rgb(0.008, 0.17, 0.25),
            directional_light_color: Color::NONE,
            falloff: FogFalloff::Linear {
                start: 0.,
                end: 14.,
            },
            ..default()
        });
    } else if settings.fog {
        commands.entity(id).insert(horizon(settings.distance));
    } else {
        commands.entity(id).remove::<DistanceFog>();
    }
}

fn horizon(distance: i32) -> DistanceFog {
    let reach = (distance * crate::world::CHUNK) as f32;
    DistanceFog {
        color: Color::linear_rgb(0.51, 0.69, 0.86),
        directional_light_color: Color::NONE,
        falloff: FogFalloff::Linear {
            start: reach * 0.78,
            end: reach * 0.96,
        },
        ..default()
    }
}
pub type Monitors<'w, 's> = Query<'w, 's, (Entity, &'static Monitor, Has<PrimaryMonitor>)>;
pub fn preferred<'a>(monitors: &'a Monitors) -> Option<(Entity, &'a Monitor)> {
    monitors
        .iter()
        .max_by_key(|(_, _, primary)| *primary)
        .map(|(id, m, _)| (id, m))
}
#[derive(Default)]
pub struct DisplayState {
    requested: Option<(Screen, (u32, u32))>,
    windowed: Option<UVec2>,
    restore: Option<Restore>,
}

struct Restore {
    fullscreen: UVec2,
    target: UVec2,
    deadline: Instant,
}

pub fn display(
    settings: Res<Graphics>,
    mut window: Single<&mut Window>,
    monitors: Monitors,
    mut state: Local<DisplayState>,
) {
    let request = (settings.screen, settings.size);
    if state.requested == Some(request) {
        if let Some(restore) = &state.restore
            && (window.physical_size() != restore.fullscreen || Instant::now() >= restore.deadline)
        {
            if window.physical_size() != restore.target {
                window
                    .resolution
                    .set_physical_resolution(restore.target.x, restore.target.y);
            }
            state.restore = None;
        }
        return;
    }
    state.restore = None;
    let previous = state.requested.replace(request);
    match settings.screen {
        Screen::Fullscreen => {
            if previous.is_some_and(|(mode, _)| mode == Screen::Window) {
                let size = window.physical_size();
                if size.min_element() > 0 {
                    state.windowed = Some(size);
                }
            }
            // Native desktop fullscreen on the current output, including Wayland.
            // Let the compositor manage decorations, DPI and the video mode.
            if previous.is_none() {
                window.mode = settings.screen.initial_mode();
            } else {
                window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
            }
        }
        Screen::Window => {
            window.mode = WindowMode::Windowed;
            let size = state
                .windowed
                .take()
                .filter(|_| previous == Some((Screen::Fullscreen, settings.size)))
                .unwrap_or_else(|| {
                    let requested = UVec2::from(settings.size);
                    preferred(&monitors)
                        .map_or(requested, |(_, m)| requested.min(m.physical_size()))
                });
            if previous.is_some_and(|(mode, _)| mode == Screen::Fullscreen) {
                // In X11 a size request during the mode change can include
                // the title bar. Wait for the native resize, then correct the
                // client area once. Some compositors send no resize at all.
                state.restore = Some(Restore {
                    fullscreen: window.physical_size(),
                    target: size,
                    deadline: Instant::now() + Duration::from_millis(200),
                });
            } else {
                window.resolution.set_physical_resolution(size.x, size.y);
            }
        }
    }
}
#[derive(PartialEq)]
pub struct ShaderSettings(ShaderStyle, Vec4, Vec4, Vec2, Vec4, Vec4);

#[allow(clippy::too_many_arguments)]
pub fn update_shader_materials(
    balance: Res<crate::performance::Balance>,
    solar: Res<crate::lighting::SolarTime>,
    settings: Res<Graphics>,
    dome: Res<crate::lighting::Dome>,
    terrain: Res<crate::TerrainMaterial>,
    mut sky_materials: ResMut<Assets<crate::lighting::SkyMaterial>>,
    mut terrain_materials: ResMut<Assets<crate::ChunkMaterial>>,
    mut water_materials: ResMut<Assets<crate::world::water::Surface>>,
    mut last: Local<Option<ShaderSettings>>,
) {
    let settings = balance.graphics(*settings);
    let state = ShaderSettings(
        settings.shader_style,
        settings.cloud_params(),
        settings.sky_style(),
        solar.orbit(),
        settings.foliage_params(),
        solar.foliage_tint(),
    );
    if last.as_ref() == Some(&state) {
        return;
    }
    let Some(sky) = sky_materials.get_mut(&dome.1) else {
        return;
    };
    let Some(ground) = terrain_materials.get_mut(&terrain.1) else {
        return;
    };
    let Some(water) = water_materials.get_mut(&terrain.2) else {
        return;
    };
    sky.orbit = solar.orbit();
    ground.extension.orbit = sky.orbit;
    ground.extension.season = solar.foliage_tint();
    ground.extension.foliage = settings.foliage_params();
    water.orbit = sky.orbit;
    sky.sky_style = settings.sky_style();
    sky.cloud_settings = settings.cloud_params();
    ground.extension.visuals = settings.shader_style.terrain_params();
    ground.extension.cloud_settings = settings.cloud_params();
    ground.extension.sky_style = settings.sky_style();
    water.cloud_settings = settings.cloud_params();
    water.sky_style = settings.sky_style();
    *last = Some(state);
}

#[allow(clippy::too_many_arguments)]
pub fn apply(
    balance: Res<crate::performance::Balance>,
    dome: Res<crate::lighting::Dome>,
    shells: Query<Entity, With<crate::lighting::SkyShell>>,
    mut commands: Commands,
    settings: Res<Graphics>,
    mut window: Single<&mut Window>,
    mut shadow_map: ResMut<bevy::light::DirectionalLightShadowMap>,
    mut light: Single<&mut DirectionalLight>,
    mut cascades: Single<&mut bevy::light::CascadeShadowConfig>,
    mut cameras: Query<(Entity, &mut Projection), With<crate::view::Lens>>,
    mut last: Local<Option<Graphics>>,
) {
    use bevy::{light::ShadowFilteringMethod, post_process::bloom::Bloom};

    // Remember the actual applied values. Changing one option must not rebuild
    // unrelated camera effects (for example, toggling VSync must not reset sky LUTs).
    let settings = &balance.graphics(*settings);
    let previous = last.replace(*settings);
    if previous == Some(*settings)
        && !cameras
            .iter_mut()
            .any(|(_, projection)| projection.is_added())
    {
        return;
    }
    let vsync_changed = previous.is_none_or(|old| old.vsync != settings.vsync);
    let shadows_changed = previous.is_none_or(|old| old.shadows != settings.shadows);
    let quality_changed = previous.is_none_or(|old| old.quality != settings.quality);
    let msaa_changed = previous.is_none_or(|old| old.msaa() != settings.msaa());
    let distance_changed = previous.is_none_or(|old| old.distance != settings.distance);
    let fov_changed = previous.is_none_or(|old| old.fov != settings.fov);
    let sky_mode_changed = previous.is_none_or(|old| old.light_fx != settings.light_fx);
    let bloom_changed = previous.is_none_or(|old| old.bloom != settings.bloom);
    let fog_changed = previous.is_none_or(|old| old.fog != settings.fog);

    if vsync_changed {
        window.present_mode = if settings.vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        };
    }
    if shadows_changed {
        light.shadows_enabled = settings.shadows;
    }
    if shadow_map.size != settings.shadow_size() {
        shadow_map.size = settings.shadow_size();
    }
    if quality_changed || previous.is_none_or(|old| old.shadow_reach() != settings.shadow_reach()) {
        **cascades = crate::lighting::cascades(*settings);
    }

    for (entity, mut camera) in &mut cameras {
        let added = camera.is_added();
        if !matches!(&*camera, Projection::Perspective(_)) {
            continue;
        }

        if (added || fov_changed)
            && let Projection::Perspective(lens) = &mut *camera
        {
            lens.fov = (settings.fov as f32).to_radians();
        }

        if added || sky_mode_changed {
            // Keep the custom sky (and its cloud layer) in both performance modes.
            // This toggle changes shadow filtering only, never the sky implementation.
            let mut view = commands.entity(entity);
            view.insert(if settings.light_fx {
                ShadowFilteringMethod::Hardware2x2
            } else {
                ShadowFilteringMethod::Gaussian
            });
            if shells.is_empty() {
                view.with_child((
                    crate::lighting::SkyShell,
                    Mesh3d(dome.0.clone()),
                    MeshMaterial3d(dome.1.clone()),
                    bevy::light::NotShadowCaster,
                ));
            }
        }

        if added || bloom_changed {
            if settings.bloom {
                commands.entity(entity).insert(Bloom {
                    intensity: 0.08,
                    ..Bloom::NATURAL
                });
            } else {
                commands.entity(entity).remove::<Bloom>();
            }
        }

        if added || msaa_changed {
            use bevy::core_pipeline::prepass::DepthPrepass;
            let mut view = commands.entity(entity);
            view.insert(settings.msaa());
            // Cutout overdraw is expensive with full atmospheric lighting.
            // Avoid an extra multisampled depth attachment on MSAA cameras.
            if settings.msaa() == Msaa::Off {
                view.insert(DepthPrepass);
            } else {
                view.remove::<DepthPrepass>();
            }
        }
        if added || distance_changed || fog_changed {
            let mut view = commands.entity(entity);
            if settings.fog {
                view.insert(horizon(settings.distance));
            } else {
                view.remove::<DistanceFog>();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lightweight_effects_switch_without_overriding_image_quality() {
        use crate::lighting::{Dome, SkyShell};
        use bevy::post_process::bloom::Bloom;

        let mut app = App::new();
        app.insert_resource(Dome(default(), default()))
            .init_resource::<Graphics>()
            .init_resource::<crate::performance::Balance>()
            .init_resource::<bevy::light::DirectionalLightShadowMap>()
            .add_systems(Update, apply);
        app.world_mut().spawn(Window::default());
        app.world_mut().spawn((
            DirectionalLight::default(),
            crate::lighting::cascades(default()),
        ));
        let camera = app
            .world_mut()
            .spawn((crate::view::Lens::default(), Camera3d::default()))
            .id();

        for quality in [false, true] {
            for light_fx in [true, false, true] {
                for bloom in [false, true] {
                    *app.world_mut().resource_mut::<Graphics>() = Graphics {
                        quality,
                        light_fx,
                        bloom,
                        ..default()
                    };
                    app.update();

                    let world = app.world_mut();
                    assert!(world.get::<bevy::pbr::Atmosphere>(camera).is_none());
                    assert!(world.get::<DistanceFog>(camera).is_some());
                    assert_eq!(world.get::<Bloom>(camera).is_some(), bloom);
                    assert_eq!(
                        world
                            .resource::<bevy::light::DirectionalLightShadowMap>()
                            .size,
                        if quality { 2048 } else { 1024 }
                    );
                    assert!(
                        matches!(
                            world.get::<Msaa>(camera),
                            Some(Msaa::Sample4) if quality
                        ) || matches!(
                            world.get::<Msaa>(camera),
                            Some(Msaa::Off) if !quality
                        )
                    );

                    let mut sun =
                        world.query::<(&DirectionalLight, &bevy::light::CascadeShadowConfig)>();
                    let (sun, cascades) = sun.single(world).unwrap();
                    assert!(sun.shadows_enabled);
                    assert_eq!(cascades.bounds.len(), if quality { 4 } else { 3 });
                    assert_eq!(world.query::<&SkyShell>().iter(world).count(), 1);
                }
            }
        }

        *app.world_mut().resource_mut::<Graphics>() = Graphics {
            fog: false,
            ..default()
        };
        app.update();
        assert!(app.world().get::<DistanceFog>(camera).is_none());

        let world = app.world_mut();
        world.despawn(camera);
        assert_eq!(world.query::<&SkyShell>().iter(world).count(), 0);
    }
    #[test]
    fn frame_limit_is_optional_and_cycles_both_ways() {
        let mut settings: Graphics = ron::from_str("(distance:12)").unwrap();
        assert_eq!(settings.fps_limit, 0);
        settings.change_limit(-1);
        assert_eq!(settings.fps_limit, 240);
        settings.change_limit(1);
        assert_eq!(settings.fps_limit, 0);
        settings.fps_limit = 2;
        assert_eq!(settings.bounded().fps_limit, 0);
    }
    #[test]
    fn settings_round_trip_and_limit_invalid_values() {
        let g = Graphics {
            distance: 9,
            quality: true,
            light_fx: false,
            clouds: false,
            cloud_coverage: 140,
            bloom: true,
            fog: false,
            shader_style: ShaderStyle::Cinematic,
            shadows: false,
            vsync: false,
            fps_limit: 75,
            fov: 80,
            screen: Screen::Fullscreen,
            size: (1600, 900),
            shadow_resolution: 4096,
            antialiasing: Antialiasing::Off,
            cloud_detail: CloudDetail::High,
            ..default()
        };
        assert_eq!(
            ron::from_str::<Graphics>(&ron::to_string(&g).unwrap()).unwrap(),
            g
        );
        let invalid = ron::from_str::<Graphics>("(distance:9999,fov:-1)")
            .unwrap()
            .bounded();
        assert_eq!((invalid.distance, invalid.fov), (MAX_DISTANCE, 40));
        assert_eq!(invalid.cloud_coverage, 65);
        assert!(invalid.shadows && invalid.light_fx && invalid.clouds);
        assert!(!invalid.bloom);
        assert_eq!(invalid.shader_style, ShaderStyle::Vibrant);
    }

    #[test]
    fn hud_fits_small_windows_and_obeys_the_selected_scale_on_large_screens() {
        for percent in [-100, 70, 100, 120, 160, 999] {
            let g = Graphics {
                hud_percent: percent,
                ..default()
            }
            .bounded();
            for screen in [
                Vec2::new(480., 270.),
                Vec2::new(960., 540.),
                Vec2::new(1280., 720.),
                Vec2::new(2560., 1440.),
            ] {
                let viewport = screen / g.hud_scale(screen);
                assert!(viewport.x >= 999.9 && viewport.y >= 599.9);
            }
            assert!(
                (g.hud_scale(Vec2::new(2560., 1440.)) * 100. - percent.clamp(70, 160) as f32).abs()
                    < 0.001
            );
        }
    }

    #[test]
    fn independent_controls_remain_bounded_and_wind_wraps() {
        let defaults = Graphics::default();
        assert_eq!((defaults.distance, defaults.shadow_reach()), (16, 256.));
        for quality in [false, true] {
            for speed in [i32::MIN, 0, 13, 61, 100, 147, i32::MAX] {
                let g = Graphics {
                    quality,
                    cloud_speed: speed,
                    cloud_height: 999,
                    clouds: false,
                    shadow_distance: 0,
                    shadow_resolution: 4096,
                    antialiasing: Antialiasing::Off,
                    ..defaults
                }
                .bounded();
                assert_eq!(g.cloud_speed % 25, 0);
                assert!((0..=300).contains(&g.cloud_speed));
                assert_eq!(g.cloud_params().x, 0.);
                assert_eq!(g.cloud_height, 320);
                assert_eq!(g.shadow_distance, 20);
                assert_eq!(g.shadow_size(), 4096);
                assert_eq!(g.msaa(), Msaa::Off);
                assert_eq!(
                    Graphics {
                        antialiasing: Antialiasing::Msaa4,
                        ..g
                    }
                    .msaa(),
                    Msaa::Sample4
                );
            }
        }
    }

    #[test]
    fn shader_styles_produce_finite_bounded_uniforms() {
        for style in [
            ShaderStyle::Natural,
            ShaderStyle::Vibrant,
            ShaderStyle::Cinematic,
        ] {
            let terrain = style.terrain_params();
            let sky = style.sky_params(true);
            assert!(terrain.is_finite() && sky.is_finite());
            assert!((0.8..=1.3).contains(&terrain.x));
            assert!((0.9..=1.2).contains(&terrain.y));
            assert!((0.9..=1.2).contains(&terrain.w));
            assert_eq!(sky.x, 1.0);
        }
        assert_eq!(ShaderStyle::Vibrant.sky_params(false).x, 0.0);
    }
    #[test]
    fn fog_covers_edge_but_keeps_interaction_range_clear() {
        for d in 2..=MAX_DISTANCE {
            let FogFalloff::Linear { start, end } = horizon(d).falloff else {
                panic!()
            };
            let reach = (d * crate::world::CHUNK) as f32;
            assert!(start >= reach * 0.75 && start < end && end < reach);
        }
    }
}

#[test]
fn fullscreen_is_native_and_restores_manual_window_size() {
    let mut app = App::new();
    app.init_resource::<Graphics>().add_systems(Update, display);
    let id = app.world_mut().spawn(Window::default()).id();
    app.update();
    for size in [(1152, 648), (1536, 864)] {
        app.world_mut()
            .get_mut::<Window>(id)
            .unwrap()
            .resolution
            .set_physical_resolution(size.0, size.1);
        app.world_mut().resource_mut::<Graphics>().screen = Screen::Fullscreen;
        app.update();
        let mut window = app.world_mut().get_mut::<Window>(id).unwrap();
        assert_eq!(
            window.mode,
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        );
        window.resolution.set_physical_resolution(1920, 1080);
        app.world_mut().resource_mut::<Graphics>().screen = Screen::Window;
        app.update();
        app.world_mut()
            .get_mut::<Window>(id)
            .unwrap()
            .resolution
            .set_physical_resolution(size.0, size.1 - 37);
        app.update();
        let window = app.world().get::<Window>(id).unwrap();
        assert_eq!(window.mode, WindowMode::Windowed);
        assert!(window.decorations);
        assert_eq!(window.physical_size(), UVec2::from(size));
    }
}

#[test]
fn starting_fullscreen_uses_primary_and_then_restores_saved_size() {
    let mut app = App::new();
    let g = Graphics {
        screen: Screen::Fullscreen,
        size: (1024, 576),
        ..default()
    };
    app.insert_resource(g).add_systems(Update, display);
    let id = app
        .world_mut()
        .spawn(Window {
            mode: g.screen.initial_mode(),
            resolution: (1920, 1080).into(),
            ..default()
        })
        .id();
    app.update();
    assert_eq!(
        app.world().get::<Window>(id).unwrap().mode,
        WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
    );
    app.world_mut().resource_mut::<Graphics>().screen = Screen::Window;
    app.update();
    app.world_mut()
        .get_mut::<Window>(id)
        .unwrap()
        .resolution
        .set_physical_resolution(1024, 545);
    app.update();
    let window = app.world().get::<Window>(id).unwrap();
    assert_eq!(window.mode, WindowMode::Windowed);
    assert_eq!(window.physical_size(), UVec2::new(1024, 576));
}

#[test]
fn old_modes_and_explicit_distance_survive_migration() {
    assert_eq!(Graphics::default().distance, 16);
    for legacy in ["Borderless", "Exclusive"] {
        let g = ron::from_str::<Graphics>(&format!("(screen:{legacy},distance:8)"))
            .unwrap()
            .bounded();
        assert_eq!(g.screen, Screen::Fullscreen);
        assert_eq!(g.screen.toggle().toggle(), g.screen);
        assert_eq!(g.distance, 8);
        assert_eq!(g.cloud_height, 120);
    }
}
