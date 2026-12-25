//! Shared invariant harness for recipe unit tests.

#![expect(
    unreachable_pub,
    reason = "the test-only harness exposes its items crate-wide"
)]

use serde::de::DeserializeOwned;
use stunt_core::contracts::EmissiveMaterial;
use stunt_core::world::{OpenModelMesh, is_night_face};

use crate::colour::Colour;
use crate::model::{FitMode, Model};
use crate::recipe::{Recipe, RecipeError, Site};
use crate::solid::{dot, facet};

/// One test row: its label, its typed parameters, the TOML row it parses from and whether it is
/// a flat prop.
#[derive(Clone, Debug)]
pub struct RecipeCase<'a, P> {
    /// The case's name in assertion messages.
    pub label: &'a str,
    /// The row's typed parameters.
    pub params: P,
    /// The row's parameters as a TOML inline table.
    pub toml: &'a str,
    /// Whether the row is a flat prop, built with zero-height sites and required to have zero
    /// height.
    pub flat: bool,
}

/// What [`check_recipe`] expects of the recipe's meshes.
#[derive(Clone, Copy, Debug)]
pub struct CheckOpts {
    /// The recipe's fit mode, matching [`Recipe::FIT`].
    pub fit: FitMode,
    /// Whether the mesh's triangles must close into a surface.
    pub closed_solids: bool,
    /// Whether an empty mesh is accepted.
    pub allow_empty: bool,
}

const SEEDS: [u32; 3] = [0, 7, 542];

static SIZES: [[f32; 3]; 3] = [[4.0, 6.0, 4.0], [16.0, 6.0, 4.0], [4.0, 6.0, 16.0]];

static FLAT_SIZES: [[f32; 3]; 3] = [[4.0, 0.0, 4.0], [16.0, 0.0, 4.0], [4.0, 0.0, 16.0]];

/// The site sizes to try for a case: zero-height boxes for a flat case, else the standing boxes.
fn site_sizes(flat: bool) -> &'static [[f32; 3]; 3] {
    if flat { &FLAT_SIZES } else { &SIZES }
}

/// Checks `T` over `cases`, seeds, box aspect ratios and budgets derived from `row_budgets`.
///
/// Each point builds directly through [`Recipe::build`] and through [`crate::build_row`], then
/// checks both meshes for budget, geometry, fill or containment, grounding, determinism and
/// aligned corner data. A case's `flat` input selects zero-height sites and requires zero height;
/// other cases use standing sites. `row_budgets` holds `(tris, placed)` pairs passed to
/// [`crate::budget`]; [`Recipe::FLOOR`] and a budget above 2000 are always included. Invalid
/// TOML parameters must fail [`crate::check_row`], and budgets below [`Recipe::FLOOR`] must
/// not panic.
///
/// # Panics
/// When any assertion fails.
pub fn check_recipe<T: Recipe>(
    cases: &[RecipeCase<'_, T::Params>],
    row_budgets: &[(u32, u32)],
    opts: CheckOpts,
) {
    check_harness(
        RecipeSpec {
            name: T::NAME,
            fit: T::FIT,
            floor: T::FLOOR,
        },
        cases,
        row_budgets,
        opts,
        T::build,
        |value| crate::check_row(T::NAME, value),
        |value, site| crate::build_row(T::NAME, value, site),
    );
}

/// A recipe's name and invariants for [`check_harness`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct RecipeSpec<'a> {
    pub(crate) name: &'a str,
    pub(crate) fit: FitMode,
    pub(crate) floor: u32,
}

/// [`check_recipe`]'s matrix with its row entry points injected, so a test-only recipe or an
/// internal design can run it without joining the registry.
pub(crate) fn check_harness<P, B, C, R>(
    spec: RecipeSpec<'_>,
    cases: &[RecipeCase<'_, P>],
    row_budgets: &[(u32, u32)],
    opts: CheckOpts,
    build: B,
    check_row: C,
    build_row: R,
) where
    B: Fn(&P, &Site, &mut Model),
    C: Fn(toml::Value) -> Result<(), RecipeError>,
    R: Fn(toml::Value, &Site) -> Result<OpenModelMesh, RecipeError>,
{
    assert_eq!(
        opts.fit, spec.fit,
        "{}: check_recipe fit disagrees with Recipe::FIT",
        spec.name
    );
    match check_row(toml::Value::String("not a row".to_owned())) {
        Ok(()) => panic!("{}: check_row accepts invalid TOML params", spec.name),
        Err(err) => assert!(
            err.to_string().contains(spec.name),
            "{}: refusal does not name the recipe: {err}",
            spec.name
        ),
    }

    let mut budgets: Vec<u32> = row_budgets
        .iter()
        .map(|&(tris, near)| crate::budget(tris, near))
        .collect();
    budgets.push(spec.floor);
    budgets.push(crate::budget(2500, 1));
    budgets.sort_unstable();
    budgets.dedup();
    for case in cases {
        let value = toml_row(case.toml);
        check_row(value.clone()).unwrap_or_else(|err| {
            panic!(
                "{} ({}): check_row refused its row: {err}",
                spec.name, case.label
            );
        });
        let sizes = site_sizes(case.flat);
        for &size in sizes {
            for seed in SEEDS {
                for &budget in &budgets {
                    let site = Site { size, seed, budget };
                    let what = format!(
                        "{} ({}) size {size:?} seed {seed} budget {budget}",
                        spec.name, case.label
                    );
                    let mut m = Model::new();
                    build(&case.params, &site, &mut m);
                    let direct = m.finish_with(site.size, spec.fit);
                    let row = build_row(value.clone(), &site)
                        .unwrap_or_else(|err| panic!("{what}: build_row failed: {err}"));
                    check_mesh(&direct, &site, opts, case.flat, &format!("{what} direct"));
                    check_mesh(&row, &site, opts, case.flat, &what);
                    assert_eq!(direct, row, "{what}: direct and row builds differ");
                }
            }
        }
        if spec.floor > 0 {
            for budget in [0, spec.floor - 1] {
                let site = Site {
                    size: sizes[0],
                    seed: SEEDS[0],
                    budget,
                };
                let what = format!("{} ({}) below floor budget {budget}", spec.name, case.label);
                let mut m = Model::new();
                build(&case.params, &site, &mut m);
                let direct = m.finish_with(site.size, spec.fit);
                let row = build_row(value.clone(), &site)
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

/// The parsed value of the TOML inline table `text`.
#[must_use]
pub(crate) fn toml_row(text: &str) -> toml::Value {
    let wrapped = format!("p = {text}");
    let doc: toml::Value =
        toml::from_str(&wrapped).unwrap_or_else(|err| panic!("test row is not TOML: {err}"));
    doc.get("p")
        .cloned()
        .unwrap_or_else(|| panic!("test row has no value: {text}"))
}

/// The mesh `T` builds from the TOML inline table `row`.
pub(crate) fn row_mesh<T: Recipe>(
    row: &str,
    size: [f32; 3],
    seed: u32,
    budget: u32,
) -> OpenModelMesh {
    let site = Site { size, seed, budget };
    crate::build_row(T::NAME, toml_row(row), &site).unwrap_or_else(|err| panic!("{row}: {err}"))
}

/// Every triangle corner of `mesh` drawn in `colour`, repeats included.
#[must_use]
pub(crate) fn corners_in(mesh: &OpenModelMesh, colour: Colour) -> Vec<[f32; 3]> {
    mesh.triangles
        .iter()
        .zip(&mesh.corner_colours)
        .flat_map(|((corners, _), colours)| corners.iter().zip(colours))
        .filter(|(_, rgb)| **rgb == colour.0)
        .map(|(corner, _)| *corner)
        .collect()
}

/// The corners [`corners_in`] gives, of the round-shaded triangles alone.
pub(crate) fn smooth_corners_in(mesh: &OpenModelMesh, colour: Colour) -> Vec<[f32; 3]> {
    mesh.smooth
        .iter()
        .filter_map(|s| {
            Some((
                mesh.triangles.get(s.triangle)?,
                mesh.corner_colours.get(s.triangle)?,
            ))
        })
        .flat_map(|((corners, _), colours)| corners.iter().zip(colours))
        .filter(|(_, rgb)| **rgb == colour.0)
        .map(|(corner, _)| *corner)
        .collect()
}

/// Each triangle of `mesh` wholly painted `colour`, with its material slot and that slot's
/// material.
pub(crate) fn materials_in(
    mesh: &OpenModelMesh,
    colour: Colour,
) -> Vec<([[f32; 3]; 3], u8, EmissiveMaterial)> {
    let table: Vec<EmissiveMaterial> = mesh.materials.slots().copied().collect();
    mesh.triangles
        .iter()
        .zip(&mesh.corner_colours)
        .enumerate()
        .filter(|(_, (_, colours))| colours.iter().all(|rgb| *rgb == colour.0))
        .map(|(at, ((corners, _), _))| {
            let slot = mesh.material_slot(at);
            (*corners, slot, table[usize::from(slot)])
        })
        .collect()
}

/// One standing test row with its typed parameters parsed from `text`.
pub(crate) fn recipe_case<P: DeserializeOwned>(
    label: &'static str,
    text: &'static str,
) -> RecipeCase<'static, P> {
    let params: P = toml_row(text)
        .try_into()
        .unwrap_or_else(|err| panic!("{label}: invalid test row params: {err}"));
    RecipeCase {
        label,
        params,
        toml: text,
        flat: false,
    }
}

/// Asserts that `row`, built at `size` before any fit, reaches within 2% of every face of its box
/// and at most 1 mm past one, so that an `Exact` fit would keep it as authored.
///
/// # Panics
/// When the row draws nothing or misses a face.
#[track_caller]
pub(crate) fn assert_authored_fills<T: Recipe>(row: &'static str, size: [f32; 3]) {
    let params = recipe_case::<T::Params>(row, row).params;
    let site = Site {
        size,
        seed: 7,
        budget: 100_000,
    };
    let mut m = Model::new();
    T::build(&params, &site, &mut m);
    let found = m.bounds().unwrap_or_else(|| panic!("{row}: nothing drawn"));
    let low = [-size[0] / 2.0, 0.0, -size[2] / 2.0];
    let high = [size[0] / 2.0, size[1], size[2] / 2.0];
    for axis in 0..3 {
        for past in [
            low[axis] - found.min()[axis],
            found.max()[axis] - high[axis],
        ] {
            assert!(
                past <= 1e-3 && past >= -0.02 * size[axis],
                "{row} in {size:?}: {past} m past a face on axis {axis}"
            );
        }
    }
}

fn check_mesh(mesh: &OpenModelMesh, site: &Site, opts: CheckOpts, flat: bool, what: &str) {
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
    for joint in &mesh.joints {
        assert!(
            joint.triangles.start <= joint.triangles.end,
            "{what}: inverted joint range {:?}",
            joint.triangles
        );
        assert!(
            joint.triangles.end <= n,
            "{what}: joint range {:?} past {n}",
            joint.triangles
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
    // A decal stands off its face, so it is left out of the bounds.
    let base = n.saturating_sub(mesh.decals);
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
                if index < base {
                    lo[axis] = lo[axis].min(*value);
                    hi[axis] = hi[axis].max(*value);
                }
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
    if flat {
        assert!(
            hi[1] - lo[1] <= 1e-4,
            "{what}: flat mesh has height {}",
            hi[1] - lo[1]
        );
    }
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
            let turns = mesh.yaw_quarters % 4;
            let (local_width, local_length) = if turns % 2 == 1 {
                (site.size[2], site.size[0])
            } else {
                (site.size[0], site.size[2])
            };
            let box_lo = [-local_width / 2.0, 0.0, -local_length / 2.0];
            let box_hi = [local_width / 2.0, site.size[1], local_length / 2.0];
            for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
                for corner in corners {
                    for axis in 0..3 {
                        assert!(
                            corner[axis] >= box_lo[axis] - tol
                                && corner[axis] <= box_hi[axis] + tol,
                            "{what}: triangle {index} vertex {corner:?} outside Exact box \
                             {box_lo:?}..{box_hi:?} at yaw {turns}"
                        );
                    }
                }
            }
        }
    }
    if opts.closed_solids {
        let mut base = mesh.clone();
        base.triangles.truncate(n.saturating_sub(mesh.decals));
        assert!(is_closed(&base), "{what}: mesh is not closed");
    }
}

pub(crate) fn is_closed(mesh: &OpenModelMesh) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Look;
    use crate::solid::{facing, taper_box};
    use serde::Deserialize;

    const EXTENTS: [f32; 3] = [16.0, 6.0, 4.0];
    const FLAT_EXTENTS: [f32; 3] = [16.0, 0.0, 4.0];
    const RISE_WITHIN_TOLERANCE: f32 = 0.002;

    /// Parameters for [`ExactFlatFixture`]: a positive `rise` makes the mesh gain height, while
    /// zero takes its height from the site.
    #[derive(Clone, Copy, Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct FlatFixtureParams {
        rise: f32,
    }

    /// A test-only Exact recipe whose flat build is zero height only on a zero-height site.
    #[derive(Clone, Copy, Debug)]
    struct ExactFlatFixture;

    impl Recipe for ExactFlatFixture {
        const NAME: &'static str = "exact_flat_fixture";
        const FLOOR: u32 = 12;
        const FIT: FitMode = FitMode::Exact;
        type Params = FlatFixtureParams;

        fn build(p: &FlatFixtureParams, site: &Site, m: &mut Model) {
            let (width, length) = (site.size[0], site.size[2]);
            let height = if p.rise > 0.0 { p.rise } else { site.size[1] };
            if height > 0.0 {
                m.add(
                    taper_box([0.0; 4], true).fit(
                        [-width / 2.0, 0.0, -length / 2.0],
                        [width / 2.0, height, length / 2.0],
                    ),
                    [40, 80, 120],
                    Look::Flat,
                );
            } else {
                let ring = [
                    [-width / 2.0, 0.0, -length / 2.0],
                    [width / 2.0, 0.0, -length / 2.0],
                    [width / 2.0, 0.0, length / 2.0],
                    [-width / 2.0, 0.0, length / 2.0],
                ];
                m.add(facing(&ring, [0.0, 1.0, 0.0]), [40, 80, 120], Look::Flat);
            }
        }

        fn check(p: &FlatFixtureParams) -> Result<(), RecipeError> {
            if p.rise.is_finite() && p.rise >= 0.0 {
                Ok(())
            } else {
                Err(RecipeError::invalid("rise must be finite and non-negative"))
            }
        }
    }

    fn fixture_row(name: &str, value: toml::Value) -> Result<FlatFixtureParams, RecipeError> {
        let params: FlatFixtureParams =
            value.try_into().map_err(|err| RecipeError::InvalidParams {
                recipe: name.to_owned(),
                reason: err.to_string(),
            })?;
        ExactFlatFixture::check(&params).map_err(|err| err.named(name))?;
        Ok(params)
    }

    fn fixture_case(
        label: &'static str,
        text: &'static str,
    ) -> RecipeCase<'static, FlatFixtureParams> {
        let params = fixture_row(ExactFlatFixture::NAME, toml_row(text))
            .unwrap_or_else(|err| panic!("{err}"));
        RecipeCase {
            label,
            params,
            toml: text,
            flat: true,
        }
    }

    fn check_flat_fixture(cases: &[RecipeCase<'_, FlatFixtureParams>]) {
        let name = ExactFlatFixture::NAME;
        check_harness(
            RecipeSpec {
                name,
                fit: ExactFlatFixture::FIT,
                floor: ExactFlatFixture::FLOOR,
            },
            cases,
            &[(20, 1)],
            CheckOpts {
                fit: ExactFlatFixture::FIT,
                closed_solids: false,
                allow_empty: false,
            },
            ExactFlatFixture::build,
            |value| fixture_row(name, value).map(|_| ()),
            |value, site| {
                let params = fixture_row(name, value)?;
                let mut m = Model::new();
                ExactFlatFixture::build(&params, site, &mut m);
                Ok(m.finish_with(site.size, ExactFlatFixture::FIT))
            },
        );
    }

    fn test_site(size: [f32; 3]) -> Site {
        Site {
            size,
            seed: 0,
            budget: 200,
        }
    }

    /// A non-square Exact fixture occupying the local box of a yawed prop.
    fn box_fixture(size: [f32; 3], geometry_yaw: u8, mesh_yaw: u8) -> OpenModelMesh {
        let (width, length) = if geometry_yaw % 2 == 1 {
            (size[2], size[0])
        } else {
            (size[0], size[2])
        };
        let mut m = Model::new();
        m.add(
            taper_box([0.0; 4], true).fit(
                [-width / 2.0, 0.0, -length / 2.0],
                [width / 2.0, size[1], length / 2.0],
            ),
            [40, 80, 120],
            Look::Flat,
        );
        let mut mesh = m.finish_with(size, FitMode::Exact);
        mesh.yaw_quarters = mesh_yaw;
        mesh
    }

    #[test]
    fn exact_containment_uses_the_yawed_non_square_local_box() {
        let site = test_site(EXTENTS);
        let opts = CheckOpts {
            fit: FitMode::Exact,
            closed_solids: true,
            allow_empty: false,
        };
        check_mesh(
            &box_fixture(EXTENTS, 1, 1),
            &site,
            opts,
            false,
            "yawed non-square Exact fixture",
        );
    }

    #[test]
    #[should_panic(expected = "outside Exact box")]
    fn exact_containment_rejects_a_mis_yawed_non_square_fixture() {
        let site = test_site(EXTENTS);
        let opts = CheckOpts {
            fit: FitMode::Exact,
            closed_solids: true,
            allow_empty: false,
        };
        check_mesh(
            &box_fixture(EXTENTS, 1, 0),
            &site,
            opts,
            false,
            "mis-yawed non-square Exact fixture",
        );
    }

    #[test]
    fn flat_exact_fixture_is_checked_at_zero_height_under_yaw() {
        let site = test_site(FLAT_EXTENTS);
        let (width, length) = (FLAT_EXTENTS[2], FLAT_EXTENTS[0]);
        let ring = [
            [-width / 2.0, 0.0, -length / 2.0],
            [width / 2.0, 0.0, -length / 2.0],
            [width / 2.0, 0.0, length / 2.0],
            [-width / 2.0, 0.0, length / 2.0],
        ];
        let mut m = Model::new();
        m.add(facing(&ring, [0.0, 1.0, 0.0]), [40, 80, 120], Look::Flat);
        let mut mesh = m.finish_with(FLAT_EXTENTS, FitMode::Exact);
        mesh.yaw_quarters = 1;
        let opts = CheckOpts {
            fit: FitMode::Exact,
            closed_solids: false,
            allow_empty: false,
        };
        check_mesh(
            &mesh,
            &site,
            opts,
            true,
            "yawed non-square flat Exact fixture",
        );
    }

    #[test]
    fn a_decal_on_a_flat_prop_leaves_it_flat() {
        let ring = [
            [-2.0, 0.0, -2.0],
            [2.0, 0.0, -2.0],
            [2.0, 0.0, 2.0],
            [-2.0, 0.0, 2.0],
        ];
        let mut m = Model::new();
        m.add(facing(&ring, [0.0, 1.0, 0.0]), [40, 80, 120], Look::Flat);
        let top = crate::space::FaceFrame {
            o: [-1.0, 0.0, 1.0],
            u: [2.0, 0.0, 0.0],
            v: [0.0, 0.0, -2.0],
        };
        let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        assert!(m.try_decal(&mut crate::Budget(10), &top, 0.01, &square, [200, 0, 0]));
        let mesh = m.finish_with(FLAT_EXTENTS, FitMode::Exact);
        assert!(mesh.triangles.iter().any(|(t, _)| t[0][1] > 0.0), "lifted");
        let opts = CheckOpts {
            fit: FitMode::Exact,
            closed_solids: false,
            allow_empty: false,
        };
        check_mesh(&mesh, &test_site(FLAT_EXTENTS), opts, true, "decal on flat");
    }

    #[test]
    #[should_panic(expected = "flat mesh has height")]
    fn flat_input_rejects_a_mesh_that_regains_height() {
        let site = test_site(FLAT_EXTENTS);
        let mut m = Model::new();
        m.add(
            taper_box([0.0; 4], true).fit([-2.0, 0.0, -8.0], [2.0, RISE_WITHIN_TOLERANCE, 8.0]),
            [40, 80, 120],
            Look::Flat,
        );
        let mut mesh = m.finish_with(FLAT_EXTENTS, FitMode::Exact);
        mesh.yaw_quarters = 1;
        let opts = CheckOpts {
            fit: FitMode::Exact,
            closed_solids: true,
            allow_empty: false,
        };
        check_mesh(&mesh, &site, opts, true, "height regression in flat case");
    }

    #[test]
    fn flat_case_input_selects_zero_height_sites() {
        assert_eq!(site_sizes(true), &FLAT_SIZES);
        assert!(FLAT_SIZES.iter().all(|size| size[1] == 0.0));
        assert_eq!(site_sizes(false), &SIZES);
        assert!(SIZES.iter().all(|size| size[1] > 0.0));
    }

    #[test]
    fn exact_flat_case_passes_the_shared_harness_matrix() {
        check_flat_fixture(&[fixture_case("exact-flat", "{ rise = 0.0 }")]);
    }

    #[test]
    #[should_panic(expected = "flat mesh has height")]
    fn exact_flat_case_that_regains_height_fails_the_shared_harness_matrix() {
        check_flat_fixture(&[fixture_case("raised-exact-flat", "{ rise = 0.002 }")]);
    }
}
