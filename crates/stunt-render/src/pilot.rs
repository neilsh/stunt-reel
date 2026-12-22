//! Branch-only #2263 pilot instrumentation: one row of figures per prepared frame.

use std::cell::RefCell;

/// One frame's figures.
#[derive(Debug, Default, Clone, Copy)]
pub struct PilotFrame {
    pub encode_ns: u64,
    pub finish_ns: u64,
    pub walk_ns: u64,
    pub restage_ns: u64,
    pub unbaked_ns: u64,
    pub write_ns: u64,
    pub baked_slices: u64,
    pub baked_vertices: u64,
    pub baked_indices: u64,
    pub baked_edges: u64,
    pub unbaked_nodes: u64,
    pub unbaked_meshes: u64,
    pub unbaked_vertices: u64,
    pub unbaked_indices: u64,
    pub unbaked_edges: u64,
    pub ranked_nodes: u64,
    pub ranked_vertices: u64,
    pub ranked_indices: u64,
    pub ranked_edges: u64,
    pub mesh_bytes_seen: u64,
    pub stream_capacity: u64,
    /// Taking the props out and writing their instances.
    pub partition_ns: u64,
    /// Props drawn instanced.
    pub instanced_nodes: u64,
    /// Shared meshes drawn instanced.
    pub instanced_meshes: u64,
    /// The prop arena's buffer.
    pub arena_bytes: u64,
    /// The instance buffer's capacity.
    pub instance_bytes: u64,
}

thread_local! {
    pub(crate) static CURRENT: RefCell<PilotFrame> = RefCell::new(PilotFrame::default());
    pub(crate) static SEEN: RefCell<std::collections::HashSet<u32>> = RefCell::default();
    pub(crate) static EVER: RefCell<std::collections::HashSet<u32>> = RefCell::default();
    pub(crate) static EVER_BYTES: RefCell<u64> = const { RefCell::new(0) };
}

/// Whether the per-slice counters run; they cost time inside the restage timer, so timing
/// runs leave them off.
pub(crate) fn counting() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("STUNT_PILOT_COUNT").is_some())
}

pub(crate) fn with(f: impl FnOnce(&mut PilotFrame)) {
    CURRENT.with(|c| f(&mut c.borrow_mut()));
}

/// The figures since the last call, and resets them.
pub fn take() -> PilotFrame {
    SEEN.with(|s| s.borrow_mut().clear());
    CURRENT.with(|c| std::mem::take(&mut *c.borrow_mut()))
}
