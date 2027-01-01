#import bevy_pbr::{forward_io::VertexOutput, mesh_view_bindings as scene}

#import "shaders/celestial.wgsl"::{solar_direction, daylight}
#import "shaders/clouds.wgsl"::{cloud_shadow, cloud_reflection, horizon_fade, atmosphere}

// Horizontal flow, stroke phase and strength at the waterline.
@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> wake: vec4<f32>;

@fragment
fn fragment(v: VertexOutput) -> @location(0) vec4<f32> {
    let delta = scene::view.world_position - v.world_position.xyz;
    let eye = normalize(delta);
    let sun = scene::lights.directional_lights[0].direction_to_light.xyz;
    let day = smoothstep(0.0,0.6,solar_direction().y);
    let sunlit = daylight();
    // Quantise ripples to the terrain's texel grid.
    let p = floor(v.world_position.xz*32.) / 32.;
    let t = scene::globals.time * 1.55;
    let wave = sin(6.7*p.y + t + sin(1.7*p.x-t*0.4)) + 0.42*sin(dot(p,vec2(4.3,12.4))-t*1.55);
    // Disturb only the water near the player. A crest moves outward on
    // each arm pull, stretching behind the swimmer during a sprint.
    var ripple = 0.;
    var bubbles = 0.;
    if wake.w > 0. && dot(delta.xz, delta.xz) < 12. {
        let local = p - scene::view.world_position.xz;
        let r = length(local + 0.16 * wake.xy) + 0.24 * dot(local, wake.xy);
        let envelope = wake.w * (1. - smoothstep(0.65, 2.6, r));
        ripple = sin(13.*r - 2.*wake.z + 0.24*wave) * envelope;
        bubbles = smoothstep(0.15, 0.69, ripple) * (0.65 + 0.24 * wave);
    }
    let n = normalize(vec3(0.04*cos(p.x*3. + p.y+t) + 0.09*ripple,1.,0.058*wave - 0.08*ripple));
    let fresnel = pow(max(1.-abs(dot(eye,n)),0.),3.);
    let above = delta.y > 0.;
    let sky_base = mix(vec3(0.30,0.64,1.),vec3(1.,0.51,0.19),1.-day);
    var sky = sky_base;
    if above {
        let reflection = cloud_reflection(v.world_position.xyz,reflect(-eye,n));
        sky = mix(sky_base,mix(vec3(1.03,0.60,0.36),vec3(1.28,1.35,1.43),day),0.72*reflection);
    }
    let blocks = v.color.r * 16.;
    let depth = 1. - exp2(-0.31 * blocks);
    let base = mix(vec3(0.016,0.53,0.50),vec3(0.012,0.105,0.31),depth);
    let spec = pow(max(dot(reflect(-sun,n),eye),0.),160.) * (0.46 + 0.21*wave);
    let shore = v.color.g + 0.12*wave + 0.075*sin(dot(p,vec2(2.4,3.8))+t*0.7);
    let lace = smoothstep(0.42, 0.49, shore) * (1. - smoothstep(0.49, 0.56, shore));
    let foam = max(bubbles, smoothstep(0.74,0.98,shore) + lace * (0.25 + 0.12*wave));
    let shimmer= smoothstep(1.25,1.42,wave);
    var rgb = mix(base,sky,0.055+0.65*fresnel)+vec3(0.048,0.105,0.14)*shimmer;
    let reflection_tint = mix(vec3(0.37,0.64,1.0),vec3(1.,0.91,0.64),sunlit);
    rgb = mix(rgb,vec3(0.64,0.98,0.96),foam*0.76)*(0.42+0.58*day);
    rgb *= mix(vec3(0.07,0.20,0.48),vec3(1.),sunlit);
    rgb += reflection_tint * spec * mix(0.82,1.6,sunlit) * smoothstep(0.,0.13,sun.y);
    // Exponential attenuation. A knee-deep ford reveals the bed, a
    // six-block channel absorbs most of it. Grazing angles see more sky.
    let path = blocks * (1. + 0.45 * (1. - abs(eye.y)));
    let transmission = 0.84 * exp2(-0.47 * path);
    let alpha = clamp(1. - transmission * (1. - 0.86 * fresnel) + 0.23 * foam + spec, 0., 0.999);
    rgb *= cloud_shadow(v.world_position.xyz, sun);
    let distance = length(delta);
    let haze = horizon_fade(delta,distance);
    return vec4(atmosphere(rgb,-eye,distance,v.position.xy,haze),alpha);
}
