//! Shared invariant harness for template unit tests.

#![expect(
    unreachable_pub,
    reason = "the test-only harness exposes its items crate-wide"
)]

use stunt_core::world::{OpenModelMesh, is_night_face};

use crate::model::{FitMode, Model};
use crate::solid::{dot, facet};
use crate::template::{Site, Template};

/// One test row: its label, its typed parameters and the TOML row it parses from.
#[derive(Clone, Debug)]
pub struct TemplateCase<'a, P> {
    /// The case's name in assertion messages.
    pub label: &'a str,
    /// The row's typed parameters.
    pub params: P,
    /// The row's parameters as a TOML inline table.
    pub toml: &'a str,
}

/// What [`check_template`] expects of the template's meshes.
#[derive(Clone, Copy, Debug)]
pub struct CheckOpts {
    /// The template's fit mode, matching [`Template::FIT`].
    pub fit: FitMode,
    /// Whether the mesh's triangles must close into a surface.
    pub closed_solids: bool,
    /// Whether an empty mesh is accepted.
    pub allow_empty: bool,
}

const SEEDS: [u32; 3] = [0, 7, 542];

const SIZES: [[f32; 3]; 3] = [[4.0, 6.0, 4.0], [16.0, 6.0, 4.0], [4.0, 6.0, 16.0]];

const FLAT_SIZES: [[f32; 3]; 3] = [[4.0, 0.0, 4.0], [16.0, 0.0, 4.0], [4.0, 0.0, 16.0]];

/// Checks `T` over `cases`, seeds, box aspect ratios and budgets derived from `row_budgets`.
///
/// Each point builds directly through [`Template::build`] and through [`crate::build_row`], then
/// checks both meshes for budget, geometry, fill or containment, grounding, determinism and
/// aligned corner data. `row_budgets` holds `(tris, near)` pairs passed to [`crate::budget`];
/// [`Template::FLOOR`] and a budget above 2000 are always included. Invalid TOML parameters must
/// fail [`crate::check_row`], and budgets below [`Template::FLOOR`] must not panic.
///
/// # Panics
/// When any assertion fails.
pub fn check_template<T: Template>(
    cases: &[TemplateCase<'_, T::Params>],
    row_budgets: &[(u32, u32)],
    opts: CheckOpts,
) {
    assert_eq!(
        opts.fit,
        T::FIT,
        "{}: check_template fit disagrees with Template::FIT",
        T::NAME
    );
    match crate::check_row(T::NAME, toml::Value::String("not a row".to_owned())) {
        Ok(()) => panic!("{}: check_row accepts invalid TOML params", T::NAME),
        Err(err) => assert!(
            err.contains(T::NAME),
            "{}: refusal does not name the template: {err}",
            T::NAME
        ),
    }

    let mut budgets: Vec<u32> = row_budgets
        .iter()
        .map(|&(tris, near)| crate::budget(tris, near))
        .collect();
    budgets.push(T::FLOOR);
    budgets.push(crate::budget(2500, 1));
    budgets.sort_unstable();
    budgets.dedup();
    let largest = budgets.last().copied().unwrap_or(T::FLOOR);

    for case in cases {
        let value = toml_row(case.toml);
        crate::check_row(T::NAME, value.clone()).unwrap_or_else(|err| {
            panic!(
                "{} ({}): check_row refused its row: {err}",
                T::NAME,
                case.label
            );
        });
        let sizes = if opts.fit == FitMode::Exact && is_flat::<T>(case, largest) {
            FLAT_SIZES
        } else {
            SIZES
        };
        for size in sizes {
            for seed in SEEDS {
                for &budget in &budgets {
                    let site = Site { size, seed, budget };
                    let what = format!(
                        "{} ({}) size {size:?} seed {seed} budget {budget}",
                        T::NAME,
                        case.label
                    );
                    let mut m = Model::new();
                    T::build(&case.params, &site, &mut m);
                    let direct = m.finish_with(site.size, T::FIT);
                    let row = crate::build_row(T::NAME, value.clone(), &site)
                        .unwrap_or_else(|err| panic!("{what}: build_row failed: {err}"));
                    check_mesh(&direct, &site, opts, &format!("{what} direct"));
                    check_mesh(&row, &site, opts, &what);
                    assert_eq!(direct, row, "{what}: direct and row builds differ");
                }
            }
        }
        if T::FLOOR > 0 {
            for budget in [0, T::FLOOR - 1] {
                let site = Site {
                    size: SIZES[0],
                    seed: SEEDS[0],
                    budget,
                };
                let what = format!("{} ({}) below floor budget {budget}", T::NAME, case.label);
                let mut m = Model::new();
                T::build(&case.params, &site, &mut m);
                let direct = m.finish_with(site.size, T::FIT);
                let row = crate::build_row(T::NAME, value.clone(), &site)
                    .unwrap_or_else(|err| panic!("{what}: build_row failed: {err}"));
                for (name, mesh) in [("direct", &direct), ("row", &row)] {
                    assert_eq!(
                        mesh.corner_colours.len(),
                        mesh.triangles.len(),
                        "{what} {name}: corner colours misaligned"
                    );
                    assert_eq!(
                        mesh.corner_normals.len(),
                        mesh.triangles.len(),
                        "{what} {name}: corner normals misaligned"
                    );
                }
            }
        }
    }
}

fn toml_row(text: &str) -> toml::Value {
    let wrapped = format!("p = {text}");
    let doc: toml::Value =
        toml::from_str(&wrapped).unwrap_or_else(|err| panic!("test row is not TOML: {err}"));
    doc.get("p")
        .cloned()
        .unwrap_or_else(|| panic!("test row has no value: {text}"))
}

fn is_flat<T: Template>(case: &TemplateCase<'_, T::Params>, budget: u32) -> bool {
    let site = Site {
        size: SIZES[0],
        seed: SEEDS[0],
        budget,
    };
    let mut m = Model::new();
    T::build(&case.params, &site, &mut m);
    let mesh = m.finish_with(site.size, T::FIT);
    if mesh.triangles.is_empty() {
        return false;
    }
    let mut lo = f32::INFINITY;
    let mut hi = f32::NEG_INFINITY;
    for (corners, _) in &mesh.triangles {
        for corner in corners {
            lo = lo.min(corner[1]);
            hi = hi.max(corner[1]);
        }
    }
    lo.abs() <= 1e-4 && hi.abs() <= 1e-4
}

fn check_mesh(mesh: &OpenModelMesh, site: &Site, opts: CheckOpts, what: &str) {
    let n = mesh.triangles.len();
    let tris = u32::try_from(n).unwrap_or(u32::MAX);
    assert!(
        tris <= site.budget,
        "{what}: {tris} triangles over budget {}",
        site.budget
    );
    assert_eq!(
        mesh.corner_colours.len(),
        n,
        "{what}: corner colours misaligned"
    );
    assert_eq!(
        mesh.corner_normals.len(),
        n,
        "{what}: corner normals misaligned"
    );
    for part in &mesh.parts {
        assert!(
            part.triangles.start <= part.triangles.end,
            "{what}: inverted part range {:?}",
            part.triangles
        );
        assert!(
            part.triangles.end <= n,
            "{what}: part range {:?} past {n}",
            part.triangles
        );
    }
    for smooth in &mesh.smooth {
        assert!(
            smooth.triangle < n,
            "{what}: smooth triangle {} past {n}",
            smooth.triangle
        );
    }
    if n == 0 {
        assert!(opts.allow_empty, "{what}: empty mesh");
        return;
    }
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for (index, (corners, paint)) in mesh.triangles.iter().enumerate() {
        assert!(
            *paint == 0 || is_night_face(*paint),
            "{what}: triangle {index} has invalid palette index {paint}"
        );
        let normal = facet(*corners);
        assert!(
            dot(normal, normal) > 1e-12,
            "{what}: triangle {index} is degenerate"
        );
        for corner in corners {
            for (axis, value) in corner.iter().enumerate() {
                assert!(
                    value.is_finite(),
                    "{what}: triangle {index} has non-finite vertex {corner:?}"
                );
                lo[axis] = lo[axis].min(*value);
                hi[axis] = hi[axis].max(*value);
            }
        }
    }
    for (index, normals) in mesh.corner_normals.iter().enumerate() {
        for normal in normals {
            assert!(
                normal.iter().all(|value| value.is_finite()),
                "{what}: triangle {index} has non-finite normal {normal:?}"
            );
            assert!(
                (dot(*normal, *normal) - 1.0).abs() < 1e-3,
                "{what}: triangle {index} has non-unit normal {normal:?}"
            );
        }
    }
    assert!(lo[1].abs() <= 1e-4, "{what}: floor is at {}", lo[1]);
    match opts.fit {
        FitMode::Stretch => {
            for axis in 0..3 {
                let want = site.size[axis];
                let got = hi[axis] - lo[axis];
                assert!(
                    (got - want).abs() <= want * 0.01,
                    "{what}: axis {axis} fills {got} of {want}"
                );
            }
        }
        FitMode::Exact => {
            let tol = 1e-3 * site.size.iter().copied().fold(1.0f32, f32::max);
            let box_lo = [-site.size[0] / 2.0, 0.0, -site.size[2] / 2.0];
            let box_hi = [site.size[0] / 2.0, site.size[1], site.size[2] / 2.0];
            for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
                for corner in corners {
                    for axis in 0..3 {
                        assert!(
                            corner[axis] >= box_lo[axis] - tol
                                && corner[axis] <= box_hi[axis] + tol,
                            "{what}: triangle {index} vertex {corner:?} outside Exact box \
                             {box_lo:?}..{box_hi:?}"
                        );
                    }
                }
            }
        }
    }
    if opts.closed_solids {
        assert!(is_closed(mesh), "{what}: mesh is not closed");
    }
}

fn is_closed(mesh: &OpenModelMesh) -> bool {
    fn bits(point: [f32; 3]) -> [u32; 3] {
        point.map(|v| if v.abs() > 0.0 { v.to_bits() } else { 0 })
    }
    let mut edges: Vec<([u32; 3], [u32; 3])> = Vec::with_capacity(mesh.triangles.len() * 3);
    for (corners, _) in &mesh.triangles {
        let [a, b, c] = corners.map(bits);
        edges.extend([(a, b), (b, c), (c, a)]);
    }
    edges.sort_unstable();
    let unique = edges.windows(2).all(|pair| pair.first() != pair.last());
    unique
        && edges
            .iter()
            .all(|&(a, b)| edges.binary_search(&(b, a)).is_ok())
}
