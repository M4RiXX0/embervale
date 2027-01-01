//! Adapt presentation and streaming only. Never change the simulation tick,
//! persisted graphics settings or terrain view distance to hit a frame rate.
mod gpu;
use crate::{
    ChunkEntities,
    game::Session,
    graphics::{Antialiasing, CloudDetail, Graphics},
    menu::{Menu, Page},
};
use bevy::prelude::*;
use std::time::Instant;

#[derive(Resource, Default)]
pub struct Balance {
    pub cpu_busy: bool,
    gpu_spare: bool,
    pub detail_step: u8,
    pub cpu_ms: f32,
    pub gpu_ms: Option<f32>,
    pressure: u8,
    headroom: u8,
    enabled: bool,
}

impl Balance {
    pub fn graphics(&self, mut g: Graphics) -> Graphics {
        if g.adaptive && self.detail_step != 0 {
            let percent = if self.detail_step == 1 { 80 } else { 60 };
            g.plant_distance = (g.plant_distance * percent / 100).max(25);
            g.shadow_distance = (g.shadow_distance * percent / 100).max(20);
            g.cloud_detail = match (g.cloud_detail, self.detail_step) {
                (CloudDetail::High, 1) => CloudDetail::Medium,
                _ => CloudDetail::Low,
            };
            if self.detail_step == 2 && g.quality {
                // Only Auto permits changing the attachment formats.
                if g.shadow_resolution == 0 {
                    g.shadow_resolution = 1024;
                }
                if g.antialiasing == Antialiasing::Auto {
                    g.antialiasing = Antialiasing::Off;
                }
            }
        }
        g
    }

    pub fn occlusion_width(&self) -> usize {
        if self.cpu_busy && self.gpu_spare {
            // Let the GPU depth pass reject covered fragments when the
            // CPU is saturated and the GPU has measured room to spare.
            0
        } else if self.cpu_busy {
            96
        } else {
            192 + self.detail_step as usize * 96
        }
    }

    pub fn summary(&self, locale: &crate::i18n::Locale) -> String {
        let gpu = self
            .gpu_ms
            .map_or_else(|| "—".into(), |v| locale.decimal(v, 1));
        let mode = if !self.enabled {
            "debug.fixed"
        } else if self.cpu_busy && self.gpu_spare {
            "debug.depth"
        } else if self.cpu_busy {
            "debug.cpu"
        } else {
            "debug.auto"
        };
        locale.format(
            "debug.balance",
            &[
                ("cpu", &locale.decimal(self.cpu_ms, 1)),
                ("gpu", &gpu),
                ("mode", &locale.text(mode)),
                ("step", &self.detail_step),
            ],
        )
    }

    // Half-second windows. React to sustained pressure and recover much
    // more slowly so that crossing a clearing cannot toggle quality every frame.
    fn adjust(&mut self, g: Graphics, frame: f32, cpu: f32, gpu: Option<f32>) {
        self.cpu_ms = cpu;
        self.gpu_ms = gpu;
        self.enabled = g.adaptive;
        if !self.enabled {
            self.cpu_busy = false;
            self.detail_step = 0;
            self.pressure = 0;
            self.headroom = 0;
            return;
        }
        let fps = if g.fps_limit == 0 {
            60
        } else if g.vsync {
            g.fps_limit.min(60)
        } else {
            g.fps_limit
        };
        let budget = 1000. / fps as f32;
        self.gpu_spare = gpu.is_some_and(|v| v < budget * 0.50);
        let missed = frame > budget * 1.08;
        let cpu_bound = cpu > budget * 0.74 || missed && gpu.is_some_and(|v| v < budget * 0.72);
        if cpu_bound || frame < budget * 1.03 && cpu < budget * 0.58 {
            self.cpu_busy = cpu_bound;
        }
        let graphics_pressure = missed && gpu.map_or(cpu < budget * 0.60, |v| v > budget * 0.88);
        let spare = frame < budget * 0.80
            || frame <= budget * 1.04 && gpu.is_some_and(|v| v < budget * 0.74);
        self.pressure = if graphics_pressure {
            self.pressure + 1
        } else {
            0
        };
        self.headroom = if spare { self.headroom + 1 } else { 0 };
        if self.pressure >= 2 {
            self.detail_step = (self.detail_step + 1).min(2);
            self.pressure = 0;
        } else if self.headroom >= 12 {
            self.detail_step = self.detail_step.saturating_sub(1);
            self.headroom = 0;
        }
    }
}

#[derive(Resource, Default)]
struct Meter {
    start: Option<Instant>,
    settings: Option<Graphics>,
    frames: u32,
    frame_ms: f32,
    cpu_ms: f32,
    gpu_ms: f32,
    samples: u32,
    request_in: f32,
}

pub fn install(app: &mut App) {
    gpu::install(app);
    app.init_resource::<Balance>()
        .init_resource::<Meter>()
        .add_systems(First, start.after(bevy::time::TimeSystems))
        .add_systems(Last, finish);
}

fn start(mut meter: ResMut<Meter>) {
    // Measured after the frame limiter, before the game schedules.
    meter.start = Some(Instant::now());
}

#[allow(clippy::too_many_arguments)]
fn finish(
    mut meter: ResMut<Meter>,
    mut balance: ResMut<Balance>,
    samples: Res<gpu::Samples>,
    time: Res<Time<Real>>,
    g: Res<Graphics>,
    session: Res<Session>,
    menu: Res<Menu>,
    window: Single<&Window>,
    chunks: Res<ChunkEntities>,
) {
    if session.menu || meter.settings != Some(*g) {
        *balance = Balance {
            enabled: g.adaptive,
            ..default()
        };
        *meter = Meter {
            settings: Some(*g),
            ..default()
        };
        return;
    }
    let Some(start) = meter.start else { return };
    if !chunks.loaded()
        || menu.page == Page::Loading
        || session.slot != 0 && (!window.focused || session.paused)
    {
        return;
    }
    let dt = time.delta_secs() * 1000.;
    if dt <= 0. || dt > 250. {
        return;
    }
    meter.frames += 1;
    meter.frame_ms += dt;
    meter.cpu_ms += start.elapsed().as_secs_f32() * 1000.;
    meter.request_in -= dt;
    if meter.request_in <= 0. {
        samples.request();
        meter.request_in = 110.;
    }
    if let Some(ms) = samples.take() {
        meter.gpu_ms += ms;
        meter.samples += 1;
    }
    if meter.frame_ms >= 500. {
        let n = meter.frames as f32;
        let gpu = (meter.samples > 0).then(|| meter.gpu_ms / meter.samples as f32);
        balance.adjust(*g, meter.frame_ms / n, meter.cpu_ms / n, gpu);
        *meter = Meter {
            settings: Some(*g),
            request_in: meter.request_in,
            ..default()
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slow_frames_are_classified_and_recovery_has_hysteresis() {
        let mut b = Balance::default();
        let g = Graphics::default();
        b.adjust(g, 33., 2., Some(28.));
        assert_eq!(b.detail_step, 0);
        b.adjust(g, 33., 2., Some(28.));
        assert_eq!(b.detail_step, 1);
        assert!(b.occlusion_width() > 192 && !b.cpu_busy);
        assert!(b.graphics(g).shadow_distance < g.shadow_distance);
        assert_eq!(b.graphics(g).distance, g.distance);
        for _ in 0..11 {
            b.adjust(g, 16.7, 2., Some(9.));
        }
        assert_eq!(b.detail_step, 1);
        b.adjust(g, 16.7, 2., Some(9.));
        assert_eq!(b.detail_step, 0);
        for _ in 0..5 {
            b.adjust(g, 25., 21., Some(4.));
        }
        assert!(b.cpu_busy && b.occlusion_width() == 0);
        assert_eq!(b.graphics(g), g);
    }
    #[test]
    fn auto_may_reduce_multisampling_but_explicit_choices_are_kept() {
        let b = Balance {
            detail_step: 2,
            ..default()
        };
        let mut g = Graphics {
            quality: true,
            ..default()
        };
        assert_eq!(b.graphics(g).msaa(), Msaa::Off);
        assert_eq!(b.graphics(g).shadow_size(), 1024);
        g.antialiasing = Antialiasing::Msaa4;
        g.shadow_resolution = 4096;
        assert_eq!(b.graphics(g).msaa(), Msaa::Sample4);
        assert_eq!(b.graphics(g).shadow_size(), 4096);
    }
    #[test]
    fn caps_missing_timestamps_and_explicit_disable_are_respected() {
        let mut b = Balance::default();
        let mut g = Graphics {
            fps_limit: 30,
            ..default()
        };
        for _ in 0..10 {
            b.adjust(g, 33.5, 2., None);
        }
        assert_eq!(b.detail_step, 0);
        for _ in 0..8 {
            b.adjust(g, 50., 2., None);
        }
        assert_eq!(b.detail_step, 2);
        g.adaptive = false;
        b.adjust(g, 80., 50., Some(65.));
        assert_eq!(b.graphics(g), g);
        assert_eq!(b.detail_step, 0);
        assert!(!b.cpu_busy);
    }
}
