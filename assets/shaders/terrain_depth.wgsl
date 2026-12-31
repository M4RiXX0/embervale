#import bevy_pbr::{
    prepass_io,
    mesh_view_bindings::view,
    pbr_bindings::{base_color_texture, base_color_sampler},
}

// Chunk atlas UVs are already final. All terrain uses the same white mask material.
@fragment
#ifdef PREPASS_FRAGMENT
fn fragment(v: prepass_io::VertexOutput) -> prepass_io::FragmentOutput {
#else
fn fragment(v: prepass_io::VertexOutput) {
#endif
    // Dirt through LogTop are fully opaque. Keep derivatives uniform across
    // quad lanes even when the texture access is skipped for solid terrain.
    let dx = dpdx(v.uv);
    let dy = dpdy(v.uv);
    if v.uv.y >= 1.0 / 9.0 || v.uv.x >= 6.0 / 10.0 {
        let bias = exp2(view.mip_bias);
        let alpha = textureSampleGrad(base_color_texture, base_color_sampler, v.uv, dx * bias, dy * bias).a;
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