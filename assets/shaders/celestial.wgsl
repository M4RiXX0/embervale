// The same sky is used behind clouds, on water and in the distant terrain fog.
#import bevy_pbr::mesh_view_bindings as scene

@group(#{MATERIAL_BIND_GROUP}) @binding(105) var<uniform> sky_style: vec4<f32>;
// Sign of the active body (+1 sun, -1 moon) and reference solar illuminance.
// The view already supplies its direction, including when time is moving.
@group(#{MATERIAL_BIND_GROUP}) @binding(107) var<uniform> orbit: vec2<f32>;

fn solar_direction() -> vec3<f32> {
    return scene::lights.directional_lights[0].direction_to_light.xyz * orbit.x;
}

fn daylight() -> f32 {
    return smoothstep(-0.22,0.12,solar_direction().y);
}

fn cell_random(cell: vec2<f32>) -> vec3<f32> {
    var p = fract(vec3(cell.xyx) * vec3(0.1031,0.1030,0.0973));
    p += dot(p,p.yxz + vec3(33.33));
    return fract((p.xxy + p.yxx)*p.zyx);
}

fn starlight(ray: vec3<f32>) -> vec3<f32> {
    // Stereographic projection has no seam in the visible hemisphere. Scale
    // the smallest stars with the pixel footprint to keep them from flashing.
    let scale = 136.0 / (1.0+ray.y);
    let uv = ray.xz * scale;
    let seed = cell_random(floor(uv));
    if seed.z < 0.79 { return vec3(0.); }
    let delta = fract(uv) - (seed.xy * 0.64 + vec2(0.18));
    let magnitude = (seed.z - 0.79) / 0.21;
    let pixel = scale * 2.0 / (scene::view.viewport.w * scene::view.clip_from_view[1][1]);
    let size = max(0.05 + 0.067*magnitude*magnitude, 0.57 * pixel);
    let distance = dot(delta,delta) / (size * size);
    let twinkle = 0.91 + 0.09 * sin(1.7 * scene::globals.time + 61. * seed.x);
    let star = exp2(-1.6*distance) * (0.25 + 2.1*magnitude*magnitude);
    return mix(vec3(0.57,0.78,1.0),vec3(1.,0.9,0.68),seed.y) * star * twinkle;
}

fn maria(uv: vec2<f32>, center: vec2<f32>, r: f32) -> f32 {
    let d = uv - center;
    return 1.0 - smoothstep(0.68*r*r,r*r,dot(d,d));
}

fn lunar_disc(ray: vec3<f32>, moon: vec3<f32>) -> vec3<f32> {
    let alignment = max(dot(ray,moon),0.);
    let delta = 1.0 - min(1.0,alignment);
    var rgb = vec3(0.35,0.59,1.0) * (0.09*exp2(-17.*delta) + 0.38*exp2(-370.*delta));
    if delta < 0.0014 {
        let east = normalize(vec3(1.,0.,0.45));
        let north = cross(east,moon);
        let uv = vec2(dot(ray,east),dot(ray,north)) / 0.046;
        let r2 = dot(uv,uv);
        let rim = sqrt(max(1.0 - r2,0.0));
        let basalt = max(max(maria(uv,vec2(-0.29,0.27),0.38), maria(uv,vec2(-0.52,-0.05),0.19)),
            max(maria(uv,vec2(0.21,0.39),0.20),maria(uv,vec2(0.43,0.15),0.13)));
        let dust = 0.93 + 0.07 * cell_random(floor(uv*16.)).z;
        let albedo = (1.55 - 0.62*basalt + 0.23*rim - 0.30*uv.x)*dust;
        let edge = 1. - smoothstep(0.94,1.06,r2);
        rgb += vec3(0.78,0.89,1.) * albedo * edge;
    }
    return rgb;
}

fn sky_radiance(ray: vec3<f32>) -> vec3<f32> {
    let sun = solar_direction();
    let day = smoothstep(0.06, 0.62, sun.y);
    let light = daylight();
    let height = max(ray.y, 0.0);
    let facing = dot(ray, sun);
    let afterglow = pow(max(facing,0.),3.);
    let sunset = mix(vec3(0.78,0.42,0.42),vec3(1.6,0.60,0.19),afterglow);
    let horizon = mix(sunset,vec3(0.66,0.87,1.14),day);
    let zenith = mix(vec3(0.065,0.08,0.20),vec3(0.055,0.245,0.655),day);
    var rgb = mix(horizon, zenith, 1.0-exp2(-4.3*height));
    let delta = 1.0-clamp(facing,0.0,1.0);
    let glow = vec3(1.0,0.77,0.42)*(0.35*exp2(-9.0*delta)+1.4*exp2(-140.0*delta));
    rgb += glow;
    rgb += vec3(9.0,7.0,4.0)*(1.0-smoothstep(0.00048,0.00063,delta));
    let luminance = dot(rgb, vec3(0.2126, 0.7152, 0.0722));
    rgb = (mix(vec3(luminance), rgb, sky_style.y) - vec3(0.5)) * sky_style.z + vec3(0.5);
    rgb *= mix(vec3(1.0), vec3(1.06, 0.96, 0.84), clamp(sky_style.w, 0.0, 1.0));
    if light < 1. {
        var night = mix(vec3(0.048,0.093,0.177),vec3(0.003,0.009,0.036),1.-exp2(-5.4*height));
        if ray.y > 0. {
            night += starlight(ray) * smoothstep(0.,0.2,height);
            night += lunar_disc(ray,-sun) * smoothstep(0.,0.04,height);
        }
        let mix_day = mix(light, light*light, smoothstep(0.,0.58,height));
        rgb = mix(night,rgb,mix_day);
    }
    return rgb;
}
