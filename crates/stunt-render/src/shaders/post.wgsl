//! The modern look's post chain: full-screen passes over the finished scene colour.
//!
//! With `post.flags.y` set, the bloom chain (`renderer/post.rs`) runs first: `fs_bloom_first`
//! downsamples the scene's bright colour into the first level, `fs_bloom_down` each level into the
//! next, and `fs_bloom_up` adds each level back into the one before. Every bloom pass writes a
//! whole level, so a level whose footprint holds no bright colour is exactly 0.
//!
//! `fs_finish` reads its own texel with `textureLoad`, so a pixel the chain leaves alone
//! round-trips the target exactly. With `post.flags.x` set it runs FXAA, written from Timothy
//! Lottes' FXAA 3.11 "quality" algorithm (NVIDIA, 2011) at preset 12 and its published defaults:
//! a local-contrast early exit, the edge's direction, a search for the edge's ends, and a
//! sub-pixel blend. On a view under `SMALL_PAGE_ROWS` it leaves one-pixel marks and the pixels
//! across an edge from them as they are. Luma is Rec. 709 over the stored, display-ready colour, the gamma-space luma
//! FXAA expects (on a window's sRGB-only fallback surface the loads decode to linear values, so
//! luma and the blend run in linear space there). The page's alpha is 1, the scene's being the bloom
//! mask. With `post.vignette.w` set
//! it then darkens the pixel by the ink line the main pass's depth and colour put there. Last, with bloom on,
//! it adds the first bloom level, vignetted like the scene.

struct PostUniform {
    // 1 / width, 1 / height, width, height of the texture the pass reads, in pixels.
    texel: vec4<f32>,
    // The view rectangle `[x, y, width, height]` in scene pixels; taps are kept inside it.
    view: vec4<f32>,
    // x: FXAA on (1) or off (0); y: the bloom's composite scale, 0 when off.
    flags: vec4<f32>,
    // The vignette (`modern_finish` in mode13h.wgsl): strength (0 when off), start, end.
    // w: ink lines on (1) or off (0).
    vignette: vec4<f32>,
    // The bright pass's luma thresholds: x where it starts, y where it takes the whole colour.
    bloom: vec4<f32>,
    // 1 / width, 1 / height, width, height of the texture the pass writes, in pixels.
    target_size: vec4<f32>,
};

// The scene texture; in a bloom pass, the level it reads.
@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var scene_sampler: sampler;
@group(0) @binding(2) var<uniform> post: PostUniform;
// The first bloom level, which `fs_finish` adds.
@group(0) @binding(3) var bloom_level: texture_2d<f32>;

// The main pass's depth, reversed and infinite: `near / distance`, affine across a flat face.
@group(0) @binding(4) var scene_depth: texture_depth_2d;
// How much the smoke and dust discs cover each pixel, under cel shading (`encode_ink_depth`);
// a pass without the mask binds another texture and does not read this.
@group(0) @binding(5) var ink_mask: texture_2d<f32>;

// How much of its colour a solid line takes away: a line darkens what is there, so a faded or black
// frame draws none.
const INK_OPACITY: f32 = 0.3;
// The page height each side of a line is one pixel wide at; a taller page draws it wider in
// proportion.
const INK_ROWS: f32 = 400.0;
// The near clip in metres (`MODERN_NEAR_CLIP`), and the distances the ink fades out between, so a
// far town does not turn black.
const INK_NEAR: f32 = 0.0125;
const INK_FADE = vec2<f32>(350.0, 1600.0);
// The depth's second difference, as a share of the depth, at which a line starts and is solid:
// positive on the far side of a silhouette; negative, and inked fainter, on its near side and on a
// convex crease.
const INK_SILHOUETTE = vec2<f32>(0.03, 0.08);
const INK_CREASE = vec2<f32>(0.06, 0.12);
const INK_CREASE_STRENGTH: f32 = 0.8;
// How far apart the colours on and beside a line are, in the channel where they differ most, when it
// starts and is solid: the game draws two surfaces of one colour as one, such as a ground tile and
// the floor under it (#3935, #3802).
const INK_COLOURS = vec2<f32>(0.02, 0.05);

fn depth_at(texel: vec2<i32>) -> f32 {
    let lo = vec2<i32>(post.view.xy);
    let hi = lo + vec2<i32>(post.view.zw) - vec2<i32>(1, 1);
    return textureLoad(scene_depth, clamp(texel, lo, hi), 0);
}

// Whether the surface at depth `n` is a silhouette's step behind the one at `d`.
fn far_behind(d: f32, n: f32) -> bool {
    return d > n && (d - n) / max(d, 1.25e-8) > INK_SILHOUETTE.x;
}

// Whether the pixel at depth `d` lies on a strip up to `2 * step` wide along `step`, such as a post
// against the sky: `a` is the depth one `step` on and `b` one back. A crease on such a strip would
// darken the whole of it. With a step of 2 or more, a strip under `3 * step` also passes on its
// inner pixels.
fn on_thin_strip(texel: vec2<i32>, step: vec2<i32>, d: f32, a: f32, b: f32) -> bool {
    let behind_a = far_behind(d, a);
    let behind_b = far_behind(d, b);
    if (behind_a == behind_b) {
        return behind_a;
    }
    // The strip goes on one step to the side that is not behind: it ends by the second.
    let outer = texel + select(-2, 2, behind_b) * step;
    let lo = vec2<i32>(post.view.xy);
    let hi = lo + vec2<i32>(post.view.zw) - vec2<i32>(1, 1);
    return all(outer >= lo) && all(outer <= hi) && far_behind(d, depth_at(outer));
}

// How much of a line the pixel takes: the depth's second difference is 0 across a flat face and
// large at a silhouette or a crease. A line belongs to the nearest surface of its samples, and
// fades by the discs' cover there: a silhouette's strong line lies on the far pixel, where smoke
// behind a nearer object must not erase it. Surfaces of one colour take no line (`INK_COLOURS`).
fn ink_at(texel: vec2<i32>) -> f32 {
    let width = max(1, i32(round(post.view.w / INK_ROWS)));
    let d = depth_at(texel);
    var edge = 0.0;
    var nearest = d;
    var owner = texel;
    var axes = array<vec2<i32>, 2>(vec2<i32>(width, 0), vec2<i32>(0, width));
    let lo = vec2<i32>(post.view.xy);
    let hi = lo + vec2<i32>(post.view.zw) - vec2<i32>(1, 1);
    for (var i = 0u; i < 2u; i++) {
        // A clamped neighbour would read a receding surface at the border as a crease.
        if (any(texel + axes[i] > hi) || any(texel - axes[i] < lo)) {
            continue;
        }
        let a = depth_at(texel + axes[i]);
        let b = depth_at(texel - axes[i]);
        if (a > nearest) {
            nearest = a;
            owner = texel + axes[i];
        }
        if (b > nearest) {
            nearest = b;
            owner = texel - axes[i];
        }
        let bend = (a + b - 2.0 * d) / max(max(a, b), max(d, 1.25e-8));
        let silhouette = smoothstep(INK_SILHOUETTE.x, INK_SILHOUETTE.y, bend);
        var crease = INK_CREASE_STRENGTH * smoothstep(INK_CREASE.x, INK_CREASE.y, -bend);
        if (on_thin_strip(texel, axes[i], d, a, b)) {
            crease = 0.0;
        }
        let here = textureLoad(scene, texel, 0).rgb;
        let ahead = textureLoad(scene, texel + axes[i], 0).rgb;
        let behind = textureLoad(scene, texel - axes[i], 0).rgb;
        let spread = max(here, max(ahead, behind)) - min(here, min(ahead, behind));
        let apart = smoothstep(INK_COLOURS.x, INK_COLOURS.y, max(spread.r, max(spread.g, spread.b)));
        edge = max(edge, max(silhouette, crease) * apart);
    }
    let distance = INK_NEAR / max(nearest, 1.25e-10);
    let cover = textureLoad(ink_mask, owner, 0).r;
    return edge * (1.0 - smoothstep(INK_FADE.x, INK_FADE.y, distance)) * (1.0 - cover);
}

// FXAA 3.11 quality preset 12 and the published defaults.
const EDGE_THRESHOLD: f32 = 0.166;
const EDGE_THRESHOLD_MIN: f32 = 0.0833;
const SUBPIX: f32 = 0.75;
// The view height below which one-pixel marks are kept: three page pixels a row of PLAYONE's 185-row
// view, a little under three where the view fills the page.
const SMALL_PAGE_ROWS: f32 = 555.0;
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

// Pixel position `p` clamped half a texel inside the view rectangle.
fn in_view(p: vec2<f32>) -> vec2<f32> {
    let lo = post.view.xy + vec2<f32>(0.5);
    let hi = post.view.xy + post.view.zw - vec2<f32>(0.5);
    return clamp(p, lo, hi);
}

// The filtered colour at pixel position `p`, clamped half a texel inside the view rectangle so
// the frame's border never pulls in the clear colour or the letterbox.
fn sample_at(p: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(scene, scene_sampler, in_view(p) * post.texel.xy, 0.0).rgb;
}

// The vignette's factor at scene pixel position `p`, as `modern_finish` darkens it; 1 when off.
fn vignette_at(p: vec2<f32>) -> f32 {
    if (post.vignette.x <= 0.0) {
        return 1.0;
    }
    let centre = post.view.xy + 0.5 * post.view.zw;
    let r = length(p - centre) / (0.5 * length(post.view.zw));
    return 1.0 - post.vignette.x * smoothstep(post.vignette.y, post.vignette.z, r);
}

@fragment
fn fs_finish(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let texel = vec2<i32>(floor(position.xy));
    let centre = textureLoad(scene, texel, 0);
    var rgb = centre.rgb;
    if (post.flags.x != 0.0) {
        rgb = fxaa(position.xy, texel, rgb);
    }
    if (post.vignette.w != 0.0) {
        rgb = rgb * (1.0 - INK_OPACITY * ink_at(texel));
    }
    if (post.flags.y != 0.0) {
        let glow = textureSampleLevel(bloom_level, scene_sampler, position.xy * post.texel.xy, 0.0);
        rgb = min(rgb + post.flags.y * vignette_at(position.xy) * glow.rgb, vec3<f32>(1.0));
    }
    return vec4<f32>(rgb, 1.0);
}

// Bloom.

// The bright part of the scene's colour at pixel position `p` (kept inside the view): the colour
// with the vignette undone, weighted by `smoothstep` of its luma between the thresholds, times
// the bloom mask in the scene's alpha. Exactly 0 at or below the lower threshold or where the mask
// is 0.
fn bright_at(p: vec2<f32>) -> vec3<f32> {
    let q = in_view(p);
    let sampled = textureSampleLevel(scene, scene_sampler, q * post.texel.xy, 0.0);
    let rgb = min(sampled.rgb / vignette_at(q), vec3<f32>(1.0));
    return rgb * sampled.a * smoothstep(post.bloom.x, post.bloom.y, luma(rgb));
}

// The read texture's pixel position under the written pixel at `position`.
fn source_position(position: vec4<f32>) -> vec2<f32> {
    return position.xy * post.target_size.xy * post.texel.zw;
}

// The filtered colour of the read texture `offset` of its pixels from pixel position `p`.
fn tap(p: vec2<f32>, offset: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(scene, scene_sampler, (p + offset) * post.texel.xy, 0.0).rgb;
}

// Jimenez's 13-tap downsample: a box of four taps a pixel off the centre (half the weight) and
// four overlapping boxes of four taps two pixels out (an eighth each), from `t`: the corners and
// edges at two pixels, `t[0]` to `t[8]` row by row, then the inner four, `t[9]` to `t[12]`. With
// `karis`, each box is weighted by `1 / (1 + luma)` as well, so one bright pixel does not
// flicker as it crosses texels.
fn downsample13(t: array<vec3<f32>, 13>, karis: bool) -> vec3<f32> {
    let boxes = array<vec3<f32>, 5>(
        (t[9] + t[10] + t[11] + t[12]) * 0.25,
        (t[0] + t[1] + t[3] + t[4]) * 0.25,
        (t[1] + t[2] + t[4] + t[5]) * 0.25,
        (t[3] + t[4] + t[6] + t[7]) * 0.25,
        (t[4] + t[5] + t[7] + t[8]) * 0.25,
    );
    var sum = vec3<f32>(0.0);
    var total = 0.0;
    for (var i = 0u; i < 5u; i++) {
        var w = select(0.125, 0.5, i == 0u);
        if (karis) {
            w = w / (1.0 + luma(boxes[i]));
        }
        sum += boxes[i] * w;
        total += w;
    }
    return sum / total;
}

// The 13 tap offsets of `downsample13`, in pixels of the read texture.
const DOWN_TAPS = array<vec2<f32>, 13>(
    vec2<f32>(-2.0, -2.0), vec2<f32>(0.0, -2.0), vec2<f32>(2.0, -2.0),
    vec2<f32>(-2.0, 0.0), vec2<f32>(0.0, 0.0), vec2<f32>(2.0, 0.0),
    vec2<f32>(-2.0, 2.0), vec2<f32>(0.0, 2.0), vec2<f32>(2.0, 2.0),
    vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(-1.0, 1.0), vec2<f32>(1.0, 1.0),
);

@fragment
fn fs_bloom_first(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let p = source_position(position);
    var t: array<vec3<f32>, 13>;
    for (var i = 0u; i < 13u; i++) {
        t[i] = bright_at(p + DOWN_TAPS[i]);
    }
    return vec4<f32>(downsample13(t, true), 1.0);
}

@fragment
fn fs_bloom_down(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let p = source_position(position);
    var t: array<vec3<f32>, 13>;
    for (var i = 0u; i < 13u; i++) {
        t[i] = tap(p, DOWN_TAPS[i]);
    }
    return vec4<f32>(downsample13(t, false), 1.0);
}

// A 3x3 tent upsample of the smaller level, a pixel of it apart, added onto the level written.
@fragment
fn fs_bloom_up(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let p = source_position(position);
    var sum = tap(p, vec2<f32>(0.0)) * 4.0;
    sum += (tap(p, vec2<f32>(-1.0, 0.0)) + tap(p, vec2<f32>(1.0, 0.0))
        + tap(p, vec2<f32>(0.0, -1.0)) + tap(p, vec2<f32>(0.0, 1.0))) * 2.0;
    sum += tap(p, vec2<f32>(-1.0, -1.0)) + tap(p, vec2<f32>(1.0, -1.0))
        + tap(p, vec2<f32>(-1.0, 1.0)) + tap(p, vec2<f32>(1.0, 1.0));
    return vec4<f32>(sum / 16.0, 0.0);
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

    // On a small page a one-pixel line or dot is the film's own mark, which a blend would fade away: leave it, and the pixels beside it, alone.
    let small = post.view.w < SMALL_PAGE_ROWS;
    let above = max(luma_m - max(luma_n, luma_s), luma_m - max(luma_e, luma_w));
    let below = max(min(luma_n, luma_s) - luma_m, min(luma_e, luma_w) - luma_m);
    if (small && max(above, below) >= max(EDGE_THRESHOLD_MIN, range_max * EDGE_THRESHOLD)) {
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
    // Nor blend a pixel beside such a mark, which would leave dots along it.
    let across = select(vec2<i32>(i32(length_sign), 0), vec2<i32>(0, i32(length_sign)), horz_span);
    let luma_mark = select(luma_s, luma_n, pair_n);
    let luma_far = luma_at(texel, 2 * across);
    let stands = max(luma_mark - max(luma_m, luma_far), min(luma_m, luma_far) - luma_mark);
    if (small && stands >= max(EDGE_THRESHOLD_MIN, range_max * EDGE_THRESHOLD)) {
        return rgb_m;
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
