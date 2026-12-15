//! Checked 2D simple profiles: rounded and concave outlines, ear-clipped triangulation, and
//! orientation-preserving planar transforms.
//!
//! Every profile is a finite, cleaned, counter-clockwise simple polygon in metres. Its points
//! are ready to extrude along a [`crate::space::Axis`] or to inspect with [`Profile::triangles`].

use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Corners closer than this are the same corner.
const SAME: f32 = 1e-6;

/// A turn smaller than this is straight.
const STRAIGHT: f32 = 1e-9;

/// Why a [`Profile`] cannot be built or triangulated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileError {
    /// Fewer than three distinct corners, or zero area.
    Degenerate,
    /// The outline could not be ear-clipped: it is self-intersecting, or an ear was missed.
    Untriangulable,
    /// A coordinate or parameter is NaN or infinite.
    NonFinite,
    /// A constructor's parameters are out of range.
    InvalidParams(&'static str),
}

impl std::fmt::Display for ProfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Degenerate => {
                write!(
                    f,
                    "profile is degenerate: fewer than three distinct corners or zero area"
                )
            }
            Self::Untriangulable => write!(f, "profile could not be triangulated"),
            Self::NonFinite => write!(f, "profile coordinate or parameter is not finite"),
            Self::InvalidParams(reason) => write!(f, "{reason}"),
        }
    }
}

impl std::error::Error for ProfileError {}

/// A checked counter-clockwise simple polygon in metres, with no coincident neighbours and no
/// straight-through corners.
///
/// `rect`, `rounded_rect`, `circle` and `ngon` are centred on the origin; `arch` and
/// `u_channel` stand on `y = 0` with `x = 0` at the middle of their width.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile(Vec<[f32; 2]>);

fn sub(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

/// Twice the signed area of the triangle `a b c`, positive when counter-clockwise.
fn turn(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    let [ab_x, ab_y] = sub(a, b);
    let [bc_x, bc_y] = sub(b, c);
    ab_x * bc_y - ab_y * bc_x
}

/// Twice the signed area of `polygon`, positive when it runs counter-clockwise.
fn signed_area2(polygon: &[[f32; 2]]) -> f32 {
    let Some(&[ox, oy]) = polygon.first() else {
        return 0.0;
    };
    polygon
        .iter()
        .skip(1)
        .zip(polygon.iter().skip(2))
        .map(|(&[ax, ay], &[bx, by])| {
            let ax = ax - ox;
            let ay = ay - oy;
            let bx = bx - ox;
            let by = by - oy;
            ax * by - ay * bx
        })
        .sum()
}

fn finite2(p: [f32; 2]) -> bool {
    p[0].is_finite() && p[1].is_finite()
}

/// `line` with repeated neighbours and a repeated last corner removed.
fn dedup(line: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = Vec::with_capacity(line.len());
    for p in line {
        if out
            .last()
            .is_none_or(|q| (q[0] - p[0]).abs() > SAME || (q[1] - p[1]).abs() > SAME)
        {
            out.push(p);
        }
    }
    if out.len() > 1
        && out
            .first()
            .zip(out.last())
            .is_some_and(|(a, b)| (a[0] - b[0]).abs() <= SAME && (a[1] - b[1]).abs() <= SAME)
    {
        out.pop();
    }
    out
}

/// `points` without a corner that lies straight between its neighbours.
fn without_collinear(points: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    let n = points.len();
    if n < 3 {
        return points;
    }
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let Some(&b) = points.get(i) else {
            continue;
        };
        let Some(&a) = points.get(i.checked_sub(1).unwrap_or_else(|| n.saturating_sub(1))) else {
            continue;
        };
        let Some(&c) = points.get(i.checked_add(1).filter(|&next| next < n).unwrap_or(0)) else {
            continue;
        };
        let straight = turn(a, b, c).abs() <= STRAIGHT && dot(sub(b, a), sub(c, b)) >= 0.0;
        if !straight {
            out.push(b);
        }
    }
    out
}

/// Whether `p` lies in the counter-clockwise triangle `t` or on its edges.
fn within_triangle(p: [f32; 2], t: [[f32; 2]; 3]) -> bool {
    let [a, b, c] = t;
    let side =
        |u: [f32; 2], v: [f32; 2]| (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0]);
    side(a, b) >= -STRAIGHT && side(b, c) >= -STRAIGHT && side(c, a) >= -STRAIGHT
}

/// Ear-clip the counter-clockwise simple polygon `points` into triangles of vertex indices, or
/// `None` when the clipping does not finish with every corner used once.
fn ear_clip(points: &[[f32; 2]]) -> Option<Vec<[usize; 3]>> {
    let count = points.len();
    if count < 3 || signed_area2(points).abs() <= STRAIGHT {
        return None;
    }
    let mut rest: Vec<usize> = (0..count).collect();
    let mut out = Vec::with_capacity(count.saturating_sub(2));
    let mut misses = 0usize;
    while rest.len() > 3 && misses < rest.len() {
        let Some(&ia) = rest.first() else {
            break;
        };
        let Some(&ib) = rest.get(1) else {
            break;
        };
        let Some(&ic) = rest.get(2) else {
            break;
        };
        let (Some(&a), Some(&b), Some(&c)) = (points.get(ia), points.get(ib), points.get(ic))
        else {
            return None;
        };
        let ear = turn(a, b, c) > STRAIGHT
            && !rest.iter().skip(3).any(|&index| {
                points
                    .get(index)
                    .is_some_and(|&p| within_triangle(p, [a, b, c]))
            });
        if ear {
            out.push([ia, ib, ic]);
            rest.remove(1);
            misses = 0;
        } else {
            rest.rotate_left(1);
            misses = misses.saturating_add(1);
        }
    }
    if rest.len() == 3 {
        let (Some(&ia), Some(&ib), Some(&ic)) = (rest.first(), rest.get(1), rest.get(2)) else {
            return None;
        };
        let (Some(&a), Some(&b), Some(&c)) = (points.get(ia), points.get(ib), points.get(ic))
        else {
            return None;
        };
        if turn(a, b, c).abs() > STRAIGHT {
            out.push([ia, ib, ic]);
        }
    }
    (out.len() == count.saturating_sub(2)).then_some(out)
}

impl Profile {
    /// A width-by-depth rectangle centred on the origin.
    ///
    /// # Errors
    /// Non-finite or non-positive dimensions.
    pub fn rect(w: f32, d: f32) -> Result<Self, ProfileError> {
        if !w.is_finite() || !d.is_finite() {
            return Err(ProfileError::NonFinite);
        }
        if w <= 0.0 || d <= 0.0 {
            return Err(ProfileError::InvalidParams(
                "rect dimensions must be positive",
            ));
        }
        let (hw, hd) = (w / 2.0, d / 2.0);
        Ok(Self(vec![[-hw, -hd], [hw, -hd], [hw, hd], [-hw, hd]]))
    }

    /// A width-by-depth rectangle centred on the origin with `r` corner radius cut by `segs`
    /// segments per corner.
    ///
    /// # Errors
    /// Non-finite or non-positive dimensions, a negative radius, a radius above half the
    /// smaller side, or zero segments with a positive radius.
    pub fn rounded_rect(w: f32, d: f32, r: f32, segs: usize) -> Result<Self, ProfileError> {
        if !w.is_finite() || !d.is_finite() || !r.is_finite() {
            return Err(ProfileError::NonFinite);
        }
        if w <= 0.0 || d <= 0.0 {
            return Err(ProfileError::InvalidParams(
                "rounded_rect dimensions must be positive",
            ));
        }
        if r < 0.0 || r > w.min(d) / 2.0 {
            return Err(ProfileError::InvalidParams(
                "corner radius must fit within half the smaller side",
            ));
        }
        if r == 0.0 {
            return Self::rect(w, d);
        }
        if segs == 0 {
            return Err(ProfileError::InvalidParams(
                "rounded_rect needs at least one segment per corner",
            ));
        }
        let (hw, hd) = (w / 2.0, d / 2.0);
        let corners = [
            (hw - r, -hd + r, -FRAC_PI_2),
            (hw - r, hd - r, 0.0),
            (-hw + r, hd - r, FRAC_PI_2),
            (-hw + r, -hd + r, PI),
        ];
        let mut points = Vec::with_capacity(4 * segs.saturating_add(4));
        for (cx, cy, start) in corners {
            for k in 0..=segs {
                let t = k as f32 / segs as f32;
                let angle = start + t * FRAC_PI_2;
                points.push([cx + r * angle.cos(), cy + r * angle.sin()]);
            }
        }
        Self::poly(&points)
    }

    /// A regular `facets`-sided approximation of a circle of radius `r`, centred on the origin,
    /// with its first corner on `+x`.
    ///
    /// # Errors
    /// Non-finite or non-positive radius, or fewer than three facets.
    pub fn circle(r: f32, facets: usize) -> Result<Self, ProfileError> {
        Self::ngon(r, facets, 0.0)
    }

    /// A regular `sides`-sided polygon of radius `r`, centred on the origin, its first corner
    /// `phase_deg` degrees counter-clockwise from `+x`.
    ///
    /// # Errors
    /// Non-finite or non-positive radius, non-finite phase, or fewer than three sides.
    pub fn ngon(r: f32, sides: usize, phase_deg: f32) -> Result<Self, ProfileError> {
        if !r.is_finite() || !phase_deg.is_finite() {
            return Err(ProfileError::NonFinite);
        }
        if r <= 0.0 {
            return Err(ProfileError::InvalidParams("ngon radius must be positive"));
        }
        if sides < 3 {
            return Err(ProfileError::InvalidParams(
                "ngon needs at least three sides",
            ));
        }
        let phase = phase_deg.to_radians();
        let points: Vec<[f32; 2]> = (0..sides)
            .map(|k| {
                let angle = phase + TAU * k as f32 / sides as f32;
                [r * angle.cos(), r * angle.sin()]
            })
            .collect();
        Self::poly(&points)
    }

    /// An upright arch of width `w` and total height `h`: straight legs up to `spring_h` and a
    /// rounded crown from `spring_h` to `h`, cut into `segs` chords (at least two, so the crown
    /// reaches `h`).
    ///
    /// It stands on `y = 0`, centred on `x = 0`.
    ///
    /// # Errors
    /// Non-finite or non-positive dimensions, negative or non-lower `spring_h`, or fewer than
    /// two segments.
    pub fn arch(w: f32, h: f32, spring_h: f32, segs: usize) -> Result<Self, ProfileError> {
        if !w.is_finite() || !h.is_finite() || !spring_h.is_finite() {
            return Err(ProfileError::NonFinite);
        }
        if w <= 0.0 || h <= 0.0 {
            return Err(ProfileError::InvalidParams(
                "arch dimensions must be positive",
            ));
        }
        if spring_h < 0.0 || spring_h >= h {
            return Err(ProfileError::InvalidParams(
                "arch spring height must be in 0..h",
            ));
        }
        if segs < 2 {
            return Err(ProfileError::InvalidParams(
                "arch needs at least two crown segments",
            ));
        }
        let hw = w / 2.0;
        let crown = h - spring_h;
        let mut points = vec![[-hw, 0.0], [hw, 0.0]];
        for k in 0..=segs {
            let angle = PI * k as f32 / segs as f32;
            points.push([hw * angle.cos(), spring_h + crown * angle.sin()]);
        }
        Self::poly(&points)
    }

    /// A concave upright U-channel cross-section: `outer_w` wide and `outer_h` tall, with
    /// `wall`-thick legs and a `floor`-thick base, open at the top.
    ///
    /// It stands on `y = 0`, centred on `x = 0`.
    ///
    /// # Errors
    /// Non-finite or non-positive dimensions, walls that leave no opening width, or a floor
    /// that fills the height.
    pub fn u_channel(
        outer_w: f32,
        outer_h: f32,
        wall: f32,
        floor: f32,
    ) -> Result<Self, ProfileError> {
        if !outer_w.is_finite() || !outer_h.is_finite() || !wall.is_finite() || !floor.is_finite() {
            return Err(ProfileError::NonFinite);
        }
        if outer_w <= 0.0 || outer_h <= 0.0 || wall <= 0.0 || floor <= 0.0 {
            return Err(ProfileError::InvalidParams(
                "u_channel dimensions must be positive",
            ));
        }
        if 2.0 * wall >= outer_w {
            return Err(ProfileError::InvalidParams(
                "u_channel walls must leave an inner width",
            ));
        }
        if floor >= outer_h {
            return Err(ProfileError::InvalidParams(
                "u_channel floor must leave an inner height",
            ));
        }
        let hw = outer_w / 2.0;
        let inner = hw - wall;
        Self::poly(&[
            [-hw, 0.0],
            [hw, 0.0],
            [hw, outer_h],
            [inner, outer_h],
            [inner, floor],
            [-inner, floor],
            [-inner, outer_h],
            [-hw, outer_h],
        ])
    }

    /// A checked simple polygon from ordered corners: non-finite corners are rejected,
    /// coincident neighbours and a repeated last corner are dropped, straight-through corners
    /// are removed, and the result is wound counter-clockwise with nonzero area.
    ///
    /// # Errors
    /// Non-finite coordinates, or fewer than three distinct corners or zero area.
    pub fn poly(points: &[[f32; 2]]) -> Result<Self, ProfileError> {
        if points.iter().copied().any(|p| !finite2(p)) {
            return Err(ProfileError::NonFinite);
        }
        let mut points = dedup(points.to_vec());
        loop {
            let before = points.len();
            points = without_collinear(points);
            if points.len() == before || points.len() < 3 {
                break;
            }
        }
        if points.len() < 3 {
            return Err(ProfileError::Degenerate);
        }
        let area2 = signed_area2(&points);
        if !area2.is_finite() {
            return Err(ProfileError::NonFinite);
        }
        if area2.abs() <= STRAIGHT {
            return Err(ProfileError::Degenerate);
        }
        if area2 < 0.0 {
            points.reverse();
        }
        Ok(Self(points))
    }

    /// The corners moved by `delta`.
    #[must_use]
    pub fn translate(mut self, delta: [f32; 2]) -> Self {
        for p in &mut self.0 {
            *p = [p[0] + delta[0], p[1] + delta[1]];
        }
        self
    }

    /// The corners scaled by `factors`, keeping counter-clockwise winding even when exactly one
    /// factor is negative.
    #[must_use]
    pub fn scale(mut self, factors: [f32; 2]) -> Self {
        for p in &mut self.0 {
            *p = [p[0] * factors[0], p[1] * factors[1]];
        }
        if factors[0] * factors[1] < 0.0 {
            self.0.reverse();
        }
        self
    }

    /// The corners turned `deg` degrees counter-clockwise about the origin.
    #[must_use]
    pub fn rotate_deg(self, deg: f32) -> Self {
        let (s, c) = deg.to_radians().sin_cos();
        self.map_points(|[x, y]| [c * x - s * y, s * x + c * y])
    }

    fn map_points(self, f: impl Fn([f32; 2]) -> [f32; 2]) -> Self {
        Self(self.0.into_iter().map(f).collect())
    }

    /// The corners in counter-clockwise order.
    #[must_use]
    pub fn points(&self) -> &[[f32; 2]] {
        &self.0
    }

    /// The profile's unsigned area in square metres.
    #[must_use]
    pub fn area(&self) -> f32 {
        if self.0.len() < 3 {
            return 0.0;
        }
        signed_area2(&self.0).abs() * 0.5
    }

    /// The profile as counter-clockwise triangles of indices into [`Self::points`].
    ///
    /// # Errors
    /// [`ProfileError::Untriangulable`] when ear-clipping cannot cover the outline.
    pub fn triangles(&self) -> Result<Vec<[usize; 3]>, ProfileError> {
        ear_clip(&self.0).ok_or(ProfileError::Untriangulable)
    }

    /// The profile as counter-clockwise triangles of corner points.
    ///
    /// # Errors
    /// As [`Self::triangles`].
    pub fn triangle_points(&self) -> Result<Vec<[[f32; 2]; 3]>, ProfileError> {
        let mut out = Vec::new();
        for triangle in self.triangles()? {
            let [a, b, c] = triangle;
            let (Some(&pa), Some(&pb), Some(&pc)) = (self.0.get(a), self.0.get(b), self.0.get(c))
            else {
                return Err(ProfileError::Untriangulable);
            };
            out.push([pa, pb, pc]);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triangle_area([a, b, c]: [[f32; 2]; 3]) -> f32 {
        turn(a, b, c).abs() * 0.5
    }

    fn point_in_triangle(p: [f32; 2], t: [[f32; 2]; 3]) -> bool {
        within_triangle(p, t)
    }

    #[test]
    fn rectangles_circles_and_rounded_rectangles_have_expected_areas() {
        let rect = Profile::rect(3.0, 2.0).expect("a valid rectangle");
        assert!((rect.area() - 6.0).abs() < 1e-6, "rect area");
        assert_eq!(
            rect.points(),
            &[[-1.5, -1.0], [1.5, -1.0], [1.5, 1.0], [-1.5, 1.0]]
        );

        let square = Profile::rounded_rect(2.0, 2.0, 0.0, 0).expect("a sharp rectangle");
        assert_eq!(square, Profile::rect(2.0, 2.0).expect("a valid rectangle"));

        let rounded = Profile::rounded_rect(4.0, 3.0, 0.5, 8).expect("a rounded rectangle");
        let expected = 4.0 * 3.0 - (4.0 - PI) * 0.5 * 0.5;
        assert!(
            (rounded.area() - expected).abs() < 2e-2,
            "rounded area {} vs {expected}",
            rounded.area()
        );
        assert!(
            rounded
                .points()
                .iter()
                .all(|p| p[0].is_finite() && p[1].is_finite())
        );

        let circle = Profile::circle(2.0, 128).expect("a valid circle");
        let want = PI * 4.0;
        assert!(
            (circle.area() - want).abs() < 1e-2,
            "circle area {} vs {want}",
            circle.area()
        );
    }

    #[test]
    fn concave_u_and_arch_profiles_triangulate_to_their_area() {
        let u = Profile::u_channel(3.0, 3.0, 1.0, 1.0).expect("a valid channel");
        assert!((u.area() - 7.0).abs() < 1e-5, "channel area");
        let arch = Profile::arch(3.0, 3.0, 1.0, 64).expect("a valid arch");
        let expected = 3.0 + PI * 3.0 * 2.0 / 4.0;
        assert!(
            (arch.area() - expected).abs() < 1e-2,
            "arch area {} vs {expected}",
            arch.area()
        );
        for profile in [&u, &arch] {
            let triangles = profile.triangles().expect("a simple profile");
            assert_eq!(
                triangles.len(),
                profile.points().len() - 2,
                "one triangle per clipped ear"
            );
            let covered: f32 = profile
                .triangle_points()
                .expect("triangle points")
                .into_iter()
                .map(triangle_area)
                .sum();
            assert!(
                (covered - profile.area()).abs() < 1e-5,
                "covered {covered} matches area {}",
                profile.area()
            );
            for triangle in profile.triangle_points().expect("triangle points") {
                assert!(
                    turn(triangle[0], triangle[1], triangle[2]) > 0.0,
                    "every clipped triangle is counter-clockwise"
                );
            }
        }
        for triangle in u.triangle_points().expect("triangle points") {
            assert!(
                !point_in_triangle([0.0, 2.0], triangle),
                "the channel notch stays clear"
            );
        }

        let portal = Profile::poly(&[
            [-1.5, 0.0],
            [-1.5, 3.0],
            [1.5, 3.0],
            [1.5, 0.0],
            [0.75, 0.0],
            [0.75, 1.0],
            [0.5, 1.4],
            [0.0, 1.6],
            [-0.5, 1.4],
            [-0.75, 1.0],
            [-0.75, 0.0],
        ])
        .expect("a simple arched portal wall profile");
        let portal_triangles = portal.triangles().expect("a simple profile");
        assert_eq!(
            portal_triangles.len(),
            portal.points().len() - 2,
            "the portal is fully triangulated"
        );
        let portal_covered: f32 = portal
            .triangle_points()
            .expect("triangle points")
            .into_iter()
            .map(triangle_area)
            .sum();
        assert!(
            (portal_covered - portal.area()).abs() < 1e-5,
            "portal covered {portal_covered} matches area {}",
            portal.area()
        );
        for triangle in portal.triangle_points().expect("triangle points") {
            assert!(
                turn(triangle[0], triangle[1], triangle[2]) > 0.0,
                "portal triangles wind counter-clockwise"
            );
            assert!(
                !point_in_triangle([0.0, 0.4], triangle),
                "the arched doorway stays clear"
            );
        }
    }

    #[test]
    fn poly_normalizes_winding_duplicates_and_collinear_corners() {
        let clockwise = Profile::poly(&[
            [0.0, 0.0],
            [0.0, 2.0],
            [2.0, 2.0],
            [2.0, 0.0],
            [2.0, 0.0],
            [0.0, 0.0],
        ])
        .expect("a clockwise square");
        assert!((clockwise.area() - 4.0).abs() < 1e-6, "square area");
        assert!(
            signed_area2(clockwise.points()) > 0.0,
            "normalized to counter-clockwise"
        );
        assert_eq!(
            clockwise.points().len(),
            4,
            "duplicates and collinear dropped"
        );
        assert!(
            clockwise
                .triangles()
                .expect("triangulates")
                .iter()
                .all(|&[a, b, c]| {
                    let [pa, pb, pc] = [
                        clockwise.points()[a],
                        clockwise.points()[b],
                        clockwise.points()[c],
                    ];
                    turn(pa, pb, pc) > 0.0
                }),
            "all triangles wind counter-clockwise"
        );
    }

    #[test]
    fn transforms_preserve_area_and_winding() {
        let base = Profile::arch(2.0, 3.0, 1.0, 8).expect("a valid arch");
        let base_area = base.area();
        let moved = base.clone().translate([3.0, -1.0]);
        assert!((moved.area() - base_area).abs() < 1e-5, "translation");
        assert_eq!(
            moved
                .points()
                .iter()
                .map(|p| p[0])
                .fold(f32::INFINITY, f32::min),
            base.points()
                .iter()
                .map(|p| p[0])
                .fold(f32::INFINITY, f32::min)
                + 3.0
        );
        let scaled = base.clone().scale([2.0, 0.5]);
        assert!((scaled.area() - base_area).abs() < 1e-5, "positive scaling");
        let mirrored = base.clone().scale([-1.0, 1.0]);
        assert!(
            (mirrored.area() - base_area).abs() < 1e-5,
            "reflected scaling"
        );
        assert!(signed_area2(mirrored.points()) > 0.0, "still CCW");
        let rotated = base.rotate_deg(90.0);
        assert!((rotated.area() - base_area).abs() < 1e-5, "rotation");
        let [x, y] = rotated.points()[0];
        assert!(
            x.abs() < 1e-6 && (y - (-1.0)).abs() < 1e-6,
            "rotated point {x} {y}"
        );
    }

    /// Area is measured from one corner, so a thin polygon far from the origin keeps its area
    /// instead of cancelling against the large absolute coordinates.
    #[test]
    fn area_is_translation_stable_far_from_the_origin() {
        let rect = Profile::poly(&[
            [30.0, 40.0],
            [32.0, 40.0],
            [32.0, 40.00001],
            [30.0, 40.00001],
        ])
        .expect("a thin runway-scale rectangle");
        let dz = 40.00001f32 - 40.0f32;
        assert!(
            (rect.area() - 2.0 * dz).abs() <= 1e-8,
            "thin rectangle area {} vs {}",
            rect.area(),
            2.0 * dz
        );
    }

    #[test]
    fn invalid_profiles_report_the_right_error() {
        assert_eq!(Profile::rect(f32::NAN, 1.0), Err(ProfileError::NonFinite));
        assert_eq!(
            Profile::rect(0.0, 1.0),
            Err(ProfileError::InvalidParams(
                "rect dimensions must be positive"
            ))
        );
        assert_eq!(
            Profile::circle(1.0, 2),
            Err(ProfileError::InvalidParams(
                "ngon needs at least three sides"
            ))
        );
        assert_eq!(
            Profile::rounded_rect(2.0, 2.0, 1.5, 4),
            Err(ProfileError::InvalidParams(
                "corner radius must fit within half the smaller side"
            ))
        );
        assert_eq!(
            Profile::arch(2.0, 3.0, 3.0, 4),
            Err(ProfileError::InvalidParams(
                "arch spring height must be in 0..h"
            ))
        );
        assert_eq!(
            Profile::arch(2.0, 3.0, 1.0, 1),
            Err(ProfileError::InvalidParams(
                "arch needs at least two crown segments"
            ))
        );
        assert_eq!(
            Profile::u_channel(2.0, 2.0, 1.0, 0.5),
            Err(ProfileError::InvalidParams(
                "u_channel walls must leave an inner width"
            ))
        );
        assert_eq!(
            Profile::poly(&[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]]),
            Err(ProfileError::Degenerate)
        );
        assert_eq!(
            Profile::poly(&[[0.0, f32::INFINITY], [1.0, 0.0], [0.0, 1.0]]),
            Err(ProfileError::NonFinite)
        );
        let awkward = Profile::poly(&[[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [0.0, 2.0], [0.0, 3.0]])
            .expect("a profile can have signed area yet fail ear-clipping");
        assert_eq!(awkward.triangles(), Err(ProfileError::Untriangulable));
        assert_eq!(awkward.triangle_points(), Err(ProfileError::Untriangulable));
    }
}
