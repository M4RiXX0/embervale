#import bevy_pbr::{
    prepass_io,
    pbr_bindings::{base_color_texture, base_color_sampler},
}

#ifdef SUN_DEPTH
// Use a linear footprint for sub-texel leaves moving across the sun's
// grid. The colour and camera depth passes keep crisp, matching cutouts.
@group(#{MATERIAL_BIND_GROUP}) @binding(104) var linear_filter: sampler;
#endif

// Chunk atlas UVs are already final. All terrain uses the same white mask material.
@fragment
#ifdef PREPASS_FRAGMENT
fn fragment(v: prepass_io::VertexOutput) -> prepass_io::FragmentOutput {
#else
fn fragment(v: prepass_io::VertexOutput) {
#endif
    // Dirt through LogSide are fully opaque. Keep derivatives uniform across
    // quad lanes even when the texture access is skipped for solid terrain.
    let dx = dpdx(v.uv);
    let dy = dpdy(v.uv);
    if v.uv.y >= 1.0 / 12.0 || v.uv.x >= 5.0 / 10.0 {
#ifdef SUN_DEPTH
        let alpha = textureSampleGrad(base_color_texture, linear_filter, v.uv, dx, dy).a;
#else
        let alpha = textureSampleGrad(base_color_texture, base_color_sampler, v.uv, dx, dy).a;
#endif
        if alpha < 0.5 { discard; }
    }
#ifdef PREPASS_FRAGMENT
    var out: prepass_io::FragmentOutput;
#ifdef UNCLIPPED_DEPTH_ORTHO_EMULATION
    out.frag_depth = v.unclipped_depth;
#endif
    return out;
#endif
}