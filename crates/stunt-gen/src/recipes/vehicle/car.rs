//! Passenger and sports-car kinds of the vehicle recipe.

use super::{Cx, Feature, box_piece, lamps, night_box_piece, rod_piece, tapered_piece};
use crate::parts::body::{Section, body, cab};
use crate::parts::paint::Paint;
use crate::parts::wheel::axle;
use crate::prelude::*;
use crate::profile::Profile;
use crate::solid::{Axis, Caps, Solid};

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

    if cx.has(Feature::Checker) {
        let mut checks = Model::new();
        for row in 0..2 {
            for i in 0..8 {
                let z0 = 0.29 + i as f32 * 0.052;
                let ink = if (i + row) % 2 == 0 {
                    swatch::BLACK
                } else {
                    swatch::WHITE
                };
                for x in [[0.0, 0.025], [0.975, 1.0]] {
                    let y0 = 0.34 + row as f32 * 0.048;
                    checks.push(box_piece(cx, x, [y0, y0 + 0.048], [z0, z0 + 0.052], ink));
                }
            }
        }
        pieces.push(checks);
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

/// A flat mark on a car: a convex ring on a frame, laid on the faces within `reach` of it.
pub(super) struct Mark {
    pub(super) frame: FaceFrame,
    pub(super) reach: f32,
    pub(super) ring: Vec<[f32; 2]>,
    pub(super) colour: Colour,
}

/// The sides of the body a mark can lie on.
#[derive(Clone, Copy)]
enum On {
    /// Level, at a height share; the ring is in `(x, z)` shares.
    Top(f32),
    /// Facing `-x` or `+x`, at a width share; the ring is in `(z, y)` shares.
    Left(f32),
    Right(f32),
    /// Facing `+z`, at a length share; the ring is in `(x, y)` shares.
    Front(f32),
}

/// `ring`, in the box's shares, on `on`, reaching `reach` of the box's size across the face.
fn mark(cx: &Cx, on: On, reach: f32, ring: &[[f32; 2]], colour: Colour) -> Mark {
    let [x0, y0, z0] = cx.b.min();
    let [w, h, l] = cx.b.size();
    // Each frame's `u` cross `v` points out of the face.
    let (frame, across, flip) = match on {
        On::Top(y) => (
            FaceFrame {
                o: [x0, y0 + y * h, z0 + l],
                u: [w, 0.0, 0.0],
                v: [0.0, 0.0, -l],
            },
            h,
            [false, true],
        ),
        On::Left(x) => (
            FaceFrame {
                o: [x0 + x * w, y0, z0],
                u: [0.0, 0.0, l],
                v: [0.0, h, 0.0],
            },
            w,
            [false, false],
        ),
        On::Right(x) => (
            FaceFrame {
                o: [x0 + x * w, y0, z0 + l],
                u: [0.0, 0.0, -l],
                v: [0.0, h, 0.0],
            },
            w,
            [true, false],
        ),
        On::Front(z) => (
            FaceFrame {
                o: [x0, y0, z0 + z * l],
                u: [w, 0.0, 0.0],
                v: [0.0, h, 0.0],
            },
            l,
            [false, false],
        ),
    };
    let ring = ring
        .iter()
        .map(|&[s, t]| {
            [
                if flip[0] { 1.0 - s } else { s },
                if flip[1] { 1.0 - t } else { t },
            ]
        })
        .collect();
    Mark {
        frame,
        reach: reach * across,
        ring,
        colour,
    }
}

/// The rectangle from `s` to `s` and `t` to `t`.
fn rect([s0, s1]: [f32; 2], [t0, t1]: [f32; 2]) -> [[f32; 2]; 4] {
    [[s0, t0], [s1, t0], [s1, t1], [s0, t1]]
}

/// An octagon with half sizes `half` about `centre`.
fn roundel([s, t]: [f32; 2], [hs, ht]: [f32; 2]) -> [[f32; 2]; 8] {
    let (a, b) = (0.414, 1.0);
    [
        [a, b],
        [b, a],
        [b, -a],
        [a, -b],
        [-a, -b],
        [-b, -a],
        [-b, a],
        [-a, b],
    ]
    .map(|[u, v]| [s + u * hs, t + v * ht])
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
        cx,
        On::Front(0.985),
        0.003,
        &fascia,
        Paint::Silver.colour(),
    ));
    let grille = rect([0.32, 0.68], [0.36, 0.49]);
    marks.push(mark(cx, On::Front(0.985), 0.003, &grille, swatch::BLACK));
    for y in [0.375, 0.41, 0.445, 0.48] {
        let bar = rect([0.32, 0.68], [y - 0.007, (y + 0.007f32).min(0.49)]);
        marks.push(mark(cx, On::Front(0.985), 0.003, &bar, swatch::GREY));
    }
    // Unequal offset stripes lie on the rear deck, the flat roof and the hood.
    for x in [[0.31, 0.39], [0.52, 0.58]] {
        for (y, reach, z) in [
            (0.52, 0.03, [0.015, 0.13]),
            (0.86, 0.005, [0.26, 0.80]),
            (0.55, 0.02, [0.91, 0.985]),
        ] {
            marks.push(mark(cx, On::Top(y), reach, &rect(x, z), cx.trim));
        }
    }
    for side in [On::Left(0.012), On::Right(0.988)] {
        for y in [[0.365, 0.415], [0.445, 0.465]] {
            let stripe = rect([0.28, 0.72], y);
            marks.push(mark(cx, side, 0.015, &stripe, cx.trim));
        }
        // Blank side roundels keep this a race sedan without adding the game's number.
        let ring = roundel([0.485, 0.44], [0.085, 0.09]);
        marks.push(mark(cx, side, 0.015, &ring, cx.trim));
        let centre = roundel([0.485, 0.44], [0.052, 0.054]);
        marks.push(mark(cx, side, 0.015, &centre, cx.paint));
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

/// A seven-pointed star badge, blue on a gold rim and without lettering, on each front door.
fn patrol_badges(cx: &Cx) -> Vec<Model> {
    let [_, height, _] = cx.b.size();
    let [_, y, z] = cx.pt(0.0, 0.36, 0.595);
    let mut badges = Model::new();
    for (radius, colour, spans) in [
        (
            0.17,
            Paint::Ochre.colour(),
            [[0.004, 0.012], [0.988, 0.996]],
        ),
        (0.13, swatch::DARK_BLUE, [[0.0, 0.008], [0.992, 1.0]]),
    ] {
        let points: Vec<[f32; 2]> = (0..14u8)
            .map(|i| {
                let r = radius * height * if i % 2 == 0 { 1.0 } else { 0.55 };
                let (sin, cos) = (f32::from(i) * std::f32::consts::PI / 7.0).sin_cos();
                [y + r * cos, z + r * sin]
            })
            .collect();
        let Ok(star) = Profile::poly(&points) else {
            continue;
        };
        for [x0, x1] in spans {
            let span = cx.pt(x0, 0.0, 0.0)[0]..cx.pt(x1, 0.0, 0.0)[0];
            if let Ok(solid) = Solid::extrude(&star, Axis::X, span, Caps::Both) {
                badges.add(solid, colour, Look::Flat);
            }
        }
    }
    // Any near-level blue edge would otherwise draw as water.
    badges.ground(GroundKind::Plain, |c| c == swatch::DARK_BLUE.0);
    vec![badges]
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
    let mut pieces = wagon_shell(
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
    );
    pieces.extend([
        body(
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
        ),
        cab(
            cx.at([0.08, 0.92], [0.52, 0.82], [0.66, 0.83]),
            0.25,
            cx.paint,
            swatch::GLASS,
        ),
    ]);
    let wheel = cx.wheel(0.19, 0.15, 0.4);
    for z in [0.20, 0.80] {
        pieces.push(axle(cx.b, z, wheel, swatch::TYRE, swatch::CHROME));
    }
    pieces.push(box_piece(
        cx,
        [0.20, 0.80],
        [0.57, 0.74],
        [0.04, 0.065],
        swatch::GLASS,
    ));
    // Outer faces clear the cabin's slanted shoulder facet (widest x 0.06 and 0.94).
    for x in [[0.053, 0.078], [0.922, 0.947]] {
        // A patrol wagon has one long pane behind its front-door window.
        let panes: &[[f32; 2]] = if cx.is_patrol() {
            &[[0.14, 0.46], [0.50, 0.64]]
        } else {
            &[[0.11, 0.27], [0.30, 0.46], [0.49, 0.64]]
        };
        for &z in panes {
            pieces.push(box_piece(cx, x, [0.56, 0.73], z, swatch::GLASS));
        }
    }
    for x in [[0.105, 0.135], [0.865, 0.895]] {
        // Buried below the roof top (y 0.82), so no rail face shares the roof plane.
        pieces.push(box_piece(cx, x, [0.80, 0.845], [0.12, 0.64], swatch::BLACK));
    }
    cx.shine(&mut pieces, &[cx.paint, cx.trim], swatch::GLASS);
    if cx.is_patrol() {
        pieces.extend(patrol_badges(cx));
    }
    if cx.light_bar {
        pieces.push(roof_light_bar(cx, 0.82, 0.33));
    }
    pieces.push(lamps(cx, [0.30, 0.42]));
    pieces
}

/// A long sedan with a stretched cabin and three side-window bays.
pub(super) fn limo(cx: &Cx) -> Vec<Model> {
    let mut pieces = sedan_shape(cx, true);
    let mut pillars = Vec::new();
    for x in [[0.055, 0.07], [0.93, 0.945]] {
        for z in [[0.35, 0.37], [0.62, 0.66]] {
            pillars.push(box_piece(cx, x, [0.56, 0.74], z, cx.paint));
        }
    }
    cx.shine(&mut pillars, &[cx.paint], swatch::GLASS);
    pieces.extend(pillars);
    pieces.push(box_piece(
        cx,
        [0.32, 0.68],
        [0.31, 0.42],
        [0.985, 1.0],
        cx.paint.darker(0.18),
    ));
    for x in [0.35, 0.41, 0.47, 0.53, 0.59, 0.65] {
        pieces.push(rod_piece(
            cx,
            [x, 0.32, 0.998],
            [x, 0.41, 0.998],
            0.008,
            6,
            swatch::GREY,
        ));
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
        if cx.has(Feature::RearFins) {
            // Small muted shoulder marks replace the broad full-length pink panels.
            let accent = trim.darker(0.08);
            // Centred on each fin blade (centres x 0.13 and 0.87), straddling its top edge.
            for x in [[0.08, 0.18], [0.82, 0.92]] {
                pieces.push(box_piece(cx, x, [0.52, 0.59], [0.04, 0.14], accent));
            }
        } else {
            for x in [[0.08, 0.12], [0.88, 0.92]] {
                pieces.push(box_piece(cx, x, [0.30, 0.37], [0.10, 0.90], trim));
            }
        }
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
        for x in [[0.02, 0.24], [0.76, 0.98]] {
            pieces.push(body(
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
            ));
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
