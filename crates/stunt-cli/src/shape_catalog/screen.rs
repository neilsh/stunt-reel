//! The screen half of the catalog: which shape drew each pixel of a film's pages.
//!
//! A page's layer plane says what drew a pixel and its shape plane names a prop's shape
//! (`shape id + 1`, layer [`LAYER_PROP`]); an actor's pixels carry layer
//! `LAYER_FIRST_ACTOR + n` and shape word 0, so their shape is that tick's `n`th actor draw.

use std::collections::BTreeMap;

use serde::Serialize;
use stunt_core::frame::{LAYER_FIRST_ACTOR, LAYER_PROP};

/// How a film shows a shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Role {
    /// A film slot's actor (or the loose model of a scene with no actors).
    Actor,
    /// A world prop or a view-facing prop.
    Scenery,
}

/// A screen rectangle, inclusive pixel bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) struct Bounds {
    /// Leftmost column.
    pub(crate) x0: u32,
    /// Top row.
    pub(crate) y0: u32,
    /// Rightmost column.
    pub(crate) x1: u32,
    /// Bottom row.
    pub(crate) y1: u32,
}

impl Bounds {
    fn point(x: u32, y: u32) -> Self {
        Self {
            x0: x,
            y0: y,
            x1: x,
            y1: y,
        }
    }

    fn union(self, other: Self) -> Self {
        Self {
            x0: self.x0.min(other.x0),
            y0: self.y0.min(other.y0),
            x1: self.x1.max(other.x1),
            y1: self.y1.max(other.y1),
        }
    }
}

/// What one film's pages showed of one shape in one role.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Seen {
    /// Pages with at least one body pixel of it.
    pub(crate) ticks: u32,
    /// Union of its body pixels' bounds over every page; `None` when never seen.
    pub(crate) bounds: Option<Bounds>,
    /// Most body pixels on one page.
    pub(crate) peak_pixels: u32,
    /// Body pixels summed over every page.
    pub(crate) pixel_ticks: u64,
    /// Shadow pixels (palette index 0 on an actor's layer) summed over every page.
    pub(crate) shadow_pixel_ticks: u64,
}

/// One page's count of one shape, before it is folded into [`Seen`].
#[derive(Debug, Clone, Copy, Default)]
struct PageCount {
    pixels: u32,
    shadow: u32,
    bounds: Option<Bounds>,
}

/// The per-shape totals of one film's pages.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct FilmTally {
    /// Pages folded in.
    pub(crate) pages: u32,
    /// Totals by shape and role.
    pub(crate) seen: BTreeMap<(u16, Role), Seen>,
    /// Prop-layer pixels with no shape word, summed over every page.
    pub(crate) unnamed_prop_pixel_ticks: u64,
}

impl FilmTally {
    /// Folds in one page `width` pixels wide: its layer, shape and palette-index planes, and
    /// the shape id of each actor draw of the frame it shows, in draw order.
    pub(crate) fn add_page(
        &mut self,
        width: u32,
        layers: &[u32],
        shapes: &[u32],
        indices: &[u8],
        actors: &[u16],
    ) {
        self.pages += 1;
        let mut page: BTreeMap<(u16, Role), PageCount> = BTreeMap::new();
        let columns = width.max(1) as usize;
        for (pixel, ((&layer, &word), &index)) in layers.iter().zip(shapes).zip(indices).enumerate()
        {
            let (key, shadow) = if layer == LAYER_PROP {
                let Some(id) = word.checked_sub(1).and_then(|id| u16::try_from(id).ok()) else {
                    self.unnamed_prop_pixel_ticks += 1;
                    continue;
                };
                ((id, Role::Scenery), false)
            } else if let Some(draw) = layer.checked_sub(LAYER_FIRST_ACTOR) {
                let Some(&id) = actors.get(draw as usize) else {
                    continue;
                };
                ((id, Role::Actor), index == 0)
            } else {
                continue;
            };
            let count = page.entry(key).or_default();
            if shadow {
                count.shadow += 1;
                continue;
            }
            count.pixels += 1;
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a page's pixel index divided by its width fits its u32 height"
            )]
            let here = Bounds::point((pixel % columns) as u32, (pixel / columns) as u32);
            count.bounds = Some(count.bounds.map_or(here, |b| b.union(here)));
        }
        for (key, count) in page {
            let seen = self.seen.entry(key).or_default();
            seen.shadow_pixel_ticks += u64::from(count.shadow);
            if count.pixels == 0 {
                continue;
            }
            seen.ticks += 1;
            seen.peak_pixels = seen.peak_pixels.max(count.pixels);
            seen.pixel_ticks += u64::from(count.pixels);
            seen.bounds = match (seen.bounds, count.bounds) {
                (Some(a), Some(b)) => Some(a.union(b)),
                (a, b) => a.or(b),
            };
        }
    }
}
