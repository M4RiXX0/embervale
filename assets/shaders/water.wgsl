#import bevy_pbr::{forward_io::VertexOutput, mesh_view_bindings as scene, fog}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> speed: f32;

@fragment
fn fragment(v: VertexOutput) -> @location(0) vec4<f32> {
    let delta = scene::view.world_position - v.world_position.xyz;
    let eye = normalize(delta);
    let sun = scene::lights.directional_lights[0].direction_to_light.xyz;
    let day = smoothstep(0.0,0.6,sun.y);
    // Quantise ripples to the terrain's texel grid.
    let p = floor(v.world_position.xz*32.) / 32.;
    let t = scene::globals.time * speed;
    let wave = sin(6.7*p.y + t + sin(1.7*p.x-t*0.4)) + 0.42*sin(dot(p,vec2(4.3,12.4))-t*1.55);
    let n = normalize(vec3(0.04*cos(p.x*3. + p.y+t),1.,0.058*wave));
    let fresnel = pow(max(1.-abs(dot(eye,n)),0.),3.);
    let sky = mix(vec3(0.30,0.64,1.),vec3(1.,0.51,0.19),1.-day);
    let depth = smoothstep(0.,0.95,v.color.r);
    let base = mix(vec3(0.016,0.53,0.50),vec3(0.012,0.105,0.31),depth);
    let spec = pow(max(dot(reflect(-sun,n),eye),0.),128.);
    let foam = smoothstep(0.72,0.96,v.color.g+0.12*wave);
    let shimmer= smoothstep(1.25,1.42,wave);
    var rgb = mix(base,sky,0.055+0.65*fresnel)+vec3(0.048,0.105,0.14)*shimmer;
    rgb = mix(rgb,vec3(0.64,0.98,0.96),foam*0.76)*(0.42+0.58*day)+vec3(1.,0.91,0.64)*spec*1.6;
    let alpha = clamp(0.48+0.38*depth+0.34*fresnel+0.24*foam+spec,0.,0.97);
    let mist = fog::linear_fog(scene::fog,vec4(rgb,1.),length(delta),vec3(0.));
    return vec4(mist.rgb,alpha);
}
