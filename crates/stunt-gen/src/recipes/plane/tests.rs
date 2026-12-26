//! The plane recipe's tests: every committed plane recipe row at its real box and
//! `(tris, placed)` budget, the shared harness over rows holding every part and mark,
//! joints against today's builder, and marks against the faces they paint.

use super::*;
use crate::model::Model;
use crate::recipe::Site;
use crate::solid::{dot, facet};
use crate::testing::{CheckOpts, RecipeCase, RowSite, check_recipe, check_rows};
use std::collections::HashMap;
use stunt_core::contracts::GroundKind;
use stunt_core::world::{
    Dome, EngineKind, Hull, Pilot, Pose, PropClass, PropOpenModel, TailKind, open_model_shape,
};

/// One committed row: its spec, real box, `(tris, placed)` budget and inline TOML.
struct Row {
    id: u16,
    spec: PlaneSpec,
    min: [f32; 3],
    max: [f32; 3],
    tris: u32,
    placed: u32,
    toml: &'static str,
}

impl Row {
    /// The box's size, as a recipe site takes it.
    fn size(&self) -> [f32; 3] {
        [0, 1, 2].map(|a| self.max[a] - self.min[a])
    }

    /// The recipe budget `budget(tris, placed)` for this row.
    fn budget(&self) -> u32 {
        crate::budget(self.tris, self.placed)
    }
}

/// A plane recipe row: its `params` are the spec, aircraft name included.
#[derive(serde::Deserialize)]
struct PlaneRow {
    id: u32,
    #[serde(default, rename = "recipe")]
    _recipe: Option<String>,
    #[serde(rename = "params")]
    spec: PlaneSpec,
}

/// The plane recipe file.
#[derive(serde::Deserialize)]
struct PlanesFile {
    recipe: Vec<PlaneRow>,
}

/// A `props/planes.toml` row's box.
#[derive(serde::Deserialize)]
struct PropRow {
    id: u32,
    min: [f32; 3],
    max: [f32; 3],
}

/// The `props/planes.toml` file.
#[derive(serde::Deserialize)]
struct PropsFile {
    prop: Vec<PropRow>,
}

/// `value` as an inline TOML table, for `toml_row`.
fn inline(value: &toml::Value) -> String {
    match value {
        toml::Value::String(s) => format!("{s:?}"),
        toml::Value::Integer(i) => i.to_string(),
        toml::Value::Float(f) => {
            let text = f.to_string();
            if text.contains(['.', 'e', 'E']) {
                text
            } else {
                format!("{text}.0")
            }
        }
        toml::Value::Boolean(b) => b.to_string(),
        toml::Value::Datetime(d) => d.to_string(),
        toml::Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(inline).collect();
            format!("[{}]", parts.join(", "))
        }
        toml::Value::Table(table) => {
            let parts: Vec<String> = table
                .iter()
                .map(|(k, v)| format!("{k} = {}", inline(v)))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
    }
}

/// Each id's `(tris, placed)` from `shapes.csv` (its `near` column) plus `far-shapes.csv`.
fn shape_budgets() -> HashMap<u32, (u32, u32)> {
    const SHAPES: &str = include_str!("../../../../../data/open/shapes.csv");
    const FAR: &str = include_str!("../../../../../data/open/far-shapes.csv");
    let mut lines = SHAPES.lines();
    let header: Vec<&str> = lines.next().unwrap_or_default().split(',').collect();
    let (itris, inear) = (
        header
            .iter()
            .position(|h| *h == "tris")
            .unwrap_or(usize::MAX),
        header
            .iter()
            .position(|h| *h == "near")
            .unwrap_or(usize::MAX),
    );
    let mut budgets: HashMap<u32, (u32, u32)> = HashMap::new();
    for line in lines {
        let fields: Vec<&str> = line.split(',').collect();
        let parse_id = |text: &str| u32::from_str_radix(text.trim_start_matches("0x"), 16);
        let (Some(id), Some(tris)) = (
            fields.first().and_then(|t| parse_id(t).ok()),
            fields.get(itris).and_then(|t| t.parse().ok()),
        ) else {
            continue;
        };
        let near: u32 = fields.get(inear).and_then(|t| t.parse().ok()).unwrap_or(0);
        budgets.insert(id, (tris, near));
    }
    for line in FAR.lines().skip(1) {
        let fields: Vec<&str> = line.split(',').collect();
        let (Some(first), Some(last)) = (fields.first(), fields.last()) else {
            continue;
        };
        let Ok(id) = u32::from_str_radix(first.trim_start_matches("0x"), 16) else {
            continue;
        };
        let Ok(placed) = last.parse::<u32>() else {
            continue;
        };
        if let Some((_, nearer)) = budgets.get_mut(&id) {
            *nearer = nearer.saturating_add(placed);
        }
    }
    budgets
}

/// All 52 rows of the plane recipe file with their props boxes and shape budgets.
fn rows() -> Vec<Row> {
    const PLANES: &str = include_str!("../../../../../data/open/packs/stunt-gen/plane.toml");
    const PROPS: &str = include_str!("../../../../../data/open/props/planes.toml");
    let file: PlanesFile = toml::from_str(PLANES).expect("plane.toml reads");
    let props: PropsFile = toml::from_str(PROPS).expect("props/planes.toml reads");
    let boxes: HashMap<u32, ([f32; 3], [f32; 3])> = props
        .prop
        .into_iter()
        .map(|p| (p.id, (p.min, p.max)))
        .collect();
    let budgets = shape_budgets();
    assert_eq!(file.recipe.len(), 52, "plane.toml row count");
    file.recipe
        .into_iter()
        .map(|row| {
            assert!(
                !row.spec.aircraft.is_empty(),
                "row {:#06X} names no aircraft",
                row.id
            );
            let id = u16::try_from(row.id).expect("a prop id fits u16");
            let (min, max) = boxes
                .get(&row.id)
                .copied()
                .unwrap_or_else(|| panic!("{id:#06X} is in props/planes.toml"));
            let (tris, placed) = budgets
                .get(&row.id)
                .copied()
                .unwrap_or_else(|| panic!("{id:#06X} is in shapes.csv"));
            let value = toml::Value::try_from(&row.spec).expect("a plane row serializes to TOML");
            let toml: &'static str = Box::leak(inline(&value).into_boxed_str());
            Row {
                id,
                spec: row.spec,
                min,
                max,
                tris,
                placed,
                toml,
            }
        })
        .collect()
}

/// The row with `id`, or a panic naming it.
fn row(all: &[Row], id: u16) -> &Row {
    all.iter()
        .find(|r| r.id == id)
        .unwrap_or_else(|| panic!("{id:#06X} is a plane row"))
}

/// A harness case for `row`.
fn case(row: &Row) -> RecipeCase<'static, PlaneSpec> {
    RecipeCase {
        label: Box::leak(format!("{:#06X}", row.id).into_boxed_str()),
        params: row.spec.clone(),
        toml: row.toml,
        flat: false,
    }
}

/// A mesh built directly at `row`'s box and budget.
fn direct(spec: &PlaneSpec, size: [f32; 3], budget: u32) -> stunt_core::world::OpenModelMesh {
    let site = Site {
        size,
        seed: 0,
        budget,
    };
    let mut m = Model::new();
    Plane::build(spec, &site, &mut m);
    m.finish_with(size, Plane::FIT)
}

/// The non-decal triangles' least and greatest corners.
fn face_extents(mesh: &stunt_core::world::OpenModelMesh) -> ([f32; 3], [f32; 3]) {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for (corners, _) in mesh
        .triangles
        .iter()
        .take(mesh.triangles.len().saturating_sub(mesh.decals))
    {
        for p in corners {
            for a in 0..3 {
                lo[a] = lo[a].min(p[a]);
                hi[a] = hi[a].max(p[a]);
            }
        }
    }
    (lo, hi)
}

#[test]
fn check_refuses_only_nonfinite_sizes_and_places_and_oversized_counts() {
    let all = rows();
    let base = row(&all, 0x7F02).spec.clone();
    assert!(Plane::check(&base).is_ok(), "the F-86 row is refused");
    // Every part a committed row uses is accepted.
    let mut wide = base.clone();
    wide.hulls = vec![Hull {
        paint: Ramp::White,
        edge: 0.4,
        stations: vec![[0.0, 1.0, 0.0, 0.5, 0.9, 0.1]],
    }];
    wide.struts = true;
    wide.dome = Some(Dome {
        along: 0.3,
        height: 2.6,
        radius: 0.13,
        thickness: 0.035,
        paint: Ramp::White,
    });
    wide.pilot = Some(Pilot {
        pose: Pose::Prone,
        at: [0.5, 0.4, 0.6],
        size: 0.3,
        suit: Ramp::Red,
        helmet: Ramp::Black,
    });
    if let Some(wing) = wide.wings.first_mut() {
        wing.pattern = Some(stunt_core::world::WingPattern {
            colours: [Ramp::Black, Ramp::Yellow],
            cells: [2, 2],
        });
    }
    if let Some(tail) = wide.tail.as_mut() {
        tail.kind = TailKind::Twin;
    }
    wide.markings.fin_flash = vec![Ramp::Red];
    wide.markings.fin_band = Some(Ramp::Yellow);
    wide.markings.wingtips = Some(Ramp::Red);
    assert!(
        Plane::check(&wide).is_ok(),
        "a row with every part is refused"
    );
    // A non-finite size or place is refused.
    let mut bad = base.clone();
    if let Some(f) = bad.fuselage.as_mut() {
        f.half_width = f32::NAN;
    }
    assert!(Plane::check(&bad).is_err(), "a NaN half-width is accepted");
    let mut bad = base.clone();
    if let Some(wing) = bad.wings.first_mut() {
        wing.sweep = f32::INFINITY;
    }
    assert!(Plane::check(&bad).is_err(), "an infinite sweep is accepted");
    // More than 8 wings or 8 engines is refused.
    let mut many = base.clone();
    while many.wings.len() <= 8 {
        let wing = *many.wings.first().expect("a wing");
        many.wings.push(wing);
    }
    assert!(Plane::check(&many).is_err(), "9 wings are accepted");
    let mut many = base;
    while many.engines.len() <= 8 {
        let engine = many
            .engines
            .first()
            .copied()
            .unwrap_or_else(|| *row(&all, 0x7F06).spec.engines.first().expect("an engine"));
        many.engines.push(engine);
    }
    assert!(Plane::check(&many).is_err(), "9 engines are accepted");
}

#[test]
fn every_row_passes_check_rows_at_its_real_box() {
    let all = rows();
    let cases: Vec<(RecipeCase<'static, PlaneSpec>, Vec<RowSite>)> = all
        .iter()
        .map(|r| (case(r), vec![(r.size(), (r.tris, r.placed))]))
        .collect();
    // Each case carries its own site slice; build them owned through leaked boxes.
    let owned: Vec<(RecipeCase<'static, PlaneSpec>, &[RowSite])> = cases
        .iter()
        .map(|(c, s)| {
            (c.clone(), {
                let leaked: &'static [RowSite] = Box::leak(s.clone().into_boxed_slice());
                leaked
            })
        })
        .collect();
    check_rows::<Plane>(
        &owned,
        CheckOpts {
            fit: Plane::FIT,
            closed_solids: false,
            allow_empty: false,
        },
    );
}

#[test]
fn every_row_fills_its_box_within_a_millimetre() {
    for r in rows() {
        let mesh = direct(&r.spec, r.size(), r.budget());
        assert!(!mesh.triangles.is_empty(), "{:#06X}: nothing drawn", r.id);
        let (lo, hi) = face_extents(&mesh);
        let size = r.size();
        let want_lo = [-size[0] / 2.0, 0.0, -size[2] / 2.0];
        let want_hi = [size[0] / 2.0, size[1], size[2] / 2.0];
        for a in 0..3 {
            assert!(
                (lo[a] - want_lo[a]).abs() <= 1e-3 && (hi[a] - want_hi[a]).abs() <= 1e-3,
                "{:#06X} axis {a}: got {lo:?}..{hi:?}, want {want_lo:?}..{want_hi:?}",
                r.id
            );
        }
    }
}

/// Rows between them holding every part and mark.
const HARNESS_IDS: [u16; 14] = [
    0x7F02, 0x7F03, 0x7F07, 0x7F0C, 0x7F11, 0x7F12, 0x7F15, 0x7F1A, 0x7F1F, 0x7F22, 0x7F2A, 0x7F30,
    0x7F35, 0x7F37,
];

#[test]
fn every_part_row_passes_check_recipe() {
    // A hull or pilot row that cannot pass made-up boxes is covered by check_rows at
    // its real box instead (see every_row_passes_check_rows_at_its_real_box); this test
    // keeps every part over all the rows it can hold.
    let all = rows();
    let cases: Vec<RecipeCase<'static, PlaneSpec>> =
        HARNESS_IDS.iter().map(|&id| case(row(&all, id))).collect();
    let budgets: Vec<(u32, u32)> = HARNESS_IDS
        .iter()
        .map(|&id| {
            let r = row(&all, id);
            (r.tris, r.placed)
        })
        .collect();
    check_recipe::<Plane>(
        &cases,
        &budgets,
        CheckOpts {
            fit: Plane::FIT,
            closed_solids: false,
            allow_empty: false,
        },
    );
}

/// Today's builder on the prop's real box, for pivot comparison.
fn today(spec: &PlaneSpec, min: [f32; 3], max: [f32; 3]) -> Vec<(u16, [f32; 3], [f32; 3])> {
    let prop = PropOpenModel {
        id: 1,
        min,
        max,
        class: PropClass::Plane,
        solid: false,
        pass_through: false,
        hide_inside: None,
        flat: false,
        sprite: false,
        plane: Some(spec.clone()),
        mesh: None,
        colour: None,
        dressing: None,
        scatter: None,
    };
    let centre = [0, 1, 2].map(|a| f32::midpoint(min[a], max[a]));
    open_model_shape(&prop)
        .joint_turns()
        .map(|t| {
            (
                t.operand,
                t.axis,
                [
                    t.pivot[0] - centre[0],
                    t.pivot[1] - min[1],
                    t.pivot[2] - centre[2],
                ],
            )
        })
        .collect()
}

/// The rows that already fill their box as built today, whose pivots the fit does not move.
const FILLED_TODAY: [u16; 22] = [
    0x7F02, 0x7F09, 0x7F0A, 0x7F0B, 0x7F0C, 0x7F0D, 0x7F0F, 0x7F10, 0x7F12, 0x7F16, 0x7F17, 0x7F1E,
    0x7F20, 0x7F21, 0x7F22, 0x7F23, 0x7F2B, 0x7F2C, 0x7F2E, 0x7F30, 0x7F32, 0x7F35,
];

#[test]
fn joints_match_todays_builder_for_all_52() {
    for r in rows() {
        let mesh = direct(&r.spec, r.size(), r.budget());
        let ours: Vec<(u16, [f32; 3], [f32; 3])> = mesh
            .joints
            .iter()
            .map(|j| (j.operand, j.axis, j.pivot))
            .collect();
        let theirs = today(&r.spec, r.min, r.max);
        let key = |list: &[(u16, [f32; 3], [f32; 3])]| {
            let mut keys: Vec<(u16, [f32; 3])> = list.iter().map(|(o, a, _)| (*o, *a)).collect();
            keys.sort_by(|a, b| {
                a.0.cmp(&b.0)
                    .then_with(|| a.1.partial_cmp(&b.1).unwrap_or(core::cmp::Ordering::Equal))
            });
            keys
        };
        assert_eq!(
            key(&ours),
            key(&theirs),
            "{:#06X}: joint count, operands and axes",
            r.id
        );
        // A pivot lies on its own leg or hub: inside its joint triangles' bounds.
        for joint in &mesh.joints {
            let (range, pivot) = (&joint.triangles, joint.pivot);
            let mut lo = [f32::INFINITY; 3];
            let mut hi = [f32::NEG_INFINITY; 3];
            for (corners, _) in mesh.triangles.get(range.clone()).unwrap_or(&[]) {
                for p in corners {
                    for a in 0..3 {
                        lo[a] = lo[a].min(p[a]);
                        hi[a] = hi[a].max(p[a]);
                    }
                }
            }
            assert!(
                (0..3).all(|a| pivot[a] >= lo[a] - 1e-3 && pivot[a] <= hi[a] + 1e-3),
                "{:#06X}: pivot {pivot:?} off its leg or hub {lo:?}..{hi:?}",
                r.id
            );
        }
        if !FILLED_TODAY.contains(&r.id) {
            continue;
        }
        // Each of today's pivots sits within 0.05 m of a distinct one of ours.
        let mut used = vec![false; ours.len()];
        for (operand, axis, pivot) in &theirs {
            let mut best: Option<(usize, f32)> = None;
            for (i, (o, a, p)) in ours.iter().enumerate() {
                if used[i] || o != operand || (*a).map(f32::to_bits) != (*axis).map(f32::to_bits) {
                    continue;
                }
                let d = (p[0] - pivot[0]).powi(2)
                    + (p[1] - pivot[1]).powi(2)
                    + (p[2] - pivot[2]).powi(2);
                if best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((i, d));
                }
            }
            let (i, d) = best.unwrap_or_else(|| panic!("{:#06X}: no match for {operand:#x}", r.id));
            used[i] = true;
            assert!(
                d.sqrt() <= 0.05,
                "{:#06X}: pivot {pivot:?} is {} m from ours",
                r.id,
                d.sqrt()
            );
        }
    }
}

/// The distance from `p` to the triangle `a b c`.
fn dist_point_triangle(p: [f32; 3], [a, b, c]: [[f32; 3]; 3]) -> f32 {
    let sub = |x: [f32; 3], y: [f32; 3]| [x[0] - y[0], x[1] - y[1], x[2] - y[2]];
    let dot = |x: [f32; 3], y: [f32; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
    let ab = sub(b, a);
    let ac = sub(c, a);
    let ap = sub(p, a);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    let closest = if d1 <= 0.0 && d2 <= 0.0 {
        a
    } else {
        let bc_p = sub(p, b);
        let (d3, d4) = (dot(ab, bc_p), dot(ac, bc_p));
        if d3 >= 0.0 && d4 <= d3 {
            b
        } else {
            let vc = d1 * d4 - d3 * d2;
            if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
                let v = d1 / (d1 - d3);
                [a[0] + v * ab[0], a[1] + v * ab[1], a[2] + v * ab[2]]
            } else {
                let (d5, d6) = (dot(sub(p, c), ab), dot(sub(p, c), ac));
                if d6 >= 0.0 && d5 <= d6 {
                    c
                } else {
                    let vb = d5 * d2 - d1 * d6;
                    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
                        let w = d2 / (d2 - d6);
                        [a[0] + w * ac[0], a[1] + w * ac[1], a[2] + w * ac[2]]
                    } else {
                        let va = d3 * d6 - d5 * d4;
                        if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
                            let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
                            let ba = sub(b, c);
                            [b[0] + w * ba[0], b[1] + w * ba[1], b[2] + w * ba[2]]
                        } else {
                            let denom = 1.0 / (va + vb + vc);
                            let v = vb * denom;
                            let w = vc * denom;
                            [
                                a[0] + ab[0] * v + ac[0] * w,
                                a[1] + ab[1] * v + ac[1] * w,
                                a[2] + ab[2] * v + ac[2] * w,
                            ]
                        }
                    }
                }
            }
        }
    };
    let d = sub(p, closest);
    dot(d, d).sqrt()
}

/// The signed area of a ring in its frame's `(s, t)` metres, scaled to square metres.
fn ring_area(frame: &crate::space::FaceFrame, ring: &[[f32; 2]]) -> f32 {
    let signed: f32 = ring
        .iter()
        .zip(ring.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum::<f32>()
        / 2.0;
    let (uu, vv, uv) = (
        frame.u.iter().zip(frame.u).map(|(a, b)| a * b).sum::<f32>(),
        frame.v.iter().zip(frame.v).map(|(a, b)| a * b).sum::<f32>(),
        frame.u.iter().zip(frame.v).map(|(a, b)| a * b).sum::<f32>(),
    );
    signed.abs() * (uu * vv - uv * uv).max(0.0).sqrt()
}

fn unit3(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 0.0 { v.map(|c| c / l) } else { v }
}

/// Lays `marks` on `model` in order at `size`, spending `ledger` as the build does, and
/// asserts each mark is affordable, lands on the body in `base`, and covers its ring.
fn check_marks(
    model: &mut Model,
    ledger: &mut Budget,
    marks: &[markings::Mark],
    size: [f32; 3],
    base: &[[[f32; 3]; 3]],
    id: u16,
) {
    let mut prev_len = model
        .clone()
        .finish_with(size, FitMode::Exact)
        .triangles
        .len();
    for (mi, mark) in marks.iter().enumerate() {
        let added = model.try_decal(ledger, &mark.frame, mark.reach, &mark.ring, mark.colour);
        assert!(added, "{id:#06X} mark {mi}: refused");
        let mesh = model.clone().finish_with(size, FitMode::Exact);
        // Within 0.03 m of the body it paints: every vertex of the decal this
        // mark added sits that close to a body face (they are lifted onto the
        // faces they paint).
        let farthest = mesh
            .triangles
            .iter()
            .skip(prev_len)
            .flat_map(|(tri, _)| tri.iter().copied())
            .map(|p| {
                base.iter()
                    .map(|tri| dist_point_triangle(p, *tri))
                    .fold(f32::INFINITY, f32::min)
            })
            .fold(0.0, f32::max);
        assert!(
            farthest <= 0.03,
            "{id:#06X} mark {mi}: a vertex {farthest} m from the body"
        );
        let n = unit3(mark.frame.normal());
        let project = |p: [f32; 3]| {
            let d = [
                p[0] - mark.frame.o[0],
                p[1] - mark.frame.o[1],
                p[2] - mark.frame.o[2],
            ];
            let k = d[0] * n[0] + d[1] * n[1] + d[2] * n[2];
            [p[0] - k * n[0], p[1] - k * n[1], p[2] - k * n[2]]
        };
        let mut area = 0.0f32;
        let mut surface = 0.0f32;
        for (tri, _) in mesh.triangles.iter().skip(prev_len) {
            let [a, bb, c] = tri.map(project);
            let u = [bb[0] - a[0], bb[1] - a[1], bb[2] - a[2]];
            let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let cx = u[1] * v[2] - u[2] * v[1];
            let cy = u[2] * v[0] - u[0] * v[2];
            let cz = u[0] * v[1] - u[1] * v[0];
            area += (cx * cx + cy * cy + cz * cz).sqrt() / 2.0;
            let nn = facet(*tri);
            surface += dot(nn, nn).sqrt() / 2.0;
        }
        prev_len = mesh.triangles.len();
        let want = ring_area(&mark.frame, &mark.ring);
        // Either measure may carry a folded piece: projected onto the ring's
        // plane or following the curved surface it paints. Missing paint fails both.
        let covers = |got: f32| want > 0.0 && (got - want).abs() <= 0.05 * want + 1e-6;
        assert!(
            covers(area) || covers(surface),
            "{id:#06X} mark {mi}: decal area {area} (surface {surface}) vs ring {want}"
        );
    }
}

#[test]
fn every_mark_is_affordable_and_covers_its_ring() {
    for r in rows() {
        let size = r.size();
        let budget = r.budget();
        let placed = place(&r.spec);
        let (inner, _) = fitted_inner(&placed, size, budget);
        let mut ledger = Budget(budget);
        let aspect = size[1] / size[0].max(f32::EPSILON);
        let outer = Box3::from_size(size).unwrap_or(Box3::ZERO);
        let body = crew::body_scale(placed.pilot, outer);
        // The build lays its marks before the fuselage-top attachments (cabin, canopy,
        // dome), so no face of theirs lies within a mark's reach; this base leaves
        // them out the same way (`struts` also defeats the cabin's rule).
        let mut early = placed.clone();
        early.canopy = None;
        early.dome = None;
        early.struts = true;
        let (mut model, _joints, _) = build_static(&early, inner, aspect, body, &mut ledger, false);
        let mut marks = markings::marks(&placed, inner, true, true);
        markings::fin_marks(&placed, inner, &mut marks);
        if marks.is_empty() {
            continue;
        }
        let base_mesh = model.clone().finish_with(size, FitMode::Exact);
        assert_eq!(base_mesh.decals, 0, "{:#06X}: base carries decals", r.id);
        let base: Vec<[[f32; 3]; 3]> = base_mesh.triangles.iter().map(|(t, _)| *t).collect();
        check_marks(&mut model, &mut ledger, &marks, size, &base, r.id);
    }
}

/// Triangle counts of `spec` and of `variant`, built generously at `size`.
fn counts(spec: &PlaneSpec, variant: &PlaneSpec, size: [f32; 3]) -> (usize, usize) {
    (
        direct(spec, size, 100_000).triangles.len(),
        direct(variant, size, 100_000).triangles.len(),
    )
}

#[test]
fn removing_each_part_removes_triangles() {
    let all = rows();
    let check = |label: &str, id: u16, variant: &dyn Fn(&mut PlaneSpec)| {
        let r = row(&all, id);
        let mut changed = r.spec.clone();
        variant(&mut changed);
        let (with, without) = counts(&r.spec, &changed, r.size());
        assert!(
            without < with,
            "{label} ({id:#06X}): removing it keeps {without} of {with} triangles"
        );
    };
    check("struts", 0x7F37, &|s| s.struts = false);
    check("twin fins", 0x7F17, &|s| {
        if let Some(tail) = s.tail.as_mut() {
            tail.kind = TailKind::Conventional;
        }
    });
    check("T-tail", 0x7F12, &|s| s.tail = None);
    check("hull", 0x7F1F, &|s| s.hulls.clear());
    check("high-wing cabin", 0x7F11, &|s| {
        if let Some(wing) = s.wings.first_mut() {
            wing.mount = -1.0;
        }
    });
    check("pusher propeller", 0x7F07, &|s| {
        s.engines.retain(|e| e.kind != EngineKind::Pusher);
    });
    check("seated pilot", 0x7F07, &|s| s.pilot = None);
    check("prone pilot", 0x7F03, &|s| s.pilot = None);
    check("radar dome", 0x7F30, &|s| s.dome = None);
    check("rider plane", 0x7F35, &|s| s.rider = None);
}

#[test]
fn a_hull_covered_engine_gets_no_pylon() {
    let all = rows();
    let r = row(&all, 0x7F1F);
    let placed = place(&r.spec);
    let b = Box3::from_size(r.size()).expect("a box");
    let mut covered = 0;
    for e in &placed.engines {
        if e.kind != EngineKind::Jet {
            continue;
        }
        let zs = [e.at[2] - e.length, e.at[2]];
        if surfaces::hull_covers(&placed.hulls, e.at[0], zs, e.at[1]) {
            covered += 1;
            assert!(
                surfaces::pylon_model(e, &placed, b).is_none(),
                "0x7F1F: a hull-covered engine still gets a pylon"
            );
        }
    }
    assert!(covered > 0, "0x7F1F: no engine is hull-covered");
}

#[test]
fn a_rider_turns_nothing() {
    let all = rows();
    let r = row(&all, 0x7F35);
    let mesh = direct(&r.spec, r.size(), r.budget());
    let mut host = r.spec.clone();
    host.rider = None;
    let theirs = today(&host, r.min, r.max);
    let key = |list: &[(u16, [f32; 3], [f32; 3])]| {
        let mut keys: Vec<(u16, [f32; 3])> = list.iter().map(|(o, a, _)| (*o, *a)).collect();
        keys.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.partial_cmp(&b.1).unwrap_or(core::cmp::Ordering::Equal))
        });
        keys
    };
    let ours: Vec<(u16, [f32; 3], [f32; 3])> = mesh
        .joints
        .iter()
        .map(|j| (j.operand, j.axis, j.pivot))
        .collect();
    assert_eq!(
        key(&ours),
        key(&theirs),
        "0x7F35: the rider added or dropped a turning joint"
    );
}

#[test]
fn blue_level_faces_are_plain_ground_marks_included() {
    let all = rows();
    let r = row(&all, 0x7F02);
    let mut spec = r.spec.clone();
    if let Some(f) = spec.fuselage.as_mut() {
        f.paint = Ramp::Blue;
    }
    for wing in &mut spec.wings {
        wing.paint = Ramp::Blue;
    }
    if let Some(tail) = spec.tail.as_mut() {
        tail.paint = Ramp::Blue;
    }
    spec.markings.fin_flash = vec![Ramp::Blue, Ramp::White];
    let mesh = direct(&spec, r.size(), r.budget());
    let slots: Vec<_> = mesh.materials.slots().copied().collect();
    let mut level_blue = 0;
    let mut level_blue_decal = 0;
    for (i, ((corners, _), colours)) in mesh.triangles.iter().zip(&mesh.corner_colours).enumerate()
    {
        let n = facet(*corners);
        let len = dot(n, n).sqrt();
        if len <= 1e-12 || (n[1] / len).abs() < 0.9 {
            continue;
        }
        if !colours.iter().all(|c| blue_shade(*c)) {
            continue;
        }
        level_blue += 1;
        if i >= mesh.triangles.len().saturating_sub(mesh.decals) {
            level_blue_decal += 1;
        }
        let slot = mesh.material_slot(i);
        assert_eq!(
            slots.get(usize::from(slot)).map(|m| m.ground),
            Some(GroundKind::Plain),
            "a level blue face #{i} is not plain ground"
        );
    }
    assert!(level_blue > 0, "no level blue face was drawn");
    assert!(level_blue_decal > 0, "no level blue mark was drawn");
}

#[test]
fn flat_wings_and_fins_take_a_shade_by_their_facing() {
    // A wing's level faces and its upright edges take different shades of the paint, so
    // the edges read; no wing, fin or tailplane face is smooth-shaded.
    let up = surfaces::shaded(swatch::WHITE, [0.0, 1.0, 0.0]);
    let side = surfaces::shaded(swatch::WHITE, [1.0, 0.0, 0.0]);
    let front = surfaces::shaded(swatch::WHITE, [0.0, 0.0, 1.0]);
    assert!(
        up != side && up != front,
        "the level shade matches an upright edge: up {up:?}, side {side:?}, front {front:?}"
    );
    let all = rows();
    let r = row(&all, 0x7F02);
    let b = Box3::from_size(r.size()).expect("a box");
    let placed = place(&r.spec);
    let mut parts = surfaces::tail_models(&placed, b);
    assert!(!parts.is_empty(), "no fin or tailplane");
    for wing in &placed.wings {
        parts.extend(surfaces::wing_models(wing, b));
    }
    for part in parts {
        let mesh = part.finish_with(r.size(), FitMode::Exact);
        assert!(!mesh.triangles.is_empty(), "an empty part");
        assert!(mesh.smooth.is_empty(), "a smooth-shaded wing or tail face");
    }
}

#[test]
fn the_floor_budget_keeps_fuselage_wings_and_tail() {
    let all = rows();
    let r = row(&all, 0x7F02);
    let mesh = direct(&r.spec, r.size(), Plane::FLOOR);
    assert!(
        mesh.triangles.len() >= 138,
        "0x7F02: {} triangles at the floor budget",
        mesh.triangles.len()
    );
    let red = mesh
        .corner_colours
        .iter()
        .flat_map(|cs| cs.iter())
        .filter(|c| {
            let (r, g, b) = (i32::from(c[0]), i32::from(c[1]), i32::from(c[2]));
            r > 100 && r > g + 40 && r > b + 40
        })
        .count();
    assert!(red > 0, "the F-86's red fin is missing at the floor budget");
}

#[test]
fn a_direct_build_ignores_the_seed() {
    let all = rows();
    let r = row(&all, 0x7F02);
    let mut meshes = Vec::new();
    for seed in [0, 7, 542] {
        let site = Site {
            size: r.size(),
            seed,
            budget: r.budget(),
        };
        let mut m = Model::new();
        Plane::build(&r.spec, &site, &mut m);
        meshes.push(m.finish_with(site.size, Plane::FIT));
    }
    assert!(
        meshes.windows(2).all(|w| matches!(w, [a, b] if a == b)),
        "seed changed the mesh"
    );
}

#[test]
fn an_engine_set_into_a_wing_gets_no_pylon() {
    // The `in_a_wing` rule beside `hull_covers`: an engine whose axis sits within its
    // nacelle of a wing panel it overlaps needs no pylon. No committed row sets one in
    // a wing (0x7F22's hang below theirs and keep their pylons), so lift its engine to
    // the wing's level to see the rule bite.
    let all = rows();
    let r = row(&all, 0x7F22);
    let b = Box3::from_size(r.size()).expect("a box");
    let placed = place(&r.spec);
    assert!(
        placed.engines.iter().any(|e| e.kind == EngineKind::Jet),
        "0x7F22: no jet to check"
    );
    assert!(
        placed
            .engines
            .iter()
            .filter(|e| e.kind == EngineKind::Jet)
            .all(|e| surfaces::pylon_model(e, &placed, b).is_some()),
        "0x7F22: an engine hanging below its wing lost its pylon"
    );
    let mut lifted = r.spec.clone();
    for engine in &mut lifted.engines {
        engine.at[1] = 0.0;
    }
    let placed = place(&lifted);
    assert!(
        placed
            .engines
            .iter()
            .filter(|e| e.kind == EngineKind::Jet)
            .all(|e| surfaces::pylon_model(e, &placed, b).is_none()),
        "an engine set into a wing still gets a pylon"
    );
}

#[test]
fn cabane_struts_span_from_the_fuselage_to_the_upper_wing_on_0x7f37() {
    let all = rows();
    let r = row(&all, 0x7F37);
    let placed = place(&r.spec);
    let f = placed.fuselage.expect("0x7F37: no fuselage");
    assert!(placed.struts, "0x7F37: struts are off");
    let fuselage_top = f.y + f.half_height;
    let wing = placed
        .wings
        .iter()
        .max_by(|a, b| a.y.total_cmp(&b.y))
        .expect("0x7F37: no wing");
    assert!(
        wing.y > fuselage_top,
        "0x7F37: the upper wing at {} does not clear the fuselage top at {fuselage_top}",
        wing.y
    );
    let b = Box3::from_size(r.size()).expect("a box");
    let mesh = surfaces::struts_model(&placed, b).finish_with(r.size(), FitMode::Exact);
    let top_y = b.point_at([0.5, fuselage_top, 0.5])[1];
    let wing_y = b.point_at([0.5, wing.y, 0.5])[1];
    let half_width = f.half_width * r.size()[0];
    let chord_mid_z = b.point_at([0.5, 0.0, wing.z - 0.5 * wing.chord[0]])[2];
    // One entry per strut corner column inside the fuselage's half-width, holding
    // the lowest and highest vertices sharing that (x, z).
    let mut columns: Vec<([f32; 2], (f32, f32))> = Vec::new();
    for p in mesh
        .triangles
        .iter()
        .flat_map(|(tri, _)| tri.iter().copied())
        .filter(|p| p[0].abs() < half_width)
    {
        if let Some((_, span)) = columns
            .iter_mut()
            .find(|(xz, _)| (xz[0] - p[0]).abs() <= 1e-4 && (xz[1] - p[2]).abs() <= 1e-4)
        {
            span.0 = span.0.min(p[1]);
            span.1 = span.1.max(p[1]);
        } else {
            columns.push(([p[0], p[2]], (p[1], p[1])));
        }
    }
    // A cabane column starts below the fuselage top and ends above the wing's
    // lower face, so it reaches into both with no gap.
    let mut found = [[false; 2]; 2];
    for ([x, z], (lo, hi)) in &columns {
        if *lo < top_y && *hi > wing_y {
            found[usize::from(*x > 0.0)][usize::from(*z > chord_mid_z)] = true;
        }
    }
    assert!(
        found.iter().all(|side| side.iter().all(|&hit| hit)),
        "0x7F37: no cabane strut spans from the fuselage to the upper wing \
         on a side and chord half: {found:?}"
    );
}

#[test]
fn no_cabane_strut_intersects_the_june_bug_pilots_torso_or_helmet() {
    let all = rows();
    let r = row(&all, 0x7F07);
    let placed = place(&r.spec);
    let pilot = placed.pilot.expect("0x7F07: no pilot");
    assert_eq!(pilot.pose, Pose::Seated, "0x7F07: the pilot is not seated");
    let b = Box3::from_size(r.size()).expect("a box");
    let body = crew::body_scale(placed.pilot, b);
    // The torso and helmet boxes (`crew::pilot_boxes`): across +/-0.11 (helmet
    // +/-0.065), up 0..0.36 (helmet 0.37..0.51) and forward -0.07..0.07 of a body
    // length from the hips, seated.
    let torso_hi_z = b.point_at([0.5, 0.0, pilot.at[2] + 0.07 * body[2]])[2];
    let torso_lo_z = b.point_at([0.5, 0.0, pilot.at[2] - 0.07 * body[2]])[2];
    let torso_lo_y = b.point_at([0.5, pilot.at[1], 0.5])[1];
    let helmet_hi_y = b.point_at([0.5, pilot.at[1] + 0.51 * body[1], 0.5])[1];
    let torso_half_x = 0.11 * body[0] * r.size()[0];
    let mesh = surfaces::struts_model(&placed, b).finish_with(r.size(), FitMode::Exact);
    // One (x, z) column per cabane strut corner, spanning the pilot's height.
    let mut columns: Vec<([f32; 2], [f32; 2])> = Vec::new();
    for p in mesh
        .triangles
        .iter()
        .flat_map(|(tri, _)| tri.iter().copied())
        .filter(|p| p[0].abs() < torso_half_x && p[1] > torso_lo_y && p[1] < helmet_hi_y)
    {
        if let Some((_, span)) = columns
            .iter_mut()
            .find(|(xz, _)| (xz[0] - p[0]).abs() <= 1e-4 && (xz[1] - p[2]).abs() <= 1e-4)
        {
            span[0] = span[0].min(p[2]);
            span[1] = span[1].max(p[2]);
        } else {
            columns.push(([p[0], p[2]], [p[2], p[2]]));
        }
    }
    assert!(!columns.is_empty(), "0x7F07: no cabane strut by the pilot");
    for ([x, _], [lo, hi]) in &columns {
        assert!(
            *hi <= torso_lo_z || *lo >= torso_hi_z,
            "0x7F07: a cabane strut at x {x}, z {lo}..{hi} meets the pilot's torso \
             or helmet at z {torso_lo_z}..{torso_hi_z}"
        );
    }
}
