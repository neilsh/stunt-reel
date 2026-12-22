// The summed light pool's light image laid over the scene (`--lamp-lights`, #2489,
// `renderer/lamps.rs`): the image (`fs_modern_lamp_light` in `mode13h.wgsl`) multiplies the
// scene's own colour by `1 + LAMP_GAIN * light`, then `LAMP_VEIL` of it is screened over, so
// ground that is nearly black still shows its light.

const LAMP_GAIN: vec3<f32> = vec3<f32>(2.0, 1.6, 1.0);
const LAMP_VEIL: f32 = 0.1;

@group(0) @binding(0) var light: texture_2d<f32>;

// A triangle over the whole viewport.
@vertex
fn vs_lamp_apply(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

// Blended as `scene * (1 + out)` and drawn twice: a normalised target holds `out` in `0..1`, so
// each draw takes the square root of the whole factor.
@fragment
fn fs_lamp_multiply(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let l = textureLoad(light, vec2<i32>(at.xy), 0).rgb;
    return vec4<f32>(min(sqrt(1.0 + LAMP_GAIN * l) - 1.0, vec3<f32>(1.0)), 0.0);
}

// Screened over the scene.
@fragment
fn fs_lamp_veil(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(LAMP_VEIL * textureLoad(light, vec2<i32>(at.xy), 0).rgb, 0.0);
}
