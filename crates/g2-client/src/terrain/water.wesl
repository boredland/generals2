// Water: what lies under it shows through by how deep it is (`water.rs` puts that in the red of
// the vertex colour), two layers of ripples drift across each other, and foam laps at the edge.

import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    mesh_view_bindings::globals,
};

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io::{VertexOutput, FragmentOutput},
    deferred::functions::deferred_output,
};
@else
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(101)
var waves: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102)
var waves_sampler: sampler;

// `p` turned by `a`: each layer runs its own way, so that the noise's grid lines up nowhere.
fn turned(p: vec2<f32>, a: f32) -> vec2<f32> {
    return vec2(p.x * cos(a) - p.y * sin(a), p.x * sin(a) + p.y * cos(a));
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
@if(VERTEX_COLORS) {
    let deep = in.color.r;
    let p = in.world_position.xz;
    let t = globals.time;
    let fine = textureSample(waves, waves_sampler, turned(p, 0.6) / 17.0 + vec2(0.011, 0.007) * t).rgb;
    let cross = textureSample(waves, waves_sampler, turned(p, 2.0) / 29.0 + vec2(-0.006, 0.009) * t).rgb;
    let broad = textureSample(waves, waves_sampler, turned(p, 1.2) / 113.0 + vec2(0.002, -0.001) * t).rgb;
    // Wind ruffles it in patches; the shallows lie calmer.
    let wind = (0.35 + 0.9 * broad.b) * smoothstep(0.0, 1.2, deep);
    let slope = (turned(fine.xy - 0.5, -0.6) + turned(cross.xy - 0.5, -2.0) * 0.8) * 0.36 * wind;
    let normal = normalize(vec3(-slope.x, 1.0, -slope.y));

    // Red goes first, then green: sand under a hand's breadth, green over it, blue-black below.
    let through = exp(-max(deep, 0.0) * vec3(2.3, 1.25, 1.5));
    let sand = vec3(0.30, 0.225, 0.125) * (0.8 + 0.5 * fine.b * cross.b);
    let body = mix(vec3(0.014, 0.034, 0.036), vec3(0.026, 0.056, 0.052), broad.b);
    var c = mix(body, sand, through) * (0.9 + 0.35 * (fine.b * cross.b - 0.25) * wind);

    // Lines of foam run in and thin out, and a broken edge stays at the shore.
    let ragged = fine.b * 0.6 + cross.b * 0.6;
    let edge = smoothstep(0.16, 0.02, deep + (ragged - 0.6) * 0.45);
    let swash = smoothstep(0.80, 1.0, sin(deep * 7.0 + t * 0.7 + broad.b * 9.0)) * smoothstep(1.3, 0.2, deep) * smoothstep(0.55, 0.8, ragged);
    let foam = clamp(edge * 0.42 + swash * 0.3 * smoothstep(0.02, 0.25, fwidth(deep) * 30.0), 0.0, 0.8);
    c = mix(c, vec3(0.62, 0.60, 0.53), foam);

    pbr_input.material.base_color = vec4(c, 1.0);
    pbr_input.material.perceptual_roughness = mix(0.13, 0.8, foam);
    pbr_input.N = normal;
    pbr_input.world_normal = normal;
}

    var out: FragmentOutput;
@if(PREPASS_PIPELINE) {
    out = deferred_output(in, pbr_input);
} @else {
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
}

    return out;
}
