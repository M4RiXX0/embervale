// Axis-aligned terrain in 12 bytes, including UV and tint. The mesh tag is
// the canonical chunk, the instance transform translates wrapped copies.
#import bevy_pbr::{mesh_functions, view_transformations::position_world_to_clip}
#ifdef PREPASS_PIPELINE
#import bevy_pbr::prepass_io::VertexOutput
#else
#import bevy_pbr::forward_io::VertexOutput
#endif

struct Voxel {
    @builtin(instance_index) instance: u32,
    @location(0) point: u32,
#ifdef PREPASS_PIPELINE
    @location(1) uv: vec2<f32>,
    @location(7) tint: vec4<f32>,
#else
    @location(2) uv: vec2<f32>,
    @location(5) tint: vec4<f32>,
#endif
}

@vertex
fn vertex(input: Voxel) -> VertexOutput {
    var out: VertexOutput;
    let bits = input.point;
    let code = u32(round(input.tint.a * 255.));
    let tag = mesh_functions::get_tag(input.instance);
    let origin = vec2<f32>(vec2<i32>(i32(tag << 16u) >> 16u, i32(tag) >> 16u)) * 16.;
    let xz = origin + vec2<f32>(vec2(bits & 2047u, (bits >> 11u) & 2047u)) * (1. / 64.);
    let height = f32(bits >> 22u) - 256. + f32(code >> 3u) * (1. / 32.);
    let transform = mesh_functions::get_world_from_local(input.instance);
    let world = mesh_functions::mesh_position_local_to_world(transform, vec4(xz.x, height, xz.y, 1.));
    out.position = position_world_to_clip(world.xyz);
    out.world_position = world;
    out.uv = input.uv;
    out.color = vec4(input.tint.rgb, 1.);
#ifdef VERTEX_OUTPUT_INSTANCE_INDEX
    out.instance_index = input.instance;
#endif
#ifdef UNCLIPPED_DEPTH_ORTHO_EMULATION
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.);
#endif
#ifndef PREPASS_PIPELINE
    let axis = (code >> 1u) & 3u;
    let sign = select(1., -1., (code & 1u) != 0u);
    out.world_normal = select(vec3(0.), vec3(sign), vec3(axis) == vec3(0u, 1u, 2u));
#endif
    return out;
}
