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
    let alpha = textureSampleBias(base_color_texture, base_color_sampler, v.uv, view.mip_bias).a;
    if alpha < 0.5 { discard; }
#ifdef PREPASS_FRAGMENT
    var out: prepass_io::FragmentOutput;
#ifdef UNCLIPPED_DEPTH_ORTHO_EMULATION
    out.frag_depth = v.unclipped_depth;
#endif
    return out;
#endif
}