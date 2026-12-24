// Something going up (`site.rs`): the standard PBR material, cut off above the height the work
// has reached. Walls end in a ragged line of panels, some already up and some still missing, and
// where one looks in from above, the inside is bare and gets darker with depth. The same cut in
// the prepass gives the shadow the same shape.

@if(!PREPASS_PIPELINE)
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};
@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{VertexOutput, FragmentOutput};

// x: how high the work has got, in the world; y: the height of a row of panels, 0 for what isn't
// panelled; z: the ground; w: the top of the slab.
@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> rise: vec4<f32>;

fn scatter(p: vec3<f32>) -> f32 {
    let q = fract(p * vec3(0.1031, 0.1030, 0.0973));
    let r = q + dot(q, q.yzx + 33.33);
    return fract((r.x + r.y) * r.z);
}

/// How far below the work's edge `p` is; not there yet if negative.
fn under(p: vec3<f32>) -> f32 {
    // The slab is poured in one.
    if rise.y <= 0.0 || p.y < rise.w {
        return rise.x - p.y;
    }
    // Each panel goes up in one piece, in its row's turn or a little before or after it.
    let row = floor((p.y - rise.z) / rise.y);
    let cell = floor(vec2(p.x + 0.31, p.z + 0.17) / 1.3);
    let turn = (row + scatter(vec3(cell.x, row, cell.y)) * 1.7 - 0.35) * rise.y;
    return min(rise.x - rise.z - turn, rise.x + rise.y - p.y);
}

@if(!PREPASS_PIPELINE)
@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    if under(in.world_position.xyz) < 0.0 {
        discard;
    }
    if !is_front && rise.y > 0.0 {
        let depth = max(rise.x - in.world_position.y, 0.0);
        let bare = vec3(0.17, 0.155, 0.135) * (0.22 + 0.78 * exp(-depth * 0.55));
        pbr_input.material.base_color = vec4(bare, 1.0);
        pbr_input.material.emissive = vec4(0.0, 0.0, 0.0, pbr_input.material.emissive.a);
        pbr_input.material.perceptual_roughness = 0.95;
        pbr_input.material.metallic = 0.0;
    }
    pbr_input.material.base_color.a = 1.0;

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}

@if(PREPASS_PIPELINE && PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    if under(in.world_position.xyz) < 0.0 {
        discard;
    }
    var out: FragmentOutput;
@if(NORMAL_PREPASS)
    out.normal = vec4(normalize(in.world_normal) * select(-0.5, 0.5, is_front) + vec3(0.5), 1.0);
@if(MOTION_VECTOR_PREPASS)
    out.motion_vector = vec2(0.0);
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
    return out;
}

@if(PREPASS_PIPELINE && !PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput) {
    if under(in.world_position.xyz) < 0.0 {
        discard;
    }
}
