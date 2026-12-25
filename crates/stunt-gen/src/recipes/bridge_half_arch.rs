//! The `bridge` recipe's `half_arch`: half a braced steel arch over a deck chord along `x`, rising to the `+x` end.
//!
//! A faceted parabolic top chord swept as one loft, a deck chord along the floor and vertical
//! posts form a Pratt truss with diagonals sloping down toward the crown at `+x`, plus joint
//! gussets at the post heads. The chord starts on the floor at `x min` and its top reaches
//! `y max` at `x max`, so partner halves butt into one arch.

use crate::prelude::*;
use crate::solid::SideShading;

/// Steel blue of every member.
const STEEL: Colour = Colour::rgb(60, 90, 170);
/// Straight segments of the curved chord.
const SEGMENTS: usize = 8;
/// Member size in `y`, metres, before clamping to a small box.
const MEMBER: f32 = 0.35;
/// Post half-width in `x`, metres, before clamping to a short box.
const POST_HALF: f32 = 0.16;
/// Diagonal half-width across its face, in metres.
const DIAGONAL_HALF: f32 = 0.13;
/// Gusset plate size across `x` and up `y`, metres.
const GUSSET: f32 = 0.66;

/// The parabola's share at `t` along `x`: `1 - (1 - t)^2`.
fn parabola(t: f32) -> f32 {
    1.0 - (1.0 - t) * (1.0 - t)
}

/// Chord edges at share `t`: `(bottom, top)` in `y`, inside `[y0, y1]`.
fn chord_edges(t: f32, y0: f32, y1: f32, member: f32) -> (f32, f32) {
    let p = parabola(t.clamp(0.0, 1.0));
    let bottom = y0 + p * (y1 - member - y0).max(0.0);
    let top = (y0 + member) + p * (y1 - y0 - member).max(0.0);
    (bottom.min(y1), top.min(y1).max(bottom.min(y1)))
}

/// The chord band's middle `y` at `x`, for post heads and gussets.
fn chord_mid(x: f32, bounds: Box3, member: f32) -> f32 {
    let [x0, y0, _] = bounds.min();
    let [_x1, y1, _] = bounds.max();
    let length = bounds.width();
    let t = if length > 0.0 { (x - x0) / length } else { 0.0 };
    let (bottom, top) = chord_edges(t, y0, y1, member);
    f32::midpoint(bottom, top)
}

/// One diagonal member from `a` to `b` in the `x`-`y` plane: `half` across its face and the
/// full `z` span thick. `None` when the loft cannot be built.
fn diagonal(a: [f32; 2], b: [f32; 2], half: f32, z0: f32, z1: f32) -> Option<Solid> {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let length = (dx * dx + dy * dy).sqrt();
    if length <= 0.0 || half <= 0.0 || z1 <= z0 {
        return None;
    }
    let (ux, uy) = (dx / length, dy / length);
    let (vx, vy) = (-uy, ux);
    let ring = |p: [f32; 2]| {
        [
            [p[0] + vx * half, p[1] + vy * half, z0],
            [p[0] + vx * half, p[1] + vy * half, z1],
            [p[0] - vx * half, p[1] - vy * half, f32::midpoint(z0, z1)],
        ]
        .to_vec()
    };
    Solid::loft(&[ring(a), ring(b)], Caps::Both, SideShading::Faceted).ok()
}

/// Adds the half arch.
pub(super) fn half_arch(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [x0, y0, z0] = bounds.min();
    let [x1, y1, z1] = bounds.max();
    let length = bounds.width();
    let height = bounds.height();
    let thick = z1 - z0;
    if length <= 0.0 || height <= 0.0 || thick <= 0.0 {
        return;
    }
    // Member size in y, shrunk only on a box too shallow for the full size.
    let member = MEMBER.min(height * 0.45);
    if member <= 0.0 {
        return;
    }
    let spacing = length / SEGMENTS as f32;
    let post_half = POST_HALF.min(length * 0.04);

    // The curved chord first: one loft of eight straight bands in constant-x rings, its
    // first ring standing on the floor and its last reaching the top, full z thick.
    let rings: Vec<Vec<[f32; 3]>> = (0..=SEGMENTS)
        .map(|i| {
            let t = i as f32 / SEGMENTS as f32;
            let x = x0 + t * length;
            let (bottom, top) = chord_edges(t, y0, y1, member);
            vec![[x, bottom, z0], [x, top, z0], [x, top, z1], [x, bottom, z1]]
        })
        .collect();
    if let Ok(chord) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, chord, STEEL, Look::Flat);
    }

    // The deck chord along the floor, end to end, inset 2% in z so its end cap does not
    // share the curved chord's identical first-ring cap at x min.
    let deck_inset = thick * 0.02;
    if let Ok(deck) = Box3::try_new(
        [x0, y0, z0 + deck_inset],
        [x1, (y0 + member).min(y1), z1 - deck_inset],
    ) {
        m.try_add_solid(budget, Solid::box_(deck), STEEL, Look::Flat);
    }

    // Triangular posts at the interior chord stations, their heads on the chord's middle so
    // they meet it inside its band and never poke above it.
    let mut stations: Vec<f32> = Vec::new();
    for i in 1..SEGMENTS {
        let x = x0 + spacing * i as f32;
        stations.push(x);
        let ring = |y: f32| vec![[x - post_half, y, z0], [x + post_half, y, z0], [x, y, z1]];
        let top = chord_mid(x, bounds, member).min(y1);
        if let Ok(post) = Solid::loft(&[ring(y0), ring(top)], Caps::Both, SideShading::Faceted) {
            m.try_add_solid(budget, post, STEEL, Look::Flat);
        }
    }

    // Pratt diagonals as one group: from each post head down to the next post's foot,
    // sloping toward the crown. Their ends sit inside the post/chord and post/deck joints.
    let diagonal_half = DIAGONAL_HALF.min(member * 0.45).min(spacing * 0.1);
    let mut diagonals = Model::new();
    for pair in stations.windows(2) {
        if let [xa, xb] = pair {
            let a = [*xa, chord_mid(*xa, bounds, member) - member * 0.2];
            let b = [*xb, y0 + member * 0.5];
            if a[1] - b[1] > member * 0.5
                && let Some(solid) = diagonal(a, b, diagonal_half, z0, z1)
            {
                diagonals.add(solid, STEEL, Look::Flat);
            }
        }
    }
    m.try_add(budget, diagonals);

    // Joint gussets as one group: a plate centred on each post head, clamped into the box.
    let gusset_x = GUSSET.min(spacing * 0.4);
    let gusset_y = GUSSET.min(member * 1.9).min(height * 0.2);
    let mut gussets = Model::new();
    if gusset_x > 0.0 && gusset_y > 0.0 {
        for &x in &stations {
            let cy = chord_mid(x, bounds, member);
            let lo = [
                (x - gusset_x / 2.0).max(x0),
                (cy - gusset_y / 2.0).max(y0),
                z0,
            ];
            let hi = [
                (x + gusset_x / 2.0).min(x1),
                (cy + gusset_y / 2.0).min(y1),
                z1,
            ];
            if hi[0] - lo[0] > gusset_x * 0.5
                && hi[1] - lo[1] > gusset_y * 0.5
                && let Ok(plate) = Box3::try_new(lo, hi)
            {
                gussets.add(Solid::box_(plate), STEEL, Look::Flat);
            }
        }
    }
    m.try_add(budget, gussets);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The half arch's box: 32 m long, 8 m high and 0.15 m thick.
    fn arch_box() -> Box3 {
        Box3::try_new([-16.0, 0.0, -0.075], [16.0, 8.0, 0.075]).expect("the half-arch box")
    }

    /// Builds the half arch in `bounds` under `tris`.
    fn built(bounds: Box3, tris: u32) -> Model {
        let mut m = Model::new();
        let mut budget = Budget(tris);
        half_arch(bounds, &mut budget, &mut m);
        m
    }

    #[test]
    fn the_arch_reaches_every_face_at_the_floor_and_large_budgets() {
        let bounds = arch_box();
        for tris in [120, 100_000] {
            let m = built(bounds, tris);
            assert!(m.tris() > 0, "drawn at budget {tris}");
            assert!(m.tris() <= tris, "within budget {tris}");
            assert_eq!(m.bounds(), Some(bounds), "fills its box at budget {tris}");
        }
    }

    #[test]
    fn everything_fits_the_near_row_budget() {
        let bounds = arch_box();
        let near = built(bounds, 320);
        assert_eq!(
            near.tris(),
            built(bounds, 100_000).tris(),
            "near row draws everything"
        );
    }

    #[test]
    fn the_far_row_budget_drops_only_the_gussets() {
        let bounds = arch_box();
        let far = built(bounds, 200);
        // Chord 68, deck 12, seven posts and six diagonals of 8 each.
        assert_eq!(far.tris(), 184);
        assert_eq!(far.bounds(), Some(bounds), "essentials still fill the box");
    }

    #[test]
    fn the_solids_are_closed_at_each_budget() {
        let bounds = arch_box();
        for tris in [120, 200, 320, 100_000] {
            let mesh = built(bounds, tris).finish(bounds.size());
            assert!(
                crate::testing::is_closed(&mesh),
                "closed solids at budget {tris}"
            );
        }
    }

    #[test]
    fn odd_boxes_still_fill_and_close() {
        for bounds in [
            Box3::try_new([-2.0, 0.0, -2.0], [2.0, 6.0, 2.0]).expect("a thick box"),
            Box3::try_new([-16.0, 0.0, -0.05], [16.0, 0.1, 0.05]).expect("a shallow box"),
        ] {
            let m = built(bounds, 100_000);
            assert_eq!(m.bounds(), Some(bounds), "fills {bounds:?}");
            let mesh = m.finish(bounds.size());
            assert!(
                crate::testing::is_closed(&mesh),
                "closed solids in {bounds:?}"
            );
        }
    }

    #[test]
    fn the_chord_rises_from_the_floor_to_the_top() {
        let bounds = arch_box();
        let mesh = built(bounds, 100_000).finish(bounds.size());
        let [x0, y0, _] = bounds.min();
        let [x1, y1, _] = bounds.max();
        let corners: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .flat_map(|(tri, _)| tri.iter().copied())
            .collect();
        // `finish` settles x to -16..16 and y to 0..8, as in `bounds` here.
        assert!(
            corners
                .iter()
                .any(|p| (p[0] - x0).abs() < 1e-3 && (p[1] - y0).abs() < 1e-3),
            "the low end stands on the floor at x min"
        );
        assert!(
            corners
                .iter()
                .any(|p| (p[0] - x1).abs() < 1e-3 && (p[1] - y1).abs() < 1e-3),
            "the high end reaches the top at x max"
        );
    }
}
