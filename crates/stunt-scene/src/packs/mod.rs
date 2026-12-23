//! The ordered shape packs open-model props draw from (ADR 0069): the first pack in a
//! [`PackOrder`] that covers a prop's id draws it, and a prop no pack covers draws a wireframe of
//! its box.
//!
//! A table pack is `packs/<name>.toml` in the open-model folder, of `[[asset]]` and
//! `[[composite]]` rows and `[[recipe]]` rows a built-in [`stunt_gen`] recipe builds
//! ([`crate::prop_assets`]), or a `packs/<name>/` folder of recipe rows, one `<recipe>.toml` per
//! recipe beside a `pack.toml` header (#2782); the built-in [`GENERATED`] pack
//! covers a prop whose row has a `generator`, `plane`, `sprite` or `flat`.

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

/// The packs the open-model folder `assets` names offers: [`GENERATED`], then each table pack's
/// name in name order.
///
/// A table pack is each `packs/<name>.toml`, and each folder pack [`PackOrder::DEFAULT`] names,
/// since a listing does not show folders.
///
/// # Errors
/// Listing or reading the packs folder fails, or a table is named [`GENERATED`], the built-in
/// pack.
pub fn pack_names(assets: &OpenAssets<'_>) -> Result<Vec<String>, LoadError> {
    let mut names = Vec::new();
    for path in assets.list(&assets.open_key(PACKS_DIR))? {
        let file = path.rsplit('/').next().unwrap_or_default();
        if let Some(name) = file.strip_suffix(".toml") {
            if name == GENERATED {
                return Err(LoadError::at(
                    path,
                    LoadError::message(format!("{GENERATED} is the built-in pack")),
                ));
            }
            names.push(name.to_owned());
        }
    }
    for name in PackOrder::DEFAULT {
        if name != GENERATED
            && !names.iter().any(|n| n == name)
            && assets.bytes(&header_key(assets, name))?.is_some()
        {
            names.push(name.to_owned());
        }
    }
    names.sort();
    names.insert(0, GENERATED.to_owned());
    Ok(names)
}

/// The key of folder pack `name`'s `pack.toml`.
fn header_key(assets: &OpenAssets<'_>, name: &str) -> String {
    assets.open_key(&format!("{PACKS_DIR}{name}/pack.toml"))
}

/// Table pack `name` from the open-model folder `assets` names, read and checked:
/// `packs/<name>.toml`, or the folder `packs/<name>/` ([`parse_pack_dir`]); `None` when it has
/// neither.
///
/// # Errors
/// A file is unreadable or invalid, the pack is both a file and a folder, or its folder has
/// `.toml` files but no `pack.toml`.
pub(crate) fn read_pack(
    assets: &OpenAssets<'_>,
    name: &str,
) -> Result<Option<PackFile>, LoadError> {
    let key = assets.open_key(&format!("{PACKS_DIR}{name}.toml"));
    let dir = assets.open_key(&format!("{PACKS_DIR}{name}/"));
    let header = header_key(assets, name);
    let shards: Vec<String> = assets
        .list(&dir)?
        .into_iter()
        .filter(|p| {
            p.rsplit_once('.')
                .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("toml"))
                && !p.eq_ignore_ascii_case(&header)
        })
        .collect();
    match (assets.text(&key)?, assets.text(&header)?) {
        (Some(_), Some(_)) => Err(LoadError::message(format!(
            "{key} and {dir}: a pack is a file or a folder; keep one"
        ))),
        (Some(_), None) if !shards.is_empty() => Err(LoadError::message(format!(
            "{key} and {dir}: a pack is a file or a folder; keep one"
        ))),
        (Some(text), None) => parse_pack(&text)
            .map(Some)
            .map_err(|e| LoadError::at(key, e)),
        (None, Some(text)) => {
            let mut texts = Vec::with_capacity(shards.len());
            for path in shards {
                let shard = assets.required_text(&path)?;
                texts.push((path, shard));
            }
            parse_pack_dir((&header, &text), &texts).map(Some)
        }
        (None, None) if !shards.is_empty() => Err(LoadError::message(format!(
            "{dir} has pack files but no pack.toml"
        ))),
        (None, None) => Ok(None),
    }
}

/// One place a prop's model can come from, as an order lists it.
pub(crate) enum Pack {
    Generated,
    Table { name: String, file: PackFile },
}

/// The packs `order` names, each table read and checked from the open-model folder `assets`
/// names; a strict order's name with no table is an error naming the known packs.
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
        match read_pack(assets, name)? {
            Some(file) => packs.push(Pack::Table {
                name: name.clone(),
                file,
            }),
            None if order.strict => {
                return Err(LoadError::message(format!(
                    "no pack named {name}; the packs are {}",
                    pack_names(assets)?.join(", ")
                )));
            }
            None => {}
        }
    }
    Ok(packs)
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
            hide_inside: None,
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
    }

    /// `tests/test_open_model_audit.py` compares [`PackOrder::DEFAULT`] with the prop sheet's
    /// order, so this is what holds the callers' `default()` to it.
    #[test]
    fn the_default_order_is_the_default_constant() {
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
}
