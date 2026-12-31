use bevy::winit::{UpdateMode, WinitSettings};
use bevy::{
    pbr::{DistanceFog, FogFalloff},
    prelude::*,
    window::{
        Monitor, MonitorSelection, PresentMode, PrimaryMonitor, VideoModeSelection, WindowMode,
    },
};
use serde::{Deserialize, Serialize};
use std::{
    io,
    time::{Duration, Instant},
};

const FPS_LIMITS: [u16; 11] = [0, 30, 40, 45, 60, 75, 90, 120, 144, 165, 240];

const FILE: &str = "graphics.ron";
pub const MAX_DISTANCE: i32 = 24;

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Screen {
    #[default]
    Window,
    Borderless,
    Exclusive,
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
    pub fn choices(self, monitor: Option<&Monitor>) -> Vec<(u32, u32)> {
        let mut list = match (self, monitor) {
            (Self::Exclusive, None) => SIZES.to_vec(),
            (Self::Exclusive, Some(m)) => {
                let modes = m
                    .video_modes
                    .iter()
                    .map(|v| v.physical_size.into())
                    .filter(|&(w, h)| w >= 960 && h >= 540)
                    .collect::<Vec<_>>();
                if modes.is_empty() {
                    vec![m.physical_size().into()]
                } else {
                    modes
                }
            }
            (Self::Borderless, Some(m)) => vec![m.physical_size().into()],
            (Self::Window, _) => SIZES
                .into_iter()
                .filter(|&(w, h)| {
                    monitor.is_none_or(|m| w <= m.physical_width && h <= m.physical_height)
                })
                .collect(),
            _ => Vec::new(),
        };
        list.sort_unstable();
        list.dedup();
        list
    }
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

    pub fn sky_params(self, clouds: bool) -> Vec4 {
        let (saturation, contrast, warmth) = match self {
            Self::Natural => (1.0, 1.0, 0.0),
            Self::Vibrant => (1.18, 1.08, 0.12),
            Self::Cinematic => (0.94, 1.14, 0.28),
        };
        Vec4::new(if clouds { 1.0 } else { 0.0 }, saturation, contrast, warmth)
    }
}

#[derive(Resource, Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Graphics {
    pub distance: i32,
    pub shadows: bool,
    pub quality: bool,
    pub light_fx: bool,
    pub clouds: bool,
    pub cloud_coverage: i32,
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
            distance: 8,
            shadows: true,
            quality: false,
            light_fx: true,
            clouds: true,
            cloud_coverage: 65,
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
impl Graphics {
    pub fn bounded(mut self) -> Self {
        if !(960..=16384).contains(&self.size.0) || !(540..=8640).contains(&self.size.1) {
            self.size = (1280, 720);
        }
        self.distance = self.distance.clamp(2, MAX_DISTANCE);
        if !FPS_LIMITS.contains(&self.fps_limit) {
            self.fps_limit = 0;
        }
        self.fov = self.fov.clamp(40, 100);
        self.cloud_coverage = self.cloud_coverage.clamp(0, 100);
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
    let active = session.slot == 0 || matches!(menu.page, Page::Play | Page::Loading);
    let focused = if active {
        UpdateMode::Continuous
    } else {
        UpdateMode::reactive_low_power(Duration::from_secs_f64(1. / 30.))
    };
    // Slot zero runs bounded smoke scenes. The normal background delay
    // would otherwise dominate their frame timings on unfocused desktops.
    let unfocused = if session.slot == 0 {
        UpdateMode::Continuous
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
    if settings.fps_limit == 0 || (session.slot != 0 && menu.page != crate::menu::Page::Play) {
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
    camera: Query<(Entity, &Transform), With<crate::player::Player>>,
    mut last: Local<Option<(Entity, bool)>>,
) {
    let Ok((id, tf)) = camera.single() else {
        *last = None;
        return;
    };
    let wet = world.submerged(tf.translation);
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
type DisplayState = (
    Screen,
    (u32, u32),
    Option<(Entity, UVec2, Option<bevy::window::VideoMode>)>,
);
pub fn display(
    settings: Res<Graphics>,
    mut window: Single<&mut Window>,
    monitors: Monitors,
    monitor_changes: Query<Entity, Changed<Monitor>>,
    mut last: Local<Option<DisplayState>>,
) {
    // Window/video-mode data changes rarely; avoid scanning every monitor mode each frame.
    let monitors_changed = monitor_changes.iter().next().is_some();
    if last.is_some() && !settings.is_changed() && !monitors_changed {
        return;
    }
    let selected = preferred(&monitors);
    let monitor = selected.map(|(_, m)| m);
    let mode = selected.map(|(id, m)| {
        let video = m
            .video_modes
            .iter()
            .filter(|v| v.physical_size == UVec2::from(settings.size))
            .max_by_key(|v| v.refresh_rate_millihertz)
            .copied();
        (id, m.physical_size(), video)
    });
    let state = (settings.screen, settings.size, mode);
    if *last == Some(state) {
        return;
    }
    *last = Some(state);
    window.mode = match settings.screen {
        Screen::Window => {
            window.decorations = true;
            let (w, h) = settings.size;
            let (w, h) = monitor.map_or((w, h), |m| {
                (w.min(m.physical_width), h.min(m.physical_height))
            });
            window.resolution.set_physical_resolution(w, h);
            WindowMode::Windowed
        }
        Screen::Borderless => {
            window.decorations = false;
            if let Some((_, size, _)) = mode {
                window.resolution.set_physical_resolution(size.x, size.y);
            }
            WindowMode::Windowed
        }
        Screen::Exclusive => {
            window.decorations = true;
            match mode {
                Some((id, _, Some(video))) => WindowMode::Fullscreen(
                    MonitorSelection::Entity(id),
                    VideoModeSelection::Specific(video),
                ),
                Some((id, _, None)) => WindowMode::Fullscreen(
                    MonitorSelection::Entity(id),
                    VideoModeSelection::Current,
                ),
                _ => WindowMode::Fullscreen(MonitorSelection::Current, VideoModeSelection::Current),
            }
        }
    };
}
pub fn update_shader_materials(
    settings: Res<Graphics>,
    dome: Res<crate::lighting::Dome>,
    terrain: Res<crate::TerrainMaterial>,
    mut sky_materials: ResMut<Assets<crate::lighting::SkyMaterial>>,
    mut terrain_materials: ResMut<Assets<crate::ChunkMaterial>>,
    mut last: Local<Option<(ShaderStyle, bool, i32)>>,
) {
    let state = (
        settings.shader_style,
        settings.clouds,
        settings.cloud_coverage,
    );
    if *last == Some(state) {
        return;
    }
    let Some(sky) = sky_materials.get_mut(&dome.1) else {
        return;
    };
    let Some(ground) = terrain_materials.get_mut(&terrain.1) else {
        return;
    };

    sky.extension.visuals = settings.shader_style.sky_params(settings.clouds);
    sky.extension.cloud_settings = Vec4::new(settings.cloud_coverage as f32 / 100.0, 1.0, 0.0, 0.0);
    ground.extension.visuals = settings.shader_style.terrain_params();
    *last = Some(state);
}

#[allow(clippy::too_many_arguments)]
pub fn apply(
    dome: Res<crate::lighting::Dome>,
    shells: Query<Entity, With<crate::lighting::SkyShell>>,
    mut commands: Commands,
    settings: Res<Graphics>,
    mut window: Single<&mut Window>,
    mut shadow_map: ResMut<bevy::light::DirectionalLightShadowMap>,
    mut light: Single<&mut DirectionalLight>,
    mut cascades: Single<&mut bevy::light::CascadeShadowConfig>,
    mut cameras: Query<(Entity, &mut Projection), With<crate::player::Player>>,
    mut last: Local<Option<Graphics>>,
) {
    use bevy::{light::ShadowFilteringMethod, post_process::bloom::Bloom};

    // Remember the actual applied values. Changing one option must not rebuild
    // unrelated camera effects (for example, toggling VSync must not reset sky LUTs).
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
    if quality_changed {
        shadow_map.size = if settings.quality { 2048 } else { 1024 };
    }
    if quality_changed || distance_changed || fov_changed {
        **cascades = crate::lighting::cascades(settings.quality, settings.distance, settings.fov);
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

        if added || quality_changed {
            commands.entity(entity).insert(if settings.quality {
                Msaa::Sample4
            } else {
                Msaa::Off
            });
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
            .init_resource::<bevy::light::DirectionalLightShadowMap>()
            .add_systems(Update, apply);
        app.world_mut().spawn(Window::default());
        app.world_mut().spawn((
            DirectionalLight::default(),
            crate::lighting::cascades(false, 8, 45),
        ));
        let camera = app
            .world_mut()
            .spawn((crate::player::Player::default(), Camera3d::default()))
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
                    assert_eq!(cascades.bounds.len(), if quality { 4 } else { 2 });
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
            screen: Screen::Borderless,
            size: (1600, 900),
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
fn fullscreen_handles_missing_primary_and_mode_changes() {
    let mut app = App::new();
    app.insert_resource(Graphics {
        screen: Screen::Exclusive,
        ..default()
    })
    .add_systems(Update, display);
    let win = app.world_mut().spawn(Window::default()).id();
    app.update();
    assert!(matches!(
        app.world().get::<Window>(win).unwrap().mode,
        WindowMode::Fullscreen(MonitorSelection::Current, VideoModeSelection::Current)
    ));
    let id = app
        .world_mut()
        .spawn(Monitor {
            name: None,
            physical_width: 1280,
            physical_height: 720,
            physical_position: IVec2::ZERO,
            refresh_rate_millihertz: None,
            scale_factor: 1.,
            video_modes: vec![],
        })
        .id();
    app.update();
    assert!(matches!(
        app.world().get::<Window>(win).unwrap().mode,
        WindowMode::Fullscreen(MonitorSelection::Entity(e), VideoModeSelection::Current) if e == id
    ));
    app.world_mut()
        .get_mut::<Monitor>(id)
        .unwrap()
        .video_modes
        .push(bevy::window::VideoMode {
            physical_size: UVec2::new(1280, 720),
            bit_depth: 24,
            refresh_rate_millihertz: 60000,
        });
    app.update();
    assert!(
        matches!(app.world().get::<Window>(win).unwrap().mode,WindowMode::Fullscreen(MonitorSelection::Entity(e),_) if e==id)
    );
}
