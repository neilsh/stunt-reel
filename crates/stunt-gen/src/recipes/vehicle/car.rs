//! Passenger and sports-car kinds of the vehicle recipe.

use super::{
    Cx, Feature, box_piece, joined, lamps, night_box_piece, painted, painted_sides, rod_piece,
    tapered_piece,
};
use crate::parts::body::{Section, body, cab};
use crate::parts::mark::{Mark, On, mark, rect, roundel};
use crate::parts::paint::Paint;
use crate::parts::wheel::axle;
use crate::prelude::*;

/// The sedan's pieces in budget order: body first, lamps last.
///
/// Sections describe the shell at each share along its length.
/// Feature flags apply trim to the roof, side stripes, or two-tone patrol quarters.
pub(super) fn sedan(cx: &Cx) -> Vec<Model> {
    sedan_shape(cx, false)
}

/// A sedan-shaped lower body with a cabin that can stretch across a limousine.
fn sedan_shape(cx: &Cx, stretched: bool) -> Vec<Model> {
    let paint = cx.paint;
    let whole = cx.b;
    let (glass_front, glass_front_shoulder, glass_back_shoulder, glass_back) = if stretched {
        (0.18, 0.25, 0.75, 0.82)
    } else if cx.has(Feature::Stripes) {
        // The race sedan has a longer, flatter roof between steep windscreens.
        (0.13, 0.24, 0.80, 0.91)
    } else {
        (0.28, 0.38, 0.62, 0.74)
    };
    let race_profile = cx.has(Feature::Stripes);
    // The race sedan's glass is seated just into its body top (y 0.54-0.56), leaving no gap.
    let glass_base = if race_profile { 0.535 } else { 0.50 };
    let glass_end = if race_profile { 0.55 } else { 0.52 };
    let glass_peak = 0.84;
    let glass_roof = if race_profile { 0.76 } else { 0.72 };
    let glass_colour = if stretched && cx.paint == Paint::Black.colour() {
        swatch::NAVY_GREY
    } else {
        swatch::GLASS
    };
    let roof_panel = [0.82, 0.86];
    let lower_body = if race_profile {
        vec![
            Section {
                at: 0.015,
                y0: 0.14,
                belt: 0.40,
                y1: 0.50,
                bottom: 0.92,
                shoulder: 0.96,
                top: 0.90,
            },
            Section {
                at: 0.10,
                y0: 0.12,
                belt: 0.42,
                y1: 0.54,
                bottom: 0.98,
                shoulder: 0.98,
                top: 0.96,
            },
            Section {
                at: 0.82,
                y0: 0.12,
                belt: 0.42,
                y1: 0.54,
                bottom: 0.98,
                shoulder: 0.98,
                top: 0.96,
            },
            Section {
                at: 0.93,
                y0: 0.12,
                belt: 0.43,
                y1: 0.56,
                bottom: 0.98,
                shoulder: 0.98,
                top: 0.96,
            },
            Section {
                at: 0.985,
                y0: 0.12,
                belt: 0.43,
                y1: 0.56,
                bottom: 0.98,
                shoulder: 0.98,
                top: 0.90,
            },
        ]
    } else if stretched {
        vec![
            Section {
                at: 0.015,
                y0: 0.13,
                belt: 0.40,
                y1: 0.50,
                bottom: 0.92,
                shoulder: 0.96,
                top: 0.90,
            },
            Section {
                at: 0.10,
                y0: 0.12,
                belt: 0.42,
                y1: 0.54,
                bottom: 0.98,
                shoulder: 0.98,
                top: 0.96,
            },
            Section {
                at: 0.88,
                y0: 0.12,
                belt: 0.42,
                y1: 0.54,
                bottom: 0.98,
                shoulder: 0.98,
                top: 0.96,
            },
            Section {
                at: 0.985,
                y0: 0.13,
                belt: 0.40,
                y1: 0.50,
                bottom: 0.92,
                shoulder: 0.96,
                top: 0.90,
            },
        ]
    } else {
        vec![
            Section {
                at: 0.015,
                y0: 0.14,
                belt: 0.40,
                y1: 0.50,
                bottom: 0.92,
                shoulder: 0.96,
                top: 0.90,
            },
            Section {
                at: 0.10,
                y0: 0.12,
                belt: 0.42,
                y1: 0.54,
                bottom: 0.98,
                shoulder: 0.98,
                top: 0.96,
            },
            Section {
                at: 0.82,
                y0: 0.12,
                belt: 0.42,
                y1: 0.52,
                bottom: 0.98,
                shoulder: 0.98,
                top: 0.96,
            },
            Section {
                at: 0.985,
                y0: 0.16,
                belt: 0.32,
                y1: 0.40,
                bottom: 0.90,
                shoulder: 0.92,
                top: 0.86,
            },
        ]
    };
    let mut pieces = lower_shell(cx, &lower_body);
    pieces.push(body(
        whole,
        &[
            Section {
                at: glass_front,
                y0: glass_base,
                belt: glass_end,
                y1: glass_end,
                bottom: 0.86,
                shoulder: 0.86,
                top: 0.86,
            },
            Section {
                at: glass_front_shoulder,
                y0: glass_base,
                belt: 0.60,
                y1: glass_peak,
                bottom: 0.86,
                shoulder: 0.86,
                top: glass_roof,
            },
            Section {
                at: glass_back_shoulder,
                y0: glass_base,
                belt: 0.60,
                y1: glass_peak,
                bottom: 0.86,
                shoulder: 0.86,
                top: glass_roof,
            },
            Section {
                at: glass_back,
                y0: glass_base,
                belt: glass_end,
                y1: glass_end,
                bottom: 0.86,
                shoulder: 0.86,
                top: 0.86,
            },
        ],
        glass_colour,
    ));
    let roof_paint = if cx.has(Feature::Stripes) {
        paint
    } else if cx.has_trim && !cx.light_bar {
        cx.trim
    } else {
        paint
    };
    if stretched {
        pieces.push(box_piece(
            cx,
            [0.13, 0.87],
            [0.84, 0.86],
            [0.25, 0.75],
            roof_paint,
        ));
    } else {
        pieces.push(tapered_piece(
            cx,
            [0.13, 0.87],
            roof_panel,
            if race_profile {
                [glass_front_shoulder, glass_back_shoulder]
            } else {
                [0.38, 0.62]
            },
            [0.02, 0.02, 0.0, 0.0],
            roof_paint,
        ));
    }

    let wheel = cx.wheel(0.19, 0.15, 0.4);
    for z in if stretched {
        [0.20, 0.84]
    } else {
        [0.20, 0.80]
    } {
        pieces.push(axle(cx.b, z, wheel, swatch::TYRE, swatch::CHROME));
    }

    if cx.is_patrol() {
        pieces.extend(patrol_pillars(cx));
    }
    // Before the light bar and lamps, which share a patrol car's white and black.
    cx.shine(&mut pieces, &[cx.paint, cx.trim], glass_colour);

    if cx.light_bar {
        pieces.push(roof_light_bar(cx, 0.84, 0.44));
    }

    if cx.has(Feature::Checker)
        && let Some(shell) = pieces.first_mut()
    {
        for row in 0..2 {
            for i in 0..8 {
                let z0 = 0.29 + i as f32 * 0.052;
                let y0 = 0.34 + row as f32 * 0.048;
                let ink = if (i + row) % 2 == 0 {
                    swatch::BLACK
                } else {
                    swatch::WHITE
                };
                let (z, y) = ([z0, z0 + 0.052], [y0, y0 + 0.048]);
                painted_sides(shell, cx, [0.01, 0.99], z, y, ink);
            }
        }
    }

    if cx.has(Feature::TaxiSign) {
        pieces.push(box_piece(
            cx,
            [0.36, 0.64],
            [0.84, 0.89],
            [0.41, 0.59],
            swatch::BLACK,
        ));
        pieces.push(box_piece(
            cx,
            [0.39, 0.61],
            [0.89, 0.97],
            [0.43, 0.57],
            Paint::White.colour(),
        ));
    }

    pieces.push(lamps(cx, [0.33, 0.39]));
    pieces
}

/// The race sedan's painted marks, laid after its pieces: none for a sedan without stripes.
pub(super) fn sedan_marks(cx: &Cx) -> Vec<Mark> {
    if !cx.has(Feature::Stripes) {
        return Vec::new();
    }
    let mut marks = Vec::new();
    // A silver-grey fascia frames the grille without adding the game's race number.
    let fascia = rect([0.08, 0.92], [0.14, 0.25]);
    marks.push(mark(
        cx.b,
        On::Front(0.985),
        0.003,
        &fascia,
        Paint::Silver.colour(),
    ));
    let grille = rect([0.32, 0.68], [0.36, 0.49]);
    marks.push(mark(cx.b, On::Front(0.985), 0.003, &grille, swatch::BLACK));
    for y in [0.375, 0.41, 0.445, 0.48] {
        let bar = rect([0.32, 0.68], [y - 0.007, (y + 0.007f32).min(0.49)]);
        marks.push(mark(cx.b, On::Front(0.985), 0.003, &bar, swatch::GREY));
    }
    // Unequal offset stripes lie on the rear deck, the flat roof and the hood.
    for x in [[0.31, 0.39], [0.52, 0.58]] {
        for (y, reach, z) in [
            (0.52, 0.03, [0.015, 0.13]),
            (0.86, 0.005, [0.26, 0.80]),
            (0.55, 0.02, [0.91, 0.985]),
        ] {
            marks.push(mark(cx.b, On::Top(y), reach, &rect(x, z), cx.trim));
        }
    }
    for side in [On::Left(0.012), On::Right(0.988)] {
        for y in [[0.365, 0.415], [0.445, 0.465]] {
            let stripe = rect([0.28, 0.72], y);
            marks.push(mark(cx.b, side, 0.015, &stripe, cx.trim));
        }
        // Blank side roundels keep this a race sedan without adding the game's number.
        let ring = roundel([0.485, 0.44], [0.085, 0.09]);
        marks.push(mark(cx.b, side, 0.015, &ring, cx.trim));
        let centre = roundel([0.485, 0.44], [0.052, 0.054]);
        marks.push(mark(cx.b, side, 0.015, &centre, cx.paint));
    }
    marks
}

/// Length shares where a patrol car's painted doors begin and end.
const PATROL_DOORS: [f32; 2] = [0.29, 0.71];

/// The lower body through `sections`: one loft in the paint, or for a patrol car the doors in
/// the paint between a nose and a tail in the trim.
fn lower_shell(cx: &Cx, sections: &[Section]) -> Vec<Model> {
    let (Some(first), Some(last)) = (sections.first(), sections.last()) else {
        return Vec::new();
    };
    if !cx.is_patrol() {
        return vec![body(cx.b, sections, cx.paint)];
    }
    let [rear, front] = PATROL_DOORS;
    [
        (first.at, rear, cx.trim),
        (rear, front, cx.paint),
        (front, last.at, cx.trim),
    ]
    .into_iter()
    .map(|(from, to, colour)| body(cx.b, &slice_sections(sections, from, to), colour))
    .collect()
}

/// The part of the loft through `sections`, in ascending `at`, between the shares `from` and `to`.
fn slice_sections(sections: &[Section], from: f32, to: f32) -> Vec<Section> {
    let cut = |at: f32| {
        sections.windows(2).find_map(|w| {
            let &[a, b] = w else {
                return None;
            };
            (a.at <= at && at <= b.at).then(|| {
                let t = (at - a.at) / (b.at - a.at).max(f32::EPSILON);
                let mix = |x: f32, y: f32| x + t * (y - x);
                Section {
                    at,
                    y0: mix(a.y0, b.y0),
                    belt: mix(a.belt, b.belt),
                    y1: mix(a.y1, b.y1),
                    bottom: mix(a.bottom, b.bottom),
                    shoulder: mix(a.shoulder, b.shoulder),
                    top: mix(a.top, b.top),
                }
            })
        })
    };
    let inner = sections
        .iter()
        .copied()
        .filter(|s| s.at > from && s.at < to);
    cut(from).into_iter().chain(inner).chain(cut(to)).collect()
}

/// Door and rear pillars in the paint up a patrol sedan's glass cabin.
fn patrol_pillars(cx: &Cx) -> Vec<Model> {
    let mut pillars = Vec::new();
    for (low, high) in [(0.075, 0.14), (0.925, 0.86)] {
        for (z0, z1) in [(0.50, 0.50), (0.31, 0.39)] {
            pillars.push(rod_piece(
                cx,
                [low, 0.53, z0],
                [high, 0.83, z1],
                0.012,
                4,
                cx.paint,
            ));
        }
    }
    pillars
}

/// Length shares where a patrol wagon's painted front door begins and ends.
const WAGON_DOOR: [f32; 2] = [0.48, 0.71];

/// The lower body through `sections`: one loft in the paint, or for a patrol wagon the paint
/// above the belt line and, below it, the trim everywhere but the front door.
fn wagon_shell(cx: &Cx, sections: &[Section]) -> Vec<Model> {
    let (Some(first), Some(last)) = (sections.first(), sections.last()) else {
        return Vec::new();
    };
    if !cx.is_patrol() {
        return vec![body(cx.b, sections, cx.paint)];
    }
    let upper: Vec<Section> = sections
        .iter()
        .map(|s| Section {
            y0: s.belt,
            bottom: s.shoulder,
            belt: f32::midpoint(s.belt, s.y1),
            shoulder: f32::midpoint(s.shoulder, s.top),
            ..*s
        })
        .collect();
    let lower: Vec<Section> = sections
        .iter()
        .map(|s| Section {
            y1: s.belt,
            top: s.shoulder,
            belt: f32::midpoint(s.y0, s.belt),
            shoulder: f32::midpoint(s.bottom, s.shoulder),
            ..*s
        })
        .collect();
    let [rear, front] = WAGON_DOOR;
    let mut pieces = vec![body(cx.b, &upper, cx.paint)];
    for (from, to, colour) in [
        (first.at, rear, cx.trim),
        (rear, front, cx.paint),
        (front, last.at, cx.trim),
    ] {
        pieces.push(body(cx.b, &slice_sections(&lower, from, to), colour));
    }
    pieces
}

/// Paints a seven-pointed star badge, blue on a gold rim and without lettering, on each front
/// door of `shell`.
#[expect(
    clippy::indexing_slicing,
    reason = "indices into the 14 points are taken modulo 14"
)]
fn patrol_badges(shell: &mut Model, cx: &Cx) {
    let [_, height, length] = cx.b.size();
    let (y, z) = (0.36, 0.595);
    for (radius, colour) in [(0.17, Paint::Ochre.colour()), (0.13, swatch::DARK_BLUE)] {
        // Tips on the even points and hollows on the odd ones, in `(z, y)` shares.
        let points: [[f32; 2]; 14] = std::array::from_fn(|i| {
            let r = radius * if i % 2 == 0 { 1.0 } else { 0.55 };
            let (sin, cos) = (i as f32 * std::f32::consts::PI / 7.0).sin_cos();
            [z + r * cos * height / length, y + r * sin]
        });
        let hollows: [[f32; 2]; 7] = std::array::from_fn(|i| points[(2 * i + 1) % 14]);
        for on in [On::Left(0.01), On::Right(0.99)] {
            painted(shell, cx, on, 0.02, &hollows, colour);
            for i in 0..7 {
                let tip = [13, 0, 1].map(|k| points[(2 * i + k) % 14]);
                painted(shell, cx, on, 0.02, &tip, colour);
            }
        }
    }
}

/// A police roof light bar: a black base under a blue lamp, a white centre and a red lamp, with
/// its base at height share `y0` and its tail edge at `z0`.
fn roof_light_bar(cx: &Cx, y0: f32, z0: f32) -> Model {
    let mut bar = Model::new();
    bar.push(box_piece(
        cx,
        [0.22, 0.78],
        [y0, y0 + 0.03],
        [z0, z0 + 0.14],
        swatch::BLACK,
    ));
    for (x, height, colour) in [
        ([0.23, 0.43], 0.11, swatch::BLUE),
        ([0.43, 0.57], 0.08, swatch::WHITE),
        ([0.57, 0.77], 0.11, swatch::RED),
    ] {
        bar.push(box_piece(
            cx,
            x,
            [y0 + 0.03, y0 + height],
            [z0 + 0.03, z0 + 0.11],
            colour,
        ));
    }
    // A level blue face draws as water in the modern look unless its ground says otherwise.
    bar.ground(GroundKind::Plain, |c| c == swatch::BLUE.0);
    bar
}

/// A sedan body with a longer, flat-roofed cabin and roof rails.
pub(super) fn wagon(cx: &Cx) -> Vec<Model> {
    let mut shell = joined(wagon_shell(
        cx,
        &[
            Section {
                at: 0.015,
                y0: 0.14,
                belt: 0.40,
                y1: 0.50,
                bottom: 0.92,
                shoulder: 0.96,
                top: 0.90,
            },
            Section {
                at: 0.10,
                y0: 0.12,
                belt: 0.42,
                y1: 0.54,
                bottom: 0.98,
                shoulder: 0.98,
                top: 0.96,
            },
            Section {
                at: 0.82,
                y0: 0.12,
                belt: 0.42,
                y1: 0.52,
                bottom: 0.98,
                shoulder: 0.98,
                top: 0.96,
            },
            Section {
                at: 0.985,
                y0: 0.16,
                belt: 0.32,
                y1: 0.40,
                bottom: 0.90,
                shoulder: 0.92,
                top: 0.86,
            },
        ],
    ));
    let mut cabin = body(
        cx.b,
        &[
            Section {
                at: 0.06,
                y0: 0.42,
                belt: 0.60,
                y1: 0.82,
                bottom: 0.88,
                shoulder: 0.88,
                top: 0.80,
            },
            Section {
                at: 0.20,
                y0: 0.39,
                belt: 0.60,
                y1: 0.82,
                bottom: 0.88,
                shoulder: 0.88,
                top: 0.80,
            },
            Section {
                at: 0.62,
                y0: 0.39,
                belt: 0.60,
                y1: 0.82,
                bottom: 0.88,
                shoulder: 0.88,
                top: 0.80,
            },
            Section {
                at: 0.66,
                y0: 0.42,
                belt: 0.60,
                y1: 0.82,
                bottom: 0.88,
                shoulder: 0.88,
                top: 0.80,
            },
        ],
        cx.paint,
    );
    let rear = rect([0.20, 0.80], [0.57, 0.74]);
    painted(&mut cabin, cx, On::Back(0.06), 0.01, &rear, swatch::GLASS);
    // A patrol wagon has one long pane behind its front-door window.
    let panes: &[[f32; 2]] = if cx.is_patrol() {
        &[[0.14, 0.46], [0.50, 0.64]]
    } else {
        &[[0.11, 0.27], [0.30, 0.46], [0.49, 0.64]]
    };
    for &z in panes {
        // The cabin's shoulder slants in above the belt line.
        for on in [On::Left(0.06), On::Right(0.94)] {
            painted(
                &mut cabin,
                cx,
                on,
                0.05,
                &rect(z, [0.56, 0.73]),
                swatch::GLASS,
            );
        }
    }
    if cx.is_patrol() {
        patrol_badges(&mut shell, cx);
    }
    let mut pieces = vec![
        shell,
        cabin,
        cab(
            cx.at([0.08, 0.92], [0.52, 0.82], [0.66, 0.83]),
            0.25,
            cx.paint,
            swatch::GLASS,
        ),
    ];
    let wheel = cx.wheel(0.19, 0.15, 0.4);
    for z in [0.20, 0.80] {
        pieces.push(axle(cx.b, z, wheel, swatch::TYRE, swatch::CHROME));
    }
    for x in [[0.105, 0.135], [0.865, 0.895]] {
        // Buried below the roof top (y 0.82), so no rail face shares the roof plane.
        pieces.push(box_piece(cx, x, [0.80, 0.845], [0.12, 0.64], swatch::BLACK));
    }
    cx.shine(&mut pieces, &[cx.paint, cx.trim], swatch::GLASS);
    if cx.light_bar {
        pieces.push(roof_light_bar(cx, 0.82, 0.33));
    }
    pieces.push(lamps(cx, [0.30, 0.42]));
    pieces
}

/// A long sedan with a stretched cabin and three side-window bays.
pub(super) fn limo(cx: &Cx) -> Vec<Model> {
    let mut pieces = sedan_shape(cx, true);
    // The grille, on the nose of the lower body.
    if let Some(shell) = pieces.first_mut() {
        let nose = On::Front(0.985);
        let plate = rect([0.32, 0.68], [0.31, 0.42]);
        painted(shell, cx, nose, 0.01, &plate, cx.paint.darker(0.18));
        let half = 0.008 / cx.b.width();
        for x in [0.35, 0.41, 0.47, 0.53, 0.59, 0.65] {
            let bar = rect([x - half, x + half], [0.32, 0.41]);
            painted(shell, cx, nose, 0.01, &bar, swatch::GREY);
        }
    }
    // The pillars, over the slanted glass.
    if let Some(glass) = pieces.get_mut(1..2) {
        for cabin in glass.iter_mut() {
            for on in [On::Left(0.07), On::Right(0.93)] {
                for z in [[0.35, 0.37], [0.62, 0.66]] {
                    painted(cabin, cx, on, 0.08, &rect(z, [0.56, 0.74]), cx.paint);
                }
            }
        }
        cx.shine(glass, &[cx.paint], swatch::GLASS);
    }
    pieces.push(box_piece(
        cx,
        [0.06, 0.94],
        [0.25, 0.29],
        [0.99, 1.0],
        swatch::GREY,
    ));
    pieces
}

/// A low coupe with a raked cabin.
pub(super) fn sports(cx: &Cx) -> Vec<Model> {
    let paint = cx.paint;
    let trim = if cx.has_trim { cx.trim } else { paint };
    let mut pieces = vec![
        body(
            cx.b,
            &[
                Section {
                    at: 0.015,
                    y0: 0.16,
                    belt: 0.30,
                    y1: 0.36,
                    bottom: 0.78,
                    shoulder: 0.82,
                    top: 0.76,
                },
                Section {
                    at: 0.12,
                    y0: 0.16,
                    belt: 0.34,
                    y1: 0.46,
                    bottom: 0.76,
                    shoulder: 0.80,
                    top: 0.74,
                },
                Section {
                    at: 0.84,
                    y0: 0.16,
                    belt: 0.34,
                    y1: 0.46,
                    bottom: 0.76,
                    shoulder: 0.80,
                    top: 0.74,
                },
                Section {
                    at: 0.990,
                    y0: 0.16,
                    belt: 0.28,
                    y1: 0.34,
                    bottom: 0.78,
                    shoulder: 0.82,
                    top: 0.76,
                },
            ],
            paint,
        ),
        body(
            cx.b,
            &[
                Section {
                    at: 0.34,
                    y0: 0.455,
                    belt: 0.47,
                    y1: 0.47,
                    bottom: 0.80,
                    shoulder: 0.80,
                    top: 0.80,
                },
                Section {
                    at: 0.43,
                    y0: 0.455,
                    belt: 0.50,
                    y1: 0.70,
                    bottom: 0.80,
                    shoulder: 0.80,
                    top: 0.70,
                },
                Section {
                    at: 0.61,
                    y0: 0.455,
                    belt: 0.50,
                    y1: 0.70,
                    bottom: 0.80,
                    shoulder: 0.80,
                    top: 0.70,
                },
                Section {
                    at: 0.70,
                    y0: 0.455,
                    belt: 0.47,
                    y1: 0.47,
                    bottom: 0.80,
                    shoulder: 0.80,
                    top: 0.80,
                },
            ],
            swatch::GLASS,
        ),
    ];
    pieces.push(box_piece(
        cx,
        [0.26, 0.74],
        [0.69, 0.715],
        [0.43, 0.60],
        trim,
    ));
    pieces.push(box_piece(
        cx,
        [0.18, 0.82],
        [0.16, 0.25],
        [0.985, 1.0],
        trim,
    ));
    if cx.has_trim
        && !cx.has(Feature::RearFins)
        && let Some(shell) = pieces.first_mut()
    {
        painted_sides(shell, cx, [0.10, 0.90], [0.10, 0.90], [0.30, 0.37], trim);
    }
    // Wheel outer faces clear the body sides (widest x 0.10 and 0.90).
    pieces.push(axle(
        cx.at([0.09, 0.91], [0.0, 1.0], [0.0, 1.0]),
        0.20,
        cx.wheel(0.16, 0.15, 0.40),
        swatch::TYRE,
        swatch::CHROME,
    ));
    pieces.push(axle(
        cx.at([0.09, 0.91], [0.0, 1.0], [0.0, 1.0]),
        0.80,
        cx.wheel(0.16, 0.15, 0.40),
        swatch::TYRE,
        swatch::CHROME,
    ));
    if cx.has_trim {
        for x in [0.27, 0.73] {
            pieces.push(rod_piece(
                cx,
                [x, 0.43, 0.13],
                [x, 0.49, 0.13],
                0.012,
                6,
                trim.darker(0.12),
            ));
        }
        if !cx.has(Feature::RearFins) {
            pieces.push(box_piece(
                cx,
                [0.18, 0.82],
                [0.47, 0.51],
                [0.08, 0.17],
                trim,
            ));
        }
    } else {
        for x in [0.27, 0.73] {
            pieces.push(rod_piece(
                cx,
                [x, 0.38, 0.10],
                [x, 0.56, 0.06],
                0.014,
                6,
                swatch::BLACK,
            ));
        }
        pieces.push(box_piece(
            cx,
            [0.18, 0.82],
            [0.56, 0.60],
            [0.04, 0.12],
            swatch::BLACK,
        ));
    }
    if cx.has(Feature::RearFins) {
        for (x, mark) in [([0.02, 0.24], [0.08, 0.18]), ([0.76, 0.98], [0.82, 0.92])] {
            let mut fin = body(
                cx.at(x, [0.30, 0.70], [0.0, 0.30]),
                &[
                    Section {
                        at: 0.0,
                        y0: 0.04,
                        belt: 0.26,
                        y1: 0.80,
                        bottom: 0.10,
                        shoulder: 0.55,
                        top: 0.14,
                    },
                    Section {
                        at: 1.0,
                        y0: 0.04,
                        belt: 0.24,
                        y1: 0.52,
                        bottom: 0.10,
                        shoulder: 0.55,
                        top: 0.24,
                    },
                ],
                paint,
            );
            if cx.has_trim {
                // Small muted shoulder marks, centred on the blade and laid on its top.
                let top = rect(mark, [0.04, 0.14]);
                painted(&mut fin, cx, On::Top(0.59), 0.07, &top, trim.darker(0.08));
            }
            pieces.push(fin);
        }
    }
    cx.shine(&mut pieces, &[cx.paint, cx.trim], swatch::GLASS);
    pieces.push(lamps(cx, [0.265, 0.315]));
    pieces
}

/// A low wedge car with a shallow glass canopy.
pub(super) fn supercar(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        body(
            cx.b,
            &[
                Section {
                    at: 0.01,
                    y0: 0.12,
                    belt: 0.24,
                    y1: 0.24,
                    bottom: 0.74,
                    shoulder: 0.78,
                    top: 0.70,
                },
                Section {
                    at: 0.28,
                    y0: 0.12,
                    belt: 0.32,
                    y1: 0.38,
                    bottom: 0.98,
                    shoulder: 1.0,
                    top: 0.92,
                },
                Section {
                    at: 0.78,
                    y0: 0.12,
                    belt: 0.29,
                    y1: 0.32,
                    bottom: 0.94,
                    shoulder: 0.96,
                    top: 0.90,
                },
                Section {
                    at: 0.99,
                    y0: 0.10,
                    belt: 0.20,
                    y1: 0.22,
                    bottom: 0.55,
                    shoulder: 0.62,
                    top: 0.52,
                },
            ],
            cx.paint,
        ),
        tapered_piece(
            cx,
            [0.22, 0.78],
            [0.30, 0.58],
            [0.38, 0.74],
            [0.04, 0.04, 0.20, 0.42],
            swatch::GLASS,
        ),
    ];
    pieces.push(axle(
        cx.b,
        0.22,
        cx.wheel(0.17, 0.15, 0.42),
        swatch::TYRE,
        swatch::CHROME,
    ));
    pieces.push(axle(
        cx.b,
        0.80,
        cx.wheel(0.14, 0.15, 0.42),
        swatch::TYRE,
        swatch::CHROME,
    ));
    for x in [0.25, 0.75] {
        pieces.push(rod_piece(
            cx,
            [x, 0.28, 0.12],
            [x, 0.56, 0.05],
            0.018,
            6,
            swatch::BLACK,
        ));
    }
    pieces.push(box_piece(
        cx,
        [0.12, 0.88],
        [0.56, 0.60],
        [0.02, 0.12],
        swatch::BLACK,
    ));
    cx.shine(&mut pieces, &[cx.paint], swatch::GLASS);
    for x in [[0.235, 0.315], [0.685, 0.765]] {
        pieces.push(night_box_piece(
            cx,
            x,
            [0.145, 0.195],
            [0.98, 1.0],
            swatch::WHITE,
        ));
        pieces.push(box_piece(cx, x, [0.16, 0.22], [0.0, 0.012], swatch::RED));
    }
    pieces
}
