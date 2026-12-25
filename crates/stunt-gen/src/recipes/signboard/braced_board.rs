//! The braced boards (#3449): a wide framed board with leaning braces and two lamps.

use super::{Style, at, paint_z};
use crate::prelude::*;
use crate::solid::rod;

/// The frame's warm brown timber.
const FRAME: Colour = Colour::rgb(115, 85, 75);
/// The braces' dark olive-brown metal.
const BRACE: Colour = Colour::rgb(52, 48, 32);
/// The notice panel's deep blue paint.
const PANEL: Colour = Colour::rgb(46, 56, 110);
/// The notice panel's pale orange bars.
const WORD: Colour = swatch::SIGNAL_ORANGE;
/// The torn scraps' blue paper.
const SCRAP: Colour = Colour::rgb(60, 70, 140);
/// The one torn scrap's dark red paper.
const SCRAP_RED: Colour = Colour::rgb(150, 60, 60);

/// Builds the `style` of braced board into `m`.
pub(super) fn build(bounds: Box3, budget: &mut Budget, m: &mut Model, style: Style) {
    add_frame(bounds, budget, m);
    add_braces(bounds, budget, m);
    add_lamps(bounds, budget, m);
    match style {
        Style::Notice => add_notice(bounds, budget, m),
        Style::Torn => add_torn(bounds, budget, m),
        _ => {}
    }
    add_dressing(bounds, budget, m);
}

/// The pointed crest over the top rail, the frame's two lower gussets and a row of pale
/// diamonds along both faces of the bottom rail.
fn add_dressing(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let mut plate = |outline: &[[f32; 2]], z: [f32; 2], colour: Colour| {
        if let Some(solid) = Solid::plate(bounds, Axis::Z, outline, z) {
            m.try_add_solid(budget, solid, colour, Look::Flat);
        }
    };
    plate(
        &[
            [0.36, 0.85],
            [0.64, 0.85],
            [0.57, 0.91],
            [0.50, 0.96],
            [0.43, 0.91],
        ],
        [0.485, 0.535],
        FRAME,
    );
    plate(
        &[[0.07, 0.17], [0.15, 0.17], [0.07, 0.34]],
        [0.48, 0.54],
        FRAME,
    );
    plate(
        &[[0.85, 0.17], [0.93, 0.17], [0.93, 0.34]],
        [0.48, 0.54],
        FRAME,
    );
    let mut diamonds = Vec::new();
    for i in 0..5 {
        let x = 0.2 + 0.15 * i as f32;
        let diamond = [[x, 0.135], [x + 0.03, 0.085], [x, 0.035], [x - 0.03, 0.085]];
        diamonds.push(diamond);
    }
    for diamond in diamonds {
        for (z, north) in [(0.53, true), (0.49, false)] {
            paint_z(bounds, budget, m, &diamond, z, north, swatch::GOLD);
        }
    }
}

/// Adds one box from `lo` to `hi` in box shares, in `colour`.
fn part(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    lo: [f32; 3],
    hi: [f32; 3],
    colour: Colour,
) {
    super::add_box(m, budget, at(bounds, lo), at(bounds, hi), colour);
}

/// Adds a rod between two points in box shares, of `radius` metres.
fn add_rod(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    [a, b]: [[f32; 3]; 2],
    radius: f32,
    sides: usize,
    colour: Colour,
) {
    m.try_add_solid(
        budget,
        rod(at(bounds, a), at(bounds, b), radius, sides),
        colour,
        Look::Flat,
    );
}

/// The warm brown frame: a wide bottom rail, a top rail and two proud side posts.
fn add_frame(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    part(
        bounds,
        budget,
        m,
        [0.0, 0.0, 0.49],
        [1.0, 0.17, 0.53],
        FRAME,
    );
    part(
        bounds,
        budget,
        m,
        [0.0, 0.0, 0.465],
        [0.07, 0.86, 0.555],
        FRAME,
    );
    part(
        bounds,
        budget,
        m,
        [0.93, 0.0, 0.465],
        [1.0, 0.86, 0.555],
        FRAME,
    );
    part(
        bounds,
        budget,
        m,
        [0.0, 0.82, 0.49],
        [1.0, 0.86, 0.53],
        FRAME,
    );
}

/// A dark triangular brace behind each end: a ground foot back to `z = 0`, a slanted
/// strut up to the board, and one mid cross rod between them.
fn add_braces(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let radius = 0.015 * bounds.size()[1];
    for x in [0.035f32, 0.965] {
        add_rod(
            bounds,
            budget,
            m,
            [[x, 0.015, 0.50], [x, 0.015, 0.0]],
            radius,
            6,
            BRACE,
        );
        add_rod(
            bounds,
            budget,
            m,
            [[x, 0.015, 0.03], [x, 0.84, 0.50]],
            radius,
            6,
            BRACE,
        );
        add_rod(
            bounds,
            budget,
            m,
            [[x, 0.43, 0.24], [x, 0.43, 0.52]],
            radius,
            6,
            BRACE,
        );
    }
}

/// Two lamps on thin grey arms over the top edge, each ending in an eight-sided cone
/// reaching `z = 1` and `y = 1`, with a bright face under it.
fn add_lamps(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let radius = 0.010 * bounds.size()[1];
    for x in [0.22f32, 0.78] {
        add_rod(
            bounds,
            budget,
            m,
            [[x, 0.84, 0.53], [x, 0.97, 0.95]],
            radius,
            6,
            swatch::CHROME,
        );
        if let Ok(shade) = Box3::try_new(
            at(bounds, [x - 0.020, 0.90, 0.90]),
            at(bounds, [x + 0.020, 1.0, 1.0]),
        ) {
            m.try_add_solid(
                budget,
                Solid::cone(0.5, 0.16, 1.0, 8).fit_box(shade),
                swatch::CHROME,
                Look::Flat,
            );
        }
        if let Ok(glow) = Box3::try_new(
            at(bounds, [x - 0.017, 0.895, 0.925]),
            at(bounds, [x + 0.017, 0.91, 0.975]),
        ) {
            m.try_add_solid(
                budget,
                Solid::cylinder(0.42, 1.0, 8).fit_box(glow),
                swatch::YELLOW,
                Look::Flat,
            );
        }
    }
}

/// Adds a closed plate of `outline` from `z[0]` to `z[1]` in box shares, in `colour`.
fn add_plate(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    outline: &[[f32; 2]],
    z: [f32; 2],
    colour: Colour,
) {
    if let Some(solid) = Solid::plate(bounds, Axis::Z, outline, z) {
        m.try_add_solid(budget, solid, colour, Look::Flat);
    }
}

/// The notice style: a deep blue panel carrying our own pale orange bars on both faces.
fn add_notice(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    part(
        bounds,
        budget,
        m,
        [0.07, 0.17, 0.49],
        [0.93, 0.82, 0.53],
        PANEL,
    );
    // Marks on both faces of the panel, the back ones mirrored in `x`.
    add_notice_face(bounds, budget, m, (0.53, true));
    add_notice_face(bounds, budget, m, (0.49, false));
    m.ground(GroundKind::Plain, |c| c == PANEL.0 || c == SCRAP.0);
}

/// One face of the notice panel's marks, mirrored in `x` on the back face.
fn add_notice_face(bounds: Box3, budget: &mut Budget, m: &mut Model, face: (f32, bool)) {
    // A row of seven pointed bars of varied width.
    for x in [
        [0.26f32, 0.34],
        [0.365, 0.405],
        [0.43, 0.50],
        [0.525, 0.565],
        [0.59, 0.67],
        [0.695, 0.735],
        [0.76, 0.91],
    ] {
        add_bar(bounds, budget, m, x, [0.58, 0.70], face);
    }
    // A thinner second row of smaller bars.
    for x in [
        [0.26f32, 0.40],
        [0.43, 0.48],
        [0.51, 0.62],
        [0.65, 0.70],
        [0.73, 0.88],
    ] {
        add_bar(bounds, budget, m, x, [0.36, 0.44], face);
    }
    add_pictogram(bounds, budget, m, face);
}

/// Adds one pointed bar, pointed at both ends, in `WORD` orange.
fn add_bar(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    x: [f32; 2],
    y: [f32; 2],
    face: (f32, bool),
) {
    let (z, north) = face;
    let (x0, x1) = if north {
        (x[0], x[1])
    } else {
        (1.0 - x[1], 1.0 - x[0])
    };
    let cut = ((x1 - x0) * 0.25).min(0.02);
    let mid = f32::midpoint(y[0], y[1]);
    let outline = [
        [x0, mid],
        [x0 + cut, y[0]],
        [x1 - cut, y[0]],
        [x1, mid],
        [x1 - cut, y[1]],
        [x0 + cut, y[1]],
    ];
    paint_z(bounds, budget, m, &outline, z, north, WORD);
}

/// The eight directions of the pictogram's ring, as `(cos, sin)` pairs.
const RING: [[f32; 2]; 8] = [
    [1.0, 0.0],
    [
        std::f32::consts::FRAC_1_SQRT_2,
        std::f32::consts::FRAC_1_SQRT_2,
    ],
    [0.0, 1.0],
    [
        -std::f32::consts::FRAC_1_SQRT_2,
        std::f32::consts::FRAC_1_SQRT_2,
    ],
    [-1.0, 0.0],
    [
        -std::f32::consts::FRAC_1_SQRT_2,
        -std::f32::consts::FRAC_1_SQRT_2,
    ],
    [0.0, -1.0],
    [
        std::f32::consts::FRAC_1_SQRT_2,
        -std::f32::consts::FRAC_1_SQRT_2,
    ],
];

/// A loop pictogram at the left end: a ring of eight small squares about a hub square.
fn add_pictogram(bounds: Box3, budget: &mut Budget, m: &mut Model, face: (f32, bool)) {
    let (_, north) = face;
    let centre = [if north { 0.155 } else { 0.845 }, 0.53];
    let sign = if north { 1.0 } else { -1.0 };
    for [dx, dy] in RING {
        add_square(
            bounds,
            budget,
            m,
            [centre[0] + sign * 0.045 * dx, centre[1] + 0.084 * dy],
            face,
        );
    }
    add_square(bounds, budget, m, centre, face);
}

/// Adds one small square of the pictogram at `centre`.
fn add_square(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    centre: [f32; 2],
    face: (f32, bool),
) {
    let (hx, hy) = (0.011f32, 0.021f32);
    let outline = [
        [centre[0] - hx, centre[1] - hy],
        [centre[0] + hx, centre[1] - hy],
        [centre[0] + hx, centre[1] + hy],
        [centre[0] - hx, centre[1] + hy],
    ];
    paint_z(bounds, budget, m, &outline, face.0, face.1, WORD);
}

/// The torn style: no panel, just torn scraps hanging from the empty frame and two strings.
fn add_torn(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let z = [0.50f32, 0.54];
    for (outline, colour) in [
        (
            &[[0.18, 0.845], [0.30, 0.835], [0.26, 0.66], [0.21, 0.57]][..],
            SCRAP,
        ),
        (&[[0.46, 0.845], [0.58, 0.84], [0.55, 0.68]][..], SCRAP),
        (&[[0.78, 0.845], [0.90, 0.835], [0.83, 0.60]][..], SCRAP_RED),
        (&[[0.05, 0.70], [0.05, 0.52], [0.20, 0.58]][..], SCRAP),
        (&[[0.40, 0.165], [0.52, 0.165], [0.46, 0.32]][..], SCRAP),
    ] {
        add_plate(bounds, budget, m, outline, z, colour);
    }
    let radius = 0.006 * bounds.size()[1];
    add_rod(
        bounds,
        budget,
        m,
        [[0.36, 0.84, 0.52], [0.38, 0.62, 0.52]],
        radius,
        4,
        BRACE,
    );
    add_rod(
        bounds,
        budget,
        m,
        [[0.68, 0.84, 0.52], [0.65, 0.66, 0.52]],
        radius,
        4,
        BRACE,
    );
    m.ground(GroundKind::Plain, |c| c == SCRAP.0 || c == PANEL.0);
}

#[cfg(test)]
mod tests {
    use super::{BRACE, FRAME};
    use crate::recipes::signboard::Signboard;
    use crate::testing::{corners_in, row_mesh};

    #[test]
    fn the_braced_boards_and_their_braces_touch_the_ground_and_each_other() {
        let size = [8.23, 4.28, 3.33];
        for style in ["notice", "torn"] {
            let row = format!(r#"{{ kind = "braced_board", style = "{style}" }}"#);
            let mesh = row_mesh::<Signboard>(&row, size, 0, 2000);
            let frame = corners_in(&mesh, FRAME);
            let braces = corners_in(&mesh, BRACE);
            assert!(frame.iter().any(|p| p[1].abs() < 1e-4), "{style}: frame");
            let span = |axis: usize| {
                frame.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
                    (lo.min(p[axis]), hi.max(p[axis]))
                })
            };
            let (near, far) = span(2);
            for end in [-1.0f32, 1.0] {
                let brace: Vec<_> = braces.iter().filter(|p| end * p[0] > 0.0).collect();
                assert!(
                    brace.iter().any(|p| p[1].abs() < 0.05),
                    "{style}: brace {end} off the ground"
                );
                // It runs into the board's side post, at this end of the frame.
                assert!(
                    brace
                        .iter()
                        .any(|p| p[2] >= near && p[2] <= far && end * p[0] > 0.43 * size[0]),
                    "{style}: brace {end} off the board"
                );
            }
        }
    }
}
