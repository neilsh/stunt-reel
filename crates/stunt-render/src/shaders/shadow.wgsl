// The modern look's shadow composite (`renderer/shadow.rs`): two passes over a quad round the
// shadows' box. The first filters the shadow mask along x into a second mask; the second filters
// that along y and multiplies the finished colour by `1 - SHADOW_DARKEN * m`, `m` the filtered
// mask, except on a shadow caster's own pixels. The filter is a tent whose taps are spaced in Mode 13h pixels, so the soft edge is as
// wide at any page size, and the pipeline's blend does the multiply, so neither pass reads the
// scene colour. Each pass binds its input mask at `shadow_mask`.
// Viewer-only: never scored or stored (docs/SPEC.md [I3]).

// camera/controller.rs `CameraUniform` up to `line_half_ndc`, half a Mode 13h pixel in NDC.
struct CameraLine {
    rotation_proj: mat4x4<f32>,
    line_half_ndc: vec2<f32>,
};

// camera/modern.rs `ModernUniform`: forty-eight vec4 fields, then the view rectangle `x, y, width, height`.
struct ModernView {
    before_view: array<vec4<f32>, 48>,
    view: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camera: CameraLine;
@group(0) @binding(1) var<uniform> modern: ModernView;
@group(1) @binding(0) var shadow_mask: texture_2d<f32>;
@group(1) @binding(1) var shadow_sampler: sampler;
// The box round the mask pass's shadow fragments (`shadow_box` in `mode13h.wgsl`): the bitwise
// complement of the least x and y, then one past the greatest x and y, in target pixels.
@group(1) @binding(2) var<uniform> shadow_box: vec4<u32>;

// The share of the colour a full shadow takes away.
const SHADOW_DARKEN: f32 = 0.5;
// The filter's taps either side of the centre along each axis, and their spacing in Mode 13h
// pixels: weights 3, 2, 1 at 0, 0.5 and 1 pixel along each axis, so an edge goes from 10% to 90%
// over 1 to 2 Mode 13h pixels, centred on PLAYONE's edge.
const TAPS: i32 = 2;
const TAP_SPACING: f32 = 0.5;

// A quad over the shadow box, widened by the filter's reach, as two triangles; every corner at
// the view's centre when the box is empty. The viewport and scissor clip it to the view.
@vertex
fn vs_shadow_composite(@builtin(vertex_index) vertex_index: u32) -> @builtin(position) vec4<f32> {
    let low = vec2<f32>(~shadow_box.xy);
    let high = vec2<f32>(shadow_box.zw);
    if (any(low >= high)) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    // The farthest tap, in target pixels, and a pixel for the linear filter.
    let reach = f32(TAPS) * TAP_SPACING * camera.line_half_ndc * modern.view.zw + 1.0;
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
    );
    let pixel = mix(low - reach, high + reach, corners[vertex_index]);
    let ndc = vec2<f32>(
        2.0 * (pixel.x - modern.view.x) / modern.view.z - 1.0,
        1.0 - 2.0 * (pixel.y - modern.view.y) / modern.view.w,
    );
    return vec4<f32>(ndc, 0.0, 1.0);
}

// The shadow a mask texel `t` gives the filter: what showed in the main pass (red), or under a
// shadow caster's pixels (green) the shadow's whole footprint (blue), so a body standing on its
// shadow leaves no lit hole for the filter to blur into the shadow's edge round it.
fn shadow_of(t: vec4<f32>) -> f32 {
    return mix(t.r, t.b, t.g);
}

// `shadow_of` the mask, or its red when `first` is false, under the filter's taps along `axis`
// (1, 0 or 0, 1) at `frag`, in `0..1`.
fn filtered(frag: vec2<f32>, axis: vec2<f32>, first: bool) -> f32 {
    // A tap's step in target pixels: one Mode 13h pixel is `line_half_ndc * view` of them.
    let step = TAP_SPACING * camera.line_half_ndc * modern.view.zw * axis;
    let size = vec2<f32>(textureDimensions(shadow_mask));
    var sum = 0.0;
    for (var i = -TAPS; i <= TAPS; i = i + 1) {
        let w = f32(TAPS + 1 - abs(i));
        let uv = (frag + f32(i) * step) / size;
        let t = textureSampleLevel(shadow_mask, shadow_sampler, uv, 0.0);
        sum = sum + w * select(t.r, shadow_of(t), first);
    }
    let total = f32((TAPS + 1) * (TAPS + 1));
    return sum / total;
}

// The first of the filter's two passes: the mask filtered along x into a second mask's red, and
// the pixel's own body mark carried in its green.
@fragment
fn fs_shadow_blur(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let body = textureLoad(shadow_mask, vec2<i32>(frag.xy), 0).g;
    return vec4<f32>(filtered(frag.xy, vec2<f32>(1.0, 0.0), true), body, 0.0, 0.0);
}

// The second: that mask filtered along y, as the share of the colour the shadow keeps; a shadow
// caster's own pixel keeps all of it.
@fragment
fn fs_shadow_composite(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let body = textureLoad(shadow_mask, vec2<i32>(frag.xy), 0).g;
    let shadow = filtered(frag.xy, vec2<f32>(0.0, 1.0), false) * (1.0 - body);
    let keep = 1.0 - SHADOW_DARKEN * shadow;
    return vec4<f32>(keep, keep, keep, 1.0);
}
