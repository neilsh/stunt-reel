//! The island airfield's own ground pieces (issue #2464): aprons, the spurs that lead from the
//! runway ends, and the windsock's segmented circle, painted with the markings of a real
//! airfield. Their outlines are the tiles' own; every marking inside is ours.
//!
//! Markings are sized in metres, so each name carries its box's `<width>x<length>` in metres,
//! `x` across and `z` along, and lines keep their width whatever the tile's proportions.

use super::{ASPHALT, Canvas, MARKING, Paint, YELLOW, colour, flat_paint};

/// Light apron concrete.
const CONCRETE: Paint = flat_paint(46);
/// The joints between concrete slabs, a little darker.
const JOINT: Paint = flat_paint(43);
/// The windsock's base, the palette's nearest to orange (as the markers' flags).
const ORANGE: Paint = flat_paint(80);

/// Width of a painted line, in metres.
const LINE: f32 = 0.6;
/// Width of a slab joint, in metres.
const JOINT_WIDTH: f32 = 0.2;
/// Side of a concrete slab, in metres.
const SLAB: f32 = 8.0;
/// A dash and its gap in a holding position's dashed lines, in metres.
const DASH_PERIOD: f32 = 2.5;

/// A tile's box in metres: `w` across `x`, `l` along `z`.
#[derive(Clone, Copy)]
struct Size {
    w: f32,
    l: f32,
}

impl Size {
    /// `<width>x<length>`, whole metres.
    fn parse(text: &str) -> Option<Self> {
        let (w, l) = text.split_once('x')?;
        let (w, l): (u16, u16) = (w.parse().ok()?, l.parse().ok()?);
        (w > 0 && l > 0).then(|| Self {
            w: f32::from(w),
            l: f32::from(l),
        })
    }

    /// The canvas point of the box point `[x, z]`, in metres from the box's low corner.
    ///
    /// The fit turns a square mesh a quarter onto a box longer in `z` (`OpenModelMesh::fitted`),
    /// which takes the canvas's `z` to the box's `x` and its `x`, reversed, to the box's `z`.
    fn canvas(self, [x, z]: [f32; 2]) -> [f32; 2] {
        if self.l > self.w {
            [1.0 - z / self.l, x / self.w]
        } else {
            [x / self.w, z / self.l]
        }
    }

    /// Paints the rectangle from `low` to `high`, in metres in the box, over what lies under
    /// it; with `only_over`, only over what is painted already.
    fn paint(
        self,
        canvas: &mut Canvas,
        low: [f32; 2],
        high: [f32; 2],
        paint: Paint,
        only_over: bool,
    ) {
        let (a, b) = (self.canvas(low), self.canvas(high));
        let outline = [
            [a[0].min(b[0]), a[1].min(b[1])],
            [a[0].max(b[0]), a[1].min(b[1])],
            [a[0].max(b[0]), a[1].max(b[1])],
            [a[0].min(b[0]), a[1].max(b[1])],
        ];
        if only_over {
            canvas.overpaint(&outline, paint);
        } else {
            canvas.convex(&outline, paint);
        }
    }

    /// [`Self::paint`] over everything under it.
    fn rect(self, canvas: &mut Canvas, low: [f32; 2], high: [f32; 2], paint: Paint) {
        self.paint(canvas, low, high, paint, false);
    }

    /// Paints a line `width` wide along `z` at `x`, from `z0` to `z1`, in metres.
    fn along_z(self, canvas: &mut Canvas, x: f32, (z0, z1): (f32, f32), width: f32, paint: Paint) {
        self.rect(canvas, [x - width / 2.0, z0], [x + width / 2.0, z1], paint);
    }

    /// Paints a line `width` wide along `x` at `z`, from `x0` to `x1`, in metres.
    fn along_x(self, canvas: &mut Canvas, z: f32, (x0, x1): (f32, f32), width: f32, paint: Paint) {
        self.rect(canvas, [x0, z - width / 2.0], [x1, z + width / 2.0], paint);
    }
}

/// An apron of `kind` on a `size` tile, `count` places a row:
///
/// - `stands`: concrete slabs, with `count` aircraft stands off each `z` end, where the tile
///   meets a taxiway: a yellow lead-in line ending in a stop bar, white lines between stands,
///   and a white-lined service road along the middle.
/// - `tiedown`: asphalt parking, white edge lines along both long sides, a yellow taxilane down
///   the middle and two rows of `count` yellow tie-down tees facing it.
pub(super) fn apron(kind: &str, size: &str, count: &str) -> Option<Canvas> {
    let size = Size::parse(size)?;
    let count: u8 = count.parse().ok().filter(|&n| n > 0)?;
    match kind {
        "stands" => Some(stands(size, count)),
        "tiedown" => Some(tiedown(size, count)),
        _ => None,
    }
}

/// The `stands` apron of [`apron`].
fn stands(size: Size, count: u8) -> Canvas {
    let Size { w, l } = size;
    let mut canvas = Canvas::filled(CONCRETE);
    for k in 1..slabs(w) {
        size.along_z(
            &mut canvas,
            f32::from(k) * SLAB,
            (0.0, l),
            JOINT_WIDTH,
            JOINT,
        );
    }
    for k in 1..slabs(l) {
        size.along_x(
            &mut canvas,
            f32::from(k) * SLAB,
            (0.0, w),
            JOINT_WIDTH,
            JOINT,
        );
    }
    let pitch = w / f32::from(count);
    // A stand runs this far in from the taxiway, its stop bar at the end.
    let depth = (l * 0.5 - 8.0).max(l * 0.25);
    for (edge, inward) in [(0.0, 1.0), (l, -1.0)] {
        let (from, to) = (edge + inward, edge + inward * depth);
        let span = (from.min(to), from.max(to));
        for i in 0..count {
            let centre = pitch * (f32::from(i) + 0.5);
            size.along_z(&mut canvas, centre, span, LINE, YELLOW);
            size.along_x(&mut canvas, to, (centre - 2.5, centre + 2.5), 1.0, YELLOW);
            // Half of the white line between stands lies on each side of the seam, so tiles
            // laid side by side join it.
            let boundary = pitch * f32::from(i);
            size.rect(
                &mut canvas,
                [boundary, span.0],
                [boundary + LINE / 2.0, span.1],
                MARKING,
            );
            size.rect(
                &mut canvas,
                [boundary + pitch - LINE / 2.0, span.0],
                [boundary + pitch, span.1],
                MARKING,
            );
        }
    }
    for side in [-1.0, 1.0] {
        size.along_x(&mut canvas, l * 0.5 + side * 4.0, (0.0, w), LINE, MARKING);
    }
    canvas
}

/// The `tiedown` apron of [`apron`].
fn tiedown(size: Size, count: u8) -> Canvas {
    let Size { w, l } = size;
    let mut canvas = Canvas::filled(ASPHALT);
    for z in [1.5, l - 1.5] {
        size.along_x(&mut canvas, z, (0.0, w), LINE, MARKING);
    }
    size.along_x(&mut canvas, l * 0.5, (0.0, w), LINE, YELLOW);
    let pitch = w / f32::from(count);
    for (row, toward) in [(l * 0.22, 1.0), (l * 0.78, -1.0)] {
        for i in 0..count {
            let x = pitch * (f32::from(i) + 0.5);
            let tip = row + toward * 5.0;
            size.along_z(&mut canvas, x, (row.min(tip), row.max(tip)), LINE, YELLOW);
            size.along_x(&mut canvas, row, (x - 2.0, x + 2.0), LINE, YELLOW);
        }
    }
    canvas
}

/// Whole slabs of [`SLAB`] metres in `metres`, at least one.
fn slabs(metres: f32) -> u8 {
    (1..u8::MAX)
        .find(|&count| f32::from(count) * SLAB + SLAB * 0.5 >= metres)
        .unwrap_or(u8::MAX)
}

/// Dashes of a holding position's dashed line, one each [`DASH_PERIOD`] metres, across `metres`.
fn dashes(metres: f32) -> u8 {
    (1..u8::MAX)
        .find(|&count| f32::from(count) * DASH_PERIOD >= metres)
        .unwrap_or(u8::MAX)
}

/// A taxiway past a runway's end, on a `size` tile already painted on `canvas`: a yellow centre
/// line along `z` and a runway holding position across it, both only on what is paved. `hold` is
/// `<z><toward>`: the hold's place along `z` in 48ths of the box from its low end, and `+` or `-`
/// for the side the runway lies on, where its two dashed lines go; its two solid lines face away.
pub(super) fn spur(size: &str, hold: &str, mut canvas: Canvas) -> Option<Canvas> {
    let size = Size::parse(size)?;
    let (at, toward) = match hold.strip_suffix('+') {
        Some(at) => (at, 1.0),
        None => (hold.strip_suffix('-')?, -1.0),
    };
    let at: u8 = at.parse().ok().filter(|&v| v <= 48)?;
    let at = f32::from(at) / 48.0 * size.l;
    let line = |canvas: &mut Canvas, low: [f32; 2], high: [f32; 2]| {
        size.paint(canvas, low, high, YELLOW, true);
    };
    let middle = size.w / 2.0;
    line(&mut canvas, [middle - 0.4, 0.0], [middle + 0.4, size.l]);
    for offset in [0.6, 1.8] {
        let solid = at - toward * offset;
        line(
            &mut canvas,
            [0.0, solid - LINE / 2.0],
            [size.w, solid + LINE / 2.0],
        );
        let dashed = at + toward * offset;
        for k in 0..dashes(size.w) {
            let x = DASH_PERIOD * f32::from(k);
            line(
                &mut canvas,
                [x, dashed - LINE / 2.0],
                [x + 1.5, dashed + LINE / 2.0],
            );
        }
    }
    Some(canvas)
}

/// Grass on a `size` tile with a windsock's white segmented circle round an orange base.
pub(super) fn windsock(size: &str) -> Option<Canvas> {
    let size = Size::parse(size)?;
    let mut canvas = Canvas::filled(colour("field")?);
    let centre = [size.w / 2.0, size.l / 2.0];
    let radius = size.w.min(size.l) * 0.35;
    let (inner, outer) = (radius - 0.35, radius + 0.35);
    let segments = 8u8;
    for k in 0..segments {
        // Each segment covers two thirds of its eighth of the ring.
        let step = std::f32::consts::TAU / f32::from(segments);
        let a0 = step * f32::from(k);
        let mut piece = Vec::with_capacity(8);
        for (r, ends) in [(outer, [0.0, 1.0]), (inner, [1.0, 0.0])] {
            for t in ends {
                let a = a0 + step * (2.0 / 3.0) * t;
                piece.push(size.canvas([centre[0] + r * a.cos(), centre[1] + r * a.sin()]));
            }
        }
        canvas.convex(&piece, MARKING);
    }
    size.rect(
        &mut canvas,
        [centre[0] - 0.6, centre[1] - 0.6],
        [centre[0] + 0.6, centre[1] + 0.6],
        ORANGE,
    );
    Some(canvas)
}
