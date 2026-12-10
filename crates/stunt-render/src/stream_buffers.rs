//! The world stream's GPU buffer: one growable buffer holding the frame's vertex, apex, index
//! and outline sections, written once a frame.
//!
//! [`StreamBuffers::write`] packs a [`WorldStream`]'s four sections back to back and uploads the
//! chunks that differ from the last frame's; [`StreamBuffers::draw_slices`] and
//! [`StreamBuffers::draw_edges`] then draw the slices [`WorldStream::restage`] rewrote, as
//! [`GpuModel`](crate::mesh::GpuModel) draws its own.

use std::mem::size_of;
use std::ops::Range;

use stunt_core::contracts::SodVertex;

use crate::mesh::{ApexVertex, GpuMeshSlice};
use crate::world_stream::WorldStream;

/// The smallest buffer the stream creates, in bytes.
///
/// The probe's largest frame is `3,019,984` B at a 28 B vertex with no apex stream (journal,
/// 2026-11-23); at the 32 B vertex and 20 B apex it was `4,833,808` B, about `4.61` MiB, and the
/// 24 B apex (#1633) adds 4 B to each vertex's 52, under 8%: 8 MiB holds it. Another film, lens or viewport may need more, which [`grown_capacity`]
/// handles.
const MIN_CAPACITY: u64 = 8 << 20;

/// Where each section of a frame's stream lies in the buffer, in bytes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct StreamLayout {
    /// The [`SodVertex`] section, vertex buffer 0.
    pub vertices: Range<u64>,
    /// The [`ApexVertex`] section, vertex buffer 1.
    pub apex: Range<u64>,
    /// The `u32` triangle indices.
    pub indices: Range<u64>,
    /// The `u32` outline indices.
    pub edges: Range<u64>,
    /// The bytes the sections span.
    pub len: u64,
}

/// `count` items of `stride` bytes laid out from `start`, with the section's end.
fn section(start: u64, count: usize, stride: usize) -> Range<u64> {
    let bytes = count as u64 * stride as u64;
    assert!(
        bytes.is_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT)
            && start.is_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT),
        "a section is a whole number of 4 B words"
    );
    start..start + bytes
}

/// The sections of `stream` back to back: vertices, apex, indices, then outline indices, each
/// exactly `count * stride` bytes long, since a draw is checked against the bound slice's size.
pub(crate) fn layout(stream: &WorldStream) -> StreamLayout {
    let vertices = section(0, stream.vertices.len(), size_of::<SodVertex>());
    let apex = section(vertices.end, stream.apex.len(), size_of::<ApexVertex>());
    let indices = section(apex.end, stream.indices.len(), size_of::<u32>());
    let edges = section(indices.end, stream.edges.len(), size_of::<u32>());
    StreamLayout {
        len: edges.end,
        vertices,
        apex,
        indices,
        edges,
    }
}

/// The capacity a buffer of `current` bytes needs to hold `needed` on a device whose buffers
/// hold at most `limit` bytes: `current` when it fits, otherwise the next power of two at or
/// above `needed` and twice `current`, and at least [`MIN_CAPACITY`], but no more than `limit`.
/// Never smaller than `current`; `None` when `needed` passes `limit`.
pub(crate) fn grown_capacity(current: u64, needed: u64, limit: u64) -> Option<u64> {
    if needed > limit {
        return None;
    }
    if needed <= current {
        return Some(current);
    }
    Some(
        needed
            .max(current.saturating_mul(2))
            .max(MIN_CAPACITY)
            .next_power_of_two()
            .min(limit),
    )
}

/// The chunk a write compares with the bytes the buffer holds, in bytes.
///
/// On the RTX 4070 a `write_buffer` call's CPU time grows with its bytes, so a skipped chunk saves
/// its copy; 4 KiB chunks beat writing every byte and 256 B ones did not beat 4 KiB
/// (research/render-perf/lavapipe-render-time.md section 3).
const WRITE_CHUNK: usize = 4096;

/// The byte ranges of `new` that differ from `old`, in [`WRITE_CHUNK`] steps from the start with
/// adjacent ones merged; `new` past `old`'s end differs.
fn dirty_runs(new: &[u8], old: &[u8]) -> Vec<Range<usize>> {
    let mut runs: Vec<Range<usize>> = Vec::new();
    for (i, piece) in new.chunks(WRITE_CHUNK).enumerate() {
        let start = i * WRITE_CHUNK;
        if old.get(start..start + piece.len()) == Some(piece) {
            continue;
        }
        let end = start + piece.len();
        match runs.last_mut() {
            Some(run) if run.end == start => run.end = end,
            _ => runs.push(start..end),
        }
    }
    runs
}

/// The bytes the world stream has carried and copied over a run.
///
/// A frame streams its packed sections and writes only the chunks that differ from what the
/// buffer holds, so `written` is at most `streamed`, and it measures the CPU copy the RTX 4070
/// loop pays for (#1227).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StreamBytes {
    /// Every written frame's packed sections, summed: the bytes the stream carries.
    pub streamed: u64,
    /// The bytes `write_buffer` copies: the changed chunks, or a whole rebuilt buffer.
    pub written: u64,
}

impl StreamBytes {
    /// Adds one frame: `streamed` packed bytes and the `runs` its write copies.
    fn add_frame(&mut self, streamed: u64, runs: &[Range<usize>]) {
        self.streamed += streamed;
        self.written += runs.iter().map(|run| run.len() as u64).sum::<u64>();
    }
}

/// The GPU copy of a [`WorldStream`], rewritten each frame.
///
/// Two frames in flight need no second buffer: `write_buffer` is ordered on the queue after
/// the submission that read the previous contents, and the renderer prepares once per submit.
#[derive(Debug, Default)]
pub(crate) struct StreamBuffers {
    /// The buffer, created by the first non-empty write.
    buffer: Option<wgpu::Buffer>,
    /// `buffer`'s size in bytes.
    capacity: u64,
    /// Where the last write put each section.
    layout: StreamLayout,
    /// The packed sections, kept between frames.
    staging: Vec<u8>,
    /// The bytes `buffer` holds from its start: the last write's packed sections.
    resident: Vec<u8>,
    /// What this stream's writes have carried and copied so far.
    bytes: StreamBytes,
    /// Whether a stream past the device's buffer limit has been reported.
    warned: bool,
}

impl StreamBuffers {
    /// Uploads `stream`, writing only the chunks that differ from what the buffer holds, or all
    /// of it into a new buffer when it does not fit; an empty stream, or one past the device's
    /// `max_buffer_size` (reported once), writes nothing and draws nothing.
    #[expect(
        clippy::print_stderr,
        reason = "the renderer has no logger; a world left undrawn must show in the run's output"
    )]
    pub(crate) fn write(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        stream: &WorldStream,
    ) {
        self.layout = layout(stream);
        if self.layout.len == 0 {
            return;
        }
        let limit = device.limits().max_buffer_size;
        let Some(capacity) = grown_capacity(self.capacity, self.layout.len, limit) else {
            if !self.warned {
                eprintln!(
                    "[stuntreel] world stream of {} B passes the device's {limit} B buffer \
                     limit; the world is not drawn this frame",
                    self.layout.len
                );
                self.warned = true;
            }
            self.layout = StreamLayout::default();
            return;
        };
        if self.buffer.is_none() || capacity != self.capacity {
            self.resident.clear();
            self.buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("stunt_world_stream"),
                size: capacity,
                usage: wgpu::BufferUsages::VERTEX
                    | wgpu::BufferUsages::INDEX
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
            self.capacity = capacity;
        }
        self.staging.clear();
        self.staging
            .extend_from_slice(bytemuck::cast_slice(&stream.vertices));
        self.staging
            .extend_from_slice(bytemuck::cast_slice(&stream.apex));
        self.staging
            .extend_from_slice(bytemuck::cast_slice(&stream.indices));
        self.staging
            .extend_from_slice(bytemuck::cast_slice(&stream.edges));
        debug_assert_eq!(
            self.staging.len() as u64,
            self.layout.len,
            "the packed sections fill the layout"
        );
        let runs = dirty_runs(&self.staging, &self.resident);
        self.bytes.add_frame(self.layout.len, &runs);
        if let Some(buffer) = &self.buffer {
            for run in runs {
                let offset = run.start as u64;
                if let Some(bytes) = self.staging.get(run) {
                    queue.write_buffer(buffer, offset, bytes);
                }
            }
        }
        std::mem::swap(&mut self.staging, &mut self.resident);
    }

    /// What this stream's writes have carried and copied so far.
    pub(crate) fn bytes(&self) -> StreamBytes {
        self.bytes
    }

    /// Encodes `meshes`' triangles into `rpass`, one `draw_indexed` a slice, the sections bound
    /// once. The pipeline and bind groups must already be set.
    pub(crate) fn draw_slices(&self, rpass: &mut wgpu::RenderPass<'_>, meshes: &[GpuMeshSlice]) {
        if !self.bind(rpass, &self.layout.indices) {
            return;
        }
        for mesh in meshes {
            rpass.draw_indexed(
                mesh.index_offset..mesh.index_offset + mesh.index_count,
                0,
                0..1,
            );
        }
    }

    /// Encodes `meshes`' outlines into `rpass` as a line list of `instances` brush stamps
    /// (`camera::edge_brush_instances`), skipping slices without one.
    pub(crate) fn draw_edges(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        meshes: &[GpuMeshSlice],
        instances: u32,
    ) {
        if !self.bind(rpass, &self.layout.edges) {
            return;
        }
        for mesh in meshes.iter().filter(|m| m.edge_count > 0) {
            rpass.draw_indexed(
                mesh.edge_offset..mesh.edge_offset + mesh.edge_count,
                0,
                0..instances,
            );
        }
    }

    /// Binds the vertex sections and `indices` as the index buffer; false, binding nothing,
    /// while nothing was written or when the section is empty.
    fn bind(&self, rpass: &mut wgpu::RenderPass<'_>, indices: &Range<u64>) -> bool {
        let Some(buffer) = self.buffer.as_ref().filter(|_| !indices.is_empty()) else {
            return false;
        };
        rpass.set_vertex_buffer(0, buffer.slice(self.layout.vertices.clone()));
        rpass.set_vertex_buffer(1, buffer.slice(self.layout.apex.clone()));
        rpass.set_index_buffer(buffer.slice(indices.clone()), wgpu::IndexFormat::Uint32);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::ApexVertex;

    fn stream(vertices: usize, indices: usize, edges: usize) -> WorldStream {
        WorldStream {
            vertices: vec![bytemuck::Zeroable::zeroed(); vertices],
            apex: vec![ApexVertex::default(); vertices],
            indices: vec![0; indices],
            edges: vec![0; edges],
            ..WorldStream::default()
        }
    }

    #[test]
    fn sections_lie_back_to_back_and_aligned() {
        let layout = layout(&stream(3, 6, 8));
        assert_eq!(layout.vertices, 0..132);
        assert_eq!(layout.apex, 132..204);
        assert_eq!(layout.indices, 204..228);
        assert_eq!(layout.edges, 228..260);
        assert_eq!(layout.len, 260);
        for start in [
            layout.vertices.start,
            layout.apex.start,
            layout.indices.start,
            layout.edges.start,
        ] {
            assert_eq!(start % wgpu::COPY_BUFFER_ALIGNMENT, 0);
            assert_eq!(start % 4, 0, "an index buffer slice starts on a word");
        }
        assert_eq!(super::layout(&stream(0, 0, 0)), StreamLayout::default());
    }

    /// [`dirty_runs`] as `(start, end)` pairs.
    fn runs(new: &[u8], old: &[u8]) -> Vec<(usize, usize)> {
        dirty_runs(new, old)
            .into_iter()
            .map(|r| (r.start, r.end))
            .collect()
    }

    #[test]
    fn dirty_runs_merge_changed_chunks_and_count_the_tail() {
        let c = WRITE_CHUNK;
        let old = vec![0u8; 5 * c];
        assert!(runs(&old, &old).is_empty(), "nothing changed");
        let mut new = old.clone();
        new[c + 7] = 1;
        new[2 * c] = 1;
        assert_eq!(runs(&new, &old), [(c, 3 * c)], "adjacent chunks merge");
        new[5 * c - 1] = 1;
        assert_eq!(
            runs(&new, &old),
            [(c, 3 * c), (4 * c, 5 * c)],
            "a run ends at an unchanged chunk"
        );
        let longer = vec![0u8; 6 * c + 8];
        assert_eq!(
            runs(&longer, &old),
            [(5 * c, 6 * c + 8)],
            "past the old end"
        );
        assert!(
            runs(&old[..c + 4], &old).is_empty(),
            "a shorter prefix is held"
        );
        assert_eq!(runs(&old, &[]), [(0, 5 * c)], "nothing held");
    }

    #[test]
    fn the_counter_adds_the_streamed_bytes_and_the_chunks_a_write_copies() {
        let c = WRITE_CHUNK;
        let held = vec![0u8; 3 * c];
        let mut frame = held.clone();
        frame[7] = 1;
        frame[2 * c + 3] = 1;
        let mut bytes = StreamBytes::default();
        bytes.add_frame(frame.len() as u64, &dirty_runs(&frame, &held));
        assert_eq!(bytes.streamed, frame.len() as u64, "the whole stream");
        assert_eq!(bytes.written, (2 * c) as u64, "the two changed chunks");
        bytes.add_frame(frame.len() as u64, &dirty_runs(&held, &held));
        assert_eq!(bytes.streamed, (2 * frame.len()) as u64);
        assert_eq!(
            bytes.written,
            (2 * c) as u64,
            "an unchanged frame writes none"
        );
        bytes.add_frame(frame.len() as u64, &dirty_runs(&frame, &[]));
        assert_eq!(
            bytes.written,
            (2 * c + frame.len()) as u64,
            "a rebuilt buffer writes the whole frame"
        );
    }

    #[test]
    fn capacity_keeps_doubles_rounds_up_and_never_shrinks() {
        const NO_LIMIT: u64 = u64::MAX;
        let mib = 1u64 << 20;
        assert_eq!(
            grown_capacity(0, 100, NO_LIMIT),
            Some(MIN_CAPACITY),
            "the floor"
        );
        assert_eq!(
            grown_capacity(8 * mib, 5 * mib, NO_LIMIT),
            Some(8 * mib),
            "fits"
        );
        assert_eq!(
            grown_capacity(8 * mib, 8 * mib, NO_LIMIT),
            Some(8 * mib),
            "fits exactly"
        );
        assert_eq!(
            grown_capacity(8 * mib, 8 * mib + 1, NO_LIMIT),
            Some(16 * mib),
            "at least double"
        );
        assert_eq!(
            grown_capacity(8 * mib, 40 * mib, NO_LIMIT),
            Some(64 * mib),
            "next power of two"
        );
        assert_eq!(
            grown_capacity(64 * mib, 1, NO_LIMIT),
            Some(64 * mib),
            "never shrinks"
        );
        assert_eq!(grown_capacity(16 * mib, 17 * mib, NO_LIMIT), Some(32 * mib));
    }

    #[test]
    fn a_grown_capacity_stops_at_the_limit() {
        let mib = 1u64 << 20;
        assert_eq!(grown_capacity(0, 200 * mib, 256 * mib), Some(256 * mib));
        assert_eq!(grown_capacity(0, 256 * mib, 256 * mib), Some(256 * mib));
        assert_eq!(
            grown_capacity(128 * mib, 129 * mib, 200 * mib),
            Some(200 * mib)
        );
    }

    #[test]
    fn a_stream_past_the_limit_is_refused() {
        let mib = 1u64 << 20;
        assert_eq!(grown_capacity(0, 256 * mib + 1, 256 * mib), None);
        assert_eq!(grown_capacity(64 * mib, 256 * mib + 1, 256 * mib), None);
    }
}
