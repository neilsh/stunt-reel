//! The shared paints, `mark` and the name dispatch for the flags in `flags.rs`.

use super::{HANGAR_OLIVE, OpenModelMesh, Paint, WALL_BRICK, quad, tri};

/// The flag colour names, each on a ramp an older generator already paints with.
pub(super) const FLAG_COLOURS: &[(&str, Paint)] = &[
    ("red", RED),
    ("white", WHITE),
    ("blue", BLUE),
    ("green", GREEN),
    ("yellow", YELLOW),
    ("black", BLACK),
    ("navy", NAVY),
    ("olive", HANGAR_OLIVE),
    ("rust", WALL_BRICK),
    ("gold", GOLD),
];

/// The red ramp of the vehicle and roof paints.
pub(super) const RED: Paint = Paint {
    base: 16,
    dim: 5,
    bright: 13,
};
/// The white ramp of `WALL_WHITE`.
pub(super) const WHITE: Paint = Paint {
    base: 48,
    dim: 4,
    bright: 15,
};
/// The blue ramp of the vehicle glass.
pub(super) const BLUE: Paint = Paint {
    base: 224,
    dim: 2,
    bright: 9,
};
/// The green ramp of the lawn.
pub(super) const GREEN: Paint = Paint {
    base: 192,
    dim: 1,
    bright: 7,
};
/// The yellow ramp of the egg yolk.
pub(super) const YELLOW: Paint = Paint {
    base: 64,
    dim: 20,
    bright: 30,
};
/// The black ramp of the tyres.
pub(super) const BLACK: Paint = Paint {
    base: 0,
    dim: 1,
    bright: 4,
};

/// The deep blue of the effect ramp at 205, which the island recolour leaves alone.
pub(super) const NAVY: Paint = Paint {
    base: 200,
    dim: 5,
    bright: 5,
};

/// The effect ramp's yellow at 203, which the island recolour leaves alone (`YELLOW` draws as sand).
pub(super) const GOLD: Paint = Paint {
    base: 203,
    dim: 0,
    bright: 0,
};

/// Appends the convex cloth-plane polygon `corners` (`(x, y)`) as a closed slab through `z`.
pub(super) fn mark(mesh: &mut OpenModelMesh, corners: &[[f32; 2]], z: (f32, f32), paint: Paint) {
    let at = |[x, y]: [f32; 2], z: f32| [x, y, z];
    let Some((&first, rest)) = corners.split_first() else {
        return;
    };
    for pair in rest.windows(2) {
        if let &[b, c] = pair {
            tri(mesh, at(first, z.0), at(c, z.0), at(b, z.0), paint);
            tri(mesh, at(first, z.1), at(b, z.1), at(c, z.1), paint);
        }
    }
    for (&a, &b) in corners
        .iter()
        .zip(rest.iter().chain(core::iter::once(&first)))
    {
        quad(
            mesh,
            [at(a, z.0), at(b, z.0), at(b, z.1), at(a, z.1)],
            paint,
        );
    }
}

/// A sign plate's or flag cloth's `z` slab; marks on the cloth sit in the slightly thicker `MARK_Z`.
pub(super) const CLOTH_Z: (f32, f32) = (0.45, 0.55);
pub(super) const MARK_Z: (f32, f32) = (0.44, 0.56);

/// The mesh for a `flag:<pattern>:<c1>[-<c2>[-<c3>]]` name, or `None` for another name or an
/// unknown part.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let (pattern, colours) = name.strip_prefix("flag:")?.split_once(':')?;
    let colours = colours.split('-').map(colour).collect::<Option<Vec<_>>>()?;
    super::flags::flag(pattern, &colours)
}

/// The paint of the flag colour `name`.
pub(super) fn colour(name: &str) -> Option<Paint> {
    FLAG_COLOURS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|&(_, paint)| paint)
}
