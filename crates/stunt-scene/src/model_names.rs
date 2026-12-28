//! What to call each open model, for a writer of film scripts (ADR 0084).

use std::collections::BTreeMap;

use stunt_core::world::{PropClass, PropOpenModel};

use crate::LoadError;
use crate::assets::OpenAssets;
use crate::island_features::load_props_sourced;
use crate::packs::read_pack;
use crate::prop_assets::RecipeRow;

/// An open model's id, name and size.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelInfo {
    /// The shape id it stands in for.
    pub id: u16,
    /// What it is, such as `grey tow truck`.
    pub name: String,
    /// Width, height and length in metres.
    pub size: [f32; 3],
}

/// Every open model, sorted by id.
///
/// A name is the first that applies of: the `stunt-gen` recipe row's `paint` followed by its
/// `aircraft`, `kind`, `species` or recipe name; the prop row's class; its file's group;
/// `model`.
///
/// # Errors
/// Unreadable or invalid props or `stunt-gen` pack.
pub fn model_list(assets: &OpenAssets<'_>) -> Result<Vec<ModelInfo>, LoadError> {
    let (props, sources) = load_props_sourced(assets)?;
    let recipes: BTreeMap<u16, String> = read_pack(assets, "stunt-gen")?.map_or_default(|pack| {
        pack.recipe
            .iter()
            .map(|row| (row.id, recipe_name(row)))
            .collect()
    });
    let models: BTreeMap<u16, ModelInfo> = props
        .into_iter()
        .map(|p| {
            let group = sources
                .get(&p.id)
                .and_then(|s| s.row.file.strip_prefix("props/"))
                .and_then(|f| f.strip_suffix(".toml"));
            let name = recipes
                .get(&p.id)
                .map(String::as_str)
                .or_else(|| class_word(&p))
                .or(group)
                .unwrap_or("model")
                .replace('_', " ");
            let size = std::array::from_fn(|i| {
                p.max.get(i).copied().unwrap_or_default()
                    - p.min.get(i).copied().unwrap_or_default()
            });
            (
                p.id,
                ModelInfo {
                    id: p.id,
                    name,
                    size,
                },
            )
        })
        .collect();
    Ok(models.into_values().collect())
}

fn recipe_name(row: &RecipeRow) -> String {
    let text = |key: &str| row.params.get(key).and_then(toml::Value::as_str);
    let what = ["aircraft", "kind", "species"]
        .into_iter()
        .find_map(text)
        .unwrap_or(&row.recipe);
    text("paint").map_or_else(|| what.to_owned(), |paint| format!("{paint} {what}"))
}

/// The prop row's class, `None` for the default `other`, which names nothing.
const fn class_word(p: &PropOpenModel) -> Option<&'static str> {
    Some(match p.class {
        PropClass::Plane => "plane",
        PropClass::Car => "car",
        PropClass::Train => "train",
        PropClass::Boat => "boat",
        PropClass::Building => "building",
        PropClass::Ramp => "ramp",
        PropClass::Person => "person",
        PropClass::Tile => "tile",
        PropClass::Other => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{repo_assets, repo_source};
    use crate::{MemSource, assets::OpenAssets};

    fn assets<'a>(source: &'a dyn crate::AssetSource, open: &'a str) -> OpenAssets<'a> {
        OpenAssets {
            source,
            open: open.into(),
            packs: "assets/packs/".into(),
        }
    }

    #[test]
    fn names_come_from_the_recipe_then_class_then_group() {
        let row = |id: u16| format!("[[prop]]\nid = {id}\nmin = [-1, 0, -2]\nmax = [1, 0.5, 2]\n");
        let props = format!(
            "group = \"ground_roads\"\n{}{}class = \"car\"\n{}{}",
            row(1),
            row(2),
            row(3),
            row(4)
        );
        let pack = "[pack]\n[[recipe]]\nid = 3\nrecipe = \"vehicle\"\n\
                    params = { kind = \"tow_truck\", paint = \"grey\", trim = \"green\" }\n";
        let source: MemSource = [
            ("open/props/ground_roads.toml", props.into_bytes()),
            ("open/packs/stunt-gen.toml", pack.as_bytes().to_vec()),
        ]
        .into_iter()
        .collect();
        let models = model_list(&assets(&source, "open/")).expect("models");
        let names: Vec<(u16, &str)> = models.iter().map(|m| (m.id, m.name.as_str())).collect();
        assert_eq!(
            names,
            [
                (1, "ground roads"),
                (2, "car"),
                (3, "grey tow truck"),
                (4, "ground roads")
            ]
        );
        assert_eq!(models[0].size, [2.0, 0.5, 4.0]);
    }

    #[test]
    fn the_committed_camel_has_its_name() {
        let source = repo_source();
        let models = model_list(&repo_assets(&source)).expect("models");
        let camel = models.iter().find(|m| m.id == 0x7F19).expect("the camel");
        assert_eq!(camel.name, "Sopwith Camel");
    }
}
