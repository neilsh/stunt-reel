//! The `mode13h.wgsl` module, with or without clip distances (#2136).
//!
//! The outline line lists write user clip distances (`vs_edge` and its modern and diagnostic
//! twins): a band around the view that keeps lavapipe from drawing near-cut lines as wedges
//! (research/parity/lavapipe/lavapipe-line-clip.md), and in a viewer look a drop of the terrain
//! outlines. A WebGPU adapter without `clip-distances` (Firefox on Windows) gets a variant
//! without the band, which a GPU does not need, and with the terrain outlines dropped by
//! placing them outside the view.

use std::borrow::Cow;

const MODE13H: &str = include_str!("shaders/mode13h.wgsl");

/// The clip distances' lines in `mode13h.wgsl`, each with what the variant puts in its place and
/// how many times it occurs.
const STRIPPED: [(&str, &str, usize); 4] = [
    ("enable clip_distances;\n", "", 1),
    (
        "    @builtin(clip_distances) clip_distances: array<f32, 4>,\n",
        "",
        3,
    ),
    (
        "    out.clip_distances = array<f32, 4>(band - c.x, band + c.x, band - c.y, band + c.y);\n",
        "",
        1,
    ),
    (
        "    out.clip_distances = viewer_edge_clip(in, array<f32, 4>(band - c.x, band + c.x, band - c.y, band + c.y));\n",
        "    out.clip_position = viewer_edge_drop(in, out.clip_position);\n",
        2,
    ),
];

/// `mode13h.wgsl` as it compiles on *device*: as written when the device has
/// `CLIP_DISTANCES`, otherwise [`without_clip_distances`].
pub(crate) fn mode13h_module(device: &wgpu::Device) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("mode13h.wgsl"),
        source: wgpu::ShaderSource::Wgsl(mode13h_source(
            device.features().contains(wgpu::Features::CLIP_DISTANCES),
        )),
    })
}

/// The cel-shading experiment's settings, from `STUNT_CEL`.
pub(crate) struct Cel {
    tones: u32,
    ground: f32,
    saturation: f32,
    /// The ink line's opacity and its width in pixels on a 400-row page.
    pub(crate) ink: f32,
    pub(crate) ink_width: f32,
}

/// `STUNT_CEL` as `bands`, `ink`, `cel` or `comic`; unset or anything else is today's look.
pub(crate) fn cel_settings() -> Option<Cel> {
    let (tones, ground, saturation, ink, ink_width) =
        match std::env::var("STUNT_CEL").ok()?.as_str() {
            "bands" => (3, 0.0, 1.0, 0.0, 1.0),
            "ink" => (0, 1.0, 1.0, 0.8, 1.0),
            "cel" => (3, 0.0, 1.05, 0.8, 1.0),
            "comic" => (2, 0.0, 1.35, 1.0, 2.0),
            _ => return None,
        };
    Some(Cel {
        tones,
        ground,
        saturation,
        ink,
        ink_width,
    })
}

/// `mode13h.wgsl`'s source, as written or without clip distances.
fn mode13h_source(clip_distances: bool) -> Cow<'static, str> {
    let source = if clip_distances {
        Cow::Borrowed(MODE13H)
    } else {
        Cow::Owned(without_clip_distances(MODE13H))
    };
    match cel_settings() {
        Some(cel) => Cow::Owned(
            source
                .replace(
                    "const CEL_TONES: u32 = 0u;",
                    &format!("const CEL_TONES: u32 = {}u;", cel.tones),
                )
                .replace(
                    "const CEL_GROUND: f32 = 1.0;",
                    &format!("const CEL_GROUND: f32 = {:?};", cel.ground),
                )
                .replace(
                    "const CEL_SATURATION: f32 = 1.0;",
                    &format!("const CEL_SATURATION: f32 = {:?};", cel.saturation),
                ),
        ),
        None => source,
    }
}

/// *source* with [`STRIPPED`]'s lines replaced.
///
/// # Panics
/// When a line does not occur as often as [`STRIPPED`] says: the shader changed under it.
fn without_clip_distances(source: &str) -> String {
    STRIPPED
        .iter()
        .fold(source.to_owned(), |text, &(line, with, count)| {
            assert_eq!(
                text.matches(line).count(),
                count,
                "mode13h.wgsl: `{}` changed",
                line.trim()
            );
            text.replace(line, with)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn validate(source: &str, capabilities: naga::valid::Capabilities) -> Result<(), String> {
        let module = naga::front::wgsl::parse_str(source).map_err(|e| e.emit_to_string(source))?;
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), capabilities)
            .validate(&module)
            .map(|_| ())
            .map_err(|e| format!("{e:?}"))
    }

    #[test]
    fn the_variant_validates_without_the_clip_distance_capability() {
        let source = mode13h_source(false);
        assert!(!source.contains("clip_distances"));
        let capabilities =
            naga::valid::Capabilities::all() - naga::valid::Capabilities::CLIP_DISTANCES;
        validate(&source, capabilities).unwrap();
    }

    #[test]
    fn the_shader_as_written_needs_the_clip_distance_capability() {
        let capabilities =
            naga::valid::Capabilities::all() - naga::valid::Capabilities::CLIP_DISTANCES;
        assert!(validate(MODE13H, capabilities).is_err());
        validate(MODE13H, naga::valid::Capabilities::all()).unwrap();
    }
}
