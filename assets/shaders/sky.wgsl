// The shell follows the camera. Cloud coordinates stay in world space.
#import bevy_pbr::{forward_io::VertexOutput, mesh_view_bindings as scene}
#import "shaders/clouds.wgsl"::cloud_view
#import "shaders/celestial.wgsl"::sky_radiance

@fragment
fn fragment(v: VertexOutput) -> @location(0) vec4<f32> {
    // The sea floor can be deeper than the visible terrain. Use the same
    // water fog as the seabed for rays that miss all streamed geometry.
    if scene::fog.be.x <= 0. && scene::fog.be.y > 0. && scene::fog.base_color.a > 0. {
        return vec4(scene::fog.base_color.rgb,1.);
    }
    let ray = normalize(v.world_position.xyz - scene::view.world_position);
    return vec4(cloud_view(sky_radiance(ray),ray,1000.,v.position.xy),1.);
}
