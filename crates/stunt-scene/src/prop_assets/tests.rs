/// [`load_glb`] of the file at `path`, with `texture`'s image when given.
pub(super) fn load_glb_path(
    path: &std::path::Path,
    snap: &[(u8, u8, u8); 256],
    island: Option<&IslandPalette>,
    tint: Option<[u8; 3]>,
    texture: Option<&std::path::Path>,
) -> Result<OpenModelMesh, LoadError> {
    let source = crate::test_support::DirSource::new("/");
    let assets = OpenAssets {
        source: &source,
        open: "".into(),
        packs: "".into(),
    };
    let key = |p: &std::path::Path| {
        let p = std::path::absolute(p).expect("absolute");
        // Keys are '/'-separated, so a Windows path's `\` must become one, or the glb's
        // folder is empty and its relative texture URI resolves from the wrong place.
        p.to_string_lossy()
            .replace('\\', "/")
            .trim_start_matches('/')
            .to_owned()
    };
    load_glb(
        &assets,
        &key(path),
        snap,
        island,
        tint,
        texture.map(key).as_deref(),
    )
}

/// The mesh `model` draws as in a committed pack whose composites are `composites`: a
/// `composite:<name>` model composed from its placements, any other model loaded from
/// `assets/packs/`.
fn load_mapped(
    root: &std::path::Path,
    composites: &[CompositeRow],
    model: &str,
    texture: Option<&std::path::Path>,
) -> OpenModelMesh {
    let packs = root.join("assets/packs");
    let load =
        |m: &str| load_glb_path(&packs.join(m), &MODE_13H_PALETTE, None, None, texture).expect(m);
    if let Some(name) = model.strip_prefix(COMPOSITE_PREFIX) {
        let composite = composites
            .iter()
            .find(|c| c.name == name)
            .expect("composite named");
        compose_placements(
            composite,
            |placement| Ok(load(&placement.model)),
            &MODE_13H_PALETTE,
        )
        .expect(model)
    } else {
        load(model)
    }
}

/// The committed `prop_assets.toml`.
fn committed_features() -> AssetsFile {
    let root = crate::test_support::workspace_root();
    let text =
        std::fs::read_to_string(root.join("data/open/prop_assets.toml")).expect("mapping reads");
    let file: AssetsFile = toml::from_str(&text).expect("mapping parses");
    check_feature_rows(&file).expect("mapping checks");
    file
}

/// Each committed table pack under `data/open/packs/`, by name, in name order.
pub(super) fn committed_packs() -> Vec<(String, PackFile)> {
    let source = crate::test_support::repo_source();
    let assets = crate::test_support::repo_assets(&source);
    crate::packs::pack_names(&assets)
        .expect("pack names")
        .into_iter()
        .filter(|name| name != GENERATED)
        .map(|name| {
            let file = crate::packs::read_pack(&assets, &name)
                .unwrap_or_else(|e| panic!("{name}: {e}"))
                .unwrap_or_else(|| panic!("{name}: no table"));
            (name, file)
        })
        .collect()
}

/// A source holding `files`, each `(key, text)`, and the committed models and textures
/// `models` under `assets/packs/`, laid out with the open-model folder at `open/`.
pub(super) fn mem_source(files: &[(&str, &str)], models: &[&str]) -> crate::MemSource {
    let root = crate::test_support::workspace_root();
    files
        .iter()
        .map(|(k, text)| ((*k).to_owned(), text.as_bytes().to_vec()))
        .chain(models.iter().map(|m| {
            let key = format!("assets/packs/{m}");
            let bytes = std::fs::read(root.join(&key)).expect("model reads");
            (key, bytes)
        }))
        .collect()
}

pub(super) fn mem_assets(source: &crate::MemSource) -> OpenAssets<'_> {
    OpenAssets {
        source,
        open: "open/".into(),
        packs: "assets/packs/".into(),
    }
}

/// `props` after [`apply_prop_assets`] of `source` in `order`.
pub(super) fn applied(
    source: &crate::MemSource,
    order: &str,
    mut props: Vec<PropOpenModel>,
) -> Result<Vec<PropOpenModel>, LoadError> {
    let root = crate::test_support::workspace_root();
    let mut features =
        crate::test_support::read_island_features(&root.join("data/open/features.toml"))?;
    apply_prop_assets(
        &mut props,
        &mut features,
        &mem_assets(source),
        &order.parse()?,
        &MODE_13H_PALETTE,
        None,
        &PropSources::default(),
    )?;
    Ok(props)
}

use super::compose::extent;
use super::*;
use crate::packs::{axis_gates, stunt_gen_gates};
use stunt_core::contracts::MODE_13H_PALETTE;
use stunt_core::contracts::{SCENERY_PROP, SodModelIr, VERTEX_FLAG_LINE};
use stunt_core::sod::ShadeLight;
use stunt_core::world::{GROUND_NODE, LodSpan, WorldInputs, build_world};

/// A synthetic world holding `shape` placed so its floor at local `floor` lands on world
/// `y = 0`, for the production ground-plane classification pass.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the synthetic fixture's floors are whole metres"
)]
fn fixture_world(shape: SodModelIr, shape_id: u16, floor: f32) -> stunt_core::world::World {
    let mut words = [0i32; 8];
    words[1] = 0; // SP_POS
    words[2] = 0;
    words[3] = floor as i32;
    words[4] = 0;
    words[5] = 12; // next -> word 6
    words[6] = 10; // SP_LEAF
    words[7] = i32::from(shape_id);
    let scenery: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let inputs = WorldInputs {
        anchors: &[],
        map: None,
        scenery: Some(scenery.as_slice().into()),
        view_eyes: &[],
        max_zoom: 1.0,
        lod_spans: &LodSpan::path(&[], 1, 0.804),
        scenery_detail: 1,
        anchored_shapes: &HashMap::new(),
        open_hills: &[],
        light: ShadeLight::default(),
    };
    let shapes = HashMap::from([(shape_id, shape)]);
    build_world(&inputs, &shapes).expect("the synthetic fixture world builds")
}

/// `RoadKit` documents each piece's open edges in the mesh's own axes; the loader must keep
/// them, so a piece meets its road where `stunt_core` turns it to.
#[test]
fn each_road_piece_opens_on_the_edges_road_kit_names() {
    let root = crate::test_support::workspace_root();
    let packs = root.join("assets/packs");
    // Edges `+x`, `+z`, `-x`, `-z`: a corner touches the middle of an edge only where the
    // asphalt reaches it.
    let opens = |model: &str| -> [bool; 4] {
        let mesh = load_glb_path(&packs.join(model), &MODE_13H_PALETTE, None, None, None)
            .expect("road piece loads");
        let corners: Vec<[f32; 3]> = mesh.triangles.iter().flat_map(|(t, _)| *t).collect();
        [(0, 0.5), (2, 0.5), (0, -0.5), (2, -0.5)].map(|(axis, side): (usize, f32)| {
            let across = 2 - axis;
            corners
                .iter()
                .any(|c| (c[axis] - side).abs() < 1e-3 && c[across].abs() < 0.2)
        })
    };
    for (model, arms) in [
        (
            "kenney/City Kit - Roads/Models/GLB format/road-straight.glb",
            [true, false, true, false],
        ),
        (
            "kenney/City Kit - Roads/Models/GLB format/road-bend.glb",
            [false, true, true, false],
        ),
        (
            "kenney/City Kit - Roads/Models/GLB format/road-intersection.glb",
            [true, true, true, false],
        ),
        (
            "kenney/City Kit - Roads/Models/GLB format/road-crossroad.glb",
            [true; 4],
        ),
    ] {
        assert_eq!(opens(model), arms, "{model}");
    }
}

#[test]
fn every_committed_mapping_model_loads_with_triangles() {
    let root = crate::test_support::workspace_root();
    let file = committed_features();
    let districts = file.district.iter().flat_map(|r| &r.models);
    let roads = file
        .roads
        .iter()
        .flat_map(|r| [&r.straight, &r.bend, &r.junction, &r.crossroad]);
    let features = file
        .asset
        .iter()
        .flat_map(|r| &r.models)
        .chain(districts)
        .chain(roads)
        .map(|m| (&[][..], m));
    let packs = committed_packs();
    let packed = packs.iter().flat_map(|(_, pack)| {
        pack.asset
            .iter()
            .flat_map(|r| &r.models)
            .map(|m| (&*pack.composite, m))
    });
    for (composites, model) in features.chain(packed) {
        let mesh = load_mapped(&root, composites, model, None);
        assert!(!mesh.triangles.is_empty(), "{model} has no triangles");
        assert_eq!(mesh.corner_colours.len(), mesh.triangles.len(), "{model}");
        assert_eq!(mesh.corner_normals.len(), mesh.triangles.len(), "{model}");
    }
}

/// Every `letter:` generator has a committed glyph that loads with triangles, its front and
/// back faces snapping to a red entry of the island palette and its sides to a light one (#2110).
#[test]
fn every_letter_has_a_two_tone_glyph() {
    let root = crate::test_support::workspace_root();
    let text =
        std::fs::read_to_string(root.join("data/open/prop_assets.toml")).expect("mapping reads");
    let file: AssetsFile = toml::from_str(&text).expect("mapping parses");
    let dir = root
        .join("assets/packs")
        .join(&file.letters.expect("a [letters] row").dir);
    // The palette the island draws in, as `read_open_models` snaps pack models to it.
    let palette = crate::island_features::parse_palette(
        &std::fs::read_to_string(root.join("data/open/palette.toml")).expect("palette reads"),
    )
    .expect("palette parses")
    .expect("an island palette");
    let snap = palette.apply(&MODE_13H_PALETTE);
    let mut total = 0;
    for name in stunt_core::world::LETTER_NAMES {
        let token = name.strip_prefix("letter:").expect("letter: prefix");
        let path = dir.join(letter_file(token));
        total += std::fs::metadata(&path).expect("glyph file").len();
        let mesh = load_glb_path(&path, &snap, Some(&palette), None, None).expect(token);
        let (lo, hi) = mesh.triangles.iter().flat_map(|(t, _)| t).fold(
            ([f32::MAX; 3], [f32::MIN; 3]),
            |(lo, hi), c| {
                (
                    [0, 1, 2].map(|i| lo[i].min(c[i])),
                    [0, 1, 2].map(|i| hi[i].max(c[i])),
                )
            },
        );
        for i in 0..3 {
            assert!(
                lo[i].abs() < 1e-3 && (hi[i] - 1.0).abs() < 1e-3,
                "{token} {lo:?} {hi:?}"
            );
        }
        let colours: std::collections::BTreeSet<u8> =
            mesh.triangles.iter().map(|(_, c)| *c).collect();
        assert_eq!(colours.len(), 2, "{token}: {colours:?}");
        let rgb = |i: &u8| snap[usize::from(*i)];
        let red = colours
            .iter()
            .map(rgb)
            .filter(|&(r, g, b)| u16::from(r) > u16::from(g.max(b)) + 40)
            .count();
        let light = colours
            .iter()
            .map(rgb)
            .filter(|&(r, g, b)| r.min(g).min(b) > 150)
            .count();
        assert_eq!((red, light), (1, 1), "{token}: {colours:?}");
    }
    assert!(total < 4_000_000, "{total} bytes over the budget");
}

/// A `letter:` prop draws its glyph model; with no file for its token it keeps the block glyph.
#[test]
fn a_letter_prop_takes_its_glyph_and_keeps_the_block_without_one() {
    let root = crate::test_support::workspace_root();
    let dir = std::env::temp_dir().join(format!("letters-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("props")).expect("temp dir");
    std::fs::write(
        dir.join("props/actors-letters.toml"),
        "[[prop]]\nid = 0x3C02\ngenerator = \"letter:excl\"\n",
    )
    .expect("props write");
    let block = || car(0x3C02, generator_mesh("letter:excl"));
    let run = |folder: &str| {
        std::fs::write(
            dir.join("prop_assets.toml"),
            format!("[letters]\ndir = \"{folder}\"\n"),
        )
        .expect("mapping write");
        let mut features =
            crate::test_support::read_island_features(&root.join("data/open/features.toml"))
                .expect("features");
        let mut props = [block()];
        let glyph = format!(
            "assets/packs/quantico-letters/Models/{}",
            letter_file("excl")
        );
        let source: crate::MemSource = [
            (
                "open/props/actors-letters.toml".to_owned(),
                std::fs::read(dir.join("props/actors-letters.toml")).expect("props"),
            ),
            (
                "open/prop_assets.toml".to_owned(),
                std::fs::read(dir.join("prop_assets.toml")).expect("mapping"),
            ),
            (
                glyph.clone(),
                std::fs::read(root.join(&glyph)).expect("glyph"),
            ),
        ]
        .into_iter()
        .collect();
        apply_prop_assets(
            &mut props,
            &mut features,
            &OpenAssets {
                source: &source,
                open: "open/".into(),
                packs: "assets/packs/".into(),
            },
            &PackOrder::default(),
            &MODE_13H_PALETTE,
            None,
            &PropSources::default(),
        )
        .expect("applies");
        props[0].mesh.clone()
    };
    let glyph = run("quantico-letters/Models");
    assert_ne!(glyph, block().mesh, "the glyph replaces the block");
    assert!(glyph.is_some_and(|m| !m.corner_normals.is_empty()));
    assert_eq!(run("no-such-folder"), block().mesh);
    std::fs::remove_dir_all(&dir).expect("temp dir removes");
}

/// The plan's proportion guard: stretching a model to its prop's box may change its aspect by at
/// most this factor between any two axes, the horizontal axes compared long to long.
pub(super) const MAX_STRETCH: f32 = 1.5;

/// A car prop with `mesh`, id `id`.
pub(super) fn car(id: u16, mesh: Option<OpenModelMesh>) -> PropOpenModel {
    PropOpenModel {
        id,
        min: [0.0; 3],
        max: [1.0; 3],
        class: stunt_core::world::PropClass::Car,
        solid: false,
        pass_through: false,
        hide_inside: None,
        flat: false,
        sprite: false,
        plane: None,
        mesh,
        colour: None,
        dressing: None,
        scatter: None,
    }
}

/// A pack table covering a prop's id draws its model, and the default order's `generated`
/// pack keeps a prop's generator mesh ahead of `kenney`.
#[test]
fn the_first_pack_covering_a_prop_draws_its_model() {
    let police = "kenney/Car Kit/Models/GLB format/police.glb";
    let row = format!("[[asset]]\nid = 0x0102\nmodels = [\"{police}\"]\n");
    let source = mem_source(
        &[("open/packs/kenney.toml", &row)],
        &[
            police,
            "kenney/Car Kit/Models/GLB format/Textures/colormap.png",
        ],
    );
    let generated = generator_mesh("lot:house");
    let props = || vec![car(0x0102, generated.clone())];
    let after = applied(&source, "generated,kenney", props()).expect("applies");
    assert_eq!(after[0].mesh, generated, "the generator draws first");
    let before = applied(&source, "kenney,generated", props()).expect("applies");
    assert_ne!(before[0].mesh, generated, "kenney draws first");
    assert!(
        before[0]
            .mesh
            .as_ref()
            .is_some_and(|m| !m.triangles.is_empty())
    );
}

/// A pack whose header keeps orientation marks each mesh it draws so, and no other pack's
/// (D1, #2406); a row may not carry the key.
#[test]
fn a_kept_orientation_pack_marks_its_meshes() {
    let police = "kenney/Car Kit/Models/GLB format/police.glb";
    let row = format!("[[asset]]\nid = 0x0102\nmodels = [\"{police}\"]\n");
    let kept = format!("[pack]\nkeep_orientation = true\n\n{row}");
    let source = mem_source(
        &[
            ("open/packs/oriented.toml", &kept),
            ("open/packs/kenney.toml", &row),
        ],
        &[
            police,
            "kenney/Car Kit/Models/GLB format/Textures/colormap.png",
        ],
    );
    for (order, want) in [("oriented", true), ("kenney", false)] {
        let after = applied(&source, order, vec![car(0x0102, None)]).expect("applies");
        let mesh = after[0].mesh.as_ref().expect("a pack mesh");
        assert_eq!(mesh.keep_orientation, want, "{order}");
    }
    let on_row = format!("[[asset]]\nid = 1\nkeep_orientation = true\nmodels = [\"{police}\"]\n");
    assert!(parse_pack(&on_row).is_err(), "not a row key");
}

#[test]
fn a_split_row_reads_the_generator_mesh_in_any_order() {
    let shed = "kenney/City Kit - Industrial/Models/GLB format/building-p.glb";
    let row = format!("[[asset]]\nid = 0x0102\nsplit = true\nmodels = [\"{shed}\"]\n");
    let source = mem_source(
        &[("open/packs/kenney.toml", &row)],
        &[
            shed,
            "kenney/City Kit - Industrial/Models/GLB format/Textures/colormap.png",
        ],
    );
    let generator = generator_mesh("lot:house");
    let mut prop = car(0x0102, generator.clone());
    prop.max = [20.0, 6.0, 20.0];
    for order in ["kenney", "kenney,generated"] {
        let after = applied(&source, order, vec![prop.clone()]).expect("applies");
        let mesh = after[0].mesh.as_ref().expect("a split mesh");
        assert_ne!(
            Some(mesh),
            generator.as_ref(),
            "{order}: the lots replace masses"
        );
        assert!(!mesh.triangles.is_empty(), "{order}");
    }
    let unsplit = applied(&source, "generated,kenney", vec![prop]).expect("applies");
    assert_eq!(
        unsplit[0].mesh, generator,
        "generated first keeps the generator"
    );
    let Err(error) = applied(&source, "kenney", vec![car(0x0102, None)]) else {
        panic!("a split row needs a generator mesh");
    };
    assert!(error.to_string().contains("split"), "{error}");
}

#[test]
fn a_prop_no_pack_covers_draws_its_box_as_a_wireframe() {
    let source = mem_source(&[], &[]);
    let mut prop = car(0x0101, None);
    prop.solid = true;
    prop.min = [-1.0, 0.0, -2.0];
    prop.max = [1.0, 3.0, 2.0];
    let after = applied(&source, "generated", vec![prop.clone()]).expect("applies");
    assert_eq!(after[0].mesh, generator_mesh("wireframe"));
    assert_eq!(
        (after[0].min, after[0].max, after[0].solid, after[0].class),
        (prop.min, prop.max, prop.solid, prop.class),
        "box, solidity and class stay"
    );
    let mut generated = car(0x0103, generator_mesh("lot:house"));
    generated.plane = Some(stunt_core::world::PlaneKind::Jet.spec());
    let left_out = applied(&source, "generated", vec![generated.clone()]).expect("applies");
    assert_eq!(left_out[0].mesh, generated.mesh, "generated draws it");
    let source = mem_source(&[("open/packs/picks.toml", "")], &[]);
    let dropped = applied(&source, "picks", vec![generated]).expect("applies");
    assert_eq!(
        dropped[0].mesh,
        generator_mesh("wireframe"),
        "a pack left out draws nothing"
    );
    assert_eq!(dropped[0].plane, None);
}

/// A dress row stands its cave on a generator's mesh, and on no pack model ordered ahead of
/// `generated`.
#[test]
fn a_dress_row_applies_only_over_a_generated_mesh() {
    let cave = "kenney/Nature Kit/Models/GLTF format/cliff_cave_stone.glb";
    let police = "kenney/Car Kit/Models/GLB format/police.glb";
    let dress =
        format!("[[asset]]\nid = 0x05E6\ndress = true\nlook = \"modern\"\nmodels = [\"{cave}\"]\n");
    let row = format!("[[asset]]\nid = 0x05E6\nmodels = [\"{police}\"]\n");
    let source = mem_source(
        &[
            ("open/prop_assets.toml", &dress),
            ("open/packs/other.toml", &row),
        ],
        &[
            cave,
            police,
            "kenney/Car Kit/Models/GLB format/Textures/colormap.png",
        ],
    );
    let hill = || vec![car(0x05E6, generator_mesh("tunnel:hill"))];
    let generated = applied(&source, "generated,other", hill()).expect("applies");
    assert!(
        generated[0].dressing.is_some(),
        "the cave stands on the hill"
    );
    let other = applied(&source, "other,generated", hill()).expect("applies");
    assert!(
        other[0].dressing.is_none(),
        "no cave on another pack's model"
    );
}

pub(super) const TREE_ROW: &str = "[[recipe]]\nid = 1\nrecipe = \"tree\"\n\
    params = { species = \"round\", leaf = \"#647718\" }\n";

/// A recipe row's model fills its prop's box within the `shapes.csv` budget, keeps its
/// orientation, turns by its yaw and takes palette indices from the snap.
#[test]
fn a_recipe_row_builds_its_model_within_its_budget() {
    let table = format!("[pack]\nkeep_orientation = true\n\n{TREE_ROW}yaw = 2\n");
    let shapes = "id,min_x,min_y,min_z,max_x,max_y,max_z,lift,family,tris,near\n\
        0x0001,0,0,0,4,9,3,,,6,2000\n";
    let source = mem_source(
        &[
            ("open/packs/stunt-gen.toml", &table),
            ("open/shapes.csv", shapes),
        ],
        &[],
    );
    let mut tree = car(1, None);
    tree.max = [4.0, 9.0, 3.0];
    let after = applied(&source, "stunt-gen", vec![tree]).expect("applies");
    let mesh = after[0].mesh.as_ref().expect("a recipe mesh");
    assert!(mesh.keep_orientation, "kept orientation");
    assert_eq!(mesh.yaw_quarters, 2, "the row's yaw");
    // budget(6, 2000): 60 tris, the share floor.
    assert!(
        mesh.triangles.len() <= 60,
        "{} triangles",
        mesh.triangles.len()
    );
    assert!(
        mesh.triangles
            .iter()
            .all(|(_, i)| usize::from(*i) < SNAP_ENTRIES),
        "snapped"
    );
    let (lo, hi) = (0..3).fold(([f32::MAX; 3], [f32::MIN; 3]), |(mut lo, mut hi), a| {
        for c in mesh.triangles.iter().flat_map(|(t, _)| t.iter()) {
            lo[a] = lo[a].min(c[a]);
            hi[a] = hi[a].max(c[a]);
        }
        (lo, hi)
    });
    for (a, want) in [4.0, 9.0, 3.0].into_iter().enumerate() {
        assert!((hi[a] - lo[a] - want).abs() < 1e-3, "axis {a}");
    }
}

/// The ids of a pack table's rows.
fn pack_ids(pack: &PackFile) -> std::collections::BTreeSet<u16> {
    pack.asset
        .iter()
        .flat_map(|r| r.id.into_iter().chain(r.ids.iter().copied()))
        .collect()
}

/// `people` holds the 23 posed crew (#2491) and `picks` 6 other ids (towers, hangars, and
/// the tank `0x3E29`, the one with no generator); `kenney` the 42 with no generator plus the 216
/// building, lot, town-block and wall ids that went back to their generators (ADR 0069,
/// #2401); no id is in two of them.
#[test]
fn picks_and_kenney_split_the_old_id_rows_by_generator() {
    let root = crate::test_support::workspace_root();
    let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
    let packs = committed_packs();
    let ids = |name: &str| pack_ids(&packs.iter().find(|(n, _)| n == name).expect("pack").1);
    let (people, picks, kenney) = (ids("people"), ids("picks"), ids("kenney"));
    assert_eq!((people.len(), picks.len(), kenney.len()), (23, 6, 258));
    assert!(picks.is_disjoint(&kenney) && people.is_disjoint(&picks));
    assert!(people.is_disjoint(&kenney));
    let generator = |id: &u16| {
        props
            .iter()
            .find(|p| p.id == *id)
            .and_then(|p| p.mesh.as_ref())
            .is_some()
    };
    let bare: Vec<u16> = people
        .iter()
        .chain(&picks)
        .copied()
        .filter(|id| !generator(id))
        .collect();
    assert_eq!(bare, [0x3E29], "people and picks ids with no generator");
    assert_eq!(kenney.iter().filter(|id| !generator(id)).count(), 42);
}

/// The pack name [`resolve`] picks for `p`: `generated`, the winning table pack's name, or
/// `floor`.
fn resolved_pack_name<'a>(packs: &'a [crate::packs::Pack], p: &PropOpenModel) -> &'a str {
    match resolve(packs, p) {
        Resolved::Generated => GENERATED,
        Resolved::Table { name, .. } | Resolved::Recipe { name, .. } => name,
        Resolved::Floor => "floor",
    }
}

/// Under the default order, a committed prop a table pack before `generated` covers draws
/// from the first such pack covering it, every `stunt-gen` recipe row names a committed
/// prop, the prop count matches the `[[prop]]` rows in `data/open/props/*.toml`, and no
/// prop draws the floor.
#[test]
fn the_default_order_resolves_each_committed_prop_to_its_pack() {
    let root = crate::test_support::workspace_root();
    let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
    let source = crate::test_support::repo_source();
    let assets = crate::test_support::repo_assets(&source);
    let packs = read_packs(&assets, &PackOrder::default()).expect("packs read");
    let generated_at = packs
        .iter()
        .position(|pack| matches!(pack, crate::packs::Pack::Generated))
        .expect("default order has generated");
    let mut floor = Vec::new();
    for p in &props {
        let got = resolved_pack_name(&packs, p);
        if got == "floor" {
            floor.push(p.id);
        }
        let expected = packs[..generated_at].iter().find_map(|pack| match pack {
            crate::packs::Pack::Table { name, file }
                if file.asset.iter().any(|r| r.maps(p.id))
                    || file.recipe.iter().any(|r| r.id == p.id) =>
            {
                Some(name.as_str())
            }
            _ => None,
        });
        if let Some(expected) = expected {
            assert!(
                matches!(
                    resolve(&packs, p),
                    Resolved::Table { .. } | Resolved::Recipe { .. }
                ) && got == expected,
                "prop {:#06X}: expected table/recipe pack {expected}, got pack {got}",
                p.id
            );
        }
    }
    assert_eq!(floor, Vec::<u16>::new());
    let committed: std::collections::BTreeSet<u16> = props.iter().map(|p| p.id).collect();
    let stunt_gen = packs
        .iter()
        .find_map(|pack| match pack {
            crate::packs::Pack::Table { name, file } if name == "stunt-gen" => Some(file),
            _ => None,
        })
        .expect("stunt-gen pack in default order");
    for row in &stunt_gen.recipe {
        assert!(
            committed.contains(&row.id),
            "stunt-gen recipe row {:#06X} is not a committed prop",
            row.id
        );
    }
    let mut want = 0;
    for entry in std::fs::read_dir(root.join("data/open/props")).expect("props folder") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|ext| ext == "toml") {
            let text = std::fs::read_to_string(&path).expect("props file reads");
            want += text
                .lines()
                .filter(|line| line.trim() == "[[prop]]")
                .count();
        }
    }
    assert_eq!(props.len(), want);
}

/// Prints the default order's per-pack prop counts for a PR body: `cargo test -p stunt-scene
/// --lib print_default_order_pack_counts -- --ignored --nocapture`.
#[test]
#[ignore = "prints the counts for PR bodies"]
fn print_default_order_pack_counts() {
    let root = crate::test_support::workspace_root();
    let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
    let source = crate::test_support::repo_source();
    let assets = crate::test_support::repo_assets(&source);
    let packs = read_packs(&assets, &PackOrder::default()).expect("packs read");
    let mut counts = std::collections::BTreeMap::<&str, usize>::new();
    for p in &props {
        *counts.entry(resolved_pack_name(&packs, p)).or_default() += 1;
    }
    for (name, count) in &counts {
        println!("{name}: {count}");
    }
    println!("total: {}", counts.values().sum::<usize>());
}

/// The #2637 pilot rows resolve by pack order, keep their final box origin and have no
/// dress, split or scatter rows. `0x058A` keeps its generated fallback mesh; `0x05D8` lost
/// its own with `bridge:piers` (#2330), so `generated` alone leaves it to the floor.
#[test]
fn pilot_arched_bridges_resolve_by_pack_order_and_keep_any_generated_fallback() {
    let root = crate::test_support::workspace_root();
    let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
    let source = crate::test_support::repo_source();
    let assets = crate::test_support::repo_assets(&source);
    let features = committed_features();
    let packs_in_tables = committed_packs();
    let base_features =
        crate::test_support::read_island_features(&root.join("data/open/features.toml"))
            .expect("features read");
    let cases = [
        (0x058Au16, Some("bridge:deck"), "footbridge", 440u32),
        (0x05D8, None, "pier_bent", 1740),
    ];
    for &(id, generator, kind, want_budget) in &cases {
        let prop = props
            .iter()
            .find(|p| p.id == id)
            .unwrap_or_else(|| panic!("no prop {id:#06X}"));
        let (want_min, want_max) = match id {
            0x058A => ([0.0, 0.0, -5.0], [1.0, 2.0, 5.0]),
            _ => ([-1.5, 0.0, -6.0], [1.5, 10.3, 6.0]),
        };
        for axis in 0..3 {
            assert!(
                (prop.min[axis] - want_min[axis]).abs() < 1e-4
                    && (prop.max[axis] - want_max[axis]).abs() < 1e-4,
                "{id:#06X} box axis {axis}: {:?}..{:?}",
                prop.min,
                prop.max
            );
        }
        assert_eq!(
            prop.mesh,
            generator.and_then(generator_mesh),
            "{id:#06X} fallback"
        );
        assert!(
            features.asset.iter().all(|row| !row.maps(id)),
            "pilot {id:#06X} has a prop_assets dress or scatter row"
        );
        for (name, pack) in &packs_in_tables {
            assert!(
                pack.asset.iter().all(|row| !row.maps(id)),
                "pilot {id:#06X} has an asset row in {name}"
            );
        }
        let shapes = crate::island_features::parse_shapes(
            &std::fs::read_to_string(root.join("data/open/shapes.csv")).expect("shapes read"),
        )
        .expect("shapes parse");
        let shape = shapes
            .iter()
            .find(|s| s.id == id)
            .unwrap_or_else(|| panic!("no shape row {id:#06X}"));
        let budget = stunt_gen::budget(shape.tris.unwrap_or(0), shape.near);
        assert_eq!(budget, want_budget, "budget for {id:#06X}");

        let orders = [
            ("default", PackOrder::default(), "stunt-gen"),
            (
                "stunt-gen",
                "stunt-gen".parse().expect("order"),
                "stunt-gen",
            ),
            (
                "generated",
                "generated".parse().expect("order"),
                "generated",
            ),
            (
                "stunt-gen,generated",
                "stunt-gen,generated".parse().expect("order"),
                "stunt-gen",
            ),
            (
                "generated,stunt-gen",
                "generated,stunt-gen".parse().expect("order"),
                "generated",
            ),
            (
                "kenney,generated,stunt-gen",
                "kenney,generated,stunt-gen".parse().expect("order"),
                "generated",
            ),
            (
                "kenney,stunt-gen,generated",
                "kenney,stunt-gen,generated".parse().expect("order"),
                "stunt-gen",
            ),
        ];
        let mut recipe_mesh: Option<OpenModelMesh> = None;
        for (label, order, want) in orders {
            // With no fallback, only an order without `stunt-gen` misses the recipe.
            let want = match generator {
                Some(_) => want,
                None if order.to_string().contains("stunt-gen") => "stunt-gen",
                None => "floor",
            };
            let packs = read_packs(&assets, &order).expect("packs read");
            let winner = match resolve(&packs, prop) {
                Resolved::Recipe { name, file, row } => {
                    assert_eq!(name, "stunt-gen", "{id:#06X} {label}");
                    assert!(
                        file.pack.keep_orientation,
                        "stunt-gen pack keeps orientation"
                    );
                    assert_eq!(row.recipe, "bridge", "{id:#06X} {label}");
                    assert_eq!(row.yaw, 0, "{id:#06X} {label}");
                    assert!(row.seed.is_none(), "{id:#06X} {label}: default seed");
                    assert_eq!(
                        row.params.get("kind").and_then(toml::Value::as_str),
                        Some(kind),
                        "{id:#06X} {label}"
                    );
                    let mesh = build_recipe(row, prop, budget, &MODE_13H_PALETTE, None)
                        .unwrap_or_else(|e| panic!("{id:#06X} {label}: {e}"));
                    assert!(mesh.keep_orientation, "{id:#06X} {label}");
                    assert_eq!(mesh.yaw_quarters, 0, "{id:#06X} {label}");
                    assert_eq!(
                        mesh.fit_turns(prop.min, prop.max),
                        0,
                        "{id:#06X} {label}: no fit turns"
                    );
                    let (mlo, mhi) = pilot_bounds(&mesh);
                    assert!(
                        mhi[2] - mlo[2] > mhi[0] - mlo[0],
                        "{id:#06X} {label}: recipe is Z-long"
                    );
                    assert!(
                        mesh.triangles.len() <= usize::try_from(budget).expect("u32 usize"),
                        "{id:#06X} {label}: triangles {} over {budget}",
                        mesh.triangles.len()
                    );
                    let (lo, hi) = pilot_bounds(&mesh.fitted(prop.min, prop.max));
                    for axis in 0..3 {
                        assert!(
                            (lo[axis] - prop.min[axis]).abs() < 1e-3
                                && (hi[axis] - prop.max[axis]).abs() < 1e-3,
                            "{id:#06X} {label}: fitted box axis {axis} {lo:?}..{hi:?} vs \
                             {:?}..{:?}",
                            prop.min,
                            prop.max
                        );
                    }
                    if let Some(first) = &recipe_mesh {
                        assert_eq!(first, &mesh, "{id:#06X} {label}: deterministic recipe");
                    } else {
                        recipe_mesh = Some(mesh);
                    }
                    "stunt-gen"
                }
                Resolved::Generated => {
                    let mesh = prop.mesh.as_ref().expect("generated mesh");
                    let generator = generator.expect("a generated prop has a generator");
                    assert_eq!(mesh, &generator_mesh(generator).expect(generator));
                    let (lo, hi) = pilot_bounds(&mesh.fitted(prop.min, prop.max));
                    for axis in 0..3 {
                        assert!(
                            (lo[axis] - prop.min[axis]).abs() < 1e-3
                                && (hi[axis] - prop.max[axis]).abs() < 1e-3,
                            "{id:#06X} {label}: fallback box axis {axis} {lo:?}..{hi:?} vs \
                             {:?}..{:?}",
                            prop.min,
                            prop.max
                        );
                    }
                    "generated"
                }
                Resolved::Table { name, .. } => {
                    panic!("{id:#06X} {label}: unexpected pack {name}")
                }
                Resolved::Floor => {
                    assert!(generator.is_none(), "{id:#06X} {label}: unexpected floor");
                    "floor"
                }
            };
            assert_eq!(winner, want, "{id:#06X} {label}");
            if winner == "floor" {
                continue;
            }
            assert!(
                recipe_mesh.is_some() || want != "stunt-gen",
                "{id:#06X} {label}: built the recipe mesh"
            );
            let mut loaded_props = vec![prop.clone()];
            let mut loaded_features = base_features.clone();
            apply_prop_assets(
                &mut loaded_props,
                &mut loaded_features,
                &assets,
                &order,
                &MODE_13H_PALETTE,
                None,
                &PropSources::default(),
            )
            .unwrap_or_else(|e| panic!("{id:#06X} {label} apply_prop_assets: {e}"));
            let loaded = &loaded_props[0];
            assert!(loaded.plane.is_none(), "{id:#06X} {label}: plane cleared");
            assert!(loaded.dressing.is_none(), "{id:#06X} {label}: no dressing");
            assert!(loaded.scatter.is_none(), "{id:#06X} {label}: no scatter");
            let loaded_mesh = loaded.mesh.as_ref().expect("applied mesh");
            if want == "stunt-gen" {
                assert_eq!(
                    loaded_mesh,
                    recipe_mesh.as_ref().expect("recipe mesh"),
                    "{id:#06X} {label}: apply_prop_assets built recipe mesh"
                );
            } else {
                assert_eq!(
                    loaded_mesh,
                    prop.mesh.as_ref().expect("generated mesh"),
                    "{id:#06X} {label}: apply_prop_assets kept fallback mesh"
                );
            }
        }
    }
}

/// The #2576 named recipes and #2525 vessels follow pack precedence in forward and reverse orders.
#[test]
fn migrated_recipe_rows_resolve_by_pack_order_and_keep_available_fallbacks() {
    let root = crate::test_support::workspace_root();
    let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
    let source = crate::test_support::repo_source();
    let assets = crate::test_support::repo_assets(&source);
    let features = committed_features();
    let packs_in_tables = committed_packs();
    let base_features =
        crate::test_support::read_island_features(&root.join("data/open/features.toml"))
            .expect("features read");
    let shapes = crate::island_features::parse_shapes(
        &std::fs::read_to_string(root.join("data/open/shapes.csv")).expect("shapes read"),
    )
    .expect("shapes parse");
    let cases = [
        (
            0x4014u16,
            "building:flat:brick",
            "building",
            "car_wash",
            16404u32,
            1570u32,
        ),
        (
            0x069C,
            "building:gable:grey",
            "building",
            "house",
            1691,
            200,
        ),
        (0x400F, "building:flat:tan", "monument", "tank", 16399, 2000),
        (
            0x0383,
            "building:gable:brick",
            "stadium",
            "end_stand",
            899,
            200,
        ),
        (
            0x0384,
            "building:gable:brick",
            "stadium",
            "end_stand",
            900,
            580,
        ),
        (
            0x0385,
            "building:gable:brick",
            "stadium",
            "end_stand",
            901,
            200,
        ),
        (0x0386, "building:gable:brick", "channel", "ditch", 902, 200),
        (
            0x06F9,
            "building:flat:tan",
            "building",
            "twin_pavilion",
            1784,
            360,
        ),
        (0x3F4C, "building:flat:tan", "bin", "trash_can", 16204, 500),
        (0x3E04, "", "vessel", "carrier", 15876, 670),
        (0x3E19, "", "vessel", "submarine", 15897, 2000),
        (0x3E25, "", "vessel", "warship", 15909, 480),
        (0x3E26, "", "vessel", "gunboat", 15910, 2000),
        (0x3E50, "", "vessel", "carrier", 15952, 760),
        (0x4132, "", "vessel", "junk", 16754, 690),
        (0x413B, "", "vessel", "liner", 16763, 950),
        (0x413C, "", "vessel", "tanker", 16764, 880),
        (0x413E, "", "vessel", "riverboat", 16766, 2000),
        (0x4141, "", "vessel", "brigantine", 16769, 1370),
        (0x414C, "", "vessel", "rowboat", 16780, 680),
        (0x414D, "", "vessel", "sailboat", 16781, 520),
        (0x414E, "", "vessel", "sailboat", 16782, 500),
        (0x4153, "", "vessel", "sailboat", 16787, 500),
        (0x4154, "", "vessel", "speedboat", 16788, 610),
        (0x415F, "", "vessel", "tugboat", 16799, 1780),
        (0x4162, "", "vessel", "patrol_boat", 16802, 2000),
    ];
    let table_covers = |pack_name: &str, id: u16| {
        packs_in_tables
            .iter()
            .find(|(name, _)| name == pack_name)
            .is_some_and(|(_, pack)| pack.asset.iter().any(|row| row.maps(id)))
    };
    let orders = [
        ("default", PackOrder::default()),
        ("stunt-gen", "stunt-gen".parse().expect("order")),
        ("generated", "generated".parse().expect("order")),
        (
            "stunt-gen,generated",
            "stunt-gen,generated".parse().expect("order"),
        ),
        (
            "generated,stunt-gen",
            "generated,stunt-gen".parse().expect("order"),
        ),
        (
            "kenney,generated,stunt-gen",
            "kenney,generated,stunt-gen".parse().expect("order"),
        ),
        (
            "kenney,stunt-gen,generated",
            "kenney,stunt-gen,generated".parse().expect("order"),
        ),
        (
            "reverse-default",
            "kenney,generated,picks,people,stunt-gen"
                .parse()
                .expect("order"),
        ),
        (
            "alternate",
            "people,kenney,picks,generated,stunt-gen"
                .parse()
                .expect("order"),
        ),
    ];
    // Loading reads every table and model, so each order reads and applies once for all cases.
    let ordered: Vec<_> = orders
        .iter()
        .map(|(label, order)| {
            let packs = read_packs(&assets, order).expect("packs read");
            let mut loaded: Vec<PropOpenModel> = cases
                .iter()
                .map(|&(id, ..)| {
                    props
                        .iter()
                        .find(|p| p.id == id)
                        .unwrap_or_else(|| panic!("no prop {id:#06X}"))
                        .clone()
                })
                .collect();
            apply_prop_assets(
                &mut loaded,
                &mut base_features.clone(),
                &assets,
                order,
                &MODE_13H_PALETTE,
                None,
                &PropSources::default(),
            )
            .unwrap_or_else(|e| panic!("{label} apply_prop_assets: {e}"));
            (*label, packs, loaded)
        })
        .collect();
    for (case, &(id, generator, recipe, kind, seed, want_budget)) in cases.iter().enumerate() {
        let prop = props
            .iter()
            .find(|p| p.id == id)
            .unwrap_or_else(|| panic!("no prop {id:#06X}"));
        assert_eq!(
            prop.mesh,
            generator_mesh(generator),
            "{id:#06X} has the expected generated fallback"
        );
        assert!(
            features.asset.iter().all(|row| !row.maps(id)),
            "#2576 {id:#06X} has a prop_assets dress or scatter row"
        );
        let shape = shapes
            .iter()
            .find(|s| s.id == id)
            .unwrap_or_else(|| panic!("no shape row {id:#06X}"));
        let budget = stunt_gen::budget(shape.tris.unwrap_or(0), shape.near);
        assert_eq!(budget, want_budget, "budget for {id:#06X}");
        let mut recipe_mesh: Option<OpenModelMesh> = None;
        for (label, packs, loaded_props) in &ordered {
            let label = *label;
            let kenney = table_covers("kenney", id);
            let want = match label {
                "default" | "stunt-gen" | "stunt-gen,generated" => "stunt-gen",
                "kenney,stunt-gen,generated" => {
                    if kenney {
                        "kenney"
                    } else {
                        "stunt-gen"
                    }
                }
                "generated" => {
                    if prop.mesh.is_some() {
                        "generated"
                    } else {
                        "floor"
                    }
                }
                "generated,stunt-gen" => {
                    if prop.mesh.is_some() {
                        "generated"
                    } else {
                        "stunt-gen"
                    }
                }
                "kenney,generated,stunt-gen" | "reverse-default" | "alternate" => {
                    if kenney {
                        "kenney"
                    } else if prop.mesh.is_some() {
                        "generated"
                    } else {
                        "stunt-gen"
                    }
                }
                other => panic!("unexpected order label {other}"),
            };
            let winner = match resolve(packs, prop) {
                Resolved::Recipe { name, file, row } => {
                    assert_eq!(name, "stunt-gen", "{id:#06X} {label}");
                    assert!(
                        file.pack.keep_orientation,
                        "stunt-gen pack keeps orientation"
                    );
                    assert_eq!(row.recipe, recipe, "{id:#06X} {label}");
                    // A stadium row draws nothing from a seed, so it names none (#2689).
                    let want_seed = (recipe != "stadium").then_some(seed);
                    assert_eq!(row.seed, want_seed, "{id:#06X} {label}");
                    assert_eq!(row.yaw, 0, "{id:#06X} {label}");
                    assert_eq!(
                        row.params.get("kind").and_then(toml::Value::as_str),
                        Some(kind),
                        "{id:#06X} {label}"
                    );
                    assert!(!row.params.contains_key("masses"), "{id:#06X} {label}");
                    let mesh = build_recipe(row, prop, budget, &MODE_13H_PALETTE, None)
                        .unwrap_or_else(|e| panic!("{id:#06X} {label}: {e}"));
                    assert!(mesh.keep_orientation, "{id:#06X} {label}");
                    assert_eq!(mesh.yaw_quarters, 0, "{id:#06X} {label}");
                    assert_eq!(
                        mesh.fit_turns(prop.min, prop.max),
                        0,
                        "{id:#06X} {label}: no fit turns"
                    );
                    assert!(
                        mesh.triangles.len() <= usize::try_from(budget).expect("u32 usize"),
                        "{id:#06X} {label}: triangles {} over {budget}",
                        mesh.triangles.len()
                    );
                    let (lo, hi) = pilot_bounds(&mesh.fitted(prop.min, prop.max));
                    for axis in 0..3 {
                        assert!(
                            (lo[axis] - prop.min[axis]).abs() < 1e-3
                                && (hi[axis] - prop.max[axis]).abs() < 1e-3,
                            "{id:#06X} {label}: fitted box axis {axis} {lo:?}..{hi:?} vs \
                             {:?}..{:?}",
                            prop.min,
                            prop.max
                        );
                    }
                    if let Some(first) = &recipe_mesh {
                        assert_eq!(first, &mesh, "{id:#06X} {label}: deterministic recipe");
                    } else {
                        recipe_mesh = Some(mesh);
                    }
                    "stunt-gen"
                }
                Resolved::Generated => {
                    let mesh = prop.mesh.as_ref().expect("generated mesh");
                    assert_eq!(mesh, &generator_mesh(generator).expect(generator));
                    "generated"
                }
                Resolved::Table { name, .. } => {
                    assert!(name == "kenney", "{id:#06X} {label}: table pack {name}");
                    name
                }
                Resolved::Floor => "floor",
            };
            assert_eq!(winner, want, "{id:#06X} {label}");
            assert!(
                recipe_mesh.is_some() || want != "stunt-gen",
                "{id:#06X} {label}: built the recipe mesh"
            );
            let loaded = &loaded_props[case];
            assert!(loaded.plane.is_none(), "{id:#06X} {label}: plane cleared");
            assert!(loaded.dressing.is_none(), "{id:#06X} {label}: no dressing");
            assert!(loaded.scatter.is_none(), "{id:#06X} {label}: no scatter");
            let loaded_mesh = loaded.mesh.as_ref().expect("applied mesh");
            match want {
                "stunt-gen" => assert_eq!(
                    loaded_mesh,
                    recipe_mesh.as_ref().expect("recipe mesh"),
                    "{id:#06X} {label}: apply_prop_assets built recipe mesh"
                ),
                "generated" => assert_eq!(
                    loaded_mesh,
                    prop.mesh.as_ref().expect("generated mesh"),
                    "{id:#06X} {label}: apply_prop_assets kept fallback mesh"
                ),
                "floor" => assert_eq!(
                    loaded_mesh,
                    &generator_mesh("wireframe").expect("floor wireframe"),
                    "{id:#06X} {label}: apply_prop_assets drew the floor wireframe"
                ),
                _ => {}
            }
        }
    }
}

fn pilot_bounds(mesh: &OpenModelMesh) -> ([f32; 3], [f32; 3]) {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for (tri, _) in &mesh.triangles {
        for p in tri {
            for axis in 0..3 {
                lo[axis] = lo[axis].min(p[axis]);
                hi[axis] = hi[axis].max(p[axis]);
            }
        }
    }
    (lo, hi)
}

/// The `kenney` ids of the one former `class = "building"` row, which predates the guard and
/// stretches its models up to 1.8 times; the default order draws none of them over a model
/// of their own kind, as none has a generator.
const FORMER_CLASS_ROW: [u16; 4] = [0x4010, 0x404B, 0x4066, 0x4087];

#[test]
fn every_id_mapping_stretches_its_model_within_the_guard() {
    let root = crate::test_support::workspace_root();
    let packs = committed_packs();
    let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
    let sorted = |d: [f32; 3]| [d[0].max(d[2]), d[1], d[0].min(d[2])];
    let mut checked = 0;
    for (_, pack) in &packs {
        for row in &pack.asset {
            if row.split {
                continue;
            }
            for id in row.id.into_iter().chain(row.ids.iter().copied()) {
                if FORMER_CLASS_ROW.contains(&id) {
                    continue;
                }
                let Some(prop) = props.iter().find(|p| p.id == id) else {
                    continue;
                };
                let boxed = sorted([0, 1, 2].map(|i| prop.max[i] - prop.min[i]));
                let texture = row
                    .texture
                    .as_ref()
                    .map(|t| root.join("assets/packs").join(t));
                for model in &row.models {
                    let mesh = load_mapped(&root, &pack.composite, model, texture.as_deref());
                    let mut own = sorted(mesh_extent(&mesh));
                    if row.yaw % 2 == 1 {
                        own.swap(0, 2);
                    }
                    let stretch = [0, 1, 2].map(|i| boxed[i] / own[i].max(1e-6));
                    let worst = stretch.iter().copied().fold(0.0f32, f32::max)
                        / stretch.iter().copied().fold(f32::INFINITY, f32::min);
                    assert!(
                        worst <= MAX_STRETCH + 1e-3,
                        "{id:#06x} {model}: stretch ratio {worst}"
                    );
                    checked += 1;
                }
            }
        }
    }
    assert!(checked >= 29, "only {checked} id mappings checked");
}

/// The size of `mesh`'s bounding box.
pub(super) fn mesh_extent(mesh: &OpenModelMesh) -> [f32; 3] {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for corner in mesh.triangles.iter().flat_map(|(t, _)| t.iter()) {
        for ((l, h), v) in lo.iter_mut().zip(hi.iter_mut()).zip(corner) {
            *l = l.min(*v);
            *h = h.max(*v);
        }
    }
    extent(lo, hi)
}

fn tree_recipe_row() -> RecipeRow {
    RecipeRow {
        line: None,
        id: 1,
        recipe: "tree".to_owned(),
        seed: Some(7),
        yaw: 0,
        params: toml::from_str("species = \"round\"\nleaf = \"#69781c\"").expect("tree params"),
    }
}

pub(super) fn recipe_prop(min: [f32; 3], max: [f32; 3], flat: bool) -> PropOpenModel {
    PropOpenModel {
        id: 1,
        min,
        max,
        class: stunt_core::world::PropClass::Other,
        solid: true,
        pass_through: false,
        hide_inside: None,
        flat,
        sprite: false,
        plane: None,
        mesh: None,
        colour: None,
        dressing: None,
        scatter: None,
    }
}

#[test]
fn build_recipe_checks_finite_and_flat_zero_boxes() {
    let row = tree_recipe_row();
    build_recipe(
        &row,
        &recipe_prop([0.0; 3], [4.0, 4.0, 3.0], false),
        200,
        &MODE_13H_PALETTE,
        None,
    )
    .expect("a positive finite box builds");
    build_recipe(
        &row,
        &recipe_prop([0.0; 3], [4.0, 0.0, 3.0], true),
        200,
        &MODE_13H_PALETTE,
        None,
    )
    .expect("a flat prop allows a zero-height box");
    for (min, max, flat) in [
        ([0.0; 3], [4.0, 0.0, 3.0], false),
        ([0.0; 3], [4.0, -1.0, 3.0], true),
        ([0.0; 3], [0.0, 4.0, 3.0], false),
        ([0.0; 3], [4.0, 4.0, 0.0], false),
        ([0.0; 3], [4.0, f32::INFINITY, 3.0], false),
        ([f32::NAN, 0.0, 0.0], [4.0, 4.0, 3.0], false),
    ] {
        assert!(
            build_recipe(
                &row,
                &recipe_prop(min, max, flat),
                200,
                &MODE_13H_PALETTE,
                None,
            )
            .is_err(),
            "{min:?}..{max:?} flat {flat}"
        );
    }
}

/// The recipe post-build pass snaps and recolours ordinary faces, but leaves night-lit
/// faces (palette 213) and their corner colours untouched, keeping the arrays aligned, when
/// built through the loader with an island palette.
#[test]
fn night_lit_recipe_faces_skip_snapping_and_recolouring() {
    let row = RecipeRow {
        line: None,
        id: 1,
        recipe: "test_mixed_night".to_owned(),
        seed: Some(7),
        yaw: 0,
        params: toml::Table::new(),
    };
    let prop = recipe_prop([0.0; 3], [4.0, 4.0, 4.0], false);
    let island = IslandPalette::new(&[(0, 0, 255)]).expect("one anchor palette");
    let site = stunt_gen::Site {
        size: [4.0, 4.0, 4.0],
        seed: 7,
        budget: 200,
    };
    let raw = stunt_gen::build_row(&row.recipe, toml::Value::Table(row.params.clone()), &site)
        .expect("fixture builds");
    assert!(raw.exact_bounds);
    assert_eq!(raw.triangles[0].1, 0);
    assert_eq!(raw.triangles[1].1, 213);
    let snapped =
        build_recipe(&row, &prop, 200, &MODE_13H_PALETTE, Some(&island)).expect("recipe loads");
    assert!(snapped.exact_bounds);
    assert_ne!(snapped.triangles[0].1, 0, "ordinary face snaps");
    assert_ne!(
        snapped.corner_colours[0], raw.corner_colours[0],
        "ordinary face recolours"
    );
    assert_eq!(snapped.triangles[1].1, 213, "night face keeps its index");
    assert_eq!(snapped.corner_colours[1], raw.corner_colours[1]);
    assert_eq!(snapped.corner_normals[1], raw.corner_normals[1]);
    assert_eq!(snapped.corner_colours.len(), snapped.triangles.len());
    assert_eq!(snapped.corner_normals.len(), snapped.triangles.len());
}

fn flat_tri_area([a, b, c]: &[[f32; 3]; 3]) -> f32 {
    let cross = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]);
    cross.abs() * 0.5
}

fn flat_xz_cross(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn flat_covered_point(triangles: &[([[f32; 3]; 3], u8)], p: [f32; 2]) -> bool {
    triangles.iter().any(|(tri, _)| {
        let q = tri.map(|v| [v[0], v[2]]);
        let area = flat_xz_cross(q[0], q[1], q[2]);
        if area.abs() <= 1e-12 {
            return false;
        }
        let sign = if area > 0.0 { 1.0 } else { -1.0 };
        sign * flat_xz_cross(q[0], q[1], p) >= -1e-5
            && sign * flat_xz_cross(q[1], q[2], p) >= -1e-5
            && sign * flat_xz_cross(q[2], q[0], p) >= -1e-5
    })
}

fn flat_xz_overlap(a: &[[f32; 3]; 3], b: &[[f32; 3]; 3]) -> bool {
    let pa = a.map(|v| [v[0], v[2]]);
    let pb = b.map(|v| [v[0], v[2]]);
    for tri in [pa, pb] {
        for k in 0..3 {
            let p = tri[k];
            let q = tri[(k + 1) % 3];
            let axis = [-(q[1] - p[1]), q[0] - p[0]];
            let len = axis[0].hypot(axis[1]);
            if len <= 0.0 {
                continue;
            }
            let project = |t: [[f32; 2]; 3]| {
                t.iter()
                    .map(|v| v[0] * axis[0] + v[1] * axis[1])
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), x| {
                        (lo.min(x), hi.max(x))
                    })
            };
            let (amin, amax) = project(pa);
            let (bmin, bmax) = project(pb);
            let tol = 1e-6 * len;
            if amax <= bmin + tol || bmax <= amin + tol {
                return false;
            }
        }
    }
    true
}

/// The flat `test_flat_canvas` fixture exercises `build_recipe`, the stunt-gen and axis pack
/// gates, `open_model_shape`, and the production ground-plane classifier: a non-square flat
/// `Exact` box at every quarter-turn yaw keeps its authored local footprint inside the
/// yawed local box, paints non-overlapping upward SOD triangles over its painted area,
/// stands a lamp off the ground, and has its surface classified as ground while the lamp
/// stays raised.
#[test]
fn flat_canvas_recipe_places_flat_sod_geometry_and_lamps() {
    let cases = [
        ([4.0, 2.0, 1.0], [12.0, 2.0, 7.0], 0u8),
        ([4.0, 2.0, 1.0], [12.0, 2.0, 7.0], 1u8),
        ([4.0, 2.0, 1.0], [12.0, 2.0, 7.0], 2u8),
        ([4.0, 2.0, 1.0], [12.0, 2.0, 7.0], 3u8),
    ];
    let slop = 1e-3;
    let budget = 200u32;
    for (min, max, yaw) in cases {
        let prop = recipe_prop(min, max, true);
        let (width, height, depth) = (max[0] - min[0], max[1] - min[1], max[2] - min[2]);
        assert!(height.abs() <= 1e-6, "flat prop size[1] is zero");
        assert_ne!(width, depth, "the yawed box is genuinely non-square");
        let floor = min[1];
        let row = RecipeRow {
            line: None,
            id: 1,
            recipe: "test_flat_canvas".to_owned(),
            seed: Some(7),
            yaw,
            params: toml::Table::new(),
        };
        let mesh = build_recipe(&row, &prop, budget, &MODE_13H_PALETTE, None)
            .unwrap_or_else(|err| panic!("yaw {yaw}: {err}"));
        assert!(mesh.exact_bounds, "flat Exact recipe keeps exact bounds");
        assert!(mesh.keep_orientation, "flat recipe keeps orientation");
        assert_eq!(mesh.yaw_quarters, yaw, "row yaw applies");
        assert!(!mesh.triangles.is_empty(), "fixture paints triangles");
        assert_eq!(mesh.corner_colours.len(), mesh.triangles.len());
        assert_eq!(mesh.corner_normals.len(), mesh.triangles.len());
        assert_eq!(mesh.lamps.len(), 1, "fixture stands one lamp");

        let turns = mesh.yaw_quarters % 4;
        let (local_width, local_length) = if turns % 2 == 1 {
            (depth, width)
        } else {
            (width, depth)
        };
        let (mut lo_x, mut hi_x, mut lo_z, mut hi_z) = (
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
        );
        for (tri, _) in &mesh.triangles {
            for p in tri {
                assert!(p[1].abs() <= slop, "local vertex {p:?} lies on y = 0");
                assert!(
                    p[0].abs() <= local_width / 2.0 + slop
                        && p[2].abs() <= local_length / 2.0 + slop,
                    "local vertex {p:?} inside yawed box {local_width} x {local_length}"
                );
                lo_x = lo_x.min(p[0]);
                hi_x = hi_x.max(p[0]);
                lo_z = lo_z.min(p[2]);
                hi_z = hi_z.max(p[2]);
            }
        }
        assert!(
            (lo_x + local_width / 2.0).abs() <= slop
                && (hi_x - local_width / 2.0).abs() <= slop
                && (lo_z + local_length / 2.0).abs() <= slop
                && (hi_z - local_length / 2.0).abs() <= slop,
            "yaw {yaw}: authored local footprint {lo_x}..{hi_x} x {lo_z}..{hi_z} fills \
             {local_width} x {local_length}"
        );
        let area: f32 = mesh
            .triangles
            .iter()
            .map(|(tri, _)| flat_tri_area(tri))
            .sum();
        let expected_area = 0.75 * width * depth;
        assert!(
            (area - expected_area).abs() <= 1e-2,
            "yaw {yaw}: partial coverage keeps the notch blank: {area} vs {expected_area}"
        );
        assert!(
            !flat_covered_point(&mesh.triangles, [local_width / 4.0, local_length / 4.0]),
            "yaw {yaw}: the concave notch stays blank"
        );
        assert!(
            flat_covered_point(&mesh.triangles, [-local_width / 8.0, local_length / 4.0]),
            "yaw {yaw}: overpaint stays on ground already painted"
        );
        for (i, (a, _)) in mesh.triangles.iter().enumerate() {
            for (b, _) in mesh.triangles.iter().skip(i + 1) {
                assert!(
                    !flat_xz_overlap(a, b),
                    "yaw {yaw}: XZ triangles overlap: {a:?} {b:?}"
                );
            }
        }
        let mut colours: Vec<[u8; 3]> = Vec::new();
        for corner in mesh.corner_colours.iter().flatten() {
            if !colours.contains(corner) {
                colours.push(*corner);
            }
        }
        assert!(
            colours.len() >= 2,
            "yaw {yaw}: base and overpaint colours both survive: {colours:?}"
        );

        let placement = axis_gates::exact_placement_error(&prop, &mesh);
        assert!(placement.is_none(), "yaw {yaw}: {placement:?}");
        let failures = stunt_gen_gates::stunt_gen_gate_failures(&prop, budget, &mesh);
        assert!(
            failures.is_empty(),
            "yaw {yaw}: stunt-gen gate failures:\n{}",
            failures.join("\n")
        );
        if yaw == 0 {
            let short = build_recipe(&row, &prop, 18, &MODE_13H_PALETTE, None)
                .expect("a below-floor budget still builds");
            assert!(
                short.triangles.is_empty(),
                "the fixture honors its 19-triangle floor"
            );
            let at_floor = build_recipe(&row, &prop, 19, &MODE_13H_PALETTE, None)
                .expect("a budget at the floor builds");
            assert_eq!(
                at_floor.triangles.len(),
                19,
                "the fixture's floor matches the triangles it draws"
            );
        }

        let surface_triangles = mesh.triangles.len();
        let mut sod_prop = prop.clone();
        sod_prop.mesh = Some(mesh);
        let shape = stunt_core::world::open_model_shape(&sod_prop);
        let surface: Vec<_> = shape
            .vertices
            .iter()
            .filter(|v| v.flags & VERTEX_FLAG_LINE == 0)
            .collect();
        assert!(!surface.is_empty(), "yaw {yaw}: flat surface draws");
        assert_eq!(
            surface.len(),
            surface_triangles * 3,
            "yaw {yaw}: every surface triangle reaches the SOD shape"
        );
        for v in &surface {
            assert!(
                (v.normal[0]).abs() <= 1e-5
                    && (v.normal[1] - 1.0).abs() <= 1e-5
                    && v.normal[2].abs() <= 1e-5,
                "yaw {yaw}: SOD surface normal is upward +Y: {:?}",
                v.normal
            );
            assert!(
                (v.position[1] - floor).abs() <= 1e-5,
                "yaw {yaw}: SOD surface vertex {:?} lies on floor {floor}",
                v.position
            );
        }
        let lamp_vertices: Vec<_> = shape
            .vertices
            .iter()
            .filter(|v| v.flags & VERTEX_FLAG_LINE != 0)
            .collect();
        assert_eq!(
            lamp_vertices.len(),
            4,
            "yaw {yaw}: one lamp draws four line corners"
        );
        for v in &lamp_vertices {
            assert_eq!(v.palette_index, 219, "SOD lamp keeps its palette index");
            assert!(
                (v.position[1] - (floor + stunt_gen::LAMP_HEIGHT_M)).abs() <= 1e-5,
                "yaw {yaw}: SOD lamp vertex {:?} stands at floor + 0.3 m",
                v.position
            );
        }

        let world = fixture_world(shape, prop.id, floor);
        assert_eq!(world.props_placed, 1, "yaw {yaw}: fixture prop is placed");
        let mut ground_triangles = 0usize;
        let mut raised_triangles = 0usize;
        for mesh in world.ir.meshes() {
            let is_ground = mesh.node.name == GROUND_NODE;
            for tri in mesh.indices.as_chunks::<3>().0 {
                let vertices: Vec<_> = tri
                    .iter()
                    .map(|&i| {
                        world
                            .ir
                            .vertices
                            .get(usize::try_from(i).expect("an arena index fits usize"))
                            .expect("an arena index is in range")
                    })
                    .collect();
                if !vertices.iter().all(|v| v.scenery_class == SCENERY_PROP) {
                    continue;
                }
                if is_ground {
                    ground_triangles += 1;
                    for v in &vertices {
                        assert!(
                            v.position[1].abs() <= 1e-5,
                            "yaw {yaw}: ground surface vertex {:?} lies on the ground plane",
                            v.position
                        );
                    }
                } else {
                    raised_triangles += 1;
                    for v in &vertices {
                        assert!(
                            v.flags & VERTEX_FLAG_LINE != 0,
                            "yaw {yaw}: raised prop triangle is the lamp line"
                        );
                        assert!(
                            (v.position[1] - stunt_gen::LAMP_HEIGHT_M).abs() <= 1e-5,
                            "yaw {yaw}: raised lamp vertex {:?} stays off the ground plane",
                            v.position
                        );
                    }
                }
            }
        }
        assert_eq!(
            ground_triangles, surface_triangles,
            "yaw {yaw}: terrain::lies_on_ground_plane classifies every surface triangle as ground"
        );
        assert_eq!(
            raised_triangles, 4,
            "yaw {yaw}: the lamp's four triangles stay off the ground plane"
        );
    }
}

/// The corner hedge 0x3F15 stands its arms on the game's +x and -z sides: halfway along each
/// side, the points 0.06 of the box in from the +x and -z sides are covered and those from the
/// -x and +z sides are not.
#[test]
fn the_corner_hedge_stands_on_its_games_sides() {
    let root = crate::test_support::workspace_root();
    let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
    let prop = props
        .iter()
        .find(|p| p.id == 0x3F15)
        .expect("0x3F15 is a committed prop");
    let mesh = prop.mesh.as_ref().expect("0x3F15 draws a mesh");
    let placed = mesh.fitted(prop.min, prop.max);
    let [x0, _, z0] = prop.min;
    let [x1, _, z1] = prop.max;
    let (inset_x, inset_z) = (0.06 * (x1 - x0), 0.06 * (z1 - z0));
    let (mid_x, mid_z) = (x0.midpoint(x1), z0.midpoint(z1));
    let sides = [
        ("+x", [x1 - inset_x, mid_z], true),
        ("-z", [mid_x, z0 + inset_z], true),
        ("-x", [x0 + inset_x, mid_z], false),
        ("+z", [mid_x, z1 - inset_z], false),
    ];
    for (side, p, covered) in sides {
        assert_eq!(
            flat_covered_point(&placed.triangles, p),
            covered,
            "the {side} side at {p:?}"
        );
    }
}

/// Each winner's origin names its own row: a grouped `ids` row, the pack the order picks, a
/// sharded recipe row, a composite, a generator, a plane and the floor.
#[test]
fn an_origin_names_the_winning_row_and_its_line() {
    let car = "kenney/Car Kit/Models/GLB format/police.glb";
    let cave = "kenney/Nature Kit/Models/GLTF format/cliff_cave_stone.glb";
    // Five lines a row, so the `n`th row's header is on line `5 n + 1`.
    let prop = |id: u16, extra: &str| {
        format!("[[prop]]\nid = {id}\nmin = [-1.0, 0.0, -1.0]\nmax = [1.0, 2.0, 1.0]\n{extra}\n")
    };
    let props = [
        prop(0x0201, "generator = \"hedge\""),
        prop(0x0202, ""),
        prop(0x0203, ""),
        prop(0x0204, ""),
        prop(0x0205, ""),
        prop(0x0206, "plane = \"jet\""),
        prop(0x0207, ""),
    ]
    .concat();
    let planes = std::fs::read_to_string(
        crate::test_support::workspace_root().join("data/open/planes.toml"),
    )
    .expect("planes");
    let first = planes.split("[[plane]]").nth(1).expect("a plane row");
    let planes = format!("# ours\n\n[[plane]]{}", first.replace("0x7F02", "0x0206"));
    let a = format!(
        "[[asset]]\nids = [0x0202, 0x0203]\nmodels = [\"{car}\"]\n\n\
         [[asset]]\nid = 0x0205\nmodels = [\"composite:pair\"]\n\n\
         [[composite]]\nname = \"pair\"\nplacements = [{{ model = \"{cave}\", \
         min = [0.0, 0.0, 0.0], max = [1.0, 1.0, 1.0] }}]\n"
    );
    let b = format!("# b\n[[asset]]\nid = 0x0202\nmodels = [\"{cave}\"]\n");
    let source = mem_source(
        &[
            (
                "open/features.toml",
                "[coast]\ncentre = [0, 0]\nradius = 10\n",
            ),
            ("open/props.toml", &props),
            ("open/planes.toml", &planes),
            ("open/packs/a.toml", &a),
            ("open/packs/b.toml", &b),
            (
                "open/packs/r/pack.toml",
                "[pack]\nkeep_orientation = true\n",
            ),
            (
                "open/packs/r/tree.toml",
                "# one tree\n[[recipe]]\nid = 0x0204\nrecipe = \"tree\"\nparams = { species = \
                 \"round\", leaf = \"#69781c\", bark = \"#839383\", trunk = 0.2, lobes = 4 }\n",
            ),
        ],
        &[
            car,
            cave,
            "kenney/Car Kit/Models/GLB format/Textures/colormap.png",
        ],
    );
    let load = |order: &str| {
        crate::island_features::load_open_models(
            &mem_assets(&source),
            &order.parse().expect("order"),
        )
        .expect("loads")
    };
    let at = |file: &str, line: u32| RowRef {
        file: file.to_owned(),
        line: Some(line),
    };
    let origin = |pack: &str, row: RowRef, via: Option<RowRef>, draws: &str| {
        Some(Origin {
            pack: pack.to_owned(),
            row,
            via,
            draws: draws.to_owned(),
        })
    };
    let models = load("a,b,r,generated");
    for (id, want) in [
        (
            0x0201,
            origin("generated", at("props.toml", 1), None, "hedge"),
        ),
        (0x0202, origin("a", at("packs/a.toml", 1), None, car)),
        (0x0203, origin("a", at("packs/a.toml", 1), None, car)),
        (
            0x0204,
            origin("r", at("packs/r/tree.toml", 2), None, "recipe tree"),
        ),
        (
            0x0205,
            origin(
                "a",
                at("packs/a.toml", 5),
                Some(at("packs/a.toml", 9)),
                "composite:pair",
            ),
        ),
        (
            0x0206,
            origin(
                "generated",
                at("props.toml", 26),
                Some(at("planes.toml", 3)),
                "plane",
            ),
        ),
        (
            0x0207,
            origin("", at("props.toml", 31), None, "wireframe box"),
        ),
    ] {
        assert_eq!(models.origin(id), want, "{id:#06X}");
    }
    assert_eq!(
        load("b,a,r,generated").origin(0x0202),
        origin("b", at("packs/b.toml", 2), None, cave),
        "the origin follows the winner"
    );
}
