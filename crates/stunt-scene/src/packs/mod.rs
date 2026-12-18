//! The ordered shape packs open-model props draw from (ADR 0069): the first pack in a
//! [`PackOrder`] that covers a prop's id draws it, and a prop no pack covers draws a wireframe of
//! its box.
//!
//! A table pack is `packs/<name>.toml` in the open-model folder, of `[[asset]]` and
//! `[[composite]]` rows and `[[recipe]]` rows a built-in [`stunt_gen`] recipe builds
//! ([`crate::prop_assets`]).
//! A table pack may instead be a folder `packs/<name>/`: its `pack.toml` holds the `[pack]`
//! header and no rows, and each `<recipe>.toml` beside it holds only `[[recipe]]` rows.
//! The built-in [`GENERATED`] pack covers a prop whose row has a
//! `generator`, `plane`, `sprite` or `flat`.

use std::fmt;
use std::str::FromStr;

use stunt_core::world::PropOpenModel;

use crate::LoadError;
use crate::assets::OpenAssets;
use crate::prop_assets::{AssetRow, PackFile, RecipeRow, parse_pack, parse_pack_dir};

/// The built-in pack: a prop's own generator mesh, plane model, sprite or flat quad.
pub const GENERATED: &str = "generated";

/// The folder of table packs in the open-model folder.
const PACKS_DIR: &str = "packs/";

/// A folder pack's header file, beside its `<recipe>.toml` row files.
const PACK_HEADER: &str = "pack.toml";

/// Why a [`PackOrder`] could not be parsed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PackOrderError {
    /// The list, or a name in it, is empty.
    #[error("pack order {text:?} has an empty name")]
    EmptyName {
        /// The list as given.
        text: String,
    },
    /// A name is not lower-case letters, digits, `-` or `_`.
    #[error("pack name {name:?} is not lower-case letters, digits, - or _")]
    InvalidName {
        /// The name as given.
        name: String,
    },
    /// A name is given twice.
    #[error("pack {name} is named twice")]
    Duplicate {
        /// The repeated name.
        name: String,
    },
}

/// The order a prop's packs are tried in, first wins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackOrder {
    names: Vec<String>,
    /// Whether a name with no table is an error (from [`FromStr`]) or skipped ([`Self::default`]).
    strict: bool,
}

impl PackOrder {
    /// The default order's pack names.
    pub const DEFAULT: [&str; 6] = [
        "stunt-gen",
        "sand3d",
        "people",
        "picks",
        GENERATED,
        "kenney",
    ];

    /// The pack names, first wins.
    #[must_use]
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// This order without the pack `name`, which then draws nothing; the same order when it
    /// names no such pack.
    #[must_use]
    pub fn without(&self, name: &str) -> Self {
        Self {
            names: self.names.iter().filter(|n| *n != name).cloned().collect(),
            strict: self.strict,
        }
    }
}

impl FromStr for PackOrder {
    type Err = PackOrderError;

    /// An order from comma-separated pack names, such as `picks,generated,kenney`; each name
    /// must later have a table or be [`GENERATED`].
    ///
    /// # Errors
    /// An empty list or name, a name given twice, or one outside `[a-z0-9_-]`.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut names: Vec<String> = Vec::new();
        for name in text.split(',').map(str::trim) {
            if name.is_empty() {
                return Err(PackOrderError::EmptyName {
                    text: text.to_owned(),
                });
            }
            if !name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
            {
                return Err(PackOrderError::InvalidName {
                    name: name.to_owned(),
                });
            }
            if names.iter().any(|n| n == name) {
                return Err(PackOrderError::Duplicate {
                    name: name.to_owned(),
                });
            }
            names.push(name.to_owned());
        }
        Ok(Self {
            names,
            strict: true,
        })
    }
}

impl fmt::Display for PackOrder {
    /// The comma-separated names [`FromStr`] reads.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, name) in self.names.iter().enumerate() {
            if i > 0 {
                f.write_str(",")?;
            }
            f.write_str(name)?;
        }
        Ok(())
    }
}

impl Default for PackOrder {
    /// [`Self::DEFAULT`]; a default pack the open-model folder has no table for draws nothing.
    fn default() -> Self {
        Self {
            names: Self::DEFAULT.map(str::to_owned).to_vec(),
            strict: false,
        }
    }
}

/// The packs the open-model folder `assets` names offers: [`GENERATED`], then in name order each
/// `packs/<name>.toml` table and each [`PackOrder::DEFAULT`] name with a `packs/<name>/pack.toml`
/// folder.
///
/// A source lists files, not folders, so a folder pack under another name is not listed, though an
/// order naming it reads it.
///
/// # Errors
/// Listing the packs folder fails, or a table is named [`GENERATED`], the built-in pack.
pub fn pack_names(assets: &OpenAssets<'_>) -> Result<Vec<String>, LoadError> {
    let mut tables: Vec<String> = Vec::new();
    for path in assets.list(&assets.open_key(PACKS_DIR))? {
        let file = path.rsplit('/').next().unwrap_or_default();
        if let Some(name) = file.strip_suffix(".toml") {
            if name == GENERATED {
                return Err(LoadError::at(
                    path,
                    LoadError::message(format!("{GENERATED} is the built-in pack")),
                ));
            }
            tables.push(name.to_owned());
        }
    }
    for name in PackOrder::DEFAULT {
        if name == GENERATED || tables.iter().any(|t| t == name) {
            continue;
        }
        let key = assets.open_key(&format!("{PACKS_DIR}{name}/{PACK_HEADER}"));
        if assets.bytes(&key)?.is_some() {
            tables.push(name.to_owned());
        }
    }
    tables.sort();
    let mut names = vec![GENERATED.to_owned()];
    names.extend(tables);
    Ok(names)
}

/// One place a prop's model can come from, as an order lists it.
pub(crate) enum Pack {
    Generated,
    Table { name: String, file: PackFile },
}

/// The packs `order` names, each table read and checked from the open-model folder `assets`
/// names; a strict order's name with no table is an error naming the known packs; a name with
/// both a file and a folder is an error.
pub(crate) fn read_packs(
    assets: &OpenAssets<'_>,
    order: &PackOrder,
) -> Result<Vec<Pack>, LoadError> {
    let mut packs = Vec::new();
    for name in order.names() {
        if name == GENERATED {
            packs.push(Pack::Generated);
            continue;
        }
        let key = assets.open_key(&format!("{PACKS_DIR}{name}.toml"));
        let dir = assets.open_key(&format!("{PACKS_DIR}{name}/"));
        let listed = assets.list(&dir)?;
        let file = match (assets.text(&key)?, listed.is_empty()) {
            (Some(_), false) => {
                return Err(LoadError::message(format!(
                    "{}: both {name}.toml and {name}/; keep one",
                    assets.open_key(PACKS_DIR)
                )));
            }
            (Some(text), true) => parse_pack(&text).map_err(|e| LoadError::at(key.clone(), e))?,
            (None, false) => read_pack_dir(assets, &dir, &listed)?,
            (None, true) if order.strict => {
                return Err(LoadError::message(format!(
                    "no pack named {name}; the packs are {}",
                    pack_names(assets)?.join(", ")
                )));
            }
            (None, true) => continue,
        };
        packs.push(Pack::Table {
            name: name.clone(),
            file,
        });
    }
    Ok(packs)
}

/// Reads a folder pack under `dir`: its `pack.toml` header and each other `.toml` file `listed`.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "pack file names are our own lower-case `<recipe>.toml` keys, and `parse_pack_dir` strips the suffix the same way"
)]
fn read_pack_dir(
    assets: &OpenAssets<'_>,
    dir: &str,
    listed: &[String],
) -> Result<PackFile, LoadError> {
    let header_key = format!("{dir}{PACK_HEADER}");
    let header = assets.required_text(&header_key)?;
    let mut files = Vec::new();
    for path in listed {
        let name = path.rsplit('/').next().unwrap_or(path.as_str());
        if name == PACK_HEADER || !name.ends_with(".toml") {
            continue;
        }
        files.push((path.clone(), assets.required_text(path)?));
    }
    parse_pack_dir(&header_key, &header, &files)
}

/// What draws a prop: the pack that resolves it, or the wireframe floor.
pub(crate) enum Resolved<'a> {
    Generated,
    Table {
        name: &'a str,
        file: &'a PackFile,
        row: &'a AssetRow,
    },
    Recipe {
        name: &'a str,
        file: &'a PackFile,
        row: &'a RecipeRow,
    },
    Floor,
}

/// Whether [`GENERATED`] covers `p`, as [`crate::island_features::load_props`] built it.
pub(crate) const fn generated_covers(p: &PropOpenModel) -> bool {
    p.mesh.is_some() || p.plane.is_some() || p.sprite || p.flat
}

/// The first of `packs` covering `p`, else [`Resolved::Floor`].
pub(crate) fn resolve<'a>(packs: &'a [Pack], p: &PropOpenModel) -> Resolved<'a> {
    for pack in packs {
        match pack {
            Pack::Generated if generated_covers(p) => return Resolved::Generated,
            Pack::Generated => {}
            Pack::Table { name, file } => {
                if let Some(row) = file.asset.iter().find(|r| r.maps(p.id)) {
                    return Resolved::Table { name, file, row };
                }
                if let Some(row) = file.recipe.iter().find(|r| r.id == p.id) {
                    return Resolved::Recipe { name, file, row };
                }
            }
        }
    }
    Resolved::Floor
}

#[cfg(test)]
pub(crate) mod axis_gates;
#[cfg(test)]
mod sand3d_gates;
#[cfg(test)]
pub(crate) mod stunt_gen_gates;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MemSource;
    use stunt_core::world::{OpenModelMesh, PropClass, generator_mesh};

    fn prop(id: u16, generator: bool) -> PropOpenModel {
        PropOpenModel {
            id,
            min: [0.0; 3],
            max: [1.0; 3],
            class: PropClass::Other,
            solid: true,
            pass_through: false,
            flat: false,
            sprite: false,
            plane: None,
            mesh: generator.then(OpenModelMesh::default),
            colour: None,
            dressing: None,
            scatter: None,
        }
    }

    fn table(name: &str, ids: &[u16]) -> Pack {
        use std::fmt::Write as _;
        let mut rows = String::new();
        for id in ids {
            writeln!(rows, "[[asset]]\nid = {id}\nmodels = [\"{name}.glb\"]")
                .expect("writing to a String cannot fail");
        }
        Pack::Table {
            name: name.to_owned(),
            file: parse_pack(&rows).expect("table parses"),
        }
    }

    fn winner(packs: &[Pack], p: &PropOpenModel) -> String {
        match resolve(packs, p) {
            Resolved::Generated => GENERATED.to_owned(),
            Resolved::Table { name, .. } | Resolved::Recipe { name, .. } => name.to_owned(),
            Resolved::Floor => "floor".to_owned(),
        }
    }

    /// Every order of `a` (covering 1 and 2), `generated` (covering 1 and 3) and `b` (covering
    /// 1, 2 and 4): each prop draws from the first of them covering it, 5 from none.
    #[test]
    fn the_first_pack_covering_an_id_draws_it() {
        let covers = |name: &str, id: u16| match name {
            "a" => [1, 2].contains(&id),
            GENERATED => [1, 3].contains(&id),
            _ => [1, 2, 4].contains(&id),
        };
        let orders = [
            ["a", GENERATED, "b"],
            ["a", "b", GENERATED],
            [GENERATED, "a", "b"],
            [GENERATED, "b", "a"],
            ["b", "a", GENERATED],
            ["b", GENERATED, "a"],
        ];
        for order in orders {
            let packs: Vec<Pack> = order
                .iter()
                .map(|&name| match name {
                    "a" => table("a", &[1, 2]),
                    "b" => table("b", &[1, 2, 4]),
                    _ => Pack::Generated,
                })
                .collect();
            for id in 1..=5 {
                let want = order
                    .iter()
                    .find(|&&name| covers(name, id))
                    .map_or("floor", |name| name);
                let got = winner(&packs, &prop(id, [1, 3].contains(&id)));
                assert_eq!(got, want, "{order:?} id {id}");
            }
        }
    }

    #[test]
    fn generated_covers_a_generator_plane_sprite_or_flat_row() {
        let packs = [Pack::Generated];
        let mut p = prop(1, false);
        assert_eq!(winner(&packs, &p), "floor");
        p.sprite = true;
        assert_eq!(winner(&packs, &p), GENERATED);
        p.sprite = false;
        p.flat = true;
        assert_eq!(winner(&packs, &p), GENERATED);
        p.flat = false;
        p.plane = Some(stunt_core::world::PlaneKind::Jet.spec());
        assert_eq!(winner(&packs, &p), GENERATED);
        assert!(generator_mesh("wireframe").is_some());
    }

    #[test]
    fn an_order_parses_and_rejects_empty_repeated_and_odd_names() {
        let order = "picks, generated,kenney"
            .parse::<PackOrder>()
            .expect("parses");
        assert_eq!(order.names(), ["picks", GENERATED, "kenney"]);
        assert_eq!(order.to_string(), "picks,generated,kenney");
        assert_eq!(
            order.to_string().parse::<PackOrder>().expect("round-trips"),
            order
        );
        assert_eq!(
            "".parse::<PackOrder>(),
            Err(PackOrderError::EmptyName {
                text: String::new()
            })
        );
        assert_eq!(
            "a,,b".parse::<PackOrder>(),
            Err(PackOrderError::EmptyName {
                text: "a,,b".to_owned()
            })
        );
        assert_eq!(
            "a,a".parse::<PackOrder>(),
            Err(PackOrderError::Duplicate {
                name: "a".to_owned()
            })
        );
        for bad in ["A", "a b", "a/b"] {
            assert_eq!(
                bad.parse::<PackOrder>(),
                Err(PackOrderError::InvalidName {
                    name: bad.to_owned()
                }),
                "{bad:?}"
            );
        }
        assert_eq!(PackOrder::default().names(), PackOrder::DEFAULT);
    }

    #[test]
    fn an_order_without_a_pack_keeps_the_rest_in_order() {
        let order: PackOrder = "people,picks,generated".parse().expect("parses");
        assert_eq!(order.without("picks").names(), ["people", GENERATED]);
        assert_eq!(order.without("absent"), order);
        let lenient = PackOrder::default().without("people");
        assert!(!lenient.strict && !lenient.names().iter().any(|n| n == "people"));
    }

    #[test]
    fn an_unknown_pack_is_an_error_naming_the_known_packs() {
        let source: MemSource = std::iter::once((
            "o/packs/picks.toml".to_owned(),
            b"[[asset]]\nid = 1\nmodels = [\"a.glb\"]\n".to_vec(),
        ))
        .collect();
        let assets = OpenAssets {
            source: &source,
            open: "o/".into(),
            packs: "p/".into(),
        };
        let order = "picks,sand3d".parse().expect("parses");
        let Err(error) = read_packs(&assets, &order) else {
            panic!("sand3d has no table");
        };
        assert!(error.to_string().contains("sand3d"), "{error}");
        assert!(error.to_string().contains("generated, picks"), "{error}");
        let lenient = read_packs(&assets, &PackOrder::default())
            .expect("the default skips sand3d and kenney");
        assert_eq!(lenient.len(), 2, "picks and generated");
        assert_eq!(pack_names(&assets).expect("lists"), ["generated", "picks"]);
    }

    fn mem(files: &[(&str, &str)]) -> MemSource {
        files
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.as_bytes().to_vec()))
            .collect()
    }

    fn mem_assets(source: &MemSource) -> OpenAssets<'_> {
        OpenAssets {
            source,
            open: "o/".into(),
            packs: "p/".into(),
        }
    }

    fn tree_row(id: u16) -> String {
        format!(
            "[[recipe]]\nid = {id}\nrecipe = \"tree\"\nparams = {{ species = \"round\", leaf = \"#647718\" }}\n"
        )
    }

    fn bin_row(id: u16) -> String {
        format!(
            "[[recipe]]\nid = {id}\nrecipe = \"bin\"\nparams = {{ kind = \"trash_can\", front = \"n\" }}\n"
        )
    }

    #[test]
    fn a_folder_pack_reads_its_header_then_each_row_file() {
        let header = "[pack]\nkeep_orientation = true\n";
        let tree = format!("{}{}", tree_row(1), tree_row(3));
        let bin = bin_row(2);
        let source = mem(&[
            ("o/packs/sg/pack.toml", header),
            ("o/packs/sg/tree.toml", &tree),
            ("o/packs/sg/bin.toml", &bin),
        ]);
        let assets = mem_assets(&source);
        let order = "sg".parse().expect("parses");
        let packs = read_packs(&assets, &order).expect("reads");
        let [Pack::Table { name, file }] = packs.as_slice() else {
            panic!("one table pack");
        };
        assert_eq!(name, "sg");
        assert!(file.pack.keep_orientation);
        assert!(file.sharded);
        let mut ids: Vec<u16> = file.recipe.iter().map(|r| r.id).collect();
        ids.sort_unstable();
        assert_eq!(ids, [1, 2, 3]);
    }

    #[test]
    fn a_folder_pack_rejects_misplaced_rows() {
        let header = "[pack]\nkeep_orientation = true\n";
        let tree1 = tree_row(1);
        let cases: Vec<(Vec<(&str, String)>, &str)> = vec![
            (
                vec![
                    ("o/packs/sg.toml", String::new()),
                    ("o/packs/sg/pack.toml", header.to_owned()),
                ],
                "both sg.toml and sg/",
            ),
            (
                vec![
                    ("o/packs/sg/pack.toml", header.to_owned()),
                    ("o/packs/sg/bin.toml", tree1.clone()),
                ],
                "recipe must be \"bin\"",
            ),
            (
                vec![
                    ("o/packs/sg/pack.toml", header.to_owned()),
                    (
                        "o/packs/sg/tree.toml",
                        format!("{}{}", tree_row(3), tree_row(1)),
                    ),
                ],
                "ids out of order",
            ),
            (
                vec![
                    ("o/packs/sg/pack.toml", header.to_owned()),
                    ("o/packs/sg/bin.toml", bin_row(1)),
                    ("o/packs/sg/tree.toml", tree1.clone()),
                ],
                "is in both",
            ),
            (
                vec![
                    (
                        "o/packs/sg/pack.toml",
                        format!("[pack]\nkeep_orientation = true\n\n{tree1}"),
                    ),
                    ("o/packs/sg/tree.toml", tree1.clone()),
                ],
                "pack.toml holds only",
            ),
            (
                vec![
                    ("o/packs/sg/pack.toml", header.to_owned()),
                    ("o/packs/sg/tree.toml", format!("[pack]\n\n{tree1}")),
                ],
                "sg/tree.toml",
            ),
            (vec![("o/packs/sg/tree.toml", tree1)], "pack.toml"),
        ];
        for (files, want) in cases {
            let source: MemSource = files
                .iter()
                .map(|(k, v)| ((*k).to_owned(), v.as_bytes().to_vec()))
                .collect();
            let assets = mem_assets(&source);
            let order = "sg".parse().expect("parses");
            let Err(error) = read_packs(&assets, &order) else {
                panic!("{files:?} must be rejected");
            };
            assert!(error.to_string().contains(want), "{error} lacks {want:?}");
        }
    }

    #[test]
    fn pack_names_lists_a_default_folder_pack() {
        let source = mem(&[
            ("o/packs/picks.toml", ""),
            ("o/packs/stunt-gen/pack.toml", "[pack]\n"),
            ("o/packs/zz/pack.toml", "[pack]\n"),
        ]);
        let assets = mem_assets(&source);
        assert_eq!(
            pack_names(&assets).expect("lists"),
            ["generated", "picks", "stunt-gen"]
        );
    }
}
