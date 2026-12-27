// Inside a camera-centred shell; sample in world space so turning does not turn the sky.
#import bevy_pbr::{forward_io::VertexOutput, mesh_view_bindings as scene,
    pbr_bindings::{base_color_texture, base_color_sampler}}
@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> visuals: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var<uniform> cloud_settings: vec4<f32>;

@fragment
fn fragment(v: VertexOutput) -> @location(0) vec4<f32> {
    let ray = normalize(v.world_position.xyz - scene::view.world_position);
    let sun = scene::lights.directional_lights[0].direction_to_light.xyz;
    let day = smoothstep(0.06, 0.62, sun.y);
    let height = max(ray.y, 0.0);
    let horizon = mix(vec3(1.35,0.60,0.30),vec3(0.66,0.87,1.14),day);
    let zenith = mix(vec3(0.065,0.08,0.20),vec3(0.055,0.245,0.655),day);
    var rgb = mix(horizon, zenith, 1.0-exp2(-4.3*height));
    let delta = 1.0-clamp(dot(ray,sun),0.0,1.0);
    let glow = vec3(1.0,0.77,0.42)*(0.35*exp2(-9.0*delta)+1.4*exp2(-140.0*delta));
    rgb += glow;
    // Avoid the cloud texture fetch entirely when clouds are disabled.
    if visuals.x > 0.0 && cloud_settings.x > 0.0 && height > 0.05 {
        let uv = fract(ray.xz * (0.12/max(height,0.04)) + vec2(0.37,0.25));
        let density = textureSampleLevel(base_color_texture,base_color_sampler,uv,0.0).r;
        let cover = smoothstep(0.05,0.29,height)*smoothstep(0.215,0.38,density);
        let cloud = mix(horizon,vec3(1.95,1.83,1.62),smoothstep(0.21,0.42,density));
        rgb = mix(rgb,cloud+glow,cover*0.88*visuals.x*cloud_settings.x);
    }
    rgb += vec3(9.0,7.0,4.0)*(1.0-smoothstep(0.00048,0.00063,delta));
    let luminance = dot(rgb, vec3(0.2126, 0.7152, 0.0722));
    rgb = (mix(vec3(luminance), rgb, visuals.y) - vec3(0.5)) * visuals.z + vec3(0.5);
    rgb *= mix(vec3(1.0), vec3(1.06, 0.96, 0.84), clamp(visuals.w, 0.0, 1.0));
    return vec4(rgb,1.0);
}
