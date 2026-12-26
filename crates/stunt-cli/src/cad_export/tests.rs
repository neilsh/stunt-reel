use super::*;
use stunt_core::contracts::SodVertex;
use stunt_core::world::{OpenModelMesh, PropClass, PropOpenModel};

const RED: [u8; 3] = [200, 0, 0];
const BLUE: [u8; 3] = [0, 0, 200];

/// A unit-metre box in millimetres, wound outward, its two top triangles in `top`.
fn cube(colour: [u8; 3], top: [u8; 3]) -> Vec<Triangle> {
    let v = |i: u8| [i & 1, (i >> 1) & 1, (i >> 2) & 1].map(|bit| f32::from(bit) * 1000.0);
    [
        [0, 2, 1],
        [1, 2, 3],
        [4, 5, 6],
        [5, 7, 6],
        [0, 1, 4],
        [1, 5, 4],
        [2, 6, 3],
        [3, 6, 7],
        [0, 4, 2],
        [2, 4, 6],
        [1, 3, 5],
        [3, 7, 5],
    ]
    .iter()
    .enumerate()
    .map(|(i, &f)| Triangle {
        corners: f.map(v),
        colour: if i == 2 || i == 3 { top } else { colour },
        decal: false,
    })
    .collect()
}

fn volume(mesh: &[[[f32; 3]; 3]]) -> f32 {
    mesh.iter()
        .map(|&[a, b, c]| dot(a, facet([[0.0; 3], b, c])) / 6.0)
        .sum()
}

#[test]
fn a_one_colour_solid_passes_through() {
    let meshes = colour_meshes(cube(RED, RED));
    assert_eq!(meshes.len(), 1);
    let mesh = &meshes[&RED];
    assert_eq!(mesh.len(), 12);
    assert!(closed(mesh));
    assert!((volume(mesh) / 1e9 - 1.0).abs() < 1e-4);
}

#[test]
fn each_colour_of_a_two_colour_solid_closes_as_a_plate() {
    let meshes = colour_meshes(cube(RED, BLUE));
    assert_eq!(meshes.len(), 2);
    for mesh in meshes.values() {
        assert!(closed(mesh));
        assert!(volume(mesh) > 0.0);
    }
    // Two faces, their two copies behind, and two triangles on each of four rim edges.
    assert_eq!(meshes[&BLUE].len(), 12);
}

#[test]
fn a_two_sided_quad_becomes_one_plate() {
    let top: Vec<Triangle> = cube(RED, BLUE).into_iter().skip(2).take(2).collect();
    let mut both = top.clone();
    both.extend(top.iter().map(|t| {
        let [a, b, c] = t.corners;
        Triangle {
            corners: [a, c, b],
            ..*t
        }
    }));
    let meshes = colour_meshes(both);
    let mesh = &meshes[&BLUE];
    assert_eq!(mesh.len(), 12);
    assert!(closed(mesh));
    // A square metre, 0.2% of a metre thick.
    assert!((volume(mesh) / 2e6 - 1.0).abs() < 1e-3);
}

#[test]
fn a_marking_lifts_clear_of_its_face() {
    let mut triangles = cube(RED, BLUE);
    for t in triangles.iter_mut().skip(2).take(2) {
        t.decal = true;
    }
    let meshes = colour_meshes(triangles);
    // The marking's underside sits on the face it marks, 0.2% of a metre below its top.
    let heights = meshes[&BLUE].iter().flatten().map(|v| v[2]);
    assert!((heights.clone().fold(f32::INFINITY, f32::min) - 1000.0).abs() < 0.01);
    assert!((heights.fold(0.0, f32::max) - 1002.0).abs() < 0.01);
}

/// An open model's mesh decal comes through as a marking, its face as a part.
#[test]
fn an_open_models_mesh_decal_exports_as_a_marking() {
    let square = |half: f32, colour: u8| {
        let [a, b, c, d] =
            [[-half, -half], [-half, half], [half, half], [half, -half]].map(|[x, z]| [x, 0.0, z]);
        [([a, b, c], colour), ([a, c, d], colour)]
    };
    let prop = PropOpenModel {
        id: 1,
        min: [-1.0, 0.0, -1.0],
        max: [1.0, 0.0, 1.0],
        class: PropClass::Other,
        solid: false,
        pass_through: false,
        hide_inside: None,
        flat: false,
        sprite: false,
        plane: None,
        mesh: Some(OpenModelMesh {
            triangles: [square(1.0, 1), square(0.5, 2)].concat(),
            decals: 2,
            under_decals: vec![0, 1],
            ..OpenModelMesh::default()
        }),
        colour: None,
        dressing: None,
        scatter: None,
    };
    let mut palette = [(0, 0, 0); 256];
    palette[1] = (255, 0, 0);
    palette[2] = (0, 0, 255);
    let marked: Vec<([u8; 3], bool)> = solid_triangles(&open_model_shape(&prop), &palette)
        .iter()
        .map(|t| (t.colour, t.decal))
        .collect();
    assert_eq!(
        marked,
        [
            ([255, 0, 0], false),
            ([255, 0, 0], false),
            ([0, 0, 255], true),
            ([0, 0, 255], true)
        ]
    );
}

#[test]
fn colours_past_the_cap_merge() {
    let mut triangles: Vec<Triangle> = (0..=255u8)
        .map(|shade| Triangle {
            corners: [[0.0; 3]; 3],
            colour: [shade, shade, shade],
            decal: false,
        })
        .collect();
    merge_colours(&mut triangles, 24);
    let distinct: BTreeSet<[u8; 3]> = triangles.iter().map(|t| t.colour).collect();
    assert!((2..=24).contains(&distinct.len()), "{}", distinct.len());
}

#[test]
fn models_stand_on_the_floor_side_by_side() {
    let placed = side_by_side(vec![(1, cube(RED, RED)), (2, cube(RED, RED))]);
    let spans: Vec<_> = placed.iter().map(|(_, t)| bounds(t)).collect();
    assert_eq!(spans[0], ([-1125.0, -500.0, 0.0], [-125.0, 500.0, 1000.0]));
    assert_eq!(spans[1], ([125.0, -500.0, 0.0], [1125.0, 500.0, 1000.0]));
}

#[test]
fn base64_pads() {
    assert_eq!(base64(b""), "");
    assert_eq!(base64(b"f"), "Zg==");
    assert_eq!(base64(b"fo"), "Zm8=");
    assert_eq!(base64(b"foo"), "Zm9v");
    assert_eq!(base64(b"foobar"), "Zm9vYmFy");
}

#[test]
fn utc_formats_a_leap_day() {
    assert_eq!(utc(0), "1970-01-01T00:00:00Z");
    assert_eq!(utc(1_709_210_096), "2024-02-29T12:34:56Z");
}

#[test]
fn an_stl_holds_its_triangle_count() {
    let bytes = stl(&colour_meshes(cube(RED, RED))[&RED]);
    assert_eq!(bytes.len(), 84 + 12 * 50);
    assert_eq!(bytes[80..84], 12u32.to_le_bytes());
}

#[test]
fn the_project_lists_one_part_a_colour() {
    let dir = std::env::temp_dir().join(format!("stunt-cad-export-{}", std::process::id()));
    let project = dir.join("project");
    write_project(&project, &[(0x0351, cube(RED, BLUE))]).expect("written");
    let main = fs::read_to_string(project.join("main.asm.txt")).expect("main");
    assert!(main.contains("use m0_0351_c80000 = part(\"m0_0351_c80000.part\")"));
    assert!(main.contains("fixed(m0_0351_0000c8.base, m0_0351_c80000.base, same_way: true)"));
    let part = fs::read_to_string(project.join("m0_0351_c80000.part.txt")).expect("part");
    assert!(part.contains("color \"#c80000\""));
    assert!(project.join("m0_0351_c80000_mesh.stl.txt").is_file());
    assert!(project.join("design.json").is_file());
    fs::remove_dir_all(dir).expect("removed");
}

/// A stadium hall, a hangar, a road sign, a plane, a breakwater and a jetty tile.
/// The plane is 0x7F06: eight recipe planes, 0x7F11 among them, do not read closed here.
/// 0x7F11's corners fall either side of `key`'s rounding boundary.
#[test]
fn committed_open_models_export_closed_meshes() {
    let dir = crate::test_support::workspace_root().join("data/open");
    let open = read_open_models(&dir, &stunt_scene::PackOrder::default()).expect("data/open loads");
    let palette = open
        .palette
        .as_ref()
        .map_or(MODE_13H_PALETTE, |p| p.apply(&MODE_13H_PALETTE));
    for id in [0x0351, 0x03E7, 0x021C, 0x05C5, 0x3D10, 0x7F06] {
        let prop = open.lookup(id, Role::Actor).expect("a prop");
        let meshes = colour_meshes(solid_triangles(&open_model_shape(&prop), &palette));
        assert!(!meshes.is_empty(), "{id:04X}");
        for (colour, mesh) in meshes {
            assert!(closed(&mesh), "{id:04X} {colour:?}");
        }
    }
}

/// Two faces run the shared edge one way and a third the other: one still needs a wall.
#[test]
fn a_plate_closes_over_an_edge_three_faces_share() {
    let spine = [[0.0, 0.0, 0.0], [1000.0, 0.0, 0.0]];
    let face = |tip: [f32; 3]| [spine[0], spine[1], tip];
    let faces = [
        face([0.0, 1000.0, 0.0]),
        face([0.0, 0.0, 1000.0]),
        [spine[1], spine[0], [0.0, -1000.0, 500.0]],
    ];
    assert!(closed(&plate(&faces, 2.0)));
}

#[test]
fn a_weapon_model_is_refused() {
    let out = std::env::temp_dir().join(format!("cad-export-weapon-{}", std::process::id()));
    // A bomb, a ship's bow section, two gun-pit bunkers, a tank monument, a rocket, a guyed spire, a car
    // with a roof gun, a far missile carrier, two tank hulls, two catapult parts and two combat aircraft.
    for id in [
        "0x3E07", "0x032F", "0x046D", "0x046E", "0x400F", "0x05AB", "0x3E1D", "0x3E13", "0x3E0C",
        "0x3E0D", "0x05F9", "0x3E1E", "0x3E2A", "0x7F02", "0x7F0F",
    ] {
        let args = ["--ids", id, "--out", out.to_str().unwrap()].map(String::from);
        let error = run(args).unwrap_err();
        assert!(error.contains("weapon"), "{id}: {error}");
        assert!(!out.join("project").exists(), "{id}");
    }
}

#[test]
fn only_the_gun_and_ship_families_are_weapon_generators() {
    assert!(is_weapon_generator("prop:gun"));
    assert!(is_weapon_generator("ship:bow"));
    assert!(!is_weapon_generator("prop:gumball"));
    assert!(!is_weapon_generator("scenery:road:diagonal"));
}

/// The armoured vehicles, ordnance and warships `stunt-gen` draws, which no generator names.
#[test]
fn every_weapon_vehicle_is_refused_by_id() {
    let dir = crate::test_support::workspace_root().join("data/open");
    for id in [
        0x05FB, 0x07B9, 0x07BA, 0x07BB, 0x3E02, 0x3E03, 0x3E04, 0x3E05, 0x3E06, 0x3E07, 0x3E08,
        0x3E09, 0x3E0A, 0x3E0B, 0x3E0E, 0x3E0F, 0x3E10, 0x3E11, 0x3E15, 0x3E18, 0x3E19, 0x3E1A,
        0x3E1B, 0x3E1C, 0x3E1F, 0x3E20, 0x3E21, 0x3E22, 0x3E23, 0x3E24, 0x3E25, 0x3E26, 0x3E27,
        0x3E28, 0x3E29, 0x3E2B, 0x3E2C, 0x3E2D, 0x3E2E, 0x3E2F, 0x3E30, 0x3E31, 0x3E32, 0x3E33,
        0x3E34, 0x3E35, 0x3E38, 0x3E39, 0x3E3B, 0x3E3D, 0x3E3F, 0x3E40, 0x3E42, 0x3E43, 0x3E44,
        0x3E48, 0x3E49, 0x3E4A, 0x3E4B, 0x3E4C, 0x3E4D, 0x3E4E, 0x3E50, 0x3E51, 0x3E52, 0x3E53,
        0x3E54, 0x3E55, 0x3E56, 0x416E,
    ] {
        let error = refuse_weapons(&dir, &[id]).unwrap_err();
        assert!(error.contains("weapon"), "0x{id:04X}: {error}");
    }
}

/// A ramp tag is not a colour of its own: the face takes its palette entry's.
#[test]
fn a_paint_ramp_exports_the_palette_colour() {
    let mut shape = SodModelIr::new("RAMP");
    shape.vertices = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
        .map(|position| {
            let mut v = SodVertex {
                position,
                normal: [0.0, 0.0, 1.0],
                palette_index: 7,
                flags: 0,
                scenery_class: 0,
                decal_tie: 0,
                list_rank: 0,
                floor_bias: 0.0,
                true_colour: [0; 4],
                smooth_normal: [0; 4],
            };
            v.set_ramp([16, 47]);
            v
        })
        .to_vec();
    shape.indices = vec![0, 1, 2];
    let mut palette = [(0, 0, 0); 256];
    palette[7] = (1, 2, 3);
    let colours: Vec<[u8; 3]> = solid_triangles(&shape, &palette)
        .iter()
        .map(|t| t.colour)
        .collect();
    assert_eq!(colours, [[1, 2, 3]]);
}
