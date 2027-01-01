//! Two timestamps around Bevy's entire camera graph, sampled a few times
//! per second. The render thread never waits for a mapped buffer.
use bevy::{
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        graph::CameraDriverLabel,
        render_graph::{Node, NodeRunError, RenderGraph, RenderGraphContext, RenderLabel},
        renderer::{RenderContext, RenderDevice, RenderQueue},
    },
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, Ordering},
};

#[derive(Resource, Clone, Default)]
pub(super) struct Samples {
    requested: Arc<AtomicBool>,
    micros: Arc<AtomicU32>,
}

impl Samples {
    pub fn request(&self) {
        self.requested.store(true, Ordering::Relaxed);
    }

    pub fn take(&self) -> Option<f32> {
        let us = self.micros.swap(0, Ordering::Relaxed);
        (us > 0).then_some(us as f32 * 0.001)
    }
}

pub(super) fn install(app: &mut App) {
    let samples = Samples::default();
    app.insert_resource(samples.clone());
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .insert_resource(samples)
            .add_systems(RenderStartup, setup)
            .add_systems(Render, prepare.in_set(RenderSystems::Prepare))
            .add_systems(Render, read.in_set(RenderSystems::Cleanup));
    }
}

#[derive(Resource)]
struct Timer {
    queries: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    staging: wgpu::Buffer,
    busy: Arc<AtomicBool>,
    active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, RenderLabel)]
enum Stamp {
    Start,
    End,
}

fn setup(mut commands: Commands, device: Res<RenderDevice>, mut graph: ResMut<RenderGraph>) {
    use wgpu::{BufferUsages as Usage, Features};
    if !device
        .features()
        .contains(Features::TIMESTAMP_QUERY | Features::TIMESTAMP_QUERY_INSIDE_ENCODERS)
    {
        return;
    }
    let device = device.wgpu_device();
    let buffer = |usage| {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Frame timestamps"),
            size: 16,
            usage,
            mapped_at_creation: false,
        })
    };
    commands.insert_resource(Timer {
        queries: device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("Camera graph"),
            ty: wgpu::QueryType::Timestamp,
            count: 2,
        }),
        resolve: buffer(Usage::QUERY_RESOLVE | Usage::COPY_SRC),
        staging: buffer(Usage::MAP_READ | Usage::COPY_DST),
        busy: default(),
        active: false,
    });
    graph.add_node(Stamp::Start, Stamp::Start);
    graph.add_node(Stamp::End, Stamp::End);
    graph.add_node_edges((Stamp::Start, CameraDriverLabel, Stamp::End));
}

fn prepare(timer: Option<ResMut<Timer>>, samples: Res<Samples>) {
    if let Some(mut timer) = timer {
        timer.active =
            !timer.busy.load(Ordering::Acquire) && samples.requested.swap(false, Ordering::Relaxed);
    }
}

impl Node for Stamp {
    fn run(
        &self,
        _: &mut RenderGraphContext,
        render: &mut RenderContext,
        world: &World,
    ) -> Result<(), NodeRunError> {
        let timer = world.resource::<Timer>();
        if timer.active {
            let encoder = render.command_encoder();
            encoder.write_timestamp(&timer.queries, *self as u32);
            if *self == Self::End {
                encoder.resolve_query_set(&timer.queries, 0..2, &timer.resolve, 0);
                encoder.copy_buffer_to_buffer(&timer.resolve, 0, &timer.staging, 0, 16);
            }
        }
        Ok(())
    }
}

fn read(timer: Option<Res<Timer>>, samples: Res<Samples>, queue: Res<RenderQueue>) {
    let Some(timer) = timer.filter(|v| v.active) else {
        return;
    };
    let period = queue.get_timestamp_period();
    let output = samples.micros.clone();
    let buffer = timer.staging.clone();
    let busy = timer.busy.clone();
    busy.store(true, Ordering::Relaxed);
    timer
        .staging
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |result| {
            if result.is_ok() {
                let data = buffer.slice(..).get_mapped_range();
                let start = u64::from_ne_bytes(data[..8].try_into().unwrap());
                let end = u64::from_ne_bytes(data[8..].try_into().unwrap());
                let us = end.wrapping_sub(start) as f32 * period * 0.001;
                if (1.0..500_000.).contains(&us) {
                    output.store(us as u32, Ordering::Relaxed);
                }
                drop(data);
                buffer.unmap();
            }
            busy.store(false, Ordering::Release);
        });
}
