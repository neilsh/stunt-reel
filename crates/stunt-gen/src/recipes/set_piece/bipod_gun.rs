//! A long gun resting on a bipod (#3460): a level olive machine gun, muzzle toward `-z` as in
//! the original, on splayed bipod legs with a small rear foot under the stock.

use crate::prelude::*;
use crate::solid::{Round, SideShading};

/// The barrel axis height, in box shares.
const AY: f32 = 0.70;

/// A box solid between two shares, empty when the part is invalid.
fn block(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Solid {
    b.part(lo, hi).map_or_else(Solid::default, Solid::box_)
}

/// A closed loft through `rings`, shaded smooth, empty when it cannot be built.
fn closed(rings: &[Vec<[f32; 3]>]) -> Solid {
    Solid::loft(rings, Caps::Both, SideShading::Smooth).unwrap_or_default()
}

/// A ring about the barrel axis at share `z`, `r` metres round.
fn barrel_ring(b: Box3, z: f32, r: f32, sides: usize) -> Vec<[f32; 3]> {
    Round {
        axis: Axis::Z,
        centre: b.point_at([0.5, AY, z]),
        radii: [r, r],
        sides,
        turn: 0.0,
    }
    .ring(0.0, 1.0)
}

/// A smooth tube from share `a` to share `b`, `r` metres round.
fn tube(b: Box3, a: [f32; 3], bb: [f32; 3], r: f32, sides: usize) -> Solid {
    let (p, q) = (b.point_at(a), b.point_at(bb));
    let w = crate::solid::unit([q[0] - p[0], q[1] - p[1], q[2] - p[2]]);
    let up = if w[1].abs() > 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = crate::solid::unit(crate::solid::cross(w, up));
    let v = crate::solid::cross(w, u);
    let ring = |c: [f32; 3]| {
        (0..sides)
            .map(|k| {
                let t = std::f32::consts::TAU * k as f32 / sides as f32;
                let (s, co) = t.sin_cos();
                [
                    c[0] + r * (co * u[0] + s * v[0]),
                    c[1] + r * (co * u[1] + s * v[1]),
                    c[2] + r * (co * u[2] + s * v[2]),
                ]
            })
            .collect::<Vec<_>>()
    };
    closed(&[ring(p), ring(q)])
}

/// Builds the gun into `m`, in budget order: receiver, barrel, stock, sight and bipod first, so
/// they fill the box at the floor budget, then the fittings.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let olive = swatch::OLIVE_DRAB.lighter(0.12);
    let olive_dark = swatch::OLIVE_DRAB.darker(0.18);
    let metal = swatch::NAVY_GREY.darker(0.45);
    let metal_light = swatch::GREY.darker(0.35);
    let brown = swatch::DARK_WOOD.lighter(0.08);
    let brown_dark = swatch::DARK_WOOD.darker(0.2);
    let r = 0.058 * b.width();
    // Built muzzle-first toward `+z`, then mirrored below: the original's muzzle sits at `-z`.
    let mut local = Model::new();

    // The receiver: a chamfered block in the middle of the box.
    let receiver = [
        [0.340f32, 0.520],
        [0.660, 0.520],
        [0.710, 0.580],
        [0.710, 0.740],
        [0.650, 0.800],
        [0.350, 0.800],
        [0.290, 0.740],
        [0.290, 0.580],
    ];
    if let Some(s) = Solid::plate(b, Axis::Z, &receiver, [0.270, 0.570]) {
        local.try_add_solid(budget, s, olive, Look::Flat);
    }
    // The barrel core, its tip at the front face.
    local.try_add_solid(
        budget,
        closed(&[barrel_ring(b, 0.500, r, 10), barrel_ring(b, 1.000, r, 10)]),
        metal,
        Look::Gouraud,
    );
    // The shaped shoulder stock at the rear, its butt at the back face.
    let stock = [
        [0.420f32, 0.000],
        [0.780, 0.000],
        [0.720, 0.200],
        [0.680, 0.310],
        [0.500, 0.310],
        [0.400, 0.100],
    ];
    if let Some(s) = Solid::plate(b, Axis::X, &stock, [0.400, 0.600]) {
        local.try_add_solid(budget, s, brown, Look::Flat);
    }
    // The rear sight post, its top at the box top.
    local.try_add_solid(
        budget,
        block(b, [0.460, 0.790, 0.420], [0.540, 1.000, 0.480]),
        metal,
        Look::Flat,
    );
    // The bipod legs, splayed to foot pads at the sides.
    let leg_r = 0.032 * b.width();
    for (top, foot) in [
        ([0.400f32, 0.620, 0.810], [0.080f32, 0.055, 0.930]),
        ([0.600, 0.620, 0.810], [0.920, 0.055, 0.930]),
    ] {
        local.try_add_solid(
            budget,
            tube(b, top, foot, leg_r, 6),
            olive_dark,
            Look::Gouraud,
        );
    }
    for (lo, hi) in [
        ([0.000f32, 0.000, 0.780], [0.160, 0.055, 0.970]),
        ([0.840, 0.000, 0.780], [1.000, 0.055, 0.970]),
    ] {
        local.try_add_solid(budget, block(b, lo, hi), metal, Look::Flat);
    }
    // The ammunition box hanging on the `+x` side, with its lid.
    local.try_add_solid(
        budget,
        block(b, [0.680, 0.380, 0.320], [0.980, 0.660, 0.540]),
        olive_dark,
        Look::Flat,
    );
    local.try_add_solid(
        budget,
        block(b, [0.660, 0.640, 0.300], [1.000, 0.710, 0.560]),
        olive,
        Look::Flat,
    );
    // The pistol grip under the rear of the receiver, raked back.
    let grip = [
        [0.560f32, 0.240],
        [0.560, 0.340],
        [0.300, 0.300],
        [0.280, 0.200],
    ];
    if let Some(s) = Solid::plate(b, Axis::X, &grip, [0.430, 0.570]) {
        local.try_add_solid(budget, s, brown_dark, Look::Flat);
    }
    // The small rear foot under the stock, on its own pad.
    local.try_add_solid(
        budget,
        block(b, [0.440, 0.000, 0.070], [0.560, 0.480, 0.150]),
        olive_dark,
        Look::Flat,
    );
    local.try_add_solid(
        budget,
        block(b, [0.380, 0.000, 0.040], [0.620, 0.050, 0.180]),
        metal,
        Look::Flat,
    );
    // The receiver top cover.
    local.try_add_solid(
        budget,
        block(b, [0.370, 0.790, 0.300], [0.630, 0.870, 0.540]),
        olive.lighter(0.10),
        Look::Flat,
    );
    // The carry handle over the barrel.
    for z in [0.580f32, 0.740] {
        local.try_add_solid(
            budget,
            block(b, [0.460, 0.700, z], [0.540, 0.950, z + 0.040]),
            metal,
            Look::Flat,
        );
    }
    local.try_add_solid(
        budget,
        block(b, [0.440, 0.900, 0.560], [0.560, 0.970, 0.800]),
        metal,
        Look::Flat,
    );
    // The bipod hinge mount under the barrel and the crossbar between the legs.
    local.try_add_solid(
        budget,
        block(b, [0.360, 0.520, 0.760], [0.640, 0.650, 0.860]),
        metal,
        Look::Flat,
    );
    local.try_add_solid(
        budget,
        tube(
            b,
            [0.240, 0.340, 0.870],
            [0.760, 0.340, 0.870],
            0.022 * b.width(),
            6,
        ),
        olive_dark,
        Look::Gouraud,
    );
    // The front sight ahead of the jacket, with its crossbar.
    local.try_add_solid(
        budget,
        block(b, [0.460, 0.740, 0.855], [0.540, 0.940, 0.885]),
        metal,
        Look::Flat,
    );
    local.try_add_solid(
        budget,
        block(b, [0.420, 0.900, 0.855], [0.580, 0.960, 0.885]),
        metal,
        Look::Flat,
    );
    // The ejection port on the `-x` side of the receiver.
    local.try_add_solid(
        budget,
        block(b, [0.250, 0.630, 0.370], [0.320, 0.710, 0.470]),
        metal,
        Look::Flat,
    );
    // The feed chute from the ammunition box up to the receiver front.
    local.try_add_solid(
        budget,
        tube(
            b,
            [0.850, 0.660, 0.500],
            [0.620, 0.780, 0.560],
            0.028 * b.width(),
            6,
        ),
        metal_light,
        Look::Gouraud,
    );
    // The trigger guard and trigger ahead of the grip.
    for (lo, hi) in [
        ([0.460f32, 0.440, 0.420], [0.540, 0.560, 0.460]),
        ([0.460, 0.400, 0.300], [0.540, 0.460, 0.440]),
    ] {
        local.try_add_solid(budget, block(b, lo, hi), metal, Look::Flat);
    }
    local.try_add_solid(
        budget,
        block(b, [0.470, 0.440, 0.360], [0.530, 0.530, 0.400]),
        metal,
        Look::Flat,
    );
    // The leg adjustment collars part-way down each leg.
    for (a, bb) in [
        ([0.288f32, 0.422, 0.852], [0.234, 0.326, 0.872]),
        ([0.712, 0.422, 0.852], [0.766, 0.326, 0.872]),
    ] {
        local.try_add_solid(
            budget,
            tube(b, a, bb, 0.042 * b.width(), 6),
            metal_light,
            Look::Gouraud,
        );
    }
    // The tapered receiver nose ahead of the receiver block.
    let nose = |z: f32, k: f32| {
        receiver
            .iter()
            .map(|&[x, y]| b.point_at([0.5 + (x - 0.5) * k, AY + (y - AY) * k, z]))
            .collect::<Vec<_>>()
    };
    local.try_add_solid(
        budget,
        Solid::loft(
            &[nose(0.550, 1.0), nose(0.630, 0.72)],
            Caps::Both,
            SideShading::Faceted,
        )
        .unwrap_or_default(),
        olive_dark,
        Look::Flat,
    );
    // The cheek plate on the stock's `+x` side.
    local.try_add_solid(
        budget,
        block(b, [0.580, 0.580, 0.040], [0.660, 0.700, 0.200]),
        brown_dark,
        Look::Flat,
    );
    // The muzzle brake, a bulged ring just behind the barrel tip.
    let brake: Vec<_> = [
        [0.915f32, 1.35],
        [0.945, 1.70],
        [0.975, 1.55],
        [0.990, 1.40],
    ]
    .iter()
    .map(|&[z, f]| barrel_ring(b, z, r * f, 12))
    .collect();
    local.try_add_solid(budget, closed(&brake), metal_light, Look::Gouraud);
    // The thicker ribbed cooling jacket over the rear barrel.
    let jacket: Vec<_> = [
        [0.560f32, 1.85],
        [0.620, 2.05],
        [0.680, 1.85],
        [0.740, 2.05],
        [0.800, 1.85],
        [0.850, 1.70],
    ]
    .iter()
    .map(|&[z, f]| barrel_ring(b, z, r * f, 12))
    .collect();
    local.try_add_solid(budget, closed(&jacket), metal, Look::Gouraud);
    local.ground(GroundKind::Plain, |_| true);
    m.place(&local, Frame::mirror(Axis::Z));
}

#[cfg(test)]
mod tests {
    use super::super::SetPiece;
    use crate::prelude::*;
    use crate::testing::{corners_in, row_mesh};

    const ROW: &str = r#"{ kind = "bipod_gun" }"#;

    /// Whether `mesh` touches both faces of `axis` in a box of `size`.
    fn reaches(mesh: &stunt_core::world::OpenModelMesh, size: [f32; 3], axis: usize) -> bool {
        let lo = if axis == 1 { 0.0 } else { -size[axis] / 2.0 };
        let hi = if axis == 1 { size[1] } else { size[axis] / 2.0 };
        mesh.triangles
            .iter()
            .flat_map(|t| t.0)
            .any(|c| c[axis] <= lo + 1e-4)
            && mesh
                .triangles
                .iter()
                .flat_map(|t| t.0)
                .any(|c| c[axis] >= hi - 1e-4)
    }

    #[test]
    fn it_draws_the_same_at_its_own_budgets_as_at_full() {
        let size = [0.48, 0.62, 2.28];
        let full = row_mesh::<SetPiece>(ROW, size, 0, 100_000).triangles.len();
        assert_eq!(
            row_mesh::<SetPiece>(ROW, size, 0, 770).triangles.len(),
            full
        );
        let small = [0.24, 0.30, 1.12];
        let full_small = row_mesh::<SetPiece>(ROW, small, 0, 100_000).triangles.len();
        assert_eq!(
            row_mesh::<SetPiece>(ROW, small, 0, 820).triangles.len(),
            full_small
        );
    }

    #[test]
    fn it_fills_its_box_at_the_floor_and_keeps_the_core_at_200() {
        let size = [0.48, 0.62, 2.28];
        for budget in [SetPiece::FLOOR, 770] {
            let mesh = row_mesh::<SetPiece>(ROW, size, 0, budget);
            assert!(
                (0..3).all(|a| reaches(&mesh, size, a)),
                "budget {budget}: reaches all sides"
            );
        }
        let mesh = row_mesh::<SetPiece>(ROW, size, 0, 200);
        let bipod = corners_in(&mesh, swatch::OLIVE_DRAB.darker(0.18));
        assert!(!bipod.is_empty(), "bipod legs at 200");
        assert!(
            bipod.iter().any(|c| c[1] < 0.10 * size[1]),
            "legs reach the floor"
        );
        assert!(
            !corners_in(&mesh, swatch::DARK_WOOD.lighter(0.08)).is_empty(),
            "stock at 200"
        );
        let barrel = corners_in(&mesh, swatch::NAVY_GREY.darker(0.45));
        assert!(!barrel.is_empty(), "barrel at 200");
        assert!(
            barrel.iter().any(|c| c[2] < -0.45 * size[2]),
            "barrel toward -z"
        );
        assert!(
            !corners_in(&mesh, swatch::OLIVE_DRAB.lighter(0.12)).is_empty(),
            "receiver at 200"
        );
    }
}
