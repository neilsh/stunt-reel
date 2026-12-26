// The diagnostic look's object labels: an image of ink and shadow laid over the view, as many
// Mode 13h pixels wide as the view (`labels.rs` `view_columns`) and at most 200 tall.
//
// A full-screen triangle; each fragment looks up the label image at its place in the view
// rectangle (`ModernUniform::view`, written by the renderer wherever it sets the viewport) and
// discards where the image is transparent. The pipeline's plane target, when the pass has one,
// has an empty write mask, so the index, layer and shape planes keep what the scene wrote.

// camera/modern.rs `ModernUniform`: forty-eight vec4 fields, then the view rectangle `x, y, width, height`.
struct ModernView {
    before_view: array<vec4<f32>, 48>,
    view: vec4<f32>,
};

@group(0) @binding(1) var<uniform> modern: ModernView;
@group(1) @binding(0) var label_image: texture_2d<f32>;

@vertex
fn vs_labels(@builtin(vertex_index) vertex_index: u32) -> @builtin(position) vec4<f32> {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    return vec4<f32>(positions[vertex_index], 0.0, 1.0);
}

// The label texel under `frag` (a fragment position in target pixels), or discards.
fn label_texel(frag: vec4<f32>) -> vec4<f32> {
    let uv = (frag.xy - modern.view.xy) / modern.view.zw;
    if (any(uv < vec2<f32>(0.0)) || any(uv >= vec2<f32>(1.0))) {
        discard;
    }
    let size = vec2<f32>(textureDimensions(label_image));
    let texel = textureLoad(label_image, vec2<i32>(floor(uv * size)), 0);
    if (texel.a == 0.0) {
        discard;
    }
    return texel;
}

@fragment
fn fs_labels(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    return label_texel(frag);
}

struct LabelPlaneOutput {
    @location(0) color: vec4<f32>,
    @location(1) plane: vec2<u32>,
};

@fragment
fn fs_labels_plane(@builtin(position) frag: vec4<f32>) -> LabelPlaneOutput {
    var out: LabelPlaneOutput;
    out.color = label_texel(frag);
    out.plane = vec2<u32>(0u, 0u);
    return out;
}
