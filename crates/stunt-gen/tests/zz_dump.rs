//! Scratch: dumps every pack row's mesh.
#![allow(warnings, clippy::all, clippy::pedantic, clippy::unwrap_used)]
use std::io::Write;
use stunt_gen::recipe::{Site, budget, build_row};
#[test]
fn dump() {
    let out = std::env::var("DUMP").unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/open/");
    let mut far = std::collections::HashMap::new();
    for l in std::fs::read_to_string(format!("{root}far-shapes.csv"))
        .unwrap()
        .lines()
        .skip(1)
    {
        let c: Vec<_> = l.split(',').collect();
        far.insert(c[0].to_owned(), c[3].parse::<u32>().unwrap_or(0));
    }
    let mut shapes = std::collections::HashMap::new();
    for l in std::fs::read_to_string(format!("{root}shapes.csv"))
        .unwrap()
        .lines()
        .skip(1)
    {
        let c: Vec<String> = l.split(',').map(str::to_owned).collect();
        shapes.insert(c[0].clone(), c);
    }
    let mut n = 0;
    let mut bad = 0;
    for f in std::fs::read_dir(format!("{root}packs/stunt-gen")).unwrap() {
        let p = f.unwrap().path();
        if p.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let v: toml::Value = toml::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        for r in v
            .get("recipe")
            .and_then(|r| r.as_array())
            .into_iter()
            .flatten()
        {
            let id = format!("0x{:04X}", r["id"].as_integer().unwrap());
            let Some(c) = shapes.get(&id) else {
                bad += 1;
                continue;
            };
            let g = |i: usize| c[i].parse::<f32>().unwrap();
            let size = [g(5) - g(2), g(6) - g(3), g(7) - g(4)];
            let placed = c[16].parse::<u32>().unwrap_or(0) + far.get(&id).copied().unwrap_or(0);
            let seed = r
                .get("seed")
                .and_then(|s| s.as_integer())
                .unwrap_or(r["id"].as_integer().unwrap()) as u32;
            let site = Site {
                size,
                seed,
                budget: budget(c[15].parse().unwrap_or(0), placed),
            };
            let name = r["recipe"].as_str().unwrap();
            let Ok(m) = build_row(name, r["params"].clone(), &site) else {
                bad += 1;
                continue;
            };
            let mut w = std::io::BufWriter::new(
                std::fs::File::create(format!("{out}/{id}-{name}.txt")).unwrap(),
            );
            for (k, (t, paint)) in m.triangles.iter().enumerate() {
                for (j, p) in t.iter().enumerate() {
                    let c = m.corner_colours.get(k).map(|c| c[j]).unwrap_or_default();
                    let q = m.corner_normals.get(k).map(|c| c[j]).unwrap_or_default();
                    writeln!(
                        w,
                        "{} {} {} {} {} {} {} {} {} {paint}",
                        p[0], p[1], p[2], q[0], q[1], q[2], c[0], c[1], c[2]
                    )
                    .unwrap();
                }
            }
            n += 1;
        }
    }
    println!("{n} rows, {bad} skipped");
}
