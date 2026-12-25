//! Gate on overlapping faces in the committed stunt-gen pack (#3522): two faces of different
//! colours in the same place, which flicker because neither is in front.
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

/// The total area of `mesh`'s visible overlapping pairs, in square metres.
fn visible_overlap(mesh: &OpenModelMesh, directions: &[Point]) -> f64 {
    let mut all = Vec::new();
    let mut faces = Vec::new();
    let first_decal = mesh.triangles.len() - mesh.decals;
    for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
        let corners = corners.map(|p| p.map(f64::from));
        all.push(corners);
        if index >= first_decal {
            continue;
        }
        let normal = cross(sub(corners[1], corners[0]), sub(corners[2], corners[0]));
        let length = dot(normal, normal).sqrt();
        if length < 1e-9 {
            continue;
        }
        let normal = normal.map(|x| x / length);
        if normal[1] < -0.9 {
            continue;
        }
        faces.push(Face {
            corners,
            normal,
            offset: dot(normal, corners[0]),
            colour: mesh.corner_colours[index][0],
        });
    }
    let mut total = 0.0;
    for (i, a) in faces.iter().enumerate() {
        for b in &faces[i + 1..] {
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
            let shows = directions.iter().any(|&d| {
                d[1] >= -0.05 && dot(d, a.normal) > 0.15 && !all.iter().any(|t| hits(origin, d, t))
            });
            if shows {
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
#[test]
#[ignore]
#[allow(warnings, clippy::all, clippy::pedantic)]
fn zz_census() {
    let directions = ray_directions();
    let names: BTreeMap<u16, (String, String)> = super::stunt_gen_gates::stunt_gen_pack().recipe.iter()
        .map(|r| (r.id, (r.recipe.clone(), format!("{:?}", r.params).replace('\n', " ")))).collect();
    for (prop, budget, mesh) in stunt_gen_models() {
        let mesh = mesh.fitted(prop.min, prop.max);
        let flush = visible_overlap(&mesh, &directions);
        let nd = mesh.triangles.len() - mesh.decals;
        let mut all = Vec::new();
        let mut faces = Vec::new();
        for (i, (c, _)) in mesh.triangles.iter().enumerate().take(nd) {
            let c = c.map(|p| p.map(f64::from));
            all.push(c);
            let n = cross(sub(c[1], c[0]), sub(c[2], c[0]));
            let l = dot(n, n).sqrt();
            if l < 1e-9 { continue; }
            let n = n.map(|x| x / l);
            if n[1] < -0.9 { continue; }
            faces.push((Face { corners: c, normal: n, offset: dot(n, c[0]), colour: mesh.corner_colours[i][0] }, l / 2.0));
        }
        // raised triangle index -> (least gap, area over base)
        let mut raised: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
        for (i, (a, asize)) in faces.iter().enumerate() {
            for (j, (b, _)) in faces.iter().enumerate() {
                if i == j || a.colour == b.colour || dot(a.normal, b.normal) < 0.999 { continue; }
                let gap = a.offset - b.offset;
                if gap < -1.0 || gap > 1.0 { continue; }
                let Some((size, middle)) = overlap(a, b) else { continue };
                let gap = dot(b.normal, sub(middle, b.corners[0]));
                if size <= MIN_AREA || size < 0.5 * asize || gap <= PLANE_TOLERANCE || gap > 0.60 { continue; }
                let e = raised.entry(i).or_insert((9.0, 0.0));
                e.0 = e.0.min(gap);
                e.1 += size;
            }
        }
        let mut clus: BTreeMap<([u8; 3], &str), (usize, f64, f64, f64)> = BTreeMap::new();
        let mut bins = [0usize; 6];
        let mut area = [0.0f64; 6];
        for (&i, &(gap, _)) in &raised {
            let (a, size) = &faces[i];
            let m = [0, 1, 2].map(|k| (a.corners[0][k] + a.corners[1][k] + a.corners[2][k]) / 3.0 + a.normal[k] * 5e-4);
            if !directions.iter().any(|&d| d[1] >= -0.05 && dot(d, a.normal) > 0.15 && !all.iter().any(|t| hits(m, d, t))) { continue; }
            let k = if gap < 0.005 { 0 } else if gap < 0.02 { 1 } else if gap < 0.05 { 2 } else if gap < 0.10 { 3 } else if gap < 0.25 { 4 } else { 5 };
            bins[k] += 1;
            let n = a.normal; let side = if n[1] > 0.7 { "top" } else if n[0].abs() > n[2].abs() { if n[0] > 0.0 { "+x" } else { "-x" } } else if n[2] > 0.0 { "+z" } else { "-z" };
            let e = clus.entry((a.colour, side)).or_insert((0, 9.0, 0.0, 0.0)); e.0 += 1; e.1 = e.1.min(gap); e.2 = e.2.max(gap); e.3 += size;
            area[k] += size;
        }
        let (name, params) = &names[&prop.id];
        for ((c, side), (n, lo, hi, ar)) in &clus { println!("CLU\t{:#06X}\t{name}\t{:02x}{:02x}{:02x}\t{side}\t{n}\t{:.0}-{:.0}mm\t{:.2}m2", prop.id, c[0], c[1], c[2], lo * 1e3, hi * 1e3, ar); }
        println!("CEN\t{:#06X}\t{name}\t{}\t{}\t{}\t{:.3}\t{:?}\t{:.1?}\t{}", prop.id, mesh.triangles.len(), budget, mesh.decals, flush, bins, area, params.chars().take(300).collect::<String>());
    }
}
