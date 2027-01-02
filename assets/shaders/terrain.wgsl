// Matte terrain: one sun, sky hemisphere and warm ground bounce.
#import bevy_pbr::{
    forward_io::VertexOutput, shadows,
    mesh_view_bindings as scene, mesh_view_types,
    pbr_bindings::{base_color_texture, base_color_sampler},
}

#import "shaders/celestial.wgsl"::{orbit, solar_direction, daylight}
#import "shaders/clouds.wgsl"::{cloud_shadow, horizon_fade, atmosphere}
@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> lanterns: array<vec4<f32>, 8>;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var<uniform> visuals: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(109) var<uniform> season: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(106) var<uniform> hearths: array<vec4<f32>, 4>;

@fragment
fn fragment(v: VertexOutput) -> @location(0) vec4<f32> {
    let texel = textureSample(base_color_texture, base_color_sampler, v.uv) * v.color;
    if texel.a < 0.5 { discard; }
    let n = v.world_normal;
    let eye = scene::view.world_position - v.world_position.xyz;
    let distance = length(eye);
    // Preserve cutout silhouettes, but skip lighting beyond fully opaque linear fog.
    let haze = horizon_fade(eye,distance);
    let inv_distance = 1.0 / max(distance,0.001);
    var color = vec3(0.);
    if haze < 1.0 {
        color = surface(v,texel,n,eye,distance,inv_distance,haze);
    }
    return vec4(atmosphere(color,-eye * inv_distance,distance,v.position.xy,haze),1.);
}

fn surface(v: VertexOutput, texel: vec4<f32>, n: vec3<f32>, eye: vec3<f32>,
           distance: f32, inv_distance: f32, haze: f32) -> vec3<f32> {
    let sun = &scene::lights.directional_lights[0];
    let l = (*sun).direction_to_light.xyz;
    let noon = smoothstep(0.04, 0.85, solar_direction().y);
    let sunlit = daylight();
    // Irradiance is evaluated only along the six block normals. No live IBL bake.
    let bounce = vec3(0.064, 0.052, 0.040);
    let sky = vec3(0.070, 0.099, 0.145);
    var light = mix(bounce, sky, n.y * 0.5 + 0.5) * (0.50 + 0.58 * noon) * visuals.w;
    // Below the deepest seabed there is no direct sunlight. Fade towards
    // cool reflected light before adding the local lantern contribution.
    let skylight = smoothstep(-66.0, -44.0, v.world_position.y);
    light *= mix(vec3(0.24,0.39,0.72),vec3(1.),sunlit);
    light *= mix(vec3(0.52,0.61,0.76), vec3(1.0), skylight);
    let incidence = dot(n,l) * skylight * smoothstep(0.,0.12,l.y);
    if incidence > 0.0 && scene::lights.n_directional_lights > 0u {
        var visibility = 1.0;
        if ((*sun).flags & mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
            let z = (scene::view.view_from_world * v.world_position).z;
            // The final cascade has no successor to blend with. Fade radially
            // before its far plane so turning the camera never sweeps a line across water or land.
            let last = max(1u, (*sun).num_cascades) - 1u;
            let reach = (*sun).cascades[last].far_bound;
            if distance < reach {
                let weight = 1.0 - smoothstep(reach * 0.76, reach, distance);
                visibility = mix(1.0, shadows::fetch_directional_shadow(0u, v.world_position, n, z), weight);
            }
        }
        visibility *= cloud_shadow(v.world_position.xyz, l);
        let warmth = mix(vec3(1.0,0.51,0.26), vec3(1.0,0.97,0.90), noon);
        let direct = mix(vec3(0.06,0.11,0.26),warmth,sunlit);
        light += direct * (0.30 * incidence * visibility);
    }
    // A soft backlight for green foliage, strongest when viewed toward the sun.
    let forward = max(0.0, -dot(eye,l)*inv_distance);
    let green = smoothstep(0.035,0.16,texel.g-max(texel.r,texel.b));
    light += green * sunlit * vec3(0.078,0.045,0.012) * (0.42 + forward*forward);
    if lanterns[0].w > 0.0 {
        for (var i = 0u; i < 8u; i++) {
            let orb = lanterns[i];
            if orb.w == 0.0 { break; }
            let delta = orb.xyz - v.world_position.xyz;
            let d2 = dot(delta, delta);
            if d2 < 64.0 {
                let facing = max(dot(n, delta) * inverseSqrt(max(d2, 0.001)), 0.0);
                let falloff = (1.0 - smoothstep(0.0, 64.0, d2)) / (1.0 + 0.105 * d2);
                light += vec3(0.78,0.51,0.19) * orb.w * falloff * (0.23 + 0.77 * facing);
            }
        }
    }
    if hearths[0].w > 0. {
        for (var i = 0u; i < 4u; i++) {
            if hearths[i].w == 0. { break; }
            let delta = hearths[i].xyz - v.world_position.xyz;
            let d2 = dot(delta, delta);
            if d2 < 36.0 {
                let t = scene::globals.time + dot(hearths[i].xz, vec2(0.13,0.07));
                let flicker = 0.95 + 0.07 * sin(11.0 * t) + 0.04 * sin(19.0 * t);
                let diffuse = max(dot(n,delta) * inverseSqrt(max(d2,0.001)),0.);
                let falloff = (1.0 - smoothstep(0.,36.,d2)) / (1. + 0.48 * d2);
                light += vec3(1.25, 0.42, 0.09) * hearths[i].w * flicker * falloff * (0.15 + 0.85 * diffuse);
            }
        }
    }
    let tint = mix(vec3(1.0), vec3(1.05, 0.96, 0.84), clamp(visuals.z, 0.0, 1.0));
    let seasonal = vec3(texel.r, 0., texel.b) * (0.84 - 0.28 * season.w) + texel.g * season.rgb;
    // Frost settles on upper faces only. Keep the colour variation of the grass.
    let frost = season.w * max(0., n.y) * skylight;
    let frosted = vec3(0.58, 0.69, 0.79) * (0.48 + 0.5 * texel.g);
    let pigment = mix(texel.rgb, mix(seasonal, frosted, frost), green);
    let lit = pigment * light * orbit.y * scene::view.exposure * tint;
    let luminance = dot(lit, vec3(0.2126, 0.7152, 0.0722));
    // Pivot contrast at middle gray in linear space rather than clipping dark slopes.
    let pivot = mix(0.024,0.18,sunlit);
    let graded = (mix(vec3(luminance), lit, visuals.x) - vec3(pivot)) * visuals.y + vec3(pivot);
    let air = mix(vec3(0.33,0.52,0.76),vec3(1.12,0.75,0.42),forward*forward*forward);
    return mix(graded,mix(vec3(0.04,0.07,0.13),air,sunlit),0.24*haze);
}
