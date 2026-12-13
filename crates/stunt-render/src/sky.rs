//! `PLAYONE`'s sky for one view: the band polygons of `0x8C45` and the sun disc of `0x908E`
//! (`research/formats/concepts/palette-and-shading.md`, Sky Bands; `research/playone-exe/palette-fade.md`
//! section 3.2).
//!
//! `PLAYONE` projects 15 points straight ahead in heading, `j · 1024` out and `2048 - 128 j` up
//! (`j = 0` at the zenith), and draws each band edge as a screen segment through one, parallel
//! to the horizon, clipped to the view; each band's rows split at the columns a walk along the
//! clipped segment reaches (`0x8E6C`). It walks them from the zenith down: the screen up to the first
//! edge on screen takes colour `224 + j` of that edge, each later edge starts colour `224 + j`,
//! and the first edge off screen ends the walk, its colour filling the rest; an edge past
//! `j = 14` is never drawn, so a walk that reaches the end fills the rest with `0xD0`. With no
//! edge on screen the view is one colour, 224 looking up and `0xD0` looking down.
//! The sun is a flat disc of index 239 at the negated world light, drawn after the bands, or
//! under the last fill when the walk reached the end.

use glam::DVec3;

/// Band edges `PLAYONE` projects: `j = 0..15`.
pub(crate) const SKY_EDGES: usize = 15;

/// [`SKY_EDGES`] as the edge number's type.
const LAST_EDGE: u32 = 14;

/// The sky index above the zenith edge; edge `j` starts index `SKY_ZENITH_INDEX + j`.
const SKY_ZENITH_INDEX: u32 = 224;

/// The fill below the last edge, and of a view looking down with no edge on screen.
const SKY_GROUND_INDEX: u32 = 0xD0;

/// A view as `PLAYONE`'s sky code sees it: unit axes in `[I1]` and the raster it projects to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SkyCamera {
    /// Screen right.
    pub right: DVec3,
    /// Screen up.
    pub up: DVec3,
    /// Into the screen.
    pub forward: DVec3,
    /// Focal lengths in raster pixels, `[x, y]`.
    pub focal: [f64; 2],
    /// Where the view axis meets the raster, in pixels from the top left corner.
    pub centre: [f64; 2],
    /// Raster width and visible rows in pixels.
    pub size: [f64; 2],
    /// Lens zoom over the default lens (`lens / 8192`).
    pub zoom: f64,
    /// `PLAYONE`'s zoomed view matrix for this view (`stunt_core::sod::view_matrix`), when a
    /// film slot drives it; otherwise the edges project through the axes rounded to Q15.
    pub matrix: Option<[[i16; 3]; 3]>,
}

/// The sun disc: `PLAYONE`'s filled circle of index 239 (`0xCF39`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SunDisc {
    /// Centre pixel; rows `centre[1] - radius ..= centre[1] + radius - 1` are drawn.
    pub centre: [i32; 2],
    /// Radius in pixels; row `i` from the centre spans `round(sqrt(r² - i²))` either side.
    pub radius: i32,
    /// The last band fill covers the disc (the walk reached `j = 14`).
    pub under_last_band: bool,
}

/// The sky of one view: band `i + 1` lies past edge `i` ([`SkyWalk::past`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SkyLayout {
    /// How the band fills split the rows along the edges.
    pub walk: SkyWalk,
    /// Each drawn edge's segment clipped to the view, nearest the zenith first: the column
    /// and row of its upper end, then the row of its lower end.
    pub spans: [[i32; 3]; SKY_EDGES],
    /// The index above the first edge, then below each drawn edge.
    pub colours: [u32; SKY_EDGES + 1],
    /// How many edges are drawn.
    pub edge_count: u32,
    /// The sun disc, unless culled.
    pub disc: Option<SunDisc>,
}

/// The band fills' walk along an edge (`0x8E6C`): on each row an edge spans, a span ends at
/// the column `floor(column ± k · step)`, `k` rows below the edge's upper end, and the band
/// past the edge, drawn after the one before it, takes that column.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct SkyWalk {
    /// Columns a row in 16.16 (`work:0x41E2:0x41E0`).
    pub step: u32,
    /// The band past an edge lies left of the walk's column (`work:0x80C2` negative), else
    /// right of it.
    pub past_left: bool,
    /// The view is upside down (`work:0x80C8` negative): the bands climb the screen, and the
    /// band past an edge lies above it.
    pub upside_down: bool,
}

impl SkyWalk {
    /// Whether pixel `[x, y]` lies past the edge whose clipped segment is `span`
    /// ([`SkyLayout::spans`]); `mode13h.wgsl`'s `beyond_sky_edge` is the same test.
    #[cfg(test)]
    fn past(self, [column, top, bottom]: [i32; 3], [x, y]: [i32; 2]) -> bool {
        let k = i64::from(y - top);
        let travel = k * i64::from(self.step);
        // The walk runs right when the band past the edge lies on its left, below it, or on
        // its right, above it.
        let reached = if self.past_left == self.upside_down {
            i64::from(column) - ((travel + 0xFFFF) >> 16)
        } else {
            i64::from(column) + (travel >> 16)
        };
        let side = if self.past_left {
            i64::from(x) <= reached
        } else {
            i64::from(x) >= reached
        };
        if self.upside_down {
            y < top || (y < bottom && side)
        } else {
            y >= bottom || (y >= top && side)
        }
    }
}

impl SkyLayout {
    /// One fill of `index`, no edge and no sun.
    pub(crate) const fn fill(index: u32) -> Self {
        Self {
            walk: SkyWalk {
                step: 0,
                past_left: false,
                upside_down: false,
            },
            spans: [[0; 3]; SKY_EDGES],
            colours: [index; SKY_EDGES + 1],
            edge_count: 0,
            disc: None,
        }
    }
}

/// `PLAYONE`'s depth row shift `0x229E` for a lens zoom: the screen rows are scaled by a
/// mantissa below 1 and depth by `2^-shift` ([`research/playone-exe/lod.md`] section 2.2).
fn depth_shift(zoom: f64) -> i32 {
    let mut shift = 0i32;
    while zoom / f64::from(1 << shift) > 1.0 + 1e-9 && shift < 15 {
        shift = shift.saturating_add(1);
    }
    shift
}

/// The pixel `PLAYONE` puts a point at `offset` pixels from the centre on: the centre's pixel
/// plus the offset truncated, as `idiv` does.
#[expect(
    clippy::cast_possible_truncation,
    reason = "screen coordinates of on-screen or clipped points fit in i32"
)]
fn to_pixel(centre: f64, offset: f64) -> i32 {
    (centre.floor() as i32).saturating_add(offset.trunc() as i32)
}

/// The view matrix the sky drawer reads at `work:0x80C0`, in `DOS` axes: Q15 rows, the two
/// screen rows times the lens mantissa as a Q15 factor and the depth row shifted right by the
/// lens shift (`0x12DC`, [`research/playone-exe/lod.md`] section 2.2).
struct ZoomedRows([[i32; 3]; 3]);

impl ZoomedRows {
    /// The high words of `0x88FB`'s three row products with `point`: screen `x`, screen `y`
    /// and depth, each the floor of the 32-bit sum over 65,536.
    fn transform(&self, point: [i32; 3]) -> [i32; 3] {
        self.0.map(|row| {
            // The rows are Q15 words and the points 16-bit, so each product and the sum fit i64.
            let sum: i64 = row
                .iter()
                .zip(point)
                .map(|(&w, p)| i64::from(w) * i64::from(p))
                .sum();
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a high word of three i16 by i16 products fits in i32"
            )]
            let high = (sum >> 16) as i32;
            high
        })
    }

    /// The edge walk's step along the heading (`0x8CA7..0x8D0A`): the depth row's `x` and `z`,
    /// each shifted right 2, over their length as a 16.16 quotient, shifted right 4, so 1024
    /// times the unit horizontal truncated. The length is `0xB937`'s square root, taken here
    /// as the integer one; `0xB937` is a table-seeded root not read here, and its clamp of a
    /// length above `0x7FFF` (`0x8CBE`) is left out.
    fn heading_step(&self) -> [i32; 2] {
        let [x, _, z] = self.0[2];
        let length = i64::from(x)
            .pow(2)
            .saturating_add(i64::from(z).pow(2))
            .isqrt();
        let step = |w: i32| {
            if length == 0 {
                0x3FFF >> 4
            } else {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "|w| is at most the length, so the quotient is at most 0x4000"
                )]
                // w >> 2 is an i32, so its 16-bit shift fits i64; length is nonzero here.
                let quotient = ((i64::from(w >> 2) << 16) / length) as i32;
                quotient >> 4
            }
        };
        [step(x), step(z)]
    }
}

impl SkyCamera {
    /// The pixel `direction` projects to, and its depth along [`Self::forward`].
    fn project(&self, direction: DVec3) -> ([f64; 2], f64) {
        let depth = self.forward.dot(direction);
        let offset = [
            self.focal[0] * self.right.dot(direction) / depth,
            -self.focal[1] * self.up.dot(direction) / depth,
        ];
        (offset, depth)
    }

    /// [`ZoomedRows`] for this view: [`Self::matrix`], or the axes in `DOS` axes rounded to
    /// Q15, then zoomed.
    fn zoomed_rows(&self, shift: i32) -> ZoomedRows {
        if let Some(matrix) = self.matrix {
            return ZoomedRows(matrix.map(|row| row.map(i32::from)));
        }
        let scale = f64::from(1 << shift);
        let mantissa = (self.zoom * 32768.0 / scale).round().min(32767.0);
        let word = |c: f64, zoom: &dyn Fn(f64) -> f64| {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a zoomed Q15 word fits in i32"
            )]
            let word = zoom((c * 32767.0).round()).floor() as i32;
            word
        };
        let screen = |q15: f64| q15 * mantissa / 32768.0;
        let depth = |q15: f64| q15 / scale;
        ZoomedRows([
            [-self.right.x, -self.right.y, self.right.z].map(|c| word(c, &screen)),
            [self.up.x, self.up.y, -self.up.z].map(|c| word(c, &screen)),
            [-self.forward.x, -self.forward.y, self.forward.z].map(|c| word(c, &depth)),
        ])
    }

    /// The sky `PLAYONE` draws for this view, with the sun at `sun` (unit, `[I1]`).
    #[must_use]
    pub(crate) fn layout(&self, sun: Option<DVec3>) -> SkyLayout {
        let shift = depth_shift(self.zoom);
        let scale = f64::from(1 << shift);
        let rows = self.zoomed_rows(shift);
        // The two screen rows' world-down components (0x80C2, 0x80C8), halved until the larger
        // is at most 0x200 (0x8C6D): the screen normal of the edges.
        let down = [rows.0[0][1], rows.0[1][1]];
        let mut walk = SkyWalk {
            step: 0,
            past_left: down[0] < 0,
            upside_down: down[1] < 0,
        };
        // 0x8DDE: the view looks up when the depth row's vertical word is negative.
        let looking_up = rows.0[2][1] < 0;
        let largest = down[0].abs().max(down[1].abs());
        // Each drawn edge's clipped segment and the colour below it, zenith first, and the
        // colour above the first.
        let mut edges: Vec<([i32; 3], u32)> = Vec::with_capacity(SKY_EDGES);
        let mut above = SKY_ZENITH_INDEX;
        let mut last_drawn = None;
        if largest != 0 {
            let mut halves = 1i32;
            while (largest >> halves) > 0x200 {
                halves = halves.saturating_add(1);
            }
            let [ux, uy] = down.map(|c| c >> halves);
            // 0x8C88: the walk's 16.16 step, |uy| / |ux|, left as it was when ux is 0, where
            // no edge spans more than one row.
            if ux != 0 {
                // Halving keeps |uy| at most 0x201 (an arithmetic shift rounds negatives down), so its
                // 16-bit shift fits u32.
                walk.step = (uy.unsigned_abs() << 16) / ux.unsigned_abs();
            }
            let [step_x, step_z] = rows.heading_step();
            for j in 0..=LAST_EDGE {
                #[expect(clippy::cast_possible_wrap, reason = "an edge number is at most 14")]
                let along = j as i32;
                // along is 0..=14, and a heading step is at most 0x400, so these fit i32.
                let point = [step_x * along, -2048 + 128 * along, step_z * along];
                match (self.edge(&rows, point, [ux, uy]), edges.is_empty()) {
                    (None, true) => {}
                    (None, false) => break,
                    (Some(span), first) => {
                        if first {
                            // j is an edge number, at most LAST_EDGE.
                            above = SKY_ZENITH_INDEX + j;
                        }
                        edges.push((span, SKY_ZENITH_INDEX + j + 1));
                        last_drawn = Some(j);
                    }
                }
            }
        }
        let drawn_to_end = last_drawn == Some(LAST_EDGE);
        if drawn_to_end && let Some(last) = edges.last_mut() {
            last.1 = SKY_GROUND_INDEX;
        }
        if edges.is_empty() && !looking_up {
            return SkyLayout::fill(SKY_GROUND_INDEX);
        }
        let mut layout = SkyLayout::fill(above);
        layout.walk = walk;
        layout.edge_count = u32::try_from(edges.len()).unwrap_or_default();
        for ((span, colour), (slot, below)) in edges.iter().zip(
            layout
                .spans
                .iter_mut()
                .zip(layout.colours.iter_mut().skip(1)),
        ) {
            *slot = *span;
            *below = *colour;
        }
        layout.disc = sun.and_then(|sun| self.disc(sun, scale, drawn_to_end));
        layout
    }

    /// The segment of the edge through `point` (`DOS` axes, `0x8E02`) clipped to the view
    /// (`0xBBF3`), as [`SkyLayout::spans`] holds it, or `None` when the point is too near the
    /// eye's plane (depth word under `0x100`) or the segment misses the view.
    ///
    /// `0x8E02` projects in integers: each screen word is `256` times the row's high word,
    /// divided by the depth word with `idiv`, which truncates, plus the centre. The segment
    /// runs from `point`'s pixel `(-uy, ux)` to `(uy, -ux)`.
    fn edge(&self, rows: &ZoomedRows, point: [i32; 3], [ux, uy]: [i32; 2]) -> Option<[i32; 3]> {
        let [across, down, depth] = rows.transform(point);
        if depth < 0x100 {
            return None;
        }
        let [x, y] = [
            (across, self.focal[0], self.centre[0]),
            (down, self.focal[1], self.centre[1]),
        ]
        .map(|(word, focal, centre)| screen_pixel(word, depth, focal / self.zoom, centre));
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the raster's size in pixels fits in i32"
        )]
        let [columns, rows] = self.size.map(|s| s.round() as i32);
        // The band loop raised the bottom bound by one row (0x8D0D).
        let [x0, y0, x1, y1] = clip_segment(
            [
                x.saturating_sub(uy),
                y.saturating_add(ux),
                x.saturating_add(uy),
                y.saturating_sub(ux),
            ],
            [0, columns.saturating_sub(1), 0, rows],
        )?;
        Some(if y0 <= y1 { [x0, y0, y1] } else { [x1, y1, y0] })
    }

    /// The sun disc at `sun` (`0x908E`), unless culled.
    ///
    /// `0x908E` culls when `depth + 0x600 < 0` or a screen numerator is beyond
    /// `±(depth + 0x600)`; this also culls any sun at or behind the eye's plane. For a unit
    /// light the two differ only at a zoom above 8, for a sun almost straight behind, or below
    /// about 0.14, for a sun in the eye's plane, where `PLAYONE` divides by a depth word at or
    /// below 0, which is not modelled.
    fn disc(&self, sun: DVec3, scale: f64, under_last_band: bool) -> Option<SunDisc> {
        // The light is 32767 long; the rows are Q15, so each product's high word is half.
        let words = 32767.0 * 32767.0 / 65536.0;
        let depth = (self.forward.dot(sun) * words / scale).floor();
        let across = [
            self.right.dot(sun) * words * self.zoom / scale,
            -self.up.dot(sun) * words * self.zoom / scale,
        ];
        let reach = depth + f64::from(0x600);
        if depth <= 0.0 || across.iter().any(|c| c.abs() > reach) {
            return None;
        }
        let mantissa = (self.zoom * 32768.0 / scale).round().min(32767.0);
        let radius = ((f64::from(0x600) * mantissa / 256.0).floor() / depth).trunc();
        let (offset, _) = self.project(sun);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a radius of a disc in front of the eye fits in i32"
        )]
        Some(SunDisc {
            centre: [
                to_pixel(self.centre[0], offset[0]),
                to_pixel(self.centre[1], offset[1]),
            ],
            radius: radius as i32,
            under_last_band,
        })
    }
}

/// The pixel a row high word `word` at depth word `depth` projects to: `unit · word` over
/// `depth`, truncated as `idiv` does, plus the centre's pixel. `unit` is the view's focal
/// length over its zoom, 256 for every film view.
fn screen_pixel(word: i32, depth: i32, unit: f64, centre: f64) -> i32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a pixels-per-unit scale fits in i64"
    )]
    let unit = unit.round() as i64;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "an edge on or near the raster fits in i32"
    )]
    let offset = unit
        .saturating_mul(i64::from(word))
        .checked_div(i64::from(depth))
        .map_or(0, |offset| {
            offset.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
        });
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the raster centre fits in i32"
    )]
    let centre = centre.floor() as i32;
    centre.saturating_add(offset)
}

/// The segment `[x0, y0, x1, y1]` clipped to the rectangle `[left, right, top, bottom]`, edges
/// included, as `0xBBF3` clips it: to the left and right columns, then to the top and bottom
/// rows, each cut point's other coordinate moved by a quotient `idiv` truncates; `None` when
/// the segment misses.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "band edge ends and view bounds are within a few thousand pixels, so each product fits in i32"
)]
fn clip_segment(
    [mut x0, mut y0, mut x1, mut y1]: [i32; 4],
    [left, right, top, bottom]: [i32; 4],
) -> Option<[i32; 4]> {
    // One bound: `inside(a)` holds on its kept side; `a` is the coordinate tested, `b` the other.
    let clip =
        |a0: &mut i32, b0: &mut i32, a1: &mut i32, b1: &mut i32, bound: i32, keep_above: bool| {
            let inside = |a: i32| if keep_above { a >= bound } else { a <= bound };
            match (inside(*a0), inside(*a1)) {
                (false, false) => false,
                (false, true) => {
                    *b0 += (*b1 - *b0) * (*a0 - bound) / (*a0 - *a1);
                    *a0 = bound;
                    true
                }
                (true, false) => {
                    *b1 -= (*b1 - *b0) * (*a1 - bound) / (*a1 - *a0);
                    *a1 = bound;
                    true
                }
                (true, true) => true,
            }
        };
    let kept = clip(&mut x0, &mut y0, &mut x1, &mut y1, left, true)
        && clip(&mut x0, &mut y0, &mut x1, &mut y1, right, false)
        && clip(&mut y0, &mut x0, &mut y1, &mut x1, top, true)
        && clip(&mut y0, &mut x0, &mut y1, &mut x1, bottom, false);
    kept.then_some([x0, y0, x1, y1])
}

/// Half the width of row `i` of a disc of radius `r`: `0xCF39`'s span generator, which is
/// `round(sqrt(r² - i²))` for every radius below 400.
#[cfg(test)]
fn half_width(r: i32, i: i32) -> i32 {
    #[expect(clippy::cast_possible_truncation, reason = "a half width fits in i32")]
    let w = f64::from(r * r - i * i).sqrt().round() as i32;
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A view from `PLAYONE`'s live matrix at `work:0x80C0` (Q15 rows in DOS axes, screen rows
    /// times the lens mantissa, depth row shifted), on the 320 x 185 view centred at
    /// `(160, 92)` that `BALLOON.FLM` draws on.
    fn live(m: [i32; 9], mantissa: f64, shift: i32) -> SkyCamera {
        let row = |i: usize| DVec3::new(f64::from(m[i]), f64::from(m[i + 1]), f64::from(m[i + 2]));
        let (r0, r1, r2) = (row(0).normalize(), row(3).normalize(), row(6).normalize());
        let zoom = mantissa / 32768.0 * f64::from(1 << shift);
        SkyCamera {
            right: DVec3::new(-r0.x, -r0.y, r0.z),
            up: DVec3::new(r1.x, r1.y, -r1.z),
            forward: DVec3::new(-r2.x, -r2.y, r2.z),
            focal: [256.0 * zoom; 2],
            centre: [160.0, 92.0],
            size: [320.0, 185.0],
            zoom,
            matrix: Some(
                [[m[0], m[1], m[2]], [m[3], m[4], m[5]], [m[6], m[7], m[8]]].map(|row| {
                    row.map(|w| i16::try_from(w).expect("a logged matrix word is an i16"))
                }),
            ),
        }
    }

    fn sun() -> DVec3 {
        let [x, y, z] = stunt_core::sod::ShadeLight::world(0xF02D).sun_direction();
        DVec3::new(f64::from(x), f64::from(y), f64::from(z))
    }

    /// `BALLOON.FLM` tick 53 (DOSBox-X, 2026-11-20): no edge on screen, so the view is one
    /// fill of 224, and the disc at `(220, 158)` with radius 23, as `0x90EF` held them and
    /// the `vault-balloon` capture shows.
    #[test]
    fn a_steep_view_is_one_fill_and_the_sun() {
        let view = live(
            [4801, 0, -30753, 29909, 7237, 4669, 3764, -15935, 587],
            31127.0,
            1,
        );
        let layout = view.layout(Some(sun()));
        assert_eq!((layout.edge_count, layout.colours[0]), (0, 224));
        assert_eq!(
            layout.disc,
            Some(SunDisc {
                centre: [220, 158],
                radius: 23,
                under_last_band: false
            })
        );
    }

    /// `BALLOON.FLM` tick 257: the edges at rows 28 to 152 and the colours 227 to 238 then
    /// `0xD0` that the band loop drew (`0x8D64`, `0x8E86`).
    #[test]
    fn the_edges_land_where_playone_drew_them() {
        let view = live(
            [9269, 0, 31426, -7728, 31758, 2278, -30461, -8059, 8985],
            32767.0,
            0,
        );
        let layout = view.layout(None);
        let n = layout.edge_count as usize;
        assert!(
            layout.spans[..n]
                .iter()
                .all(|&[_, top, bottom]| top == bottom)
        );
        assert_eq!(
            layout.spans[..n]
                .iter()
                .map(|span| span[1])
                .collect::<Vec<_>>(),
            [28, 64, 87, 103, 114, 123, 131, 136, 141, 145, 149, 152]
        );
        assert_eq!(
            layout.colours[..=n],
            [
                227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 0xD0
            ]
        );
    }

    /// `BALLOON.FLM` tick 236: two edges, then the first off screen ends the walk with its
    /// own colour, 226, not `0xD0`.
    #[test]
    fn an_edge_off_screen_ends_the_walk() {
        let view = live(
            [27187, 0, 18286, -17717, 8106, 26340, -4525, -31748, 6727],
            32767.0,
            0,
        );
        let layout = view.layout(None);
        let n = layout.edge_count as usize;
        assert_eq!(
            layout.spans[..n]
                .iter()
                .map(|span| span[1])
                .collect::<Vec<_>>(),
            [27, 154]
        );
        assert_eq!(layout.colours[..=n], [224, 225, 226]);
    }

    /// `TRAINTNL.FLM` tick 584 (pitch word `0xFC30`, yaw `0xC100`, lens 24576): edge 14, the
    /// only one on screen, lands on row 6, where the capture's `0xD0` strip starts. `256 · -598 / 1779` is -86.05,
    /// truncated to -86; projecting the edge point in floating point gives -85.93, row 7.
    #[test]
    fn the_last_edge_projects_through_the_integer_matrix() {
        let m = stunt_core::sod::view_matrix([0, 0xFC30, 0xC100], 24576);
        let view = live(
            std::array::from_fn(|i| i32::from(m[i / 3][i % 3])),
            24575.0,
            2,
        );
        let layout = view.layout(None);
        let n = layout.edge_count as usize;
        assert_eq!(n, 1, "edges 0 to 13 lie above the view");
        assert_eq!(layout.spans[0], [0, 6, 6]);
        assert_eq!(layout.colours[..=n], [238, 0xD0]);
    }

    /// `CTRY.FLM` tick 485, a banked view (the matrix `view_matrix` builds for it): each band
    /// edge's rows split where `0x8E6C`'s walk from the clipped segment's upper end reaches,
    /// `7 + 39,321 / 65,536` columns a row (`494 / 65`), not where the line through the edge
    /// point crosses them. Edge 12 is clipped to `(0, 0)` and `(319, 43)`; the capture starts
    /// the band below it, index 237, on these rows.
    #[test]
    fn a_banked_view_splits_the_rows_where_the_walk_reaches() {
        let view = live(
            [
                -24389, -4103, -21491, -7878, 31669, 2895, 20410, 7325, -24561,
            ],
            32767.0,
            0,
        );
        let layout = view.layout(None);
        assert_eq!(
            layout.walk,
            SkyWalk {
                step: (494 << 16) / 65,
                past_left: true,
                upside_down: false
            }
        );
        assert_eq!(layout.colours[0], 231);
        let edge_12 = layout.spans[5];
        assert_eq!(edge_12, [0, 0, 43]);
        let first_row = |x| (0..185).find(|&y| layout.walk.past(edge_12, [x, y]));
        // The capture's first row of index 237, by column.
        for (x, row) in [
            (0, 0),
            (1, 1),
            (7, 1),
            (8, 2),
            (15, 2),
            (16, 3),
            (190, 26),
            (198, 27),
        ] {
            assert_eq!(first_row(x), Some(row), "column {x}");
        }
    }

    /// Looking down with no edge on screen fills `0xD0` and draws no sun.
    #[test]
    fn a_view_straight_down_is_ground_without_a_sun() {
        let mut view = live(
            [4801, 0, -30753, 29909, 7237, 4669, 3764, -15935, 587],
            31127.0,
            1,
        );
        view.forward = -view.forward;
        view.up = -view.up;
        view.matrix = None;
        let layout = view.layout(Some(sun()));
        assert_eq!((layout.edge_count, layout.colours[0]), (0, 0xD0));
        assert_eq!(layout.disc, None);
    }

    /// The tick-257 view rolled 90 degrees (rows `-r1`, `r0`, `r2`), so screen right is world
    /// up: `0x8C6D`'s half-vector is `(-31761 >> 6, 0) = (-497, 0)` and each edge is the column
    /// `160 + trunc(-256 (r1 . P) / (r2 . P))`, the row the unrolled view put it on mirrored
    /// about 92 and moved to 160. Edge 0 is too near the eye (depth word 252) and edge 1 is
    /// at column 441, so the walk starts at edge 2, column 290, which the unrolled view put
    /// above the screen at row -38.
    #[test]
    fn a_rolled_view_draws_the_edges_as_columns() {
        let view = live(
            [7728, -31758, -2278, 9269, 0, 31426, -30461, -8059, 8985],
            32767.0,
            0,
        );
        let layout = view.layout(None);
        let n = layout.edge_count as usize;
        assert_eq!(
            layout.walk,
            SkyWalk {
                step: 0,
                past_left: true,
                upside_down: false
            }
        );
        assert_eq!(
            layout.spans[..n]
                .iter()
                .map(|span| span[0])
                .collect::<Vec<_>>(),
            [
                290, 224, 188, 165, 149, 138, 129, 121, 116, 111, 107, 103, 100
            ]
        );
        assert!(layout.walk.past(layout.spans[0], [290, 50]));
        assert!(!layout.walk.past(layout.spans[0], [291, 50]));
        assert_eq!(
            layout.colours[..=n],
            [
                226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 0xD0
            ]
        );
    }

    /// A sun straight behind the eye is culled: its depth word plus `0x600` is negative.
    #[test]
    fn a_sun_behind_the_view_is_not_drawn() {
        let view = live(
            [4801, 0, -30753, 29909, 7237, 4669, 3764, -15935, 587],
            31127.0,
            1,
        );
        assert_eq!(view.layout(Some(-view.forward)).disc, None);
        assert!(view.layout(Some(view.forward)).disc.is_some());
    }

    /// The span generator's half widths for radius 23, as `0xCF39` builds them.
    #[test]
    fn the_disc_rows_are_the_span_generators() {
        let widths: Vec<i32> = (0..23).map(|i| half_width(23, i)).collect();
        assert_eq!(
            widths,
            [
                23, 23, 23, 23, 23, 22, 22, 22, 22, 21, 21, 20, 20, 19, 18, 17, 17, 15, 14, 13, 11,
                9, 7
            ]
        );
    }
}
