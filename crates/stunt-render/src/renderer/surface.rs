//! The presented surface, its configuration and its depth view.

use super::credits_overlay::CreditsOverlay;
use super::post::{PostChain, PostTargets};
use super::{Look, RenderError, create_depth_view, letterbox};

/// The presented surface, its configuration, its depth view and its post targets.
pub(super) struct SurfaceTarget {
    pub(super) surface: wgpu::Surface<'static>,
    pub(super) config: wgpu::SurfaceConfiguration,
    pub(super) depth_view: wgpu::TextureView,
    /// The credits the window's frames paint over the scene; `None` for an inset, which draws none.
    pub(super) credits: Option<CreditsOverlay>,
    /// The modern post chain and its scene texture, the window's size, when the look asks for one.
    pub(super) post: Option<(PostChain, PostTargets)>,
    /// The renderer's look: it sets the depth view's format and whether a window wider than 4:3
    /// is filled edge to edge (Hor+), as the viewer looks fill it.
    look: Look,
    max_texture_dimension_2d: u32,
}

impl SurfaceTarget {
    /// The colour format the surface will be configured with ([`pick_surface_format`]).
    pub(super) fn format(
        surface: &wgpu::Surface<'static>,
        adapter: &wgpu::Adapter,
    ) -> Result<wgpu::TextureFormat, RenderError> {
        pick_surface_format(&surface.get_capabilities(adapter).formats).ok_or_else(|| {
            RenderError::SurfaceConfig("the surface offers no texture format".to_string())
        })
    }

    pub(super) fn new(
        surface: wgpu::Surface<'static>,
        adapter: &wgpu::Adapter,
        device: &wgpu::Device,
        post: Option<PostChain>,
        look: Look,
    ) -> Result<Self, RenderError> {
        let widescreen = look != Look::Mode13h;
        let capabilities = surface.get_capabilities(adapter);
        let format = Self::format(&surface, adapter)?;
        let alpha_mode = capabilities.alpha_modes.first().copied().ok_or_else(|| {
            RenderError::SurfaceConfig("the surface offers no alpha mode".to_string())
        })?;
        let max_texture_dimension_2d = adapter.limits().max_texture_dimension_2d;

        // The caller resizes to the window's inner size before the first draw.
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: 1,
            height: 1,
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode,
            view_formats: vec![],
        };
        surface.configure(device, &config);
        let depth_view = create_depth_view(device, look, 1, 1);
        let credits = Some(CreditsOverlay::new(device, format));
        let depth = depth_view.clone();
        Ok(Self {
            surface,
            config,
            depth_view,
            credits,
            post: post.map(|chain| {
                let targets = post_targets(&chain, device, widescreen, 1, 1, &depth);
                (chain, targets)
            }),
            look,
            max_texture_dimension_2d,
        })
    }

    /// An inset surface configured at `width` x `height` in the renderer's `format`, with no
    /// credits overlay; the surface must advertise `format`.
    #[expect(
        clippy::too_many_arguments,
        reason = "the surface, its adapter and device, format, post chain, look and size"
    )]
    pub(super) fn new_inset(
        surface: wgpu::Surface<'static>,
        adapter: &wgpu::Adapter,
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        post: Option<PostChain>,
        look: Look,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        let widescreen = look != Look::Mode13h;
        let capabilities = surface.get_capabilities(adapter);
        if !capabilities.formats.contains(&format) {
            return Err(RenderError::SurfaceConfig(format!(
                "the inset surface does not offer the renderer's texture format {format:?}"
            )));
        }
        let alpha_mode = capabilities.alpha_modes.first().copied().ok_or_else(|| {
            RenderError::SurfaceConfig("the inset surface offers no alpha mode".to_string())
        })?;
        let max_texture_dimension_2d = adapter.limits().max_texture_dimension_2d;
        let width = width.clamp(1, max_texture_dimension_2d);
        let height = height.clamp(1, max_texture_dimension_2d);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width,
            height,
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode,
            view_formats: vec![],
        };
        surface.configure(device, &config);
        let depth_view = create_depth_view(device, look, width, height);
        let depth = depth_view.clone();
        Ok(Self {
            surface,
            config,
            depth_view,
            credits: None,
            post: post.map(|chain| {
                let targets = post_targets(&chain, device, widescreen, width, height, &depth);
                (chain, targets)
            }),
            look,
            max_texture_dimension_2d,
        })
    }

    /// Reconfigures the surface to `width` x `height`, clamped to the adapter's limit, and
    /// rebuilds the depth view and the post chain's targets.
    pub(super) fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        let width = width.clamp(1, self.max_texture_dimension_2d);
        let height = height.clamp(1, self.max_texture_dimension_2d);
        if self.config.width == width && self.config.height == height {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(device, &self.config);
        self.depth_view = create_depth_view(device, self.look, width, height);
        let widescreen = self.widescreen();
        if let Some((chain, targets)) = &mut self.post {
            *targets = post_targets(chain, device, widescreen, width, height, &self.depth_view);
        }
    }

    fn widescreen(&self) -> bool {
        self.look != Look::Mode13h
    }

    /// How many times wider than the 4:3 view the window shows the world (Hor+): above 1 only
    /// when the look is a viewer look and the window wider than 4:3, exactly 1 otherwise.
    pub(super) fn widening(&self) -> f32 {
        if self.widescreen() {
            letterbox::widening(self.config.width, self.config.height)
        } else {
            1.0
        }
    }

    /// The rectangle the scene fills in the window as now configured, `[x, y, width, height]`
    /// ([`frame`]).
    pub(super) fn frame(&self) -> [u32; 4] {
        frame(self.widescreen(), self.config.width, self.config.height)
    }
}

/// The rectangle the scene fills in a `width` x `height` window: [`letterbox::wide_frame`] when
/// `widescreen`, else the `[I6]` 4:3 frame ([`letterbox::four_by_three`]).
fn frame(widescreen: bool, width: u32, height: u32) -> [u32; 4] {
    if widescreen {
        letterbox::wide_frame(width, height)
    } else {
        letterbox::four_by_three(width, height)
    }
}

/// `chain`'s targets for a `width` x `height` window, reading its [`frame`].
fn post_targets(
    chain: &PostChain,
    device: &wgpu::Device,
    widescreen: bool,
    width: u32,
    height: u32,
    depth: &wgpu::TextureView,
) -> PostTargets {
    chain.targets(
        device,
        width,
        height,
        frame(widescreen, width, height),
        depth,
    )
}

/// The window surface format: plain Rgba8Unorm/Bgra8Unorm when offered, else the first.
///
/// The palette LUT holds display-ready Mode 13h colours, as the offscreen `Rgba8Unorm` target
/// stores them; an sRGB surface would encode them a second time and wash the window out.
fn pick_surface_format(formats: &[wgpu::TextureFormat]) -> Option<wgpu::TextureFormat> {
    formats
        .iter()
        .copied()
        .find(|format| {
            matches!(
                format,
                wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Bgra8Unorm
            )
        })
        .or_else(|| formats.first().copied())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_format_prefers_non_srgb() {
        use wgpu::TextureFormat::{
            Bgra8Unorm, Bgra8UnormSrgb, Rgb10a2Unorm, Rgba8Unorm, Rgba8UnormSrgb,
        };
        assert_eq!(
            pick_surface_format(&[Bgra8UnormSrgb, Bgra8Unorm]),
            Some(Bgra8Unorm)
        );
        assert_eq!(
            pick_surface_format(&[Rgb10a2Unorm, Rgba8UnormSrgb, Rgba8Unorm]),
            Some(Rgba8Unorm)
        );
        // Nothing plain on offer: the surface's first format.
        assert_eq!(
            pick_surface_format(&[Bgra8UnormSrgb, Rgb10a2Unorm]),
            Some(Bgra8UnormSrgb)
        );
        assert_eq!(pick_surface_format(&[]), None);
    }
}
