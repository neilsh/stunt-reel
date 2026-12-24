//! Paint on a flat face, split into coloured rectangles.
//!
//! Window strips, panes, stripes, checks, a door or a sign tile the face with no rectangle laid
//! over another, so nothing fights for depth. Each face is two triangles per run of one colour.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::solid::{Face as Tri, Solid};
use crate::space::FaceFrame;
use stunt_core::contracts::WindowMode;

/// A flat face, [`FaceFrame`]: the points `o + s * u + t * v` for `s` and `t` in `0..=1`, seen
/// from the side `u x v` points to.
pub type Face = FaceFrame;

/// A rectangle `[s0, t0, s1, t1]` of a face, its colour and the windows the modern look draws
/// there; a `None` colour leaves it unpainted for another part (an emblem) to fill.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch {
    /// The rectangle, in face fractions.
    pub rect: [f32; 4],
    /// Its colour, or `None` for a hole.
    pub ink: Option<Colour>,
    /// The windows drawn on it ([`Look::Windows`]).
    pub window: WindowMode,
}

impl Patch {
    /// A patch of `ink` over `rect`.
    #[must_use]
    pub const fn new(rect: [f32; 4], ink: Colour) -> Self {
        Self {
            rect,
            ink: Some(ink),
            window: WindowMode::None,
        }
    }

    /// The patch with the modern look drawing `window` on it.
    #[must_use]
    pub const fn with_window(mut self, window: WindowMode) -> Self {
        self.window = window;
        self
    }
}

/// A run of a row of paint: from `s0` to `s1` in one ink, with its windows.
struct Span {
    s0: f32,
    s1: f32,
    ink: Option<Colour>,
    window: WindowMode,
}

/// A row of paint from `t0` to `t1`.
struct Row {
    t0: f32,
    t1: f32,
    spans: Vec<Span>,
}

/// A rectangle of a face, its ink (`None` for a hole) and its windows.
pub type Run = ([f32; 4], Option<Colour>, WindowMode);

/// The runs a face paints in.
///
/// The face in `base` with `patches` laid on in order (a later one over an earlier), split into
/// rows and merged into the fewest runs a row allows, and equal rows merged. Runs merge by ink
/// alone, so a mark never costs a triangle: a merged run draws the windows of any part of it,
/// a pane before a grid.
#[must_use]
pub fn runs(base: Colour, patches: &[Patch]) -> Vec<Run> {
    let clip = |x: f32| x.clamp(0.0, 1.0);
    let mut ss = vec![0.0, 1.0];
    let mut ts = vec![0.0, 1.0];
    for p in patches {
        let [s0, t0, s1, t1] = p.rect.map(clip);
        ss.extend([s0, s1]);
        ts.extend([t0, t1]);
    }
    for v in [&mut ss, &mut ts] {
        v.sort_by(f32::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 1e-5);
    }
    let ink_at = |s: f32, t: f32| {
        patches
            .iter()
            .rev()
            .find(|p| {
                let [s0, t0, s1, t1] = p.rect.map(clip);
                s > s0 && s < s1 && t > t0 && t < t1
            })
            .map_or((Some(base), WindowMode::None), |p| (p.ink, p.window))
    };
    let mut rows: Vec<Row> = Vec::new();
    for tw in ts.windows(2) {
        let &[t0, t1] = tw else { continue };
        let tm = f32::midpoint(t0, t1);
        let mut row: Vec<Span> = Vec::new();
        for sw in ss.windows(2) {
            let &[s0, s1] = sw else { continue };
            let (ink, window) = ink_at(f32::midpoint(s0, s1), tm);
            match row.last_mut() {
                Some(last) if last.ink == ink => {
                    last.s1 = s1;
                    last.window = stronger(last.window, window);
                }
                _ => row.push(Span {
                    s0,
                    s1,
                    ink,
                    window,
                }),
            }
        }
        match rows.last_mut() {
            Some(last) if same_paint(&last.spans, &row) => {
                last.t1 = t1;
                for (span, new) in last.spans.iter_mut().zip(&row) {
                    span.window = stronger(span.window, new.window);
                }
            }
            _ => rows.push(Row { t0, t1, spans: row }),
        }
    }
    rows.into_iter()
        .flat_map(|Row { t0, t1, spans }| {
            spans
                .into_iter()
                .map(move |span| ([span.s0, t0, span.s1, t1], span.ink, span.window))
        })
        .collect()
}

/// Whether two rows paint the same inks over the same spans.
fn same_paint(a: &[Span], b: &[Span]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(a, b)| (a.s0, a.s1, a.ink) == (b.s0, b.s1, b.ink))
}

/// The windows of a run holding both `a` and `b`: a pane before a grid before none.
fn stronger(a: WindowMode, b: WindowMode) -> WindowMode {
    match (a, b) {
        (WindowMode::Glass, _) | (_, WindowMode::Glass) => WindowMode::Glass,
        (WindowMode::Grid, _) | (_, WindowMode::Grid) => WindowMode::Grid,
        _ => WindowMode::None,
    }
}

/// The triangles [`paint`] draws `patches` in: two per run that is not a hole.
#[must_use]
pub fn cost(base: Colour, patches: &[Patch]) -> u32 {
    let n = runs(base, patches).iter().filter(|r| r.1.is_some()).count();
    u32::try_from(2 * n).unwrap_or(u32::MAX)
}

/// `face` painted `base` with `patches` laid on: a model with one part per colour and windows.
#[must_use]
pub fn paint(face: &Face, base: Colour, patches: &[Patch]) -> Model {
    let mut parts: Vec<(Solid, Colour, WindowMode)> = Vec::new();
    for (rect, ink, window) in runs(base, patches) {
        let Some(ink) = ink else { continue };
        let quad = rect_solid(&face.sub(rect));
        match parts.iter_mut().find(|(_, c, w)| *c == ink && *w == window) {
            Some((s, _, _)) => s.append(quad),
            None => parts.push((quad, ink, window)),
        }
    }
    let mut model = Model::new();
    for (solid, colour, window) in parts {
        let look = match window {
            WindowMode::None => Look::Flat,
            _ => Look::Windows(window),
        };
        model.add(solid, colour, look);
    }
    model
}

/// The face as two triangles facing its normal.
#[must_use]
pub fn rect_solid(face: &Face) -> Solid {
    let verts = vec![
        face.point_at(0.0, 0.0),
        face.point_at(1.0, 0.0),
        face.point_at(1.0, 1.0),
        face.point_at(0.0, 1.0),
    ];
    Solid {
        verts,
        faces: vec![
            Tri {
                v: [0, 1, 2],
                smooth: false,
            },
            Tri {
                v: [0, 2, 3],
                smooth: false,
            },
        ],
    }
}

/// `n` stripes across `s` (or up `t` when `up`) cycling through `colours`, each full width.
#[must_use]
pub fn stripes(colours: &[Colour], n: u8, up: bool) -> Vec<Patch> {
    let n = n.max(1);
    (0..n)
        .filter_map(|k| {
            let ink = *colours.get(usize::from(k) % colours.len().max(1))?;
            let (a, b) = (f32::from(k) / f32::from(n), f32::from(k + 1) / f32::from(n));
            let rect = if up {
                [0.0, a, 1.0, b]
            } else {
                [a, 0.0, b, 1.0]
            };
            Some(Patch::new(rect, ink))
        })
        .collect()
}

/// An `ns` by `nt` chequer of `colours`, the first colour at the corner.
#[must_use]
pub fn checks(colours: &[Colour], ns: u8, nt: u8) -> Vec<Patch> {
    let (ns, nt) = (ns.max(1), nt.max(1));
    let mut out = Vec::new();
    for i in 0..ns {
        for j in 0..nt {
            let Some(&ink) = colours.get(usize::from(i + j) % colours.len().max(1)) else {
                continue;
            };
            out.push(Patch::new(
                [
                    f32::from(i) / f32::from(ns),
                    f32::from(j) / f32::from(nt),
                    f32::from(i + 1) / f32::from(ns),
                    f32::from(j + 1) / f32::from(nt),
                ],
                ink,
            ));
        }
    }
    out
}

/// Window strips on a wall of `storeys` storeys.
///
/// In each storey a band from its sill to its head, split into `panes` windows with gaps, or one
/// strip when `panes` is 0; the wall's ends keep `margin` of its width bare.
#[must_use]
pub fn windows(ink: Colour, storeys: u8, panes: u8, margin: f32) -> Vec<Patch> {
    const SILL: f32 = 0.38;
    const HEAD: f32 = 0.78;
    const GAP: f32 = 0.3;
    let mut out = Vec::new();
    let span = 1.0 - 2.0 * margin;
    for k in 0..storeys {
        let base = f32::from(k) / f32::from(storeys);
        let tall = 1.0 / f32::from(storeys);
        let (t0, t1) = (base + SILL * tall, base + HEAD * tall);
        if panes == 0 {
            out.push(Patch::new([margin, t0, 1.0 - margin, t1], ink));
            continue;
        }
        let pitch = span / f32::from(panes);
        for p in 0..panes {
            let s0 = margin + pitch * (f32::from(p) + GAP / 2.0);
            out.push(Patch::new([s0, t0, s0 + pitch * (1.0 - GAP), t1], ink));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;

    const W: Colour = Colour([200, 200, 200]);
    const K: Colour = Colour([40, 40, 60]);

    #[test]
    fn a_bare_face_is_one_run() {
        assert_eq!(
            runs(W, &[]),
            vec![([0.0, 0.0, 1.0, 1.0], Some(W), WindowMode::None)]
        );
        assert_eq!(cost(W, &[]), 2);
    }

    #[test]
    fn a_strip_costs_three_runs_and_equal_rows_merge() {
        let strip = [Patch::new([0.0, 0.4, 1.0, 0.6], K)];
        assert_eq!(cost(W, &strip), 6, "below, strip, above");
        let two = [
            Patch::new([0.1, 0.4, 0.3, 0.6], K),
            Patch::new([0.1, 0.6, 0.3, 0.8], K),
        ];
        assert_eq!(runs(W, &two).len(), 5, "the two windows' rows merge");
    }

    #[test]
    fn paint_covers_the_face_once_and_faces_its_normal() {
        let face = Face {
            o: [0.0, 0.0, 0.0],
            u: [2.0, 0.0, 0.0],
            v: [0.0, 3.0, 0.0],
        };
        let model = paint(&face, W, &windows(K, 2, 3, 0.1));
        let mesh = model.finish_with([1.0; 3], FitMode::Exact);
        let area: f32 = mesh
            .triangles
            .iter()
            .map(|(corners, _)| {
                let n = crate::solid::facet(*corners);
                assert!(n[2] > 0.0, "faces +z");
                n[2] / 2.0
            })
            .sum();
        assert!((area - 6.0).abs() < 1e-4, "area {area}");
    }

    #[test]
    fn window_marks_cost_no_triangles() {
        let door = Patch::new([0.0, 0.0, 0.5, 0.4], K);
        let pane = Patch::new([0.0, 0.4, 0.5, 0.6], K).with_window(WindowMode::Glass);
        let plain = [door, Patch::new([0.0, 0.4, 0.5, 0.6], K)];
        assert_eq!(cost(W, &[door, pane]), cost(W, &plain));
        let marked: Vec<WindowMode> = runs(W, &[door, pane])
            .into_iter()
            .filter(|r| r.1 == Some(K))
            .map(|r| r.2)
            .collect();
        assert_eq!(marked, [WindowMode::Glass], "one run, a pane");
        // A grid under the whole face shows wherever no patch lies over it.
        let whole = Patch::new([0.0, 0.0, 1.0, 1.0], W).with_window(WindowMode::Grid);
        let windows: Vec<_> = runs(W, &[whole, door])
            .into_iter()
            .map(|r| (r.1, r.2))
            .collect();
        assert!(windows.contains(&(Some(W), WindowMode::Grid)));
        assert!(windows.contains(&(Some(K), WindowMode::None)));
    }

    #[test]
    fn a_hole_is_left_unpainted() {
        let hole = [Patch {
            rect: [0.25, 0.25, 0.75, 0.75],
            ink: None,
            window: WindowMode::None,
        }];
        assert_eq!(cost(W, &hole), 2 * 4);
    }

    #[test]
    fn stripes_and_checks_cycle_their_colours() {
        assert_eq!(stripes(&[W, K], 4, true).len(), 4);
        assert_eq!(cost(W, &stripes(&[W, K], 4, false)), 8);
        assert_eq!(cost(W, &checks(&[W, K], 3, 3)), 18);
    }
}
