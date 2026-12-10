//! Reads the clean-room open-model island from disk: the discovery of `data/open` and the kit,
//! and the disk wrappers around the loaders of [`stunt_scene::island_features`] (issue #2135).

use std::path::{Path, PathBuf};

use stunt_core::world::IslandFeatures;
use stunt_scene::assets::OpenAssets;

pub(crate) use stunt_scene::island_features::*;

/// The committed open model directory: the first `data/open` holding `features.toml` above
/// the working directory or the executable, else `data/open` as given.
pub(crate) fn default_dir() -> PathBuf {
    let relative = Path::new("data/open");
    let starts = [std::env::current_dir().ok(), std::env::current_exe().ok()];
    starts
        .iter()
        .flatten()
        .flat_map(|start| start.ancestors())
        .map(|dir| dir.join(relative))
        .find(|dir| dir.join("features.toml").is_file())
        .unwrap_or_else(|| relative.to_path_buf())
}

/// The playone-dist kit's `PLAYONE.EXE` in the data root (ADR 0067): under
/// `STUNT_DATA_ROOT`, else under the first `<dir>.data` beside a directory above the working
/// directory or the executable (`stunt-reel.data` beside the primary checkout).
pub(crate) fn find_kit_player() -> Option<PathBuf> {
    let in_root = |root: &Path| {
        let kit = root.join("playone-dist");
        ["PLAYONE.EXE", "playone.exe"]
            .into_iter()
            .map(|name| kit.join(name))
            .find(|path| path.is_file())
    };
    if let Some(root) = std::env::var_os("STUNT_DATA_ROOT") {
        return in_root(Path::new(&root));
    }
    let starts = [std::env::current_dir().ok(), std::env::current_exe().ok()];
    starts
        .iter()
        .flatten()
        .flat_map(|start| start.ancestors())
        .find_map(|dir| {
            let mut name = dir.file_name()?.to_os_string();
            name.push(".data");
            in_root(&dir.with_file_name(name))
        })
}

/// Reads `features.toml` and the props ([`load_props`]) from `dir`, applying `planes.toml`'s plane specs when
/// present, and giving props and city grids the pack
/// models `prop_assets.toml` maps them to, read from `assets/packs` two levels above `dir`, their
/// colours and the smoke cels' snapped to the palette `palette.toml` recolours, when present.
pub(crate) fn read_open_models(dir: &Path) -> Result<OpenModels, String> {
    let (source, open) = crate::assets::dir_source(dir);
    load_open_models(&OpenAssets {
        source: &source,
        open,
        packs: "assets/packs/".to_owned(),
    })
}

fn read_text(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Reads [`parse_island_features`] from `path`.
pub(crate) fn read_island_features(path: &Path) -> Result<IslandFeatures, String> {
    parse_island_features(&read_text(path)?).map_err(|e| format!("{}: {e}", path.display()))
}
