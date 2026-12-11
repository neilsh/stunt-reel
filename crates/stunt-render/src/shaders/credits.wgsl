//! The window's credits overlay: the 320x200 credits texture's ink over the frame.

@group(0) @binding(0) var credits: texture_2d<f32>;
// The credits rectangle `[x, y, width, height]` in window pixels.
@group(0) @binding(1) var<uniform> rect: vec4<u32>;

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> @builtin(position) vec4<f32> {
    // Oversized triangle covering the entire viewport in clip space.
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    return vec4<f32>(positions[vertex_index], 0.0, 1.0);
}

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = vec2<u32>(pos.xy);
    if p.x < rect.x || p.y < rect.y || p.x >= rect.x + rect.z || p.y >= rect.y + rect.w {
        discard;
    }
    // The inverse of `scaled_span`: the texel whose page pixels `p` covers.
    let t = ((p - rect.xy + 1u) * vec2<u32>(320u, 200u) - 1u) / rect.zw;
    let c = textureLoad(credits, vec2<i32>(t), 0);
    if c.a < 0.5 {
        discard;
    }
    return vec4<f32>(c.rgb, 1.0);
}
