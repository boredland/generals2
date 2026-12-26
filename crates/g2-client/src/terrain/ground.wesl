// The ground: the standard PBR material, with the map's marks (`marks.rs`) applied to its
// colour before lighting, the grain of its kind, and bare rock where it is steep. Structure after Bevy's `extended_material` example.

import bevy_pbr::render::{
    pbr_bindings::{base_color_texture, base_color_sampler, emissive_texture, emissive_sampler},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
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

struct GroundMarks {
    area: vec4<f32>,
    dirt: vec4<f32>,
    scorch: vec4<f32>,
    painted: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> marks: GroundMarks;
@group(constants::MATERIAL_BIND_GROUP) @binding(101)
var marks_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102)
var marks_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103)
var paint_texture: texture_2d<f32>;

// World units one tile of the savanna's or the pavement's grain covers, and of the other kinds'.
const GRAIN_TILE: f32 = 14.0;
const KINDS_TILE: f32 = 20.0;
// World units one tile of the rock covers.
const ROCK_TILE: f32 = 15.0;

// Rock seen along one axis, at `at` (world units): height, and its lean along u and v.
fn rock_at(at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
    let t = textureSampleGrad(base_color_texture, base_color_sampler, at / ROCK_TILE, dx / ROCK_TILE, dy / ROCK_TILE);
    return vec3(t.g, (t.ba - vec2(0.502)) * 2.0);
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    // Sampled everywhere (derivatives need uniform control flow), applied inside the
    // playable area only: clamped edge texels would streak across the apron.
    let uv = (in.world_position.xz - marks.area.xy) / marks.area.zw;
    let m = textureSample(marks_texture, marks_sampler, uv);
    let inside = select(0.0, 1.0, all(uv >= vec2(0.0)) && all(uv <= vec2(1.0)));
    let on = (in.world_position.xz - marks.painted.xy) / marks.painted.zw;
    let paint = textureSample(paint_texture, marks_sampler, on)
        * select(0.0, 1.0, all(on >= vec2(0.0)) && all(on <= vec2(1.0)));
    // The grain of each kind of ground (`grain.rs`), as much of each as the mesh says. So that it
    // doesn't show repeating, a second sample, turned and shifted, takes over in places.
    let at = in.world_position.xz;
    let hard = textureSample(base_color_texture, base_color_sampler, at / GRAIN_TILE).r * 1.3;
    let swirl = mat2x2(0.788, 0.616, -0.616, 0.788);
    let one = textureSample(emissive_texture, emissive_sampler, at / KINDS_TILE);
    let two = textureSample(emissive_texture, emissive_sampler, swirl * at / KINDS_TILE + vec2(0.37, 0.71));
    let which = textureSample(base_color_texture, base_color_sampler, at / 97.0).g;
    let kinds = vec4(in.uv, in.uv_b);
    let soft = mix(one, two, smoothstep(0.42, 0.58, which)) * (255.0 / 128.0);
    let detail = dot(kinds, soft) + (1.0 - dot(kinds, vec4(1.0))) * hard;
    var c = in.color.rgb * detail;
    // Bare rock, laid on from three sides so that steep faces aren't smeared; wider than high there,
    // as in layers.
    let p = in.world_position.xyz;
    let dx = dpdx(p);
    let dy = dpdy(p);
    if in.color.a > 0.02 {
        let n = normalize(in.world_normal);
        var side = pow(abs(n), vec3(4.0));
        side = side / (side.x + side.y + side.z);
        let flat_ = vec2(0.55, 1.0);
        let rx = rock_at(p.zy * flat_, dx.zy * flat_, dy.zy * flat_);
        // Broad tops show the tile repeating, so there two of them mix: one turned and 2.7 times as big.
        let turn = mat2x2(0.296, 0.222, -0.222, 0.296);
        let near = rock_at(p.xz, dx.xz, dy.xz);
        let wide = rock_at(turn * p.xz, turn * dx.xz, turn * dy.xz);
        let share = smoothstep(0.3, 0.6, wide.x);
        let ry = vec3(mix(wide.x, near.x, 0.35 + 0.3 * share), near.yz * share + wide.yz * turn * 2.0);
        let rz = rock_at(p.xy * flat_, dx.xy * flat_, dy.xy * flat_);
        let height = rx.x * side.x + ry.x * side.y + rz.x * side.z;
        // Ground lies in the cracks where rock and ground meet.
        let k = smoothstep(0.35, 0.65, in.color.a + (height - 0.45) * 0.7);
        c = mix(c, in.color.rgb * (0.4 + height * 1.35), k);
        let lean = vec3(0.0, rx.z, rx.y) * side.x + vec3(ry.y, 0.0, ry.z) * side.y + vec3(rz.y, rz.z, 0.0) * side.z;
        pbr_input.N = normalize(pbr_input.N - lean * 0.9 * k);
    }

    // Roads and patches (`roads.rs`): sRGB times cover. They have a little of the pavement's grain.
    let laid = pow(paint.rgb / max(paint.a, 0.004), vec3(2.2));
    c = mix(c, laid * mix(1.0, hard, 0.5), paint.a);
    let grain = dot(c, vec3(0.2126, 0.7152, 0.0722));
    c = mix(c, marks.dirt.rgb * grain, m.g * inside);
    c = c * mix(1.0, m.r * 2.0, inside);
    c = mix(c, c * marks.scorch.rgb, m.b * inside);
    pbr_input.material.base_color = vec4(c, 1.0);

    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );

    var out: FragmentOutput;
@if(PREPASS_PIPELINE) {
    out = deferred_output(in, pbr_input);
} @else {
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
}

    return out;
}
