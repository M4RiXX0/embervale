// Matte terrain: one sun, sky hemisphere and warm ground bounce.
#import bevy_pbr::{
    forward_io::VertexOutput, shadows, fog,
    mesh_view_bindings as scene, mesh_view_types,
    pbr_bindings::{base_color_texture, base_color_sampler},
}

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> lantern: f32;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var<uniform> visuals: vec4<f32>;

@fragment
fn fragment(v: VertexOutput) -> @location(0) vec4<f32> {
    let texel = textureSample(base_color_texture, base_color_sampler, v.uv) * v.color;
    if texel.a < 0.5 { discard; }
    let n = v.world_normal;
    let eye = scene::view.world_position - v.world_position.xyz;
    let distance = length(eye);
    // Preserve cutout silhouettes, but skip lighting beyond fully opaque linear fog.
    if scene::fog.be.y > scene::fog.be.x && distance >= scene::fog.be.y && scene::fog.base_color.a == 1.0 {
        return vec4(scene::fog.base_color.rgb, 1.0);
    }
    let sun = &scene::lights.directional_lights[0];
    let l = (*sun).direction_to_light.xyz;
    let noon = smoothstep(0.04, 0.85, l.y);
    // Irradiance is evaluated only along the six block normals. No live IBL bake.
    let bounce = vec3(0.064, 0.052, 0.040);
    let sky = vec3(0.070, 0.099, 0.145);
    var light = mix(bounce, sky, n.y * 0.5 + 0.5) * (0.50 + 0.58 * noon) * visuals.w;
    // Below the deepest seabed there is no direct sunlight. Fade towards
    // cool reflected light before adding the local lantern contribution.
    let daylight = smoothstep(-66.0, -44.0, v.world_position.y);
    light *= mix(vec3(0.52,0.61,0.76), vec3(1.0), daylight);
    let incidence = dot(n,l) * daylight;
    if incidence > 0.0 && scene::lights.n_directional_lights > 0u {
        var visibility = 1.0;
        if ((*sun).flags & mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
            let z = (scene::view.view_from_world * v.world_position).z;
            visibility = shadows::fetch_directional_shadow(0u, v.world_position, n, z);
        }
        let warmth = mix(vec3(1.0,0.51,0.26), vec3(1.0,0.97,0.90), noon);
        light += warmth * (0.30 * incidence * visibility);
    }
    // A soft backlight for green foliage, strongest when viewed toward the sun.
    let inv_distance = 1.0 / max(distance,0.001);
    let forward = max(0.0, -dot(eye,l)*inv_distance);
    let green = smoothstep(0.035,0.16,texel.g-max(texel.r,texel.b));
    light += green * vec3(0.078,0.045,0.012) * (0.42 + forward*forward);
    if lantern > 0.0 && distance < 8.0 {
        let facing = max(dot(n,eye) * inv_distance,0.0);
        let falloff = 1.0 - smoothstep(0.0,8.0,distance);
        light += vec3(0.46,0.29,0.10) * falloff * (0.32 + 0.68 * facing);
    }
    let tint = mix(vec3(1.0), vec3(1.05, 0.96, 0.84), clamp(visuals.z, 0.0, 1.0));
    // Olive highlights and cooler foliage in shade, using the existing green mask.
    let pigment = mix(texel.rgb, texel.rgb * vec3(0.92,0.70,0.92)
        + texel.g * vec3(0.10,0.0,0.085), green);
    let lit = pigment * light * (*sun).color.rgb * scene::view.exposure * tint;
    let luminance = dot(lit, vec3(0.2126, 0.7152, 0.0722));
    // Pivot contrast at middle gray in linear space rather than clipping dark slopes.
    let graded = (mix(vec3(luminance), lit, visuals.x) - vec3(0.18)) * visuals.y + vec3(0.18);
    let haze = smoothstep(scene::fog.be.x, max(scene::fog.be.x + 0.01, scene::fog.be.y), distance) * scene::fog.base_color.a;
    let air = mix(vec3(0.33,0.52,0.76),vec3(1.12,0.75,0.42),forward*forward*forward);
    let color = vec4(mix(graded,air,0.24*haze),1.0);
    return fog::linear_fog(scene::fog, color, distance, vec3(0.0));
}
