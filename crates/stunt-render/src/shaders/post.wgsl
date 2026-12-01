//! The modern look's post chain: one full-screen pass over the finished scene colour.
//!
//! `fs_finish` reads its own texel with `textureLoad`, so a pixel the chain leaves alone
//! round-trips the target exactly. With `post.flags.x` set it runs FXAA, written from Timothy
//! Lottes' FXAA 3.11 "quality" algorithm (NVIDIA, 2011) at preset 12 and its published defaults:
//! a local-contrast early exit, the edge's direction, a search for the edge's ends, and a
//! sub-pixel blend. Luma is Rec. 709 over the stored, display-ready colour, the gamma-space luma
//! FXAA expects (on a window's sRGB-only fallback surface the loads decode to linear values, so
//! luma and the blend run in linear space there); alpha passes through.

struct PostUniform {
    // 1 / width, 1 / height, width, height of the scene texture, in pixels.
    texel: vec4<f32>,
    // The view rectangle `[x, y, width, height]` in pixels; taps are kept inside it.
    view: vec4<f32>,
    // x: FXAA on (1) or off (0).
    flags: vec4<f32>,
};

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var scene_sampler: sampler;
@group(0) @binding(2) var<uniform> post: PostUniform;

// FXAA 3.11 quality preset 12 and the published defaults.
const EDGE_THRESHOLD: f32 = 0.166;
const EDGE_THRESHOLD_MIN: f32 = 0.0833;
const SUBPIX: f32 = 0.75;
// The end-of-edge search's first step in pixels (P0); `fxaa` holds the rest (P1 to P4).
const SEARCH_FIRST: f32 = 1.0;

@vertex
fn vs_post(@builtin(vertex_index) vertex_index: u32) -> @builtin(position) vec4<f32> {
    // One triangle covering the whole viewport in clip space.
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    return vec4<f32>(positions[vertex_index], 0.0, 1.0);
}

fn luma(rgb: vec3<f32>) -> f32 {
    return dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// The luma of the texel `offset` from `texel`, clamped into the view rectangle.
fn luma_at(texel: vec2<i32>, offset: vec2<i32>) -> f32 {
    let lo = vec2<i32>(post.view.xy);
    let hi = lo + vec2<i32>(post.view.zw) - vec2<i32>(1, 1);
    return luma(textureLoad(scene, clamp(texel + offset, lo, hi), 0).rgb);
}

// The filtered colour at pixel position `p`, clamped half a texel inside the view rectangle so
// the frame's border never pulls in the clear colour or the letterbox.
fn sample_at(p: vec2<f32>) -> vec3<f32> {
    let lo = post.view.xy + vec2<f32>(0.5);
    let hi = post.view.xy + post.view.zw - vec2<f32>(0.5);
    return textureSampleLevel(scene, scene_sampler, clamp(p, lo, hi) * post.texel.xy, 0.0).rgb;
}

@fragment
fn fs_finish(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let texel = vec2<i32>(floor(position.xy));
    let centre = textureLoad(scene, texel, 0);
    if (post.flags.x == 0.0) {
        return centre;
    }
    return vec4<f32>(fxaa(position.xy, texel, centre.rgb), centre.a);
}

// FXAA over the pixel centred at `pos_m` (texel `texel`, colour `rgb_m`); positions in pixels.
fn fxaa(pos_m: vec2<f32>, texel: vec2<i32>, rgb_m: vec3<f32>) -> vec3<f32> {
    let luma_m = luma(rgb_m);
    var luma_n = luma_at(texel, vec2<i32>(0, -1));
    var luma_s = luma_at(texel, vec2<i32>(0, 1));
    let luma_e = luma_at(texel, vec2<i32>(1, 0));
    let luma_w = luma_at(texel, vec2<i32>(-1, 0));

    // Local contrast: leave the pixel alone when its cross spans too little.
    let range_max = max(max(max(luma_n, luma_s), max(luma_e, luma_w)), luma_m);
    let range_min = min(min(min(luma_n, luma_s), min(luma_e, luma_w)), luma_m);
    let contrast = range_max - range_min;
    if (contrast < max(EDGE_THRESHOLD_MIN, range_max * EDGE_THRESHOLD)) {
        return rgb_m;
    }

    let luma_nw = luma_at(texel, vec2<i32>(-1, -1));
    let luma_ne = luma_at(texel, vec2<i32>(1, -1));
    let luma_sw = luma_at(texel, vec2<i32>(-1, 1));
    let luma_se = luma_at(texel, vec2<i32>(1, 1));

    // Edge direction: horizontal when the vertical second differences dominate.
    let luma_ns = luma_n + luma_s;
    let luma_we = luma_w + luma_e;
    let luma_nwsw = luma_nw + luma_sw;
    let luma_nese = luma_ne + luma_se;
    let luma_nwne = luma_nw + luma_ne;
    let luma_swse = luma_sw + luma_se;
    let edge_horz = abs(-2.0 * luma_w + luma_nwsw)
        + abs(-2.0 * luma_m + luma_ns) * 2.0
        + abs(-2.0 * luma_e + luma_nese);
    let edge_vert = abs(-2.0 * luma_s + luma_swse)
        + abs(-2.0 * luma_m + luma_we) * 2.0
        + abs(-2.0 * luma_n + luma_nwne);
    let horz_span = edge_horz >= edge_vert;

    // Sub-pixel aliasing: how far the pixel stands out from its 3x3 low-pass.
    let subpix_a = (luma_ns + luma_we) * 2.0 + luma_nwsw + luma_nese;
    let subpix_b = subpix_a / 12.0 - luma_m;
    let subpix_c = clamp(abs(subpix_b) / contrast, 0.0, 1.0);
    let subpix_f = (-2.0 * subpix_c + 3.0) * subpix_c * subpix_c;
    let subpix_h = subpix_f * subpix_f * SUBPIX;

    // The neighbour pair across the edge; step towards the steeper one.
    if (!horz_span) {
        luma_n = luma_w;
        luma_s = luma_e;
    }
    let gradient_n = luma_n - luma_m;
    let gradient_s = luma_s - luma_m;
    let pair_n = abs(gradient_n) >= abs(gradient_s);
    let gradient = max(abs(gradient_n), abs(gradient_s));
    var length_sign = 1.0;
    if (pair_n) {
        length_sign = -1.0;
    }
    var luma_nn = luma_s + luma_m;
    if (pair_n) {
        luma_nn = luma_n + luma_m;
    }

    // Search along the edge, from half a pixel across it, until each end's luma leaves the
    // edge's average by a quarter of its gradient.
    var pos_b = pos_m;
    var off_np = vec2<f32>(0.0, 1.0);
    if (horz_span) {
        off_np = vec2<f32>(1.0, 0.0);
        pos_b.y += length_sign * 0.5;
    } else {
        pos_b.x += length_sign * 0.5;
    }
    let gradient_scaled = gradient * 0.25;
    let luma_mm = luma_m - luma_nn * 0.5;
    var pos_n = pos_b - off_np * SEARCH_FIRST;
    var pos_p = pos_b + off_np * SEARCH_FIRST;
    var luma_end_n = luma(sample_at(pos_n)) - luma_nn * 0.5;
    var luma_end_p = luma(sample_at(pos_p)) - luma_nn * 0.5;
    var done_n = abs(luma_end_n) >= gradient_scaled;
    var done_p = abs(luma_end_p) >= gradient_scaled;
    var search_steps = array<f32, 4>(1.5, 2.0, 4.0, 12.0);
    for (var i = 0u; i < 4u; i++) {
        if (done_n && done_p) {
            break;
        }
        let stride = search_steps[i];
        if (!done_n) {
            pos_n -= off_np * stride;
        }
        if (!done_p) {
            pos_p += off_np * stride;
        }
        // The last step moves the ends without reading them again, as FXAA 3.11 does.
        if (i == 3u) {
            break;
        }
        if (!done_n) {
            luma_end_n = luma(sample_at(pos_n)) - luma_nn * 0.5;
            done_n = abs(luma_end_n) >= gradient_scaled;
        }
        if (!done_p) {
            luma_end_p = luma(sample_at(pos_p)) - luma_nn * 0.5;
            done_p = abs(luma_end_p) >= gradient_scaled;
        }
    }

    // Blend towards the neighbour by how far the pixel is from the nearer end, when that end's
    // luma turns the way the centre's does; at least the sub-pixel amount.
    var dst_n = pos_m.y - pos_n.y;
    var dst_p = pos_p.y - pos_m.y;
    if (horz_span) {
        dst_n = pos_m.x - pos_n.x;
        dst_p = pos_p.x - pos_m.x;
    }
    let luma_m_lt_zero = luma_mm < 0.0;
    let good_span_n = (luma_end_n < 0.0) != luma_m_lt_zero;
    let good_span_p = (luma_end_p < 0.0) != luma_m_lt_zero;
    let direction_n = dst_n < dst_p;
    let good_span = select(good_span_p, good_span_n, direction_n);
    let pixel_offset = 0.5 - min(dst_n, dst_p) / (dst_n + dst_p);
    let offset = max(select(0.0, pixel_offset, good_span), subpix_h);

    var pos = pos_m;
    if (horz_span) {
        pos.y += offset * length_sign;
    } else {
        pos.x += offset * length_sign;
    }
    return sample_at(pos);
}
