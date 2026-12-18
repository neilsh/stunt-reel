//! Arcade walls: one comb-profile wall with flat, round or pointed heads over equal bays.

use core::f32::consts::PI;

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::profile::Profile;
use crate::solid::{Caps, Solid};
use crate::space::{Axis, Box3, Detail};

/// The head of an opening.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Head {
    /// A square top at the springing line.
    Flat,
    /// A semicircular head.
    Round,
    /// Two arcs meeting at a shared apex.
    Pointed,
}

/// The layout of an arcade wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arcade {
    /// The number of equal bays; zero makes a plain slab.
    pub openings: u8,
    /// Each opening's width as a share of its bay, from 0.05 to 0.95.
    pub opening_share: f32,
    /// The springing line's height as a share of the wall height, from 0.05 to 0.95.
    pub spring: f32,
    /// The shape above the springing line.
    pub head: Head,
    /// The sill's height as a share of the wall height, at least zero and below `spring`.
    pub sill: f32,
}

/// An arcade wall filling `bounds`, running along `along`, with `spec` openings and `colour`.
///
/// `along` is the horizontal axis the wall runs along, and `Axis::Y` reads as the box's longer
/// horizontal side (`x` on a tie); the wall spans the box's thickness across the other
/// horizontal axis. Openings are centred in equal bays, with jambs from the sill to the
/// springing line and the chosen head above it. A head whose top would come within `0.05` of the
/// wall height lowers its springing line, or gives an empty model when that lowering leaves less
/// than `0.05` of the wall height above the sill. A positive `sill` adds a solid base box below
/// the wall. An empty model is returned for a non-positive wall length, height or thickness.
/// With openings, it is also returned for non-finite shares, an opening share or spring outside
/// `0.05..=0.95`, or a sill below zero or not below `spring`.
/// `openings == 0` returns one slab filling `bounds`.
#[must_use]
pub fn arcade(bounds: Box3, along: Axis, spec: Arcade, detail: Detail, colour: Colour) -> Model {
    let mut empty = Model::new();
    let along_x = match along {
        Axis::X => true,
        Axis::Z => false,
        Axis::Y => bounds.width() >= bounds.length(),
    };
    let ([x0, y0, z0], [x1, y1, z1]) = (bounds.min(), bounds.max());
    let (a0, a1) = if along_x { (x0, x1) } else { (z0, z1) };
    let length = a1 - a0;
    let height = y1 - y0;
    let thickness = if along_x { z1 - z0 } else { x1 - x0 };
    if !(length > 0.0 && height > 0.0 && thickness > 0.0) {
        return empty;
    }
    if spec.openings == 0 {
        empty.add(Solid::box_(bounds), colour, Look::Flat);
        return empty;
    }
    if !spec.opening_share.is_finite()
        || !spec.spring.is_finite()
        || !spec.sill.is_finite()
        || !(0.05..=0.95).contains(&spec.opening_share)
        || !(0.05..=0.95).contains(&spec.spring)
        || spec.sill < 0.0
        || spec.sill >= spec.spring
    {
        return empty;
    }
    let top = y1;
    let sill_y = y0 + spec.sill * height;
    let bay = length / f32::from(spec.openings);
    let width = spec.opening_share * bay;
    let half_width = width / 2.0;
    let head_height = match spec.head {
        Head::Flat => 0.0,
        Head::Round => half_width,
        Head::Pointed => 0.8 * width * pointed_angle().sin(),
    };
    let mut spring_y = y0 + spec.spring * height;
    let ceiling = top - 0.05 * height - head_height;
    if spring_y > ceiling {
        spring_y = ceiling;
        if spring_y - sill_y < 0.05 * height {
            return empty;
        }
    }
    let mut outline: Vec<[f32; 2]> = Vec::new();
    outline.push([a0, sill_y]);
    for k in 0..spec.openings {
        let centre = a0 + (f32::from(k) + 0.5) * bay;
        outline.push([centre - half_width, sill_y]);
        outline.extend(head_points(centre, half_width, spring_y, spec.head, detail));
        outline.push([centre + half_width, sill_y]);
    }
    outline.push([a1, sill_y]);
    outline.push([a1, top]);
    outline.push([a0, top]);

    let profile_points: Vec<[f32; 2]> = if along_x {
        outline
    } else {
        outline.iter().map(|&[a, y]| [y, a]).collect()
    };
    let Ok(profile) = Profile::poly(&profile_points) else {
        return Model::new();
    };
    let (axis, span) = if along_x {
        (Axis::Z, z0..z1)
    } else {
        (Axis::X, x0..x1)
    };
    let Ok(wall) = Solid::extrude(&profile, axis, span, Caps::Both) else {
        return Model::new();
    };
    let mut model = Model::new();
    model.add(wall, colour, Look::Flat);
    if spec.sill > 0.0 {
        let [cx, _, cz] = bounds.center();
        // Pull the base's ends in a hair so its closed faces do not share edge endpoints with
        // the wall's bottom faces, which `is_closed` counts as duplicate directed edges (scaled up far from the origin, where a hair is below `f32` resolution).
        let inset = (length * 1e-6).max(a0.abs().max(a1.abs()) * 8.0 * f32::EPSILON);
        let (width, depth) = if along_x {
            (bounds.width() - 2.0 * inset, bounds.length())
        } else {
            (bounds.width(), bounds.length() - 2.0 * inset)
        };
        let base = Solid::cuboid(width, sill_y - y0, depth).at([cx, y0, cz]);
        model.add(base, colour, Look::Flat);
    }
    model
}

/// The angle of the pointed head's left arc at its apex.
fn pointed_angle() -> f32 {
    (-0.375f32).acos()
}

/// `n` as an `f32` without a lossy cast.
fn count_f32(n: usize) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(0))
}

/// The head's points from the left jamb to the right jamb, both on `spring_y`.
#[must_use]
fn head_points(
    centre: f32,
    half_width: f32,
    spring_y: f32,
    head: Head,
    detail: Detail,
) -> Vec<[f32; 2]> {
    match head {
        Head::Flat => vec![
            [centre - half_width, spring_y],
            [centre + half_width, spring_y],
        ],
        Head::Round => {
            let facets = detail.facets.max(4);
            let chords = if facets.is_multiple_of(2) {
                facets
            } else {
                facets.saturating_add(1)
            };
            let count = count_f32(chords);
            (0..=chords)
                .map(|k| {
                    let angle = PI - PI * count_f32(k) / count;
                    [
                        centre + half_width * angle.cos(),
                        spring_y + half_width * angle.sin(),
                    ]
                })
                .collect()
        }
        Head::Pointed => {
            let chords = (detail.facets / 2).max(2);
            let count = count_f32(chords);
            let theta = pointed_angle();
            let radius = 0.8 * (2.0 * half_width);
            let left_centre = centre - half_width + radius;
            let right_centre = centre + half_width - radius;
            let mut points: Vec<[f32; 2]> = (0..=chords)
                .map(|k| {
                    let angle = PI + (theta - PI) * count_f32(k) / count;
                    [
                        left_centre + radius * angle.cos(),
                        spring_y + radius * angle.sin(),
                    ]
                })
                .collect();
            for k in (0..chords).rev() {
                let angle = PI + (theta - PI) * count_f32(k) / count;
                let mirrored = PI - angle;
                points.push([
                    right_centre + radius * mirrored.cos(),
                    spring_y + radius * mirrored.sin(),
                ]);
            }
            points
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;
    use crate::parts::assert_closed;
    use crate::solid::{cross, dot};

    const STONE: Colour = Colour([150, 145, 130]);

    fn wall() -> Box3 {
        Box3::from_min_max([0.0, 0.0, 0.0], [6.0, 3.0, 1.0]).expect("a valid box")
    }

    fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        let [ax, ay, az] = a;
        let [bx, by, bz] = b;
        [ax - bx, ay - by, az - bz]
    }

    fn ray_triangle(origin: [f32; 3], dir: [f32; 3], triangle: [[f32; 3]; 3]) -> Option<f32> {
        let [a, b, c] = triangle;
        let e1 = sub(b, a);
        let e2 = sub(c, a);
        let p = cross(dir, e2);
        let det = dot(e1, p);
        if det.abs() <= 1e-7 {
            return None;
        }
        let inv = 1.0 / det;
        let tvec = sub(origin, a);
        let u = dot(tvec, p) * inv;
        if !(0.0..=1.0).contains(&u) {
            return None;
        }
        let q = cross(tvec, e1);
        let v = dot(dir, q) * inv;
        if v < 0.0 || u + v > 1.0 {
            return None;
        }
        let t = dot(e2, q) * inv;
        (t > 1e-6).then_some(t)
    }

    fn ray_hits(model: &Model, origin: [f32; 3], dir: [f32; 3]) -> bool {
        let mesh = model.clone().finish_with([1.0; 3], FitMode::Exact);
        mesh.triangles
            .iter()
            .any(|&(corners, _)| ray_triangle(origin, dir, corners).is_some())
    }

    fn cast_across(model: &Model, along_x: bool, a: f32, y: f32) -> bool {
        if along_x {
            ray_hits(model, [a, y, -1.0], [0.0, 0.0, 1.0])
        } else {
            ray_hits(model, [-1.0, y, a], [1.0, 0.0, 0.0])
        }
    }

    fn highest_head_y(model: &Model, along_x: bool, centre: f32, top: f32) -> f32 {
        let mesh = model.clone().finish_with([1.0; 3], FitMode::Exact);
        let mut best = f32::NEG_INFINITY;
        for &(corners, _) in &mesh.triangles {
            for point in corners {
                let [x, y, z] = point;
                let a = if along_x { x } else { z };
                if (a - centre).abs() < 1e-3 && y < top - 1e-4 {
                    best = best.max(y);
                }
            }
        }
        best
    }

    #[test]
    fn heads_are_closed() {
        let bounds = wall();
        for head in [Head::Flat, Head::Round, Head::Pointed] {
            for sill in [0.0, 0.1] {
                for detail in [Detail::from_budget(2000), Detail::from_budget(0)] {
                    let spec = Arcade {
                        openings: 3,
                        opening_share: 0.5,
                        spring: 0.55,
                        head,
                        sill,
                    };
                    let model = arcade(bounds, Axis::X, spec, detail, STONE);
                    assert!(model.tris() > 0, "{head:?} sill {sill}");
                    assert_closed(&model);
                }
            }
        }
    }

    #[test]
    fn openings_are_open() {
        let bounds = wall();
        let detail = Detail::from_budget(2000);
        let (length, height) = (bounds.width(), bounds.height());
        let bay = length / 3.0;
        let spring_y = 0.55 * height;
        let low = 0.05 * height;
        let high = spring_y - 0.05 * height;
        for head in [Head::Flat, Head::Round, Head::Pointed] {
            let spec = Arcade {
                openings: 3,
                opening_share: 0.5,
                spring: 0.55,
                head,
                sill: 0.0,
            };
            let model = arcade(bounds, Axis::X, spec, detail, STONE);
            for k in 0..3u8 {
                let centre = (f32::from(k) + 0.5) * bay;
                for y in [low, high] {
                    assert!(
                        !cast_across(&model, true, centre, y),
                        "{head:?} opening {k} at {y} is open"
                    );
                }
            }
            for k in 0..2u8 {
                let pier = (f32::from(k) + 1.0) * bay;
                for y in [low, high] {
                    assert!(
                        cast_across(&model, true, pier, y),
                        "{head:?} pier {k} at {y} is solid"
                    );
                }
            }
        }
    }

    #[test]
    fn pointed_head_is_taller_than_round_for_the_same_width() {
        let bounds = wall();
        let detail = Detail::from_budget(2000);
        let base = Arcade {
            openings: 3,
            opening_share: 0.5,
            spring: 0.55,
            head: Head::Round,
            sill: 0.0,
        };
        let round = arcade(bounds, Axis::X, base, detail, STONE);
        let pointed = arcade(
            bounds,
            Axis::X,
            Arcade {
                head: Head::Pointed,
                ..base
            },
            detail,
            STONE,
        );
        let centre = 0.5 * bounds.width() / 3.0;
        let top = bounds.max()[1];
        let round_y = highest_head_y(&round, true, centre, top);
        let pointed_y = highest_head_y(&pointed, true, centre, top);
        assert!(pointed_y > round_y, "pointed {pointed_y} > round {round_y}");
        let width = base.opening_share * bounds.width() / 3.0;
        let expected = 0.55 * bounds.height() + 0.8 * width * pointed_angle().sin();
        assert!(
            (pointed_y - expected).abs() < 1e-3,
            "apex {pointed_y} vs {expected}"
        );
    }

    #[test]
    fn a_high_head_is_lowered_to_fit() {
        let bounds = wall();
        let detail = Detail::from_budget(2000);
        let top = bounds.max()[1];
        let height = bounds.height();
        let high = Arcade {
            openings: 3,
            opening_share: 0.5,
            spring: 0.95,
            head: Head::Round,
            sill: 0.0,
        };
        let model = arcade(bounds, Axis::X, high, detail, STONE);
        assert!(model.tris() > 0, "the lowered head still fits");
        let centre = 0.5 * bounds.width() / 3.0;
        let head_y = highest_head_y(&model, true, centre, top);
        assert!(
            head_y <= top - 0.05 * height + 1e-4,
            "head top {head_y} clears {}",
            top - 0.05 * height
        );
        let crowded = Arcade { sill: 0.9, ..high };
        assert_eq!(
            arcade(bounds, Axis::X, crowded, detail, STONE).tris(),
            0,
            "no room above sill leaves nothing"
        );
    }

    #[test]
    fn along_z_turns_the_wall() {
        let bounds = Box3::from_min_max([0.0, 0.0, 0.0], [1.0, 3.0, 6.0]).expect("a valid box");
        let detail = Detail::from_budget(2000);
        let (length, height) = (bounds.length(), bounds.height());
        let bay = length / 3.0;
        let spring_y = 0.55 * height;
        let low = 0.05 * height;
        let high = spring_y - 0.05 * height;
        for head in [Head::Flat, Head::Round, Head::Pointed] {
            let spec = Arcade {
                openings: 3,
                opening_share: 0.5,
                spring: 0.55,
                head,
                sill: 0.0,
            };
            let model = arcade(bounds, Axis::Z, spec, detail, STONE);
            for k in 0..3u8 {
                let centre = (f32::from(k) + 0.5) * bay;
                for y in [low, high] {
                    assert!(
                        !cast_across(&model, false, centre, y),
                        "{head:?} opening {k} at {y} is open along z"
                    );
                }
            }
            for k in 0..2u8 {
                let pier = (f32::from(k) + 1.0) * bay;
                for y in [low, high] {
                    assert!(
                        cast_across(&model, false, pier, y),
                        "{head:?} pier {k} at {y} is solid along z"
                    );
                }
            }
        }
    }

    #[test]
    fn no_openings_is_a_slab() {
        let bounds = Box3::from_min_max([1.0, 2.0, 3.0], [7.0, 5.0, 5.0]).expect("a valid box");
        let spec = Arcade {
            openings: 0,
            opening_share: 0.5,
            spring: 0.55,
            head: Head::Pointed,
            sill: 0.1,
        };
        let model = arcade(bounds, Axis::X, spec, Detail::from_budget(0), STONE);
        assert_eq!(model.tris(), 12);
        assert_eq!(model.bounds(), Some(bounds));
    }

    #[test]
    fn bad_specs_are_empty() {
        let bounds = wall();
        let detail = Detail::from_budget(0);
        let good = Arcade {
            openings: 3,
            opening_share: 0.5,
            spring: 0.55,
            head: Head::Round,
            sill: 0.0,
        };
        let cases = [
            Arcade {
                opening_share: f32::NAN,
                ..good
            },
            Arcade {
                opening_share: 0.01,
                ..good
            },
            Arcade {
                opening_share: 0.99,
                ..good
            },
            Arcade {
                spring: 0.01,
                ..good
            },
            Arcade {
                spring: 0.99,
                ..good
            },
            Arcade {
                spring: f32::NAN,
                ..good
            },
            Arcade {
                sill: f32::NAN,
                ..good
            },
            Arcade { sill: -0.1, ..good },
            Arcade { sill: 0.6, ..good },
        ];
        for (index, spec) in cases.into_iter().enumerate() {
            assert_eq!(
                arcade(bounds, Axis::X, spec, detail, STONE).tris(),
                0,
                "bad spec {index}"
            );
        }
        let flat = Box3::from_min_max([0.0, 0.0, 0.0], [6.0, 3.0, 0.0]).expect("a valid box");
        assert_eq!(
            arcade(flat, Axis::X, good, detail, STONE).tris(),
            0,
            "zero thickness is empty"
        );
    }

    #[test]
    fn a_sill_wall_stays_closed_far_from_the_origin() {
        let spec = Arcade {
            openings: 3,
            opening_share: 0.5,
            spring: 0.55,
            head: Head::Round,
            sill: 0.1,
        };
        for (min, max) in [
            ([1000.0, 0.0, 0.0], [1006.0, 3.0, 1.0]),
            ([0.0, 0.0, 200.0], [1.0, 3.0, 202.0]),
        ] {
            let bounds = Box3::from_min_max(min, max).expect("a valid box");
            for along in [Axis::X, Axis::Z] {
                let model = arcade(bounds, along, spec, Detail::from_budget(2000), STONE);
                assert!(model.tris() > 0);
                assert_closed(&model);
            }
        }
    }

    #[test]
    fn bounds_fill_the_box() {
        let bounds = Box3::from_min_max([1.0, 2.0, 3.0], [7.0, 5.0, 5.0]).expect("a valid box");
        for head in [Head::Flat, Head::Round, Head::Pointed] {
            let spec = Arcade {
                openings: 3,
                opening_share: 0.5,
                spring: 0.55,
                head,
                sill: 0.1,
            };
            let model = arcade(bounds, Axis::X, spec, Detail::from_budget(1000), STONE);
            let got = model.bounds().expect("an arcade has geometry");
            for (g, w) in got.min().iter().zip(bounds.min().iter()) {
                assert!((g - w).abs() < 1e-5, "{head:?} min {g} vs {w}");
            }
            for (g, w) in got.max().iter().zip(bounds.max().iter()) {
                assert!((g - w).abs() < 1e-5, "{head:?} max {g} vs {w}");
            }
        }
    }
}
