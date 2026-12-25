//! Gate on overlapping faces in the committed stunt-gen pack (#3522): two faces of different
//! colours in the same place, which flicker because neither is in front.
//! The ignored test `print_raised_faces` lists faces that stand a little off another (#3523).
//!
//! A pair counts when its faces look the same way, lie within [`PLANE_TOLERANCE`] of one plane,
//! differ in colour, overlap by more than [`MIN_AREA`], and can be seen: of [`RAYS`] rays from
//! the middle of the overlap, at least one that is level or rising leaves the model.
//! Faces looking down are skipped, and so are decals, which the decal pass draws on top.
//!
//! What it cannot find:
//! - overlaps in one colour, which can still shade differently;
//! - faces nearly but not quite in one plane, which flicker at a distance;
//! - faces that cross at a shallow angle;
//! - faces seen only from below;
//! - an overlap whose middle is hidden while its edge shows;
//! - a face whose colour differs only at its second or third corner;
//! - overlaps that appear only when a turning part moves: models are measured at rest.
//!
//! `data/open/rules/coplanar-overlaps.toml` lists the rows that had a visible overlap when the
//! gate was added, each with its area in square metres. The list only shrinks: fix the recipe
//! instead of adding a row or raising an area.

use std::collections::BTreeMap;

use crate::test_support::workspace_root;
use stunt_core::world::OpenModelMesh;

use super::stunt_gen_gates::stunt_gen_models;

/// How far apart, in metres, two faces may lie and still be in one plane.
const PLANE_TOLERANCE: f64 = 1e-4;
/// The least overlap of one pair of faces that counts, in square metres (10 cm²).
const MIN_AREA: f64 = 1e-3;
/// How many directions are tried from an overlap to see whether it shows.
const RAYS: u32 = 96;
/// How far over its listed area a row may measure, in square metres, so that rounding and the
/// platform's arithmetic cannot fail an unchanged row.
const AREA_SLACK: f64 = 1e-3;

type Point = [f64; 3];

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(u: Point, v: Point) -> Point {
    [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ]
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The signed area of polygon `p`, positive when it turns anticlockwise.
fn area(p: &[[f64; 2]]) -> f64 {
    (0..p.len())
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            a[0] * b[1] - a[1] * b[0]
        })
        .sum::<f64>()
        / 2.0
}

/// The part of convex polygon `polygon` left of the line from `a` to `b`.
fn clip(polygon: &[[f64; 2]], a: [f64; 2], b: [f64; 2]) -> Vec<[f64; 2]> {
    let side = |p: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let mut out = Vec::new();
    for i in 0..polygon.len() {
        let (p, q) = (polygon[i], polygon[(i + 1) % polygon.len()]);
        let (from, to) = (side(p), side(q));
        if from >= 0.0 {
            out.push(p);
        }
        if (from >= 0.0) != (to >= 0.0) {
            let t = from / (from - to);
            out.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
        }
    }
    out
}

/// Whether the ray from `origin` along `direction` meets `triangle`, from either side.
fn hits(origin: Point, direction: Point, triangle: &[Point; 3]) -> bool {
    let (e1, e2) = (sub(triangle[1], triangle[0]), sub(triangle[2], triangle[0]));
    let p = cross(direction, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-12 {
        return false;
    }
    let from = sub(origin, triangle[0]);
    let u = dot(from, p) / det;
    let q = cross(from, e1);
    let v = dot(direction, q) / det;
    u >= 0.0 && v >= 0.0 && u + v <= 1.0 && dot(e2, q) / det > 1e-6
}

/// [`RAYS`] directions spread evenly over the sphere.
fn ray_directions() -> Vec<Point> {
    (0..RAYS)
        .map(|i| {
            let y = 1.0 - 2.0 * (f64::from(i) + 0.5) / f64::from(RAYS);
            let flat = (1.0 - y * y).sqrt();
            let turn = f64::from(i) * 2.399_963;
            [flat * turn.cos(), y, flat * turn.sin()]
        })
        .collect()
}

struct Face {
    corners: [Point; 3],
    normal: Point,
    offset: f64,
    colour: [u8; 3],
}

/// The overlap of `a` and `b`, two faces of one plane: its area and the middle of it.
fn overlap(a: &Face, b: &Face) -> Option<(f64, Point)> {
    let n = a.normal;
    // Project along the normal's longest axis.
    let k = (0..3)
        .max_by(|&x, &y| n[x].abs().total_cmp(&n[y].abs()))
        .unwrap_or(1);
    let (u, v) = ((k + 1) % 3, (k + 2) % 3);
    let flat = |f: &Face| {
        let mut p: Vec<[f64; 2]> = f.corners.iter().map(|c| [c[u], c[v]]).collect();
        if area(&p) < 0.0 {
            p.reverse();
        }
        p
    };
    let (mut shared, cutter) = (flat(a), flat(b));
    for edge in 0..3 {
        shared = clip(&shared, cutter[edge], cutter[(edge + 1) % 3]);
        if shared.len() < 3 {
            return None;
        }
    }
    let size = area(&shared) / n[k].abs();
    let corners = f64::from(u32::try_from(shared.len()).ok()?);
    let mut middle = [0.0; 3];
    middle[u] = shared.iter().map(|p| p[0]).sum::<f64>() / corners;
    middle[v] = shared.iter().map(|p| p[1]).sum::<f64>() / corners;
    middle[k] = (a.offset - n[u] * middle[u] - n[v] * middle[v]) / n[k];
    Some((size, middle))
}

/// A face that is no decal and does not look down, with the cross product of two of its edges.
struct SolidFace {
    face: Face,
    cross: Point,
}

/// The faces of `mesh` that can be measured: no decals, none looking down, none without area.
fn solid_faces(mesh: &OpenModelMesh) -> Vec<SolidFace> {
    let first_decal = mesh.triangles.len() - mesh.decals;
    let mut faces = Vec::new();
    for (index, (corners, _)) in mesh.triangles.iter().enumerate().take(first_decal) {
        let corners = corners.map(|p| p.map(f64::from));
        let cross = cross(sub(corners[1], corners[0]), sub(corners[2], corners[0]));
        let length = dot(cross, cross).sqrt();
        if length < 1e-9 {
            continue;
        }
        let normal = cross.map(|x| x / length);
        if normal[1] < -0.9 {
            continue;
        }
        let face = Face {
            corners,
            normal,
            offset: dot(normal, corners[0]),
            colour: mesh.corner_colours[index][0],
        };
        faces.push(SolidFace { face, cross });
    }
    faces
}

/// Whether a level or rising ray from `origin`, on a face looking along `normal`, leaves the
/// model made of `all`.
fn shows(origin: Point, normal: Point, all: &[[Point; 3]], directions: &[Point]) -> bool {
    directions
        .iter()
        .any(|&d| d[1] >= -0.05 && dot(d, normal) > 0.15 && !all.iter().any(|t| hits(origin, d, t)))
}

/// The total area of `mesh`'s visible overlapping pairs, in square metres.
fn visible_overlap(mesh: &OpenModelMesh, directions: &[Point]) -> f64 {
    let all: Vec<[Point; 3]> = mesh
        .triangles
        .iter()
        .map(|(corners, _)| corners.map(|p| p.map(f64::from)))
        .collect();
    let faces = solid_faces(mesh);
    let mut total = 0.0;
    for (i, a) in faces.iter().map(|f| &f.face).enumerate() {
        for b in faces[i + 1..].iter().map(|f| &f.face) {
            if a.colour == b.colour || dot(a.normal, b.normal) < 0.999_999 {
                continue;
            }
            let Some((size, middle)) = overlap(a, b) else {
                continue;
            };
            // Measured at the overlap: at a far corner, a rounded normal reads as a gap.
            if size <= MIN_AREA || dot(b.normal, sub(b.corners[0], middle)).abs() > PLANE_TOLERANCE
            {
                continue;
            }
            let origin = [0, 1, 2].map(|x| middle[x] + a.normal[x] * 5e-4);
            if shows(origin, a.normal, &all, directions) {
                total += size;
            }
        }
    }
    total
}

/// Why the `found` overlap areas by row id break the `listed` ones.
fn list_failures(listed: &BTreeMap<u16, f64>, found: &BTreeMap<u16, f64>) -> Vec<String> {
    let mut failures = Vec::new();
    for (&id, &area) in found {
        match listed.get(&id) {
            None => failures.push(format!(
                "prop {id:#06X}: {area:.3} m^2 of faces of two colours in one place; move or \
                 cut one of them"
            )),
            Some(&most) if area > most + AREA_SLACK => failures.push(format!(
                "prop {id:#06X}: {area:.3} m^2 of overlapping faces, over the {most:.3} listed"
            )),
            Some(_) => {}
        }
    }
    for &id in listed.keys() {
        if !found.contains_key(&id) {
            failures.push(format!(
                "prop {id:#06X} has no visible overlap now: take its line off the list"
            ));
        }
    }
    failures
}

fn listed_rows() -> BTreeMap<u16, f64> {
    let path = workspace_root().join("data/open/rules/coplanar-overlaps.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let table: toml::Table = text
        .parse()
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    table
        .iter()
        .map(|(key, value)| {
            let id = key
                .strip_prefix("0x")
                .and_then(|hex| u16::from_str_radix(hex, 16).ok())
                .unwrap_or_else(|| panic!("{key} is not a prop id"));
            let area = value
                .as_float()
                .unwrap_or_else(|| panic!("{key} has no area"));
            (id, area)
        })
        .collect()
}

#[test]
fn no_new_or_larger_overlapping_faces() {
    let directions = ray_directions();
    let found: BTreeMap<u16, f64> = stunt_gen_models()
        .into_iter()
        .filter_map(|(prop, _, mesh)| {
            let area = visible_overlap(&mesh.fitted(prop.min, prop.max), &directions);
            (area > 0.0).then_some((prop.id, area))
        })
        .collect();
    let failures = list_failures(&listed_rows(), &found);
    assert!(
        failures.is_empty(),
        "{}\n\nThe rows as measured:\n{}",
        failures.join("\n"),
        found
            .iter()
            .map(|(id, area)| format!("0x{id:04X} = {area:.3}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// A level 1 m square at height `y` facing up, of one colour.
fn square(y: f32, colour: [u8; 3]) -> OpenModelMesh {
    let [a, b, c, d] = [[0.0, y, 0.0], [0.0, y, 1.0], [1.0, y, 1.0], [1.0, y, 0.0]];
    OpenModelMesh {
        triangles: vec![([a, b, c], 0), ([a, c, d], 0)],
        corner_colours: vec![[colour; 3]; 2],
        ..OpenModelMesh::default()
    }
}

#[test]
fn only_a_visible_overlap_of_two_colours_in_one_plane_counts() {
    let directions = ray_directions();
    let (red, blue) = ([255, 0, 0], [0, 0, 255]);
    let both = |y: f32, colour: [u8; 3]| {
        let mut mesh = square(0.0, red);
        let over = square(y, colour);
        mesh.triangles.extend(over.triangles);
        mesh.corner_colours.extend(over.corner_colours);
        mesh
    };
    let area = visible_overlap(&both(0.0, blue), &directions);
    assert!((area - 1.0).abs() < 1e-6, "{area}");
    assert!(visible_overlap(&both(0.0, red), &directions) < 1e-9);
    assert!(visible_overlap(&both(0.0005, blue), &directions) < 1e-9);
    let mut decal = both(0.0, blue);
    decal.decals = 2;
    assert!(visible_overlap(&decal, &directions) < 1e-9);
    // A wide lid just above hides the pair from every ray.
    let mut covered = both(0.0, blue);
    let [a, b, c, d] = [
        [-50.0, 0.1, -50.0],
        [-50.0, 0.1, 50.0],
        [50.0, 0.1, 50.0],
        [50.0, 0.1, -50.0],
    ];
    covered.triangles.extend([([a, b, c], 0), ([a, c, d], 0)]);
    covered.corner_colours.extend([[red; 3]; 2]);
    assert!(visible_overlap(&covered, &directions) < 1e-9);
}

/// A 0.2 m mark flush on a 20 m slope, in either order, far from the origin, where rounding gives their normals
/// and so their planes' distances from the origin slightly different values.
#[test]
fn a_flush_mark_far_from_the_origin_is_found() {
    let directions = ray_directions();
    let at = |x: f32, z: f32| [176.0 + x, 0.3 * x + 0.1 * z, 200.0 + z];
    for (step, mark_first) in (0u8..20).flat_map(|step| [(step, false), (step, true)]) {
        let lo = f32::from(step) * 0.97 + 0.013;
        let mut mesh = OpenModelMesh::default();
        let mut squares = [(0.0, 20.0, [255, 0, 0]), (lo, lo + 0.2, [0, 0, 255])];
        if mark_first {
            squares.reverse();
        }
        for (from, to, colour) in squares {
            let [a, b, c, d] = [at(from, from), at(from, to), at(to, to), at(to, from)];
            mesh.triangles.extend([([a, b, c], 0), ([a, c, d], 0)]);
            mesh.corner_colours.extend([[colour; 3]; 2]);
        }
        let area = visible_overlap(&mesh, &directions);
        assert!(area > 0.04, "mark at {lo}, first {mark_first}: {area}");
    }
}

#[test]
fn the_overlap_list_rejects_new_worse_and_clean_rows() {
    let rows = |all: &[(u16, f64)]| all.iter().copied().collect::<BTreeMap<_, _>>();
    let listed = rows(&[(1, 0.5)]);
    assert!(list_failures(&listed, &rows(&[(1, 0.5)])).is_empty());
    assert!(list_failures(&listed, &rows(&[(1, 0.2)])).is_empty());
    for found in [rows(&[(1, 0.6)]), rows(&[(1, 0.5), (2, 0.1)]), rows(&[])] {
        assert_eq!(list_failures(&listed, &found).len(), 1, "{found:?}");
    }
}

/// A level square of one colour facing up at height `y`, from `from` to `to` in x and z, cut
/// into `cells` by `cells` squares.
fn tiles(y: f32, from: f32, to: f32, cells: u8, colour: [u8; 3]) -> OpenModelMesh {
    let at = |i: u8| from + (to - from) * f32::from(i) / f32::from(cells);
    let mut mesh = OpenModelMesh::default();
    for (i, k) in (0..cells).flat_map(|i| (0..cells).map(move |k| (i, k))) {
        let [a, b, c, d] =
            [(i, k), (i, k + 1), (i + 1, k + 1), (i + 1, k)].map(|(x, z)| [at(x), y, at(z)]);
        mesh.triangles.extend([([a, b, c], 0), ([a, c, d], 0)]);
        mesh.corner_colours.extend([[colour; 3]; 2]);
    }
    mesh
}

/// `meshes` as one mesh, in order.
fn joined(meshes: impl IntoIterator<Item = OpenModelMesh>) -> OpenModelMesh {
    let mut all = OpenModelMesh::default();
    for mesh in meshes {
        all.triangles.extend(mesh.triangles);
        all.corner_colours.extend(mesh.corner_colours);
    }
    all
}

#[test]
fn a_raised_face_of_another_colour_is_listed() {
    let directions = ray_directions();
    let (red, blue) = ([255, 0, 0], [0, 0, 255]);
    let wall = || tiles(0.0, 0.0, 1.0, 1, red);
    let slab = |colour| tiles(0.005, 0.25, 0.75, 1, colour);
    let found = raised_faces(&joined([wall(), slab(blue)]), &directions);
    let [((colour, side), raised)] = found.into_iter().collect::<Vec<_>>()[..] else {
        panic!("one colour and side");
    };
    assert_eq!((colour, side, raised.triangles), (blue, "top", 2));
    assert!((raised.least - 0.005).abs() < 1e-6, "{raised:?}");
    assert!((raised.most - 0.005).abs() < 1e-6, "{raised:?}");
    assert!((raised.area - 0.25).abs() < 1e-6, "{raised:?}");

    let none = |mesh: OpenModelMesh| assert!(raised_faces(&mesh, &directions).is_empty());
    let mut decal = joined([wall(), slab(blue)]);
    decal.decals = 2;
    none(decal);
    none(joined([wall(), slab(red)]));
    // A wide lid just above hides the slab from every ray.
    none(joined([
        wall(),
        slab(blue),
        tiles(0.1005, -50.0, 50.0, 1, red),
    ]));
}

/// No one face of the wall covers half of the stripe, or even [`MIN_AREA`] of it.
#[test]
fn a_stripe_over_a_finely_divided_wall_is_listed() {
    let wall = tiles(0.0, 0.0, 1.0, 40, [255, 0, 0]);
    let stripe = tiles(0.005, 0.25, 0.75, 1, [0, 0, 255]);
    let found = raised_faces(&joined([wall, stripe]), &ray_directions());
    let triangles: Vec<usize> = found.values().map(|r| r.triangles).collect();
    assert_eq!(triangles, [2]);
}

/// The gap is measured over the overlap, so a corner far out does not hide a tilted face.
#[test]
fn a_tilted_face_with_one_corner_far_out_is_listed() {
    let mut mesh = tiles(0.0, 0.0, 20.0, 1, [255, 0, 0]);
    let over = [[0.0, 0.24, 0.0], [0.0, 0.002, 20.0], [20.0, 0.002, 20.0]];
    mesh.triangles.push((over, 0));
    mesh.corner_colours.push([[0, 0, 255]; 3]);
    let found = raised_faces(&mesh, &ray_directions());
    let triangles: Vec<usize> = found.values().map(|r| r.triangles).collect();
    assert_eq!(triangles, [1]);
}

/// The farthest a face may stand in front of another and still be listed, in metres.
const MAX_RAISE: f64 = 0.1;

/// The raised faces of one colour that look one way.
#[derive(Clone, Copy, Debug)]
struct Raised {
    triangles: usize,
    /// The least and greatest distance to a face below, in metres.
    least: f64,
    most: f64,
    /// The faces' own area, in square metres.
    area: f64,
}

/// The faces of `mesh` that may be marks standing off their surface, by colour and by the side
/// they look to.
///
/// A face counts when its overlaps with the faces of other colours that look the same way, from
/// [`PLANE_TOLERANCE`] to [`MAX_RAISE`] behind it, add up to half of it and to more than
/// [`MIN_AREA`], and it can be seen from its middle.
/// Decals and faces looking down are skipped.
fn raised_faces(
    mesh: &OpenModelMesh,
    directions: &[Point],
) -> BTreeMap<([u8; 3], &'static str), Raised> {
    let all: Vec<[Point; 3]> = mesh
        .triangles
        .iter()
        .map(|(corners, _)| corners.map(|p| p.map(f64::from)))
        .collect();
    let faces = solid_faces(mesh);
    let mut found: BTreeMap<([u8; 3], &'static str), Raised> = BTreeMap::new();
    for a in &faces {
        let own = dot(a.cross, a.cross).sqrt() / 2.0;
        let (mut covered, mut least, mut most) = (0.0, f64::MAX, 0.0f64);
        for b in &faces {
            if a.face.colour == b.face.colour || dot(a.face.normal, b.face.normal) < 0.999 {
                continue;
            }
            // Cheap first: the gap at the overlap lies between those at `a`'s corners.
            let at = a
                .face
                .corners
                .map(|c| dot(b.face.normal, sub(c, b.face.corners[0])));
            if at.iter().all(|&g| g > MAX_RAISE) || at.iter().all(|&g| g <= PLANE_TOLERANCE) {
                continue;
            }
            let Some((size, middle)) = overlap(&a.face, &b.face) else {
                continue;
            };
            let gap = dot(b.face.normal, sub(middle, b.face.corners[0]));
            if gap > PLANE_TOLERANCE && gap <= MAX_RAISE {
                covered += size;
                least = least.min(gap);
                most = most.max(gap);
            }
        }
        if covered <= MIN_AREA || covered < 0.5 * own {
            continue;
        }
        let [p, q, r] = a.face.corners;
        let middle = [0, 1, 2].map(|k| (p[k] + q[k] + r[k]) / 3.0 + a.face.normal[k] * 5e-4);
        if !shows(middle, a.face.normal, &all, directions) {
            continue;
        }
        let n = a.face.normal;
        let side = match () {
            () if n[1] > 0.7 => "top",
            () if n[0].abs() > n[2].abs() && n[0] > 0.0 => "+x",
            () if n[0].abs() > n[2].abs() => "-x",
            () if n[2] > 0.0 => "+z",
            () => "-z",
        };
        let raised = found.entry((a.face.colour, side)).or_insert(Raised {
            triangles: 0,
            least,
            most,
            area: 0.0,
        });
        raised.triangles += 1;
        raised.least = raised.least.min(least);
        raised.most = raised.most.max(most);
        raised.area += own;
    }
    found
}

/// The recipes named in this variable, separated by commas, are the only ones printed.
const RECIPES_VARIABLE: &str = "RAISED_RECIPES";

/// Prints each row's [`raised_faces`], one line per colour and side.
///
/// Not a gate: a window sill and a painted stripe look the same to it.
/// It misses:
/// - marks on a face that bends away from the one below by more than about 2.5 degrees;
/// - marks in their base's own colour, or more than [`MAX_RAISE`] out;
/// - triangles less than half over a face behind, or with no more than [`MIN_AREA`] covered;
/// - faces seen only from below, or whose middle is hidden while an edge shows;
/// - a colour that differs only at a triangle's second or third corner.
#[test]
#[ignore = "a list to read, not a check"]
fn print_raised_faces() {
    let directions = ray_directions();
    let recipes: BTreeMap<u16, String> = super::stunt_gen_gates::stunt_gen_pack()
        .recipe
        .into_iter()
        .map(|row| (row.id, row.recipe))
        .collect();
    let wanted = std::env::var(RECIPES_VARIABLE).unwrap_or_default();
    let wanted: Vec<&str> = wanted.split(',').filter(|name| !name.is_empty()).collect();
    for name in &wanted {
        assert!(
            recipes.values().any(|recipe| recipe == name),
            "{RECIPES_VARIABLE}: no row uses the recipe {name}"
        );
    }
    for (prop, _, mesh) in stunt_gen_models() {
        let recipe = &recipes[&prop.id];
        if !wanted.is_empty() && !wanted.contains(&recipe.as_str()) {
            continue;
        }
        let mesh = mesh.fitted(prop.min, prop.max);
        for (([r, g, b], side), raised) in raised_faces(&mesh, &directions) {
            println!(
                "{:#06X} {recipe} #{r:02x}{g:02x}{b:02x} {side}: {} triangles, \
                 {:.1}-{:.1} mm, {:.3} m^2",
                prop.id,
                raised.triangles,
                raised.least * 1e3,
                raised.most * 1e3,
                raised.area
            );
        }
    }
}
