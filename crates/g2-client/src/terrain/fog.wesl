// Fog of war (`fog.rs`): the sheet over the ground, black by as much as it is dark there, and what
// stands on the ground, darkened by the same.

import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Fogged {
    map: vec4<f32>,
    cells: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> fogged: Fogged;
@group(constants::MATERIAL_BIND_GROUP) @binding(101)
var dark_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102)
var dark_sampler: sampler;

// The fog's cells through a cubic B-spline, in which neither they nor their steps show: sixteen of
// them, in four samples each between four.
fn dark_at(at: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(dark_texture));
    let p = at / fogged.cells.xy * size - 0.5;
    let f = fract(p);
    let i = floor(p);
    let g = 1.0 - f;
    let w0 = g * g * g / 6.0;
    let w1 = (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0;
    let w3 = f * f * f / 6.0;
    let near = w0 + w1;
    let far = 1.0 - near;
    let a = (i - 0.5 + w1 / near) / size;
    let b = (i + 1.5 + w3 / far) / size;
    let top = textureSampleLevel(dark_texture, dark_sampler, a, 0.0).r * near.x
        + textureSampleLevel(dark_texture, dark_sampler, vec2(b.x, a.y), 0.0).r * far.x;
    let bottom = textureSampleLevel(dark_texture, dark_sampler, vec2(a.x, b.y), 0.0).r * near.x
        + textureSampleLevel(dark_texture, dark_sampler, b, 0.0).r * far.x;
    return top * near.y + bottom * far.y;
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var out: FragmentOutput;
    let at = in.world_position.xz;
    // Outside the map it is as dark as beside it, and gets darker (`Layout::dusk`).
    let beside = clamp(at, vec2(0.0), fogged.map.xy);
    let dusk = smoothstep(fogged.map.z, fogged.map.w, distance(at, beside));
    let light = (1.0 - dark_at(beside)) * (1.0 - dusk);
    if fogged.cells.z > 0.5 {
        out.color = vec4(0.0, 0.0, 0.0, 1.0 - light);
        return out;
    }
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    out.color = vec4(out.color.rgb * light, out.color.a);
    return out;
}
