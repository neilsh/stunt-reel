//! The yard and film props' round parts stay round-shaded (#3460).

use stunt_gen::{Site, build_row};

/// A row's recipe, `kind`, box and budget, and how many of its triangles shade round.
type Row = (&'static str, &'static str, [f32; 3], u32, usize);

/// A part drawn flat lowers its row's count.
const ROWS: [Row; 17] = [
    ("set_piece", "sluice_box", [0.48, 0.62, 2.28], 200, 0),
    ("set_piece", "sluice_box", [0.48, 0.62, 2.28], 770, 200),
    ("set_piece", "boombox", [0.5, 0.3, 0.2], 660, 176),
    ("set_piece", "coffin", [0.68, 0.30, 1.38], 240, 108),
    ("bin", "dumpster", [0.84, 0.66, 0.66], 420, 84),
    ("set_piece", "spotlight", [0.36, 0.97, 0.40], 2000, 536),
    ("set_piece", "basin", [0.36, 0.41, 0.56], 1460, 740),
    ("set_piece", "haystack", [0.74, 0.87, 0.66], 380, 220),
    ("set_piece", "beams", [1.07, 0.31, 2.44], 880, 256),
    ("set_piece", "beams", [1.07, 0.62, 2.44], 1680, 512),
    ("set_piece", "chest", [0.70, 0.20, 0.33], 720, 144),
    ("set_piece", "lean_to", [1.22, 0.86, 1.84], 1130, 320),
    ("set_piece", "mailbox", [0.08, 0.40, 0.18], 860, 44),
    ("gravestone", "open_grave", [0.61, 0.36, 1.01], 620, 64),
    ("set_piece", "satellite", [3.0, 2.0, 0.62], 2000, 584),
    ("windmill", "turbine", [0.4, 7.3, 1.8], 780, 318),
    ("set_piece", "sluice_box", [0.24, 0.30, 1.12], 820, 200),
];

#[test]
fn every_round_part_shades_round() {
    for (recipe, kind, size, budget, round) in ROWS {
        let params: toml::Value = toml::from_str(&format!("kind = \"{kind}\"")).unwrap();
        let site = Site {
            size,
            seed: 0,
            budget,
        };
        let mesh = build_row(recipe, params, &site).unwrap();
        assert_eq!(mesh.smooth.len(), round, "{recipe} {kind} at {budget}");
    }
}
