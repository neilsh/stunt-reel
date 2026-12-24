use super::*;
use std::io::Write as _;
use stunt_core::contracts::{NodeKind, SodVertex, VisibilityCondition, arena_index};

fn fixture(name: &str) -> PathBuf {
    crate::test_support::workspace_root()
        .join("tests/fixtures")
        .join(name)
}

fn fixture_shape() -> SodModelIr {
    let bytes = fs::read(fixture("synthetic_minimal.all")).expect("fixture");
    let mut decoded = decode_archive_shapes(&bytes, &[], ShadeLight::default()).expect("decode");
    decoded.shapes.remove(&1).expect("shape 0x0001")
}

fn options(args: &[&str]) -> Options {
    Options::try_parse_from(std::iter::once("stuntreel shape-views").chain(args.iter().copied()))
        .expect("valid options")
}

#[test]
fn the_look_defaults_to_mode13h_and_accepts_modern() {
    let look =
        |extra: &[&str]| options(&[&["--archive", "a.all", "--out", "out"], extra].concat()).look;
    assert_eq!(look(&[]), LookArg::Mode13h);
    assert_eq!(look(&["--look", "modern"]), LookArg::Modern);
}

#[test]
fn modern_views_are_bare_and_mode13h_views_are_the_default_render() {
    assert_eq!(render_options(LookArg::Mode13h), RenderOptions::default());
    let modern = render_options(LookArg::Modern);
    assert_eq!(modern.look, Look::Modern);
    assert_eq!(
        modern.effects,
        ModernEffects {
            atmosphere: Atmosphere::Off,
            ..ModernEffects::default()
        }
    );
}

#[test]
fn shape_ids_parse_as_hex_lists_ranges_and_files() {
    assert_eq!(
        parse_shape_spec("7f02,0x7F04 7F03"),
        Ok(vec![0x7F02, 0x7F03, 0x7F04])
    );
    assert_eq!(
        parse_shape_spec("7F02..=7F04,7F03"),
        Ok(vec![0x7F02, 0x7F03, 0x7F04])
    );
    parse_shape_spec("7F04..=7F02").unwrap_err();
    parse_shape_spec("zz").unwrap_err();
    let file = std::env::temp_dir().join(format!("stuntreel_ids_{}.txt", std::process::id()));
    fs::write(&file, "# aircraft\nMODEL_7F02.SOD\n\n0x0001  # a comment\n").expect("write");
    let parsed = parse_shape_spec(file.to_str().expect("utf-8 path"));
    drop(fs::remove_file(&file));
    assert_eq!(parsed, Ok(vec![0x0001, 0x7F02]));
}

#[test]
fn views_are_parsed_in_order() {
    assert_eq!(
        options(&["--archive", "a", "--out", "o"]).views,
        [View::Top, View::Side, View::Front]
    );
    assert_eq!(
        options(&["--archive", "a", "--out", "o", "--views", "front,top"]).views,
        [View::Front, View::Top]
    );
    assert_eq!(
        options(&["--archive", "a", "--out", "o", "--views", "back,iso"]).views,
        [View::Back, View::Iso]
    );
}

/// Where `point` lands in normalized device coordinates (x right, y up).
fn on_screen(camera: &CameraController, point: Vec3) -> Vec3 {
    camera.world_view_proj().project_point3(point)
}

#[test]
fn each_view_puts_the_nose_where_the_issue_says() {
    let extent = ShapeExtent {
        min: [-2.0, -1.0, -4.0],
        max: [2.0, 1.0, 4.0],
        radius: 4.6,
    };
    let nose = Vec3::new(0.0, 0.0, 4.0);
    let top = View::Top.camera(&extent);
    let centre = on_screen(&top, Vec3::ZERO);
    assert!(centre.x.abs() < 1e-3 && centre.y.abs() < 1e-3, "{centre}");
    let tip = on_screen(&top, nose);
    assert!(
        tip.y > 0.9 && tip.x.abs() < 1e-3,
        "top: nose up the page, {tip}"
    );

    let tip = on_screen(&View::Side.camera(&extent), nose);
    assert!(
        tip.x > 0.9 && tip.y.abs() < 1e-3,
        "side: nose to the right, {tip}"
    );
    let up = on_screen(&View::Side.camera(&extent), Vec3::new(0.0, 1.0, 0.0));
    assert!(up.y > 0.0, "side: +y up the page, {up}");

    let front = View::Front.camera(&extent);
    let right = on_screen(&front, Vec3::new(2.0, 0.0, 0.0));
    assert!(
        right.x > 0.0 && right.x < 1.0,
        "front: +x to the right, {right}"
    );
    let tip = on_screen(&front, nose);
    assert!(
        (0.0..=1.0).contains(&tip.z),
        "front: the nose is inside the depth range"
    );
}

#[test]
fn back_looks_from_minus_z_and_iso_frames_every_corner() {
    let extent = ShapeExtent {
        min: [-2.0, -1.0, -4.0],
        max: [2.0, 1.0, 4.0],
        radius: 4.6,
    };
    let back = View::Back.camera(&extent);
    let right = on_screen(&back, Vec3::new(2.0, 0.0, 0.0));
    assert!(
        right.x < 0.0 && right.x > -1.0,
        "back: +x to the left, {right}"
    );
    let up = on_screen(&back, Vec3::new(0.0, 1.0, 0.0));
    assert!(up.y > 0.0, "back: +y up the page, {up}");

    let iso = View::Iso.camera(&extent);
    let centre = on_screen(&iso, Vec3::ZERO);
    assert!(centre.x.abs() < 1e-3 && centre.y.abs() < 1e-3, "{centre}");
    assert!(on_screen(&iso, Vec3::Y).y > 0.0, "iso: +y up the page");
    assert!(on_screen(&iso, Vec3::X).x > 0.0, "iso: +x to the right");
    for corner in [-1.0f32, 1.0].into_iter().flat_map(|x| {
        [-1.0f32, 1.0]
            .into_iter()
            .flat_map(move |y| [-1.0f32, 1.0].map(move |z| Vec3::new(2.0 * x, y, 4.0 * z)))
    }) {
        let p = on_screen(&iso, corner);
        assert!(
            p.x.abs() < 1.0 && p.y.abs() < 1.0 && (0.0..=1.0).contains(&p.z),
            "iso: corner {corner} lands inside the tile at {p}"
        );
    }
}

#[test]
fn the_geometry_hash_follows_the_geometry_only() {
    let shape = fixture_shape();
    let hash = geometry_hash(&shape).expect("hash");
    assert_eq!(hash.len(), 64);
    let mut renamed = shape.clone();
    renamed.name = "OTHER".to_string();
    assert_eq!(geometry_hash(&renamed).expect("hash"), hash);
    let mut moved = shape;
    moved.vertices[0].position[1] += 0.5;
    assert_ne!(geometry_hash(&moved).expect("hash"), hash);
}

#[test]
fn a_missing_shape_is_an_error() {
    let out = std::env::temp_dir().join(format!("stuntreel_views_missing_{}", std::process::id()));
    let archive = fixture("synthetic_minimal.all");
    let Err(ViewsError::Other(message)) = draw_views(&options(&[
        "--archive",
        archive.to_str().expect("utf-8 path"),
        "--shapes",
        "1,7F02",
        "--out",
        out.to_str().expect("utf-8 path"),
    ])) else {
        panic!("shape 7F02 is not in the fixture");
    };
    assert!(message.contains("7F02"), "{message}");
    assert!(!out.exists());
}

/// Adds a closed box with every face wound clockwise seen from outside, as `.SOD`
/// models wind their outward faces.
fn add_box(model: &mut SodModelIr, min: Vec3, max: Vec3, palette_index: u8) {
    let corner = |bits: [bool; 3]| {
        Vec3::new(
            if bits[0] { max.x } else { min.x },
            if bits[1] { max.y } else { min.y },
            if bits[2] { max.z } else { min.z },
        )
    };
    for axis in 0..3 {
        for high in [false, true] {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            let quad =
                [(false, false), (true, false), (true, true), (false, true)].map(|(a, b)| {
                    let mut bits = [false; 3];
                    bits[axis] = high;
                    bits[u] = a;
                    bits[v] = b;
                    corner(bits)
                });
            let mut outward = Vec3::ZERO;
            outward[axis] = if high { 1.0 } else { -1.0 };
            let ccw_outside = (quad[1] - quad[0]).cross(quad[2] - quad[0]).dot(outward) > 0.0;
            let order = if ccw_outside {
                [0, 3, 2, 0, 2, 1]
            } else {
                [0, 1, 2, 0, 2, 3]
            };
            let base = arena_index(model.vertices.len());
            model.vertices.extend(quad.map(|p| SodVertex {
                position: p.to_array(),
                normal: outward.to_array(),
                palette_index,
                flags: 0,
                scenery_class: 0,
                decal_tie: 0,
                list_rank: 0,
                floor_bias: 0.0,
                true_colour: [0; 4],
                smooth_normal: [0; 4],
            }));
            model.indices.extend(order.map(|i| base + i));
        }
    }
}

/// A 2 m wide, 4 m long body along z: its nose half (z > 0) in one colour and its tail
/// half in another, the tail 0.5 m taller so it stands above the nose like a fin, and a
/// pod in a third colour on the nose's +x side, hidden behind the nose from -x.
fn finned_body() -> SodModelIr {
    let mut model = SodModelIr::new("FINNED_BODY");
    add_box(
        &mut model,
        Vec3::new(-1.0, -0.5, 0.0),
        Vec3::new(1.0, 0.5, 2.0),
        40,
    );
    add_box(
        &mut model,
        Vec3::new(-1.0, -0.5, -2.0),
        Vec3::new(1.0, 1.0, 0.0),
        15,
    );
    add_box(
        &mut model,
        Vec3::new(1.0, -0.5, 0.5),
        Vec3::new(1.5, 0.5, 1.5),
        100,
    );
    under_one_root(model, "BODY")
}

/// `model` with all its vertices and indices under one root mesh node named `name`.
fn under_one_root(mut model: SodModelIr, name: &str) -> SodModelIr {
    let vertex_count = arena_index(model.vertices.len());
    let index_count = arena_index(model.indices.len());
    let node = model.allocate_node(
        name,
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count,
            index_offset: 0,
            index_count,
            is_decal: false,
        },
    );
    model.root_nodes = vec![node];
    model
}

/// A slab 200 m wide and 100 m high, whose bounding radius is about 112 m.
fn wide_slab() -> SodModelIr {
    let mut model = SodModelIr::new("WIDE_SLAB");
    add_box(
        &mut model,
        Vec3::new(-100.0, -50.0, -1.0),
        Vec3::new(100.0, 50.0, 1.0),
        40,
    );
    under_one_root(model, "WIDE_SLAB")
}

#[test]
fn a_shape_past_80_metres_in_radius_is_drawn_in_its_modern_sheet() {
    // A view's eye sits 100 bounding radii away, so a shape of 80 m radius or more lies past
    // the modern fog's end (8 km) and the fog took the whole shape, leaving the sky (#3046).
    const TILE: u32 = 96;
    let out = temp_dir("wide_slab");
    fs::create_dir_all(&out).expect("create out");
    let shapes = BTreeMap::from([(0x7F01, wide_slab())]);
    let entries = gpu_or_skip(|| {
        draw_shapes(
            shapes,
            &BTreeMap::new(),
            None,
            &[View::Front],
            TILE,
            LookArg::Modern,
            &out,
        )
    });
    let sheet = image::open(out.join("7F01.png"));
    drop(fs::remove_dir_all(&out));
    let Some(entries) = entries else { return };
    assert_eq!(entries.len(), 1);
    let sheet = sheet.expect("7F01.png written").to_rgba8();
    // The tile's top-left corner is the sky above the slab, its centre is the slab itself.
    let sky = sheet.get_pixel(2, 2).0;
    let slab = sheet.get_pixel(TILE / 2, TILE / 2).0;
    let apart = sky
        .iter()
        .zip(slab)
        .take(3)
        .map(|(a, b)| a.abs_diff(b))
        .max()
        .unwrap_or(0);
    assert!(
        apart > 30,
        "the slab {slab:?} is no different from the sky {sky:?} above it"
    );
}

/// The inclusive bounds `[left, top, right, bottom]` of `colour` in a square view
/// `size` pixels on a side.
fn footprint(view: &[image::Rgba<u8>], size: u32, colour: image::Rgba<u8>) -> [u32; 4] {
    let mut bounds = [u32::MAX, u32::MAX, 0, 0];
    for (i, _) in (0u32..).zip(view).filter(|(_, pixel)| **pixel == colour) {
        let (x, y) = (i % size, i / size);
        bounds = [
            bounds[0].min(x),
            bounds[1].min(y),
            bounds[2].max(x),
            bounds[3].max(y),
        ];
    }
    bounds
}

/// Serializes the renderers these tests open: concurrent `wgpu` instances deadlock on
/// Windows (`docs/quality-gate.md`).
static GPU: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Runs `draw`; returns `None` to skip without an adapter unless
/// `STUNT_REQUIRE_GPU=1` (ADR 0006).
fn gpu_or_skip<T>(draw: impl FnOnce() -> Result<T, ViewsError>) -> Option<T> {
    let _guard = GPU
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match draw() {
        Ok(value) => Some(value),
        Err(ViewsError::Render(error))
            if std::env::var("STUNT_REQUIRE_GPU").as_deref() != Ok("1") =>
        {
            // Past `cargo test`'s capture, so the quality gate counts the skip (issue #1114).
            drop(writeln!(
                std::io::stderr(),
                "[test] Skipping GPU test: {error}"
            ));
            None
        }
        Err(error) => panic!("shape-views failed: {error:?}"),
    }
}

fn temp_dir(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("stuntreel_views_{}_{name}", std::process::id()))
}

#[test]
fn each_view_of_a_synthetic_body_puts_its_nose_and_fin_where_the_issue_says() {
    const TILE: u32 = 96;
    let out = temp_dir("body");
    fs::create_dir_all(&out).expect("create out");
    let shapes = BTreeMap::from([(0x7F00, finned_body())]);
    let views = [View::Top, View::Side, View::Front];
    let entries = gpu_or_skip(|| {
        draw_shapes(
            shapes,
            &BTreeMap::new(),
            None,
            &views,
            TILE,
            LookArg::Mode13h,
            &out,
        )
    });
    let image = image::open(out.join("7F00.png"));
    drop(fs::remove_dir_all(&out));
    let Some(entries) = entries else { return };
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].image.as_deref(), Some("7F00.png"));
    let image = image.expect("7F00.png written").to_rgba8();
    assert_eq!(image.dimensions(), (3 * TILE, TILE + LABEL_STRIP));
    let view = |column: u32| -> Vec<image::Rgba<u8>> {
        (0..TILE)
            .flat_map(|y| (0..TILE).map(move |x| (column * TILE + x, y)))
            .map(|(x, y)| *image.get_pixel(x, y))
            .collect()
    };
    let (top, side, front) = (view(0), view(1), view(2));

    // From +z the nose hides the tail's lower part: the tile centre (y = 0.25 m) is
    // nose, and only the fin shows above it. From -z the tail would hide the nose.
    let centre = TILE / 2;
    let nose = *image.get_pixel(2 * TILE + centre, centre);
    let background = front[0];
    let fin = *front
        .iter()
        .find(|pixel| **pixel != nose && **pixel != background)
        .expect("the fin shows above the nose in the front view");
    assert!(
        footprint(&front, TILE, fin)[3] < footprint(&front, TILE, nose)[1],
        "front: +y up the page"
    );

    // The 4 m length fills the tile less the margin in the top and side views, and both
    // halves keep their size however far they are from the eye.
    let metres = |pixels: u32| pixels as f32 * 4.0 * FRAME_MARGIN / TILE as f32;
    let size = |b: [u32; 4]| [metres(b[2] - b[0] + 1), metres(b[3] - b[1] + 1)];
    let near = |[w, h]: [f32; 2], [ew, eh]: [f32; 2]| (w - ew).abs() < 0.1 && (h - eh).abs() < 0.1;

    let (nose_top, fin_top) = (footprint(&top, TILE, nose), footprint(&top, TILE, fin));
    assert!(
        nose_top[3] < fin_top[1] + 2,
        "top: nose (+z) up the page, {nose_top:?} {fin_top:?}"
    );
    assert!(near(size(nose_top), [2.0, 2.0]), "top: {nose_top:?}");
    assert!(near(size(fin_top), [2.0, 2.0]), "top: {fin_top:?}");

    // The +x pod sits left of the nose seen from above and right of it seen from the
    // front: a view from below, or a mirrored one, would swap a side.
    let pod = |view: &[image::Rgba<u8>]| {
        let colour = *view
            .iter()
            .find(|pixel| ![nose, fin, background].contains(pixel))
            .expect("the pod shows");
        footprint(view, TILE, colour)
    };
    let (pod_top, pod_front) = (pod(&top), pod(&front));
    assert!(
        pod_top[2] < nose_top[0] + 2,
        "top: +x on the left, {pod_top:?} {nose_top:?}"
    );
    let nose_front = footprint(&front, TILE, nose);
    assert!(
        pod_front[0] + 2 > nose_front[2],
        "front: +x on the right, {pod_front:?} {nose_front:?}"
    );

    let (nose_side, fin_side) = (footprint(&side, TILE, nose), footprint(&side, TILE, fin));
    assert!(
        nose_side[0] + 2 > fin_side[2],
        "side: nose to the right, {nose_side:?} {fin_side:?}"
    );
    assert!(fin_side[1] < nose_side[1], "side: the fin stands up");
    assert!(near(size(nose_side), [2.0, 1.0]), "side: {nose_side:?}");
    assert!(near(size(fin_side), [2.0, 1.5]), "side: {fin_side:?}");

    for column in 0..3 {
        let labelled = (column * TILE..column * TILE + 40)
            .flat_map(|x| (TILE..TILE + LABEL_STRIP).map(move |y| (x, y)))
            .any(|(x, y)| image.get_pixel(x, y).0 == [255, 255, 255, 255]);
        assert!(labelled, "view {column} is labelled");
    }
}

#[test]
fn back_sees_the_tail_with_the_pod_on_the_left_and_iso_fits_the_body_in_its_tile() {
    const TILE: u32 = 96;
    let out = temp_dir("back_iso");
    fs::create_dir_all(&out).expect("create out");
    let shapes = BTreeMap::from([(0x7F00, finned_body())]);
    let views = [View::Front, View::Back, View::Iso];
    let entries = gpu_or_skip(|| {
        draw_shapes(
            shapes,
            &BTreeMap::new(),
            None,
            &views,
            TILE,
            LookArg::Mode13h,
            &out,
        )
    });
    let image = image::open(out.join("7F00.png"));
    drop(fs::remove_dir_all(&out));
    if entries.is_none() {
        return;
    }
    let image = image.expect("7F00.png written").to_rgba8();
    let view = |column: u32| -> Vec<image::Rgba<u8>> {
        (0..TILE)
            .flat_map(|y| (0..TILE).map(move |x| (column * TILE + x, y)))
            .map(|(x, y)| *image.get_pixel(x, y))
            .collect()
    };
    let (front, back, iso) = (view(0), view(1), view(2));
    let background = front[0];
    let tile = TILE as usize;
    let centre = tile / 2 * tile + tile / 2;

    // Facing -z the tail hides the nose, and the +x pod shows on the left of it.
    assert_ne!(back[centre], front[centre], "back: the tail, not the nose");
    let tail = footprint(&back, TILE, back[centre]);
    let pod_left_of_tail = back
        .iter()
        .enumerate()
        .any(|(i, pixel)| *pixel != background && (i % tile) + 2 < tail[0] as usize);
    assert!(pod_left_of_tail, "back: +x on the left, {tail:?}");

    // The three-quarter view shows the tops and the +x faces together, inside the tile.
    let mut colours: Vec<_> = iso.iter().filter(|p| **p != background).collect();
    colours.sort_by_key(|p| p.0);
    colours.dedup();
    assert!(colours.len() >= 3, "iso: {} colours", colours.len());
    let on_edge = |i: usize| {
        let (x, y) = (i % tile, i / tile);
        x == 0 || y == 0 || x == tile - 1 || y == tile - 1
    };
    assert!(
        !iso.iter()
            .enumerate()
            .any(|(i, p)| *p != background && on_edge(i)),
        "iso: the body fits its tile"
    );
}

#[test]
fn the_manifest_lists_every_archive_shape_with_its_hash() {
    let out = temp_dir("manifest");
    let archive = fixture("synthetic_minimal.all");
    let manifest = gpu_or_skip(|| {
        draw_views(&options(&[
            "--archive",
            archive.to_str().expect("utf-8 path"),
            "--tile",
            "32",
            "--out",
            out.to_str().expect("utf-8 path"),
        ]))
    });
    let written = fs::read(out.join("manifest.json"));
    let png = out.join("0001.png").is_file();
    drop(fs::remove_dir_all(&out));
    let Some(manifest) = manifest else { return };
    assert_eq!(manifest.shapes.len(), 1);
    let written: serde_json::Value =
        serde_json::from_slice(&written.expect("manifest written")).expect("JSON");
    let entry = &written["shapes"][0];
    assert_eq!(entry["id"], "0001");
    assert_eq!(
        entry["geometry_hash"],
        geometry_hash(&fixture_shape()).expect("hash")
    );
    assert_eq!(entry["triangles"], 2);
    assert_eq!(entry["image"], "0001.png");
    assert!(png, "0001.png written");
    assert_eq!(
        written["views"],
        serde_json::json!(["top", "side", "front"])
    );
    assert_eq!(written["tile_px"], 32);
}

#[test]
fn hash_only_writes_the_hashes_of_a_drawing_run_and_no_images() {
    let archive = fixture("synthetic_minimal.all");
    for (name, extra) in [("game", &[][..]), ("open", &["--open-models"][..])] {
        let run = |mode: &str, more: &[&str]| {
            let out = temp_dir(&format!("hash_{name}_{mode}"));
            let mut args = vec![
                "--archive",
                archive.to_str().expect("utf-8 path"),
                "--tile",
                "32",
                "--out",
                out.to_str().expect("utf-8 path"),
            ];
            args.extend_from_slice(extra);
            args.extend_from_slice(more);
            let result = draw_views(&options(&args));
            let written = fs::read(out.join("manifest.json"));
            let png = out.join("0001.png").is_file();
            drop(fs::remove_dir_all(&out));
            result.map(|_| {
                let json: serde_json::Value =
                    serde_json::from_slice(&written.expect("manifest written")).expect("JSON");
                (json, png)
            })
        };
        // No `gpu_or_skip`: hashing must work on a machine with no adapter at all.
        let (hashed, png) = run("only", &["--hash-only"]).expect("hashes without a renderer");
        assert!(!png, "{name}: --hash-only draws nothing");
        let entry = &hashed["shapes"][0];
        assert!(entry["geometry_hash"].is_string(), "{name}: {entry}");
        assert!(entry.get("image").is_none(), "{name}: {entry}");
        assert_eq!(
            hashed["island_palette_hash"].is_string(),
            name == "open",
            "{name}: the palette is hashed only with --open-models"
        );
        let Some((drawn, png)) = gpu_or_skip(|| run("drawn", &[])) else {
            continue;
        };
        assert!(png, "{name}: the drawing run draws");
        assert_eq!(
            hashed["shapes"][0]["geometry_hash"],
            drawn["shapes"][0]["geometry_hash"]
        );
        assert_eq!(hashed["island_palette_hash"], drawn["island_palette_hash"]);
    }
}

#[test]
fn a_modern_run_draws_the_same_geometry_with_different_pixels() {
    let archive = fixture("synthetic_minimal.all");
    let draw = |name: &str, extra: &[&str]| {
        let out = temp_dir(name);
        let run = gpu_or_skip(|| {
            let mut args = vec![
                "--archive",
                archive.to_str().expect("utf-8 path"),
                // The fixture's one facet faces -z: the default views see it edge on or from behind.
                "--views",
                "back",
                "--tile",
                "32",
                "--out",
                out.to_str().expect("utf-8 path"),
            ];
            args.extend_from_slice(extra);
            draw_views(&options(&args))
        });
        let png = image::open(out.join("0001.png"));
        drop(fs::remove_dir_all(&out));
        run.map(|manifest| (manifest, png.expect("0001.png written").to_rgba8()))
    };
    let Some((parity, parity_png)) = draw("look_parity", &[]) else {
        return;
    };
    let Some((modern, modern_png)) = draw("look_modern", &["--look", "modern"]) else {
        return;
    };
    assert_eq!(
        modern.shapes[0].geometry_hash,
        parity.shapes[0].geometry_hash
    );
    assert!(parity.shapes[0].geometry_hash.is_some());
    assert_eq!(modern_png.dimensions(), parity_png.dimensions());
    assert_ne!(modern_png.as_raw(), parity_png.as_raw());
}

#[test]
fn open_model_replaces_only_shapes_with_an_open_model() {
    let mut shapes = BTreeMap::from([
        (0x0001, fixture_shape()),
        (0x0102, fixture_shape()),
        (0x7F02, fixture_shape()),
    ]);
    let island = crate::test_support::workspace_root().join("data/open");
    let palette = swap_in_open_models(&island, &stunt_scene::PackOrder::default(), &mut shapes)
        .expect("committed open models load");
    assert!(
        palette.is_some(),
        "the views draw in the island palette the open models snapped to (#2062)"
    );
    assert_eq!(shapes[&0x7F02].name, "OPEN_MODEL_7F02");
    assert_eq!(
        shapes[&0x0102].name, "OPEN_MODEL_0102",
        "the shapes.csv catch-all box"
    );
    assert_eq!(shapes[&0x0001], fixture_shape());
}

#[test]
fn open_model_views_draw_in_the_island_palette_and_game_shapes_in_the_games() {
    // An open model's colour is an island-palette index: index 30 is the Kenney bark's
    // orange there and magenta in the game palette, which the sheets drew (#2062).
    let island = crate::test_support::workspace_root().join("data/open");
    let mut shapes = BTreeMap::from([(0x7F02, fixture_shape())]);
    let palette = swap_in_open_models(&island, &stunt_scene::PackOrder::default(), &mut shapes)
        .expect("committed open models load");
    let scene = views_scene(shapes.clone(), palette.clone());
    assert_eq!(scene.island_palette(), palette.as_ref());
    assert!(scene.island_palette().is_some());
    assert_eq!(views_scene(shapes, None).island_palette(), None);
}

#[test]
fn an_unknown_pack_fails_before_loading() {
    let island = crate::test_support::workspace_root().join("data/open");
    let mut shapes = BTreeMap::from([(0x7F02, fixture_shape())]);
    let order = "generated,nosuch".parse().expect("parses");
    let Err(ViewsError::Other(err)) = swap_in_open_models(&island, &order, &mut shapes) else {
        panic!("nosuch has no table");
    };
    assert!(err.contains("no pack named nosuch"), "{err}");
    assert!(err.contains("kenney"), "names the known packs: {err}");
}
