// The same world-space volume is integrated up to the visible surface on
// land and water, or up to the atmospheric horizon for the sky.
#import bevy_pbr::mesh_view_bindings as scene

// Coverage, base altitude in blocks, wind multiplier and maximum ray samples.
@group(#{MATERIAL_BIND_GROUP}) @binding(102) var<uniform> weather: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(103) var vapour: texture_3d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(104) var vapour_sampler: sampler;

#import "shaders/celestial.wgsl"::{sky_style, sky_radiance, solar_direction, daylight}

const THICKNESS: f32 = 58.0;
const RANGE: f32 = 900.0;
const TEXELS: vec3<f32> = vec3(1.0/640.0, 1.0/THICKNESS, 1.0/640.0);

fn field_position(p: vec3<f32>) -> vec3<f32> {
    // At each wind setting the 3600 second clock wraps by whole tile periods.
    let wind = scene::globals.time * weather.z / 3600.0;
    return (p - vec3(0., weather.y, 0.)) * TEXELS + vec3(0.21 - wind*8., 0., 0.37 - wind*4.);
}

fn cloud_shadow(p: vec3<f32>, sun: vec3<f32>) -> f32 {
    let strength = sky_style.x * 0.36;
    if weather.x <= 0.0 || strength <= 0.0 || sun.y < 0.06 || p.y >= weather.y + THICKNESS {
        return 1.0;
    }
    let h = weather.y + THICKNESS * 0.42;
    let projected = p + sun * (max(h - p.y, 0.0) / sun.y);
    let sample = textureSampleLevel(vapour, vapour_sampler, field_position(projected), 0.0);
    let edge = 0.93 - 0.6 * weather.x;
    let strength_on_ground = smoothstep(edge - 0.13, edge + 0.21, sample.r);
    return 1.0 - strength * strength_on_ground * smoothstep(0.06,0.30,sun.y) * smoothstep(0.,0.15,weather.x);
}

// A single filtered sample provides the low-frequency sky reflection on
// ripples. Use the same height and wind as the volume and its moving shadows.
fn cloud_reflection(p: vec3<f32>, ray: vec3<f32>) -> f32 {
    if weather.x <= 0. || ray.y < 0.06 { return 0.; }
    let h = weather.y + THICKNESS * 0.42;
    let dist = (h - p.y) / ray.y;
    if dist <= 0. || dist >= RANGE { return 0.; }
    let uvw = field_position(p + ray * dist);
    let sample = textureSampleLevel(vapour, vapour_sampler, uvw, 0.);
    let edge = 0.93 - 0.6 * weather.x;
    return smoothstep(edge - 0.08, edge + 0.18, sample.r) * (1.-smoothstep(250., RANGE, dist))
        * smoothstep(0.,0.15,weather.x);
}

fn cloud_view(background: vec3<f32>, ray: vec3<f32>, limit: f32, pixel: vec2<f32>) -> vec3<f32> {
    if weather.x <= 0.0 {
        return background;
    }
    let origin = scene::view.world_position;
    let bottom = weather.y - origin.y;
    let top = bottom + THICKNESS;
    let last_y = ray.y * min(limit, RANGE);
    if bottom > max(0.,last_y) || top < min(0.,last_y) {
        return background;
    }
    let dy = select(min(ray.y,-0.0001),max(ray.y,0.0001),ray.y >= 0.);
    let start = max(min(bottom / dy,top / dy),0.0);
    let end = min(max(bottom / dy,top / dy),min(limit,RANGE));
    if end <= start {
        return background;
    }

    let sun = scene::lights.directional_lights[0].direction_to_light.xyz;
    let solar = solar_direction();
    let day = smoothstep(0.06,0.62,solar.y);
    let sunlight = daylight();
    let sunward = max(dot(ray,sun),0.);
    let halo = exp2(14. * (sunward - 1.)) * smoothstep(0.,0.07,sun.y);
    let twilight = mix(vec3(2.1,0.89,0.38),vec3(2.06,2.01,1.93),day);
    let white = mix(vec3(0.14,0.24,0.44),twilight,sunlight);
    let shade = mix(vec3(0.008,0.016,0.047),mix(vec3(0.28,0.18,0.26),vec3(0.39,0.52,0.72),day),sunlight);
    let edge = 0.93 - weather.x * 0.60;
    let extinction = 0.16 * smoothstep(0.,0.15,weather.x);
    // Keep short paths smooth with a stable spatial dither. Never march in
    // front of the volume, behind an opaque mountain, or past a dense core.
    let steps = min(weather.w, max(2.,ceil((end - start) * (weather.w / THICKNESS))));
    let stride = (end - start) / steps;
    // At grazing angles concentrate samples near the viewer. Stratify
    // over the entire interval to avoid horizontal bands inside a bank.
    let curve = 0.85 * smoothstep(90.,400.,end-start);
    let initial = stride * (1. - curve + curve / steps);
    let increment = stride * 2. * curve / steps;
    let jitter = fract(52.982 * fract(dot(floor(pixel),vec2(0.06711056,0.00583715))));
    let uvw = field_position(origin);
    let dir = ray * TEXELS;
    var base = start;
    var span = initial;
    var transmittance = 1.;
    var scattered = vec3(0.);
    for (var i = 0u; i < u32(steps); i += 1u) {
        let dist = base + span * jitter;
        let p = uvw + dist * dir;
        let sample = textureSampleLevel(vapour, vapour_sampler, p, 0.);
        if sample.r > edge - 0.06 {
            var field = sample.r;
            if weather.w > 10. && field < edge + 0.20 {
                let detail_uv = vec3(p.x * 6. + p.y * 0.32, 0.31 + p.y * 0.12, p.z * 6. - p.y * 0.43);
                let detail = textureSampleLevel(vapour, vapour_sampler, detail_uv, 0.).r;
                field += (detail - 0.5) * 0.12;
            }
            let density = smoothstep(edge,edge + 0.11,field);
            let sunlight = textureSampleLevel(vapour, vapour_sampler, p + 11. * sun * TEXELS, 0.).r;
            let direct = 1.0 - smoothstep(edge - 0.04,edge + 0.21, sunlight);
            let rim = halo * (1.0 - density) * (0.35 + direct);
            let light = clamp(0.55 * mix(0.48,direct,smoothstep(0.,0.09,sun.y)) + 0.39 * sample.g + p.y * 0.13, 0., 1.);
            let cloud = mix(shade,white,light) + white * (rim + 0.125 * halo);
            let aerial = smoothstep(160., RANGE, dist);
            let opacity = 1. - exp2(-extinction * span * density * (1. - aerial));
            scattered += transmittance * opacity * mix(cloud,background,aerial);
            transmittance *= 1.0 - opacity;
            if transmittance < 0.015 { break; }
        }
        base += span;
        span += increment;
    }
    return background * transmittance + scattered;
}

// Chunks are streamed in the XZ plane. Do not lose the valley immediately
// below a summit to a spherical fog cutoff. Water still uses radial fog.
fn horizon_fade(delta: vec3<f32>, distance: f32) -> f32 {
    let a = scene::fog.be.x;
    let b = scene::fog.be.y;
    if b <= a || scene::fog.base_color.a == 0.0 { return 0.; }
    if a <= 0. { return min(1.,distance/b); }
    return smoothstep(a,b,length(delta.xz));
}

fn atmosphere(color: vec3<f32>, ray: vec3<f32>, distance: f32, pixel: vec2<f32>, haze: f32) -> vec3<f32> {
    var background = color;
    var limit = distance;
    if haze > 0.0 {
        if scene::fog.be.x <= 0.0 {
            return mix(color,scene::fog.base_color.rgb,haze);
        }
        // At the horizon the surface and sky need the same colour and cloud path.
        background = mix(color,sky_radiance(ray),haze);
        limit = mix(distance,RANGE,haze*haze);
    }
    return cloud_view(background,ray,limit,pixel);
}
