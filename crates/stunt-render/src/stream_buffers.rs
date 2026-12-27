//! The world stream's GPU buffers: growable buffers holding the frame's vertex, apex, index and
//! outline sections, written once a frame; one buffer unless the stream passes the device's
//! buffer size limit.
//!
//! [`StreamBuffers::write`] packs a [`WorldStream`]'s four sections back to back, each buffer
//! holding its run of slices, and uploads them; [`StreamBuffers::draw_slices`] and
//! [`StreamBuffers::draw_edges`] then draw the slices [`WorldStream::restage`] rewrote, as
//! [`GpuModel`](crate::mesh::GpuModel) draws its own.

use std::mem::size_of;
use std::ops::Range;

use stunt_core::contracts::{SodVertex, arena_index};

use crate::mesh::{ApexVertex, GpuMeshSlice};
use crate::world_stream::{StreamEnd, WorldStream};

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
}

impl StreamLayout {
    /// The bytes the sections span.
    pub(crate) fn len(&self) -> u64 {
        self.edges.end
    }
}

/// `count` items of `stride` bytes laid out from `start`, with the section's end.
fn section(start: u64, count: usize, stride: usize) -> Range<u64> {
    let bytes = (count as u64).saturating_mul(stride as u64);
    assert!(
        bytes.is_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT)
            && start.is_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT),
        "a section is a whole number of 4 B words"
    );
    start..start.saturating_add(bytes)
}

/// The sections of `stream` back to back: vertices, apex, indices, then outline indices, each
/// exactly `count * stride` bytes long, since a draw is checked against the bound slice's size.
#[cfg(test)]
pub(crate) fn layout(stream: &WorldStream) -> StreamLayout {
    sections(
        stream.vertices.len(),
        stream.indices.len(),
        stream.edges.len(),
    )
}

/// The sections of `vertices` vertices (each with its apex), `indices` triangle indices and
/// `edges` outline indices, back to back.
fn sections(vertices: usize, indices: usize, edges: usize) -> StreamLayout {
    let apex_count = vertices;
    let vertices = section(0, vertices, size_of::<SodVertex>());
    let apex = section(vertices.end, apex_count, size_of::<ApexVertex>());
    let indices = section(apex.end, indices, size_of::<u32>());
    let edges = section(indices.end, edges, size_of::<u32>());
    StreamLayout {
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

/// Whether `a` and `b` hold the same bytes, comparing 16-byte words instead of `slice::eq`.
///
/// On `wasm32-unknown-unknown`, `slice::eq` (on `&[u8]` and on `&[u64]` alike) lowers to
/// `compiler_builtins::memcmp`, which reads one byte per iteration (`i32.load8_u`); reading
/// 16-byte chunks with `u128::from_le_bytes` lowers to paired `i64.load` instructions with one
/// branch per 16 bytes.
#[cfg(any(target_arch = "wasm32", test))]
fn chunks_eq_words(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let (a_words, a_rest) = a.as_chunks::<16>();
    let (b_words, b_rest) = b.as_chunks::<16>();
    for (x, y) in a_words.iter().zip(b_words) {
        if u128::from_le_bytes(*x) != u128::from_le_bytes(*y) {
            return false;
        }
    }
    a_rest.is_empty() || a_rest == b_rest
}

/// Whether two stream chunks hold the same bytes.
#[cfg(target_arch = "wasm32")]
fn chunks_eq(a: &[u8], b: &[u8]) -> bool {
    chunks_eq_words(a, b)
}

/// Whether two stream chunks hold the same bytes (native builds use libc's vectorized `memcmp`).
#[cfg(not(target_arch = "wasm32"))]
fn chunks_eq(a: &[u8], b: &[u8]) -> bool {
    a == b
}

/// The byte ranges of `new` that differ from `old`, in [`WRITE_CHUNK`] steps from the start with
/// adjacent ones merged; `new` past `old`'s end differs.
fn dirty_runs(new: &[u8], old: &[u8]) -> Vec<Range<usize>> {
    let mut runs: Vec<Range<usize>> = Vec::new();
    for (i, piece) in new.chunks(WRITE_CHUNK).enumerate() {
        let Some(start) = i.checked_mul(WRITE_CHUNK) else {
            break;
        };
        let Some(end) = start.checked_add(piece.len()) else {
            break;
        };
        if old
            .get(start..end)
            .is_some_and(|prev| chunks_eq(prev, piece))
        {
            continue;
        }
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
        self.streamed = self.streamed.saturating_add(streamed);
        self.written = self
            .written
            .saturating_add(runs.iter().map(|run| run.len() as u64).sum::<u64>());
    }

    /// Adds one frame of `len` bytes written whole.
    fn add_whole(&mut self, len: u64) {
        self.streamed = self.streamed.saturating_add(len);
        self.written = self.written.saturating_add(len);
    }
}

/// A run of consecutive streamed slices, as the stream's vertex, index and outline ranges it
/// holds; its triangles and outline name only its own vertices.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ChunkSpan {
    /// The stream's vertices, and their apexes.
    pub vertices: Range<u32>,
    /// The stream's triangle indices.
    pub indices: Range<u32>,
    /// The stream's outline indices.
    pub edges: Range<u32>,
}

impl ChunkSpan {
    /// The span from the end of one slice (or the stream's start) to the end of a later one.
    fn between(start: StreamEnd, end: StreamEnd) -> Self {
        Self {
            vertices: start.vertices..end.vertices,
            indices: start.indices..end.indices,
            edges: start.edges..end.edges,
        }
    }

    /// The span's sections laid out back to back, as [`layout`] lays out a whole stream.
    fn layout(&self) -> StreamLayout {
        let count = |range: &Range<u32>| range.end.saturating_sub(range.start) as usize;
        sections(
            count(&self.vertices),
            count(&self.indices),
            count(&self.edges),
        )
    }
}

/// `stream` cut at its slices' [`WorldStream::ends`] into spans of consecutive slices, each laid
/// out in at most `limit` bytes, in stream order, with the number of slices left out because
/// one alone passes `limit`.
pub(crate) fn chunk_spans(ends: &[StreamEnd], limit: u64) -> (Vec<ChunkSpan>, usize) {
    let fits =
        |start: StreamEnd, end: StreamEnd| ChunkSpan::between(start, end).layout().len() <= limit;
    let mut spans = Vec::new();
    let mut left_out = 0usize;
    let mut start = StreamEnd::default();
    let mut last = start;
    for &end in ends {
        if fits(start, end) {
            last = end;
            continue;
        }
        if last != start {
            spans.push(ChunkSpan::between(start, last));
            start = last;
        }
        if !fits(start, end) {
            left_out = left_out.saturating_add(1);
            start = end;
        }
        last = end;
    }
    if last != start {
        spans.push(ChunkSpan::between(start, last));
    }
    (spans, left_out)
}

/// Passes `span` of `stream` to `put` in pieces, in the order [`ChunkSpan::layout`] lays it
/// out, its triangle and outline indices rebased to the span's first vertex.
fn pack(stream: &WorldStream, span: &ChunkSpan, mut put: impl FnMut(&[u8])) {
    let range = |r: &Range<u32>| r.start as usize..r.end as usize;
    let base = span.vertices.start;
    put(bytemuck::cast_slice(
        stream
            .vertices
            .get(range(&span.vertices))
            .unwrap_or_default(),
    ));
    put(bytemuck::cast_slice(
        stream.apex.get(range(&span.vertices)).unwrap_or_default(),
    ));
    let mut rebased = Vec::new();
    for list in [
        stream.indices.get(range(&span.indices)),
        stream.edges.get(range(&span.edges)),
    ] {
        let list = list.unwrap_or_default();
        if base == 0 {
            put(bytemuck::cast_slice(list));
            continue;
        }
        for piece in list.chunks(REBASE_PIECE) {
            rebased.clear();
            rebased.extend(piece.iter().map(|&at| at.saturating_sub(base)));
            put(bytemuck::cast_slice(&rebased));
        }
    }
}

/// The indices [`pack`] rebases at a time.
const REBASE_PIECE: usize = 1 << 14;

/// One buffer of the stream, holding one [`ChunkSpan`]'s sections.
#[derive(Debug, Default)]
struct StreamChunk {
    /// The buffer, created by the first non-empty write.
    buffer: Option<wgpu::Buffer>,
    /// `buffer`'s size in bytes.
    capacity: u64,
    /// The slices the last write put here.
    span: ChunkSpan,
    /// Where the last write put each section.
    layout: StreamLayout,
    /// The bytes `buffer` holds from its start: the last write's packed sections.
    resident: Vec<u8>,
}

/// The GPU copy of a [`WorldStream`], rewritten each frame.
///
/// A stream that fits the device's `max_buffer_size` goes in one buffer; a larger one is cut
/// between slices into several ([`chunk_spans`]), drawn in the same order.
///
/// Two frames in flight need no second buffer: `write_buffer` is ordered on the queue after
/// the submission that read the previous contents, and the renderer prepares once per submit.
#[derive(Debug, Default)]
pub(crate) struct StreamBuffers {
    /// The buffers, kept between frames; the first `active` hold this frame's stream.
    chunks: Vec<StreamChunk>,
    /// How many of `chunks` the last write filled.
    active: usize,
    /// The packed sections of a stream that fits one buffer, kept between frames.
    staging: Vec<u8>,
    /// What this stream's writes have carried and copied so far.
    bytes: StreamBytes,
    /// Whether a slice past the device's buffer limit has been reported.
    warned: bool,
    /// A limit below the device's `max_buffer_size`, if any.
    cap: Option<u64>,
}

impl StreamBuffers {
    /// Uploads `stream`. A stream within the device's `max_buffer_size` writes only the 4 KiB
    /// pieces that differ from what its buffer holds, or all of it into a new buffer when it does
    /// not fit; a larger one is cut into several buffers, each written whole, and a slice that
    /// alone passes the limit (reported once) is not drawn. An empty stream writes nothing and
    /// draws nothing.
    #[expect(
        clippy::print_stderr,
        reason = "the renderer has no logger; a slice left undrawn must show in the run's output"
    )]
    pub(crate) fn write(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        stream: &WorldStream,
    ) {
        let device_limit = device.limits().max_buffer_size;
        let limit = self.cap.map_or(device_limit, |cap| cap.min(device_limit));
        let whole = ChunkSpan {
            vertices: 0..arena_index(stream.vertices.len()),
            indices: 0..arena_index(stream.indices.len()),
            edges: 0..arena_index(stream.edges.len()),
        };
        let fits = whole.layout().len() <= limit;
        let spans = if fits {
            vec![whole]
        } else {
            let (spans, left_out) = chunk_spans(&stream.ends, limit);
            if left_out > 0 && !self.warned {
                eprintln!(
                    "[stuntreel] {left_out} world slice(s) pass the device's {limit} B buffer \
                     limit alone; they are not drawn"
                );
                self.warned = true;
            }
            spans
        };
        // A chunk a cut frame needed and this one does not is dropped, its buffer with it.
        self.chunks.resize_with(spans.len(), StreamChunk::default);
        self.active = spans.len();
        if !fits {
            // Past the limit the stream is gigabytes: no copy of it stays on the CPU.
            self.staging = Vec::new();
        }
        for (chunk, span) in self.chunks.iter_mut().zip(spans) {
            chunk.layout = span.layout();
            chunk.span = span;
            if chunk.layout.len() == 0 {
                continue;
            }
            let Some(capacity) = grown_capacity(chunk.capacity, chunk.layout.len(), limit) else {
                chunk.layout = StreamLayout::default();
                continue;
            };
            if chunk.buffer.is_none() || capacity != chunk.capacity {
                chunk.resident.clear();
                chunk.buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("stunt_world_stream"),
                    size: capacity,
                    usage: wgpu::BufferUsages::VERTEX
                        | wgpu::BufferUsages::INDEX
                        | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }));
                chunk.capacity = capacity;
            }
            let Some(buffer) = &chunk.buffer else {
                continue;
            };
            if fits {
                self.staging.clear();
                pack(stream, &chunk.span, |bytes| {
                    self.staging.extend_from_slice(bytes);
                });
                debug_assert_eq!(
                    self.staging.len() as u64,
                    chunk.layout.len(),
                    "the packed sections fill the layout"
                );
                let runs = dirty_runs(&self.staging, &chunk.resident);
                self.bytes.add_frame(chunk.layout.len(), &runs);
                for run in runs {
                    let offset = run.start as u64;
                    if let Some(bytes) = self.staging.get(run) {
                        queue.write_buffer(buffer, offset, bytes);
                    }
                }
                std::mem::swap(&mut self.staging, &mut chunk.resident);
            } else {
                chunk.resident = Vec::new();
                let Some(size) = wgpu::BufferSize::new(chunk.layout.len()) else {
                    continue;
                };
                let Some(mut view) = queue.write_buffer_with(buffer, 0, size) else {
                    chunk.layout = StreamLayout::default();
                    continue;
                };
                let mut at = 0usize;
                pack(stream, &chunk.span, |bytes| {
                    let Some(end) = at.checked_add(bytes.len()) else {
                        return;
                    };
                    view.slice(at..end).copy_from_slice(bytes);
                    at = end;
                });
                debug_assert_eq!(
                    at as u64,
                    chunk.layout.len(),
                    "the packed sections fill the layout"
                );
                self.bytes.add_whole(chunk.layout.len());
            }
        }
    }

    /// Caps each buffer at `cap` bytes below the device's limit; `None` lifts the cap.
    pub(crate) fn set_cap(&mut self, cap: Option<u64>) {
        self.cap = cap;
    }

    /// What this stream's writes have carried and copied so far.
    pub(crate) fn bytes(&self) -> StreamBytes {
        self.bytes
    }

    /// Encodes `meshes`' triangles into `rpass`, one `draw_indexed` a slice, each chunk's
    /// sections bound when its first slice draws. The pipeline and bind groups must already be
    /// set.
    pub(crate) fn draw_slices(&self, rpass: &mut wgpu::RenderPass<'_>, meshes: &[GpuMeshSlice]) {
        let mut bound = None;
        for mesh in meshes {
            let Some(start) = self.place(
                &mut bound,
                rpass,
                Section::Indices,
                mesh.index_offset,
                mesh.index_count,
            ) else {
                continue;
            };
            rpass.draw_indexed(start..start.saturating_add(mesh.index_count), 0, 0..1);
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
        let mut bound = None;
        for mesh in meshes {
            let Some(start) = self.place(
                &mut bound,
                rpass,
                Section::Edges,
                mesh.edge_offset,
                mesh.edge_count,
            ) else {
                continue;
            };
            rpass.draw_indexed(
                start..start.saturating_add(mesh.edge_count),
                0,
                0..instances,
            );
        }
    }

    /// Binds the chunk holding the `count` stream indices of `section` from `offset` into
    /// `rpass`, unless it is `bound` already, and returns `offset` within that chunk's section;
    /// `None`, binding nothing, for an empty range or one no written chunk holds.
    fn place(
        &self,
        bound: &mut Option<usize>,
        rpass: &mut wgpu::RenderPass<'_>,
        section: Section,
        offset: u32,
        count: u32,
    ) -> Option<u32> {
        if count == 0 {
            return None;
        }
        let chunks = self.chunks.get(..self.active)?;
        let range = |chunk: &StreamChunk| match section {
            Section::Indices => chunk.span.indices.clone(),
            Section::Edges => chunk.span.edges.clone(),
        };
        let at = chunks
            .partition_point(|chunk| range(chunk).start <= offset)
            .checked_sub(1)?;
        let chunk = chunks.get(at).filter(|chunk| chunk.layout.len() > 0)?;
        let held = range(chunk);
        if offset.checked_add(count)? > held.end {
            return None;
        }
        if *bound != Some(at) {
            let buffer = chunk.buffer.as_ref()?;
            let indices = match section {
                Section::Indices => chunk.layout.indices.clone(),
                Section::Edges => chunk.layout.edges.clone(),
            };
            rpass.set_vertex_buffer(0, buffer.slice(chunk.layout.vertices.clone()));
            rpass.set_vertex_buffer(1, buffer.slice(chunk.layout.apex.clone()));
            rpass.set_index_buffer(buffer.slice(indices), wgpu::IndexFormat::Uint32);
            *bound = Some(at);
        }
        offset.checked_sub(held.start)
    }
}

/// Which index section of a chunk a draw reads.
#[derive(Debug, Clone, Copy)]
enum Section {
    /// The triangle indices.
    Indices,
    /// The outline indices.
    Edges,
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
        assert_eq!(layout.len(), 260);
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

    /// Reference byte-wise `dirty_runs` to compare against the word-wise implementation.
    fn bytewise_runs(new: &[u8], old: &[u8]) -> Vec<(usize, usize)> {
        let mut out: Vec<(usize, usize)> = Vec::new();
        for (i, piece) in new.chunks(WRITE_CHUNK).enumerate() {
            let start = i * WRITE_CHUNK;
            let end = start + piece.len();
            if old.get(start..end) == Some(piece) {
                continue;
            }
            match out.last_mut() {
                Some((_, run_end)) if *run_end == start => *run_end = end,
                _ => out.push((start, end)),
            }
        }
        out
    }

    #[test]
    fn chunks_eq_words_matches_slice_eq_across_lengths_alignments_and_diff_positions() {
        assert!(chunks_eq_words(&[], &[]));
        assert!(!chunks_eq_words(&[], &[0]));
        assert!(!chunks_eq_words(&[0u8; 16], &[0u8; 17]));
        assert!(!chunks_eq_words(
            &[0u8; WRITE_CHUNK],
            &[0u8; WRITE_CHUNK - 1]
        ));

        for len in 0..=65 {
            let a: Vec<u8> = (0..len).map(|i| (i * 13 + 7) as u8).collect();
            let b = a.clone();
            assert!(chunks_eq_words(&a, &b), "equal len={len}");
            for flip in 0..len {
                let mut diff = a.clone();
                diff[flip] ^= 0x01;
                assert!(!chunks_eq_words(&a, &diff), "diff len={len} at {flip}");
            }
        }

        let base: Vec<u8> = (0..WRITE_CHUNK + 32)
            .map(|i| ((i * 31 + 11) & 0xff) as u8)
            .collect();
        for offset in [1usize, 3, 7] {
            let a = &base[offset..offset + WRITE_CHUNK];
            let mut b_buf = base.clone();
            assert!(chunks_eq_words(a, &b_buf[offset..offset + WRITE_CHUNK]));
            for pos in [0usize, 7, 8, 15, 16, 2047, WRITE_CHUNK - 1] {
                b_buf[offset + pos] ^= 0x80;
                assert!(
                    !chunks_eq_words(a, &b_buf[offset..offset + WRITE_CHUNK]),
                    "unaligned offset={offset} pos={pos}"
                );
                b_buf[offset + pos] ^= 0x80;
            }
        }
    }

    #[test]
    fn dirty_runs_matches_bytewise_on_unaligned_and_partial_chunks() {
        let mut old_buf = vec![0x5au8; 3 * WRITE_CHUNK + 32];
        for (i, b) in old_buf.iter_mut().enumerate() {
            *b = ((i * 17 + 3) & 0xff) as u8;
        }
        let new_buf = old_buf.clone();

        for new_len in [
            0usize,
            1,
            15,
            16,
            17,
            WRITE_CHUNK,
            WRITE_CHUNK + 1,
            WRITE_CHUNK + 17,
        ] {
            let new = &new_buf[1..1 + new_len];
            let old = &old_buf[3..3 + new_len];
            assert_eq!(runs(new, old), bytewise_runs(new, old), "len={new_len}");
            if new_len > 0 {
                let mut changed = new.to_vec();
                let tail = new_len - 1;
                changed[tail] ^= 1;
                assert_eq!(
                    runs(&changed, old),
                    bytewise_runs(&changed, old),
                    "tail diff len={new_len}"
                );
            }
        }

        let mut multi = old_buf[..2 * WRITE_CHUNK + 17].to_vec();
        let old = &old_buf[..2 * WRITE_CHUNK + 17];
        multi[15] ^= 0x01;
        multi[WRITE_CHUNK + 16] ^= 0x02;
        multi[2 * WRITE_CHUNK + 16] ^= 0x04;
        assert_eq!(runs(&multi, old), bytewise_runs(&multi, old));
        assert_eq!(
            runs(&multi[1..], &old[3..]),
            bytewise_runs(&multi[1..], &old[3..])
        );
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
    fn end(vertices: u32, indices: u32, edges: u32) -> StreamEnd {
        StreamEnd {
            vertices,
            indices,
            edges,
        }
    }

    /// Bytes one vertex and its apex take.
    const VERTEX: u64 = (size_of::<SodVertex>() + size_of::<ApexVertex>()) as u64;

    #[test]
    fn spans_cut_between_slices_and_fill_up_to_the_limit() {
        // Three slices of 10 vertices, 12 indices and 6 outline indices each.
        let ends = [end(10, 12, 6), end(20, 24, 12), end(30, 36, 18)];
        let slice = 10 * VERTEX + 18 * 4;
        let (spans, left_out) = chunk_spans(&ends, 2 * slice);
        assert_eq!(left_out, 0);
        assert_eq!(
            spans,
            [
                ChunkSpan::between(StreamEnd::default(), ends[1]),
                ChunkSpan::between(ends[1], ends[2]),
            ]
        );
        for span in &spans {
            assert!(span.layout().len() <= 2 * slice);
        }
        let (whole, _) = chunk_spans(&ends, 3 * slice);
        assert_eq!(whole, [ChunkSpan::between(StreamEnd::default(), ends[2])]);
    }

    #[test]
    fn a_slice_alone_past_the_limit_is_left_out() {
        let ends = [end(1, 3, 0), end(101, 303, 0), end(102, 306, 0)];
        let (spans, left_out) = chunk_spans(&ends, 10 * VERTEX);
        assert_eq!(left_out, 1);
        assert_eq!(
            spans,
            [
                ChunkSpan::between(StreamEnd::default(), ends[0]),
                ChunkSpan::between(ends[1], ends[2]),
            ]
        );
        assert_eq!(chunk_spans(&[], 1), (Vec::new(), 0));
    }

    /// The `u32` words of `bytes` in `range`.
    fn words(bytes: &[u8], range: Range<u64>) -> Vec<u32> {
        let (Ok(start), Ok(end)) = (usize::try_from(range.start), usize::try_from(range.end))
        else {
            return Vec::new();
        };
        bytes
            .get(start..end)
            .map_or_else(Vec::new, bytemuck::pod_collect_to_vec)
    }

    #[test]
    fn a_packed_span_names_its_own_vertices_from_zero() {
        let mut whole = stream(4, 0, 0);
        whole.indices = vec![0, 1, 1, 2, 3, 2];
        whole.edges = vec![0, 1, 2, 3];
        let span = ChunkSpan {
            vertices: 2..4,
            indices: 3..6,
            edges: 2..4,
        };
        let mut staging = Vec::new();
        pack(&whole, &span, |bytes| staging.extend_from_slice(bytes));
        let layout = span.layout();
        assert_eq!(staging.len() as u64, layout.len());
        assert_eq!(words(&staging, layout.indices), [0, 1, 0]);
        assert_eq!(words(&staging, layout.edges), [0, 1]);
        let from_zero = ChunkSpan {
            vertices: 0..4,
            indices: 0..6,
            edges: 0..4,
        };
        staging.clear();
        pack(&whole, &from_zero, |bytes| staging.extend_from_slice(bytes));
        assert_eq!(words(&staging, from_zero.layout().indices), whole.indices);
    }
}
