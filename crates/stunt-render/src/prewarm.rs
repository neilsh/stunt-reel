//! A look's pipelines compiled a few at a time, ahead of the renderer that needs them (#3158).
//!
//! A browser compiles a pipeline as it is made, in the process that also draws the page.
//! [`Prewarm`] makes them in parts and holds them, on the expectation that the browser reuses
//! a held one when the renderer opened later asks for an equal descriptor.

use std::cell::RefCell;

use crate::camera::{CameraGpuResources, SunMap};
use crate::palette::PaletteLut;
use crate::pipeline::{PipelineKey, RenderPipelines, sun_depth_pipelines};
use crate::renderer::{Look, PostChain, RenderOptions, depth_format};

thread_local! {
    /// The pipelines of the part being made on this thread; `None` outside [`Prewarm::step`].
    static MAKING: RefCell<Option<Parts<wgpu::RenderPipeline>>> = const { RefCell::new(None) };
}

/// What a build repeated in parts has made: each pass asks for the same things in the same
/// order.
#[derive(Debug)]
struct Parts<T> {
    made: Vec<T>,
    /// How many the pass under way has asked for.
    asked: usize,
    /// The first it asks for that it may not make.
    end: usize,
}

impl<T: Clone> Parts<T> {
    /// The pass's next thing: as made before, or made now while the pass may, else any one made
    /// before, which the pass's result is dropped with.
    fn next(&mut self, make: impl FnOnce() -> T) -> T {
        let at = self.asked;
        self.asked = at.saturating_add(1);
        if let Some(made) = self.made.get(at) {
            return made.clone();
        }
        if at >= self.end
            && let Some(any) = self.made.first()
        {
            return any.clone();
        }
        let made = make();
        self.made.push(made.clone());
        made
    }
}

/// `device`'s pipeline for `descriptor`, or what the part under way gives in its place.
pub(crate) fn render_pipeline(
    device: &wgpu::Device,
    descriptor: &wgpu::RenderPipelineDescriptor<'_>,
) -> wgpu::RenderPipeline {
    let make = || device.create_render_pipeline(descriptor);
    MAKING.with_borrow_mut(|parts| match parts {
        Some(parts) => parts.next(make),
        None => make(),
    })
}

/// A look's pipelines being compiled ahead, for the browser: a native build compiles the scene
/// pipelines on threads of its own, which [`Self::step`]'s count does not reach.
#[derive(Debug)]
pub struct Prewarm {
    device: wgpu::Device,
    format: wgpu::TextureFormat,
    options: RenderOptions,
    camera: wgpu::BindGroupLayout,
    palette: wgpu::BindGroupLayout,
    made: Vec<wgpu::RenderPipeline>,
    done: bool,
}

impl Prewarm {
    pub(crate) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        options: RenderOptions,
    ) -> Self {
        // Layouts alone: a pipeline needs no more, and a renderer's resources are large.
        Self {
            device: device.clone(),
            format,
            options,
            camera: CameraGpuResources::create_bind_group_layout(device),
            palette: PaletteLut::create_bind_group_layout(device),
            made: Vec::new(),
            done: false,
        }
    }

    /// Compiles up to `count` more pipelines; `true` while some are left.
    pub fn step(&mut self, count: usize) -> bool {
        if self.done {
            return false;
        }
        let made = std::mem::take(&mut self.made);
        let end = made.len().saturating_add(count.max(1));
        MAKING.set(Some(Parts {
            made,
            asked: 0,
            end,
        }));
        let post = PostChain::open(&self.device, self.format, self.options);
        let pipelines = RenderPipelines::new(
            &self.device,
            self.format,
            depth_format(self.options.look),
            &self.camera,
            &self.palette,
            PipelineKey::new(self.options.look, self.options.effects),
        );
        let sun =
            (self.options.look == Look::Modern && self.options.effects.sun_shadows).then(|| {
                sun_depth_pipelines(
                    &self.device,
                    &SunMap::create_layout(&self.device),
                    &pipelines,
                )
            });
        let credits = crate::pipeline::credits_overlay_pipeline(&self.device, self.format);
        drop((post, sun, pipelines, credits));
        if let Some(parts) = MAKING.take() {
            self.done = parts.asked <= parts.made.len();
            self.made = parts.made;
        }
        !self.done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_repeated_in_parts_makes_each_thing_once() {
        let mut made: Vec<u32> = Vec::new();
        let mut makes = 0;
        for pass in 1.. {
            let mut parts = Parts {
                end: made.len() + 2,
                made: std::mem::take(&mut made),
                asked: 0,
            };
            let built: Vec<u32> = (0..5)
                .map(|at| {
                    parts.next(|| {
                        makes += 1;
                        at
                    })
                })
                .collect();
            let done = parts.asked <= parts.made.len();
            made = parts.made;
            if done {
                assert_eq!((pass, built), (3, vec![0, 1, 2, 3, 4]));
                break;
            }
        }
        assert_eq!((makes, made), (5, vec![0, 1, 2, 3, 4]));
    }
}
