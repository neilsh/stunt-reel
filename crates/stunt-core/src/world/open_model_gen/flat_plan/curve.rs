//! The `flat:curve` family (issue #2478): curved-road strips drawn as the `flat:plan` pieces of
//! each strip and its lines.

/// A side of the square, in 48ths.
const SIDE: i32 = 48;

/// A point `(x, z)` in 48ths of a side.
type Point = [i32; 2];

/// One quad of a strip, its corners in drawing order.
type Quad = [Point; 4];

/// A strip: the quads painted along it, in order.
type Strip = &'static [Quad];

/// A shape's two strips and whether its lines run across them.
struct Shape {
    name: &'static str,
    strips: [Strip; 2],
    across: bool,
}

/// The outer strip of `side-to-bottom`.
const SIDE_TO_BOTTOM_OUTER: Strip = &[
    [[0, 0], [21, 12], [16, 21], [0, 12]],
    [[21, 12], [32, 24], [28, 32], [16, 21]],
    [[32, 24], [48, 48], [40, 48], [28, 32]],
];

/// The inner strip of `side-to-bottom`.
const SIDE_TO_BOTTOM_INNER: Strip = &[
    [[0, 12], [16, 21], [12, 30], [0, 24]],
    [[16, 21], [26, 34], [18, 40], [12, 30]],
    [[26, 34], [35, 48], [27, 48], [18, 40]],
];

/// The first strip of `top-to-corner`.
const TOP_TO_CORNER_A: Strip = &[
    [[0, 0], [14, 0], [20, 12], [5, 8]],
    [[5, 8], [20, 12], [24, 24], [14, 24]],
    [[14, 24], [24, 24], [29, 40], [19, 40]],
    [[19, 40], [29, 40], [29, 48], [19, 48]],
];

/// The second strip of `top-to-corner`.
const TOP_TO_CORNER_B: Strip = &[
    [[24, 0], [38, 0], [44, 8], [32, 12]],
    [[32, 12], [44, 8], [48, 24], [38, 28]],
    [[38, 28], [48, 24], [48, 48], [38, 48]],
];

/// The first strip of `top-to-bottom`.
const TOP_TO_BOTTOM_A: Strip = &[
    [[0, 0], [10, 0], [10, 18], [0, 24]],
    [[0, 24], [10, 18], [14, 34], [4, 38]],
    [[4, 38], [14, 34], [24, 48], [9, 48]],
];

/// The second strip of `top-to-bottom`.
const TOP_TO_BOTTOM_B: Strip = &[
    [[19, 0], [29, 0], [29, 12], [19, 12]],
    [[19, 12], [29, 12], [36, 28], [24, 30]],
    [[24, 30], [36, 28], [48, 48], [34, 48]],
];

/// Every shape of the family.
const SHAPES: &[Shape] = &[
    Shape {
        name: "side-to-bottom",
        strips: [SIDE_TO_BOTTOM_OUTER, SIDE_TO_BOTTOM_INNER],
        across: false,
    },
    Shape {
        name: "top-to-corner",
        strips: [TOP_TO_CORNER_A, TOP_TO_CORNER_B],
        across: true,
    },
    Shape {
        name: "top-to-bottom",
        strips: [TOP_TO_BOTTOM_A, TOP_TO_BOTTOM_B],
        across: true,
    },
];

/// The `flat:plan` pieces of `flat:curve:<parts>`, without the prefix; `None` for an unknown shape
/// or option.
pub(super) fn pieces(parts: &[&str]) -> Option<String> {
    let (name, rest) = parts.split_first()?;
    let shape = SHAPES.iter().find(|shape| shape.name == *name)?;
    let (mirror, lines) = match *rest {
        [] => (false, false),
        ["mirror"] => (true, false),
        ["lines"] => (false, true),
        ["mirror", "lines"] => (true, true),
        _ => return None,
    };
    let strips: [Vec<Quad>; 2] = shape.strips.map(|strip| {
        strip
            .iter()
            .map(|quad| if mirror { flip(quad) } else { *quad })
            .collect()
    });
    let mut pieces = Vec::new();
    for strip in &strips {
        for quad in strip {
            pieces.push(format!("grey@{}", polygon(quad)));
        }
    }
    if lines {
        for strip in &strips {
            pieces.extend(line_pieces(strip, shape.across)?);
        }
    }
    Some(pieces.join(":"))
}

/// `quad` reflected across the middle of the square: `z` becomes `48 - z`.
fn flip(quad: &Quad) -> Quad {
    quad.map(|[x, z]| [x, SIDE.saturating_sub(z)])
}

/// `quad` as a plan polygon, `p<x,z>/<x,z>/...`.
fn polygon(quad: &Quad) -> String {
    let points: Vec<String> = quad.iter().map(|[x, z]| format!("{x},{z}")).collect();
    format!("p{}", points.join("/"))
}

/// The `dash` and two `edge` lines along `quads`, `across` the strips or along them.
fn line_pieces(quads: &[Quad], across: bool) -> Option<[String; 3]> {
    let (first, second) = if across {
        (ends(quads, 0, 3)?, ends(quads, 1, 2)?)
    } else {
        (ends(quads, 0, 1)?, ends(quads, 3, 2)?)
    };
    let at = |f: f64| {
        let mut points: Vec<Point> = Vec::with_capacity(first.len());
        for (&a, &b) in first.iter().zip(&second) {
            let point = [
                round_half_even(f64::from(a[0]), f64::from(b[0]), f),
                round_half_even(f64::from(a[1]), f64::from(b[1]), f),
            ];
            if points.last() != Some(&point) {
                points.push(point);
            }
        }
        points
            .iter()
            .map(|[x, z]| format!("{x},{z}"))
            .collect::<Vec<_>>()
            .join("-")
    };
    Some([
        format!("dash@{}", at(0.5)),
        format!("edge@{}", at(0.2)),
        format!("edge@{}", at(0.8)),
    ])
}

/// One line end: the first quad's `head` corner, then `corner` from every quad.
fn ends(quads: &[Quad], head: usize, corner: usize) -> Option<Vec<Point>> {
    let mut points = vec![*quads.first()?.get(head)?];
    for quad in quads {
        points.push(*quad.get(corner)?);
    }
    Some(points)
}

/// `a + f * (b - a)` rounded to the nearest integer, halves to even.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a curve point lies in 0..=48, so the rounded value fits"
)]
fn round_half_even(a: f64, b: f64, f: f64) -> i32 {
    (a + f * (b - a)).round_ties_even() as i32
}
