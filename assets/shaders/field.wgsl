// Cutouts share the solid terrain's fragment shaders. Both the depth and
// colour passes evaluate the same continuous wind from a fixed root.
#import bevy_pbr::{mesh_functions, mesh_view_bindings as scene, view_transformations::position_world_to_clip}
#ifdef PREPASS_PIPELINE
#import bevy_pbr::prepass_io::{Vertex, VertexOutput}
#import bevy_render::globals::Globals
// Bevy's prepass uses the compact view layout (0 view, 1 globals).
@group(0) @binding(1) var<uniform> field_time: Globals;
#else
#import bevy_pbr::forward_io::{Vertex, VertexOutput}
#endif

@group(#{MATERIAL_BIND_GROUP}) @binding(108) var<uniform> foliage: vec4<f32>;

@vertex
fn vertex(input: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let transform = mesh_functions::get_world_from_local(input.instance_index);
    var world = mesh_functions::mesh_position_local_to_world(transform, vec4(input.position,1.0));
    let tag = u32(round(input.color.a * 255.0));
    let root = floor(world.xz)+vec2(0.5);
    let far = (tag & 128u) != 0u;
    if far {
        let sight = scene::view.world_position.xz - root;
        let right = vec2(sight.y, -sight.x) * inverseSqrt(max(0.01,dot(sight,sight)));
        let edge = root + right * ((world.x - root.x) * 2.0);
        world.x = edge.x;
        world.z = edge.y;
    }
    let blade = tag & 63u;
    let low = (tag & 64u) != 0u;
    var scale = 1.;
#ifdef SUN_DEPTH
    // Tiny decorative grass never writes to the solar map.
    if low { scale = 0.; }
#else
    let range = distance(scene::view.world_position.xz, world.xz);
    // Keep a smooth outer edge even with fog off. The shorter tier fades
    // out before chunks switch to the far mesh.
    let reach = select(foliage.y, min(foliage.y, 44.), low);
    scale = 1. - smoothstep(max(0., reach - min(16.,reach * 0.26)),reach,range);
    if low {
        scale *= foliage.z;
    }
#endif
    // A card is rooted at an integer block height. Only its tips move.
    if blade != 0u && scale < 1. {
        let ground = ceil(world.y) - 1.;
        world.y = mix(ground,world.y,scale);
    }
    let flexibility = (f32(blade) - 1.) * (1. / 62.) * foliage.x * scale;
    if flexibility > 0. {
        // Speeds are whole turns over Bevy's 3600 second clock period.
#ifdef PREPASS_PIPELINE
        let t = field_time.time * (6.2831853/3600.);
#else
        let t = scene::globals.time * (6.2831853/3600.);
#endif
        let wave = dot(world.xz,vec2(0.37,0.19));
        let gust = sin(wave - 1224.0*t);
        let ripple = sin(wave*1.72 + world.z*0.41 - 2462.*t);
        let bend = (0.36 + 0.46*gust + 0.18*ripple)*flexibility;
        world.x += 0.115*bend;
        world.z += 0.041*bend;
        world.y -= 0.012*bend*bend;
    }
    out.position = position_world_to_clip(world.xyz);
    out.world_position = world;
    out.uv = input.uv;
    out.color = vec4(input.color.rgb, 1.);
#ifdef VERTEX_OUTPUT_INSTANCE_INDEX
    out.instance_index = input.instance_index;
#endif
#ifdef UNCLIPPED_DEPTH_ORTHO_EMULATION
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.);
#endif
#ifndef PREPASS_PIPELINE
    out.world_normal = vec3(0.,1.,0.);
#endif
    return out;
}
