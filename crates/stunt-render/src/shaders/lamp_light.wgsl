// The summed light pool's light image laid over the scene (`--lamp-lights`, #2489,
// `renderer/lamps.rs`): the image (`fs_modern_lamp_light` in `mode13h.wgsl`) multiplies the
// scene's own colour by `1 + LAMP_GAIN * light`, and `LAMP_VEIL` of it is screened over, so
// ground that is nearly black still shows its light. The image's alpha is the film's saturation:
// the gain greys with it. A shoulder then keeps the light from
// burning pale surfaces out to white.

const LAMP_GAIN: vec3<f32> = vec3<f32>(2.0, 1.6, 1.0);
const LAMP_VEIL: f32 = 0.1;
// The light raises a pixel's brightest channel in full up to `LAMP_KNEE` and ever less past it,
// never past `LAMP_CEILING`, chosen under the bloom's threshold. A channel already past it stays,
// so a pale pixel can still cross the threshold, as can one the vignette's undoing lifts
// (`fs_bloom_first` in `post.wgsl`).
const LAMP_KNEE: f32 = 0.6;
const LAMP_CEILING: f32 = 0.85;

@group(0) @binding(0) var light: texture_2d<f32>;
// A copy of the scene as it stood before the light.
@group(0) @binding(1) var scene: texture_2d<f32>;

// A triangle over the whole viewport.
@vertex
fn vs_lamp_apply(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

// The lit scene, written over the target. The shoulder scales all channels alike, and no channel
// ends below the scene's own, so no light leaves a pixel as it was.
@fragment
fn fs_lamp_apply(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let p = vec2<i32>(at.xy);
    let texel = textureLoad(light, p, 0);
    let l = texel.rgb;
    let s = textureLoad(scene, p, 0);
    let grey = vec3<f32>(dot(LAMP_GAIN, vec3<f32>(0.375, 0.5, 0.125)));
    let gain = select(mix(grey, LAMP_GAIN, texel.a), LAMP_GAIN, texel.a >= 1.0);
    let lit = s.rgb * (vec3<f32>(1.0) + gain * l) + LAMP_VEIL * l * (vec3<f32>(1.0) - s.rgb);
    let top = max(lit.r, max(lit.g, lit.b));
    let room = LAMP_CEILING - LAMP_KNEE;
    let held = LAMP_KNEE + room * (1.0 - exp(-(top - LAMP_KNEE) / room));
    let scale = select(1.0, held / top, top > LAMP_KNEE);
    return vec4<f32>(max(s.rgb, lit * scale), s.a);
}
