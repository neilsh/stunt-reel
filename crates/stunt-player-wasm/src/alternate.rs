//! The other version of one picked occurrence's shape, for the `?debug` inspector's swap
//! (#2280). It reads only bytes the page already holds, and fetches nothing.

use stunt_core::contracts::SodModelIr;
use stunt_core::link::shape_chunks;
use stunt_core::scene::{FilmScene, OverrideTarget, ShapeOverride};
use stunt_core::sod::{
    AngleBank, DecodeMode, ShadeLight, SodStopReason, decode_sod_lit, decode_sod_painted,
    decode_sod_sealed,
};
use stunt_core::vfs::{chunk_name, parse_all};
use stunt_core::world::open_model_shape;
use stunt_scene::island_features::{OpenModels, Role};

use crate::film::{Drawn, FilmBytes, GameFiles, PlayerLook};

/// The open models have not been handed over.
const MODELS_LOADING: &str = "The open models are still loading.";
/// Nothing in the open models draws the id.
const NOT_COVERED: &str = "No open model covers this shape.";
/// The page holds no file a game shape could come from.
const NEEDS_FILES: &str = "Needs the film's .ALL or your game folder.";
/// The files held lack the id, or its bytes do not decode.
const NOT_HELD: &str = "Your files do not hold this shape.";
/// The game shape reads the island's anchor points (`OP_TAP`).
const ANCHORED: &str = "This shape is built from the island's anchor points and cannot be swapped.";
/// A version draws sprites.
const SPRITES: &str = "This shape draws screen images and cannot be swapped.";
/// The other version has no triangles.
const EMPTY: &str = "The other version has nothing to draw.";

/// Which version of a shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Version {
    /// The game's own.
    Game,
    /// The open model.
    Open,
}

impl Version {
    /// `game` or `open`, as the inspector's JSON writes it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Game => "game",
            Self::Open => "open",
        }
    }
}

/// Takes `new` as the page's open models `held`, and drops the swap `scene` holds.
///
/// The swap may draw from the old models whether or not the film is then redrawn. Returns
/// whether `scene` held one, so its renderer must drop it too.
pub fn replace_open_models(
    held: &mut Option<OpenModels>,
    new: OpenModels,
    scene: Option<&mut FilmScene>,
) -> bool {
    *held = Some(new);
    let Some(scene) = scene.filter(|s| s.active_override().is_some()) else {
        return false;
    };
    scene.set_override(None);
    true
}

/// The version `film`, as loaded, draws shape `shape` in.
///
/// The game's on its own `.ALL`; on [`Drawn::Open`] the open model, or the game's for a custom
/// shape (one `models` does not name) that the film's `.ALL` holds; and on [`Drawn::Game`] the
/// game's where `game`'s files hold the id.
#[must_use]
pub fn shown(
    film: &FilmBytes,
    game: &GameFiles,
    models: Option<&OpenModels>,
    shape: u16,
) -> Version {
    let open = match film.drawn {
        Drawn::Own => false,
        Drawn::Open => {
            !(models.is_some_and(|models| !models.names(shape)) && archive_holds(film, shape))
        }
        Drawn::Game => in_game_files(game, shape).is_none(),
    };
    if open { Version::Open } else { Version::Game }
}

/// The version of `shape` that `target` does not draw as loaded, for `scene`, which was built
/// from `film` for `look`.
///
/// The game's comes from the film's `.ALL`, else from `game`'s files; the open model from
/// `models`.
///
/// # Errors
/// Why the occurrence cannot be swapped, as the inspector shows it.
pub fn alternate(
    film: &FilmBytes,
    game: &GameFiles,
    models: Option<&OpenModels>,
    scene: &FilmScene,
    look: PlayerLook,
    target: OverrideTarget,
    shape: u16,
) -> Result<ShapeOverride, &'static str> {
    let painted = matches!(target, OverrideTarget::Actor(_)) && look != PlayerLook::Diagnostic;
    let light = scene.relit_shapes().light();
    let sealed = scene.relit_shapes().seals();
    let from_game = game_version(film, game, light, painted, sealed, shape);
    let from_open = open_version(models, scene, target, shape);
    let (ir, stream, current) = match shown(film, game, models, shape) {
        Version::Game => {
            if from_game.as_ref().err() == Some(&ANCHORED) {
                return Err(ANCHORED);
            }
            (from_open?, None, from_game.ok().map(|(ir, _)| ir))
        }
        Version::Open => {
            let (ir, stream) = from_game?;
            (ir, Some(stream), from_open.ok())
        }
    };
    if !ir.sprites.is_empty() || current.is_some_and(|c| !c.sprites.is_empty()) {
        return Err(SPRITES);
    }
    if ir.indices.is_empty() {
        return Err(EMPTY);
    }
    Ok(ShapeOverride {
        target,
        shape,
        ir,
        stream,
    })
}

/// Whether `film`'s own `.ALL` parses and holds shape `shape`.
fn archive_holds(film: &FilmBytes, shape: u16) -> bool {
    film.all
        .as_deref()
        .and_then(|all| parse_all(all).ok())
        .is_some_and(|archive| archive.entries.contains_key(&model_name(shape)))
}

/// The bytes of shape `shape` in `game`'s files.
fn in_game_files(game: &GameFiles, shape: u16) -> Option<Vec<u8>> {
    let regions = game.regions().ok()?;
    let data = *shape_chunks(&regions).ok()?.get(&shape)?;
    (chunk_name(shape, data) == model_name(shape)).then(|| data.to_vec())
}

/// The chunk name of shape `shape`.
fn model_name(shape: u16) -> String {
    format!("MODEL_{shape:04X}.SOD")
}

/// The game's `shape`, lit under `light` and `painted` as the scene decodes it, with its
/// chunk name and stream.
fn game_version(
    film: &FilmBytes,
    game: &GameFiles,
    light: ShadeLight,
    painted: bool,
    sealed: bool,
    shape: u16,
) -> Result<(SodModelIr, (String, Vec<u8>)), &'static str> {
    let name = model_name(shape);
    let archived = film
        .all
        .as_deref()
        .and_then(|all| parse_all(all).ok())
        .and_then(|mut archive| archive.entries.remove(&name))
        .map(|entry| entry.data);
    let data = match archived {
        Some(data) => data,
        None if film.all.is_none() && !game.has_shapes() => return Err(NEEDS_FILES),
        None => in_game_files(game, shape).ok_or(NOT_HELD)?,
    };
    let mode = DecodeMode::Lenient;
    let ir = if painted {
        let decode = if sealed {
            decode_sod_sealed
        } else {
            decode_sod_painted
        };
        decode(&data, &name, None, mode, light, AngleBank::REST)
    } else {
        decode_sod_lit(&data, &name, None, mode, light)
    }
    .map_err(|_| NOT_HELD)?;
    let taps = ir
        .decode()
        .and_then(|record| record.stop.as_ref())
        .is_some_and(|stop| stop.reason == SodStopReason::MissingAnchors);
    if taps {
        return Err(ANCHORED);
    }
    Ok((ir, (name, data)))
}

/// The open model of `shape` as `target` would draw it in `scene`.
fn open_version(
    models: Option<&OpenModels>,
    scene: &FilmScene,
    target: OverrideTarget,
    shape: u16,
) -> Result<SodModelIr, &'static str> {
    let models = models.ok_or(MODELS_LOADING)?;
    let role = match target {
        OverrideTarget::Actor(_) => Role::Actor,
        OverrideTarget::ViewFacing(_) | OverrideTarget::Placement(_) => Role::Scenery,
    };
    let prop = models.lookup(shape, role).ok_or(NOT_COVERED)?;
    Ok(match role {
        Role::Actor => stunt_core::world::grounded_open_shape(&prop, &scene.actor_poses(prop.id)),
        Role::Scenery => open_model_shape(&prop),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use stunt_core::flm::FilmTimeline;
    use stunt_core::island_palette::IslandPalette;
    use stunt_core::vfs::write_all;
    use stunt_core::world::{PropClass, PropOpenModel};
    use stunt_scene::island_features::parse_island_features;

    use super::*;

    const MINIMAL_FLM: &[u8] = include_bytes!("../../../tests/fixtures/synthetic_minimal.flm");
    const MINIMAL_ALL: &[u8] = include_bytes!("../../../tests/fixtures/synthetic_minimal.all");
    const MINIMAL_SOD: &[u8] = include_bytes!("../../../tests/fixtures/synthetic_minimal.sod");
    const TAP_SOD: &[u8] = include_bytes!("../../../tests/fixtures/synthetic_tap.sod");
    /// A shape that returns at once: a header and `OP_RETURN`.
    const BARE_SOD: &[u8] = &[0x0C, 0, 0x64, 0, 0, 0, 1, 0, 0, 0, 0x95, 0x01];
    /// A stock explosion, which the open models draw as a sprite.
    const EXPLOSION: u16 = 0x0105;

    const ACTOR: OverrideTarget = OverrideTarget::Actor(1);

    fn scene() -> FilmScene {
        FilmScene::new(
            FilmTimeline::new(Vec::new(), Vec::new()),
            HashMap::new(),
            None,
        )
    }

    /// Open models that draw each of `ids` as a box.
    fn models(ids: &[u16]) -> OpenModels {
        let prop = |&id| PropOpenModel {
            id,
            min: [-1.0, 0.0, -1.0],
            max: [1.0, 2.0, 1.0],
            class: PropClass::Other,
            solid: false,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            mesh: None,
            dressing: None,
            scatter: None,
            colour: None,
        };
        OpenModels {
            features: parse_island_features("[coast]\ncentre = [0, 0]\nradius = 10\n").unwrap(),
            props: ids.iter().map(prop).collect(),
            shapes: Vec::new(),
            hills: Vec::new(),
            cels: HashMap::new(),
            palette: IslandPalette::new(&[(90, 140, 60), (200, 200, 190)]),
            origins: Vec::new(),
        }
    }

    /// A `RES` file of `index` holding `item`.
    fn res_file(index: u8, item: &[u8]) -> Vec<u8> {
        let le = |offset: usize| u32::try_from(offset).unwrap().to_le_bytes();
        let mut out = vec![b'R', b'S', index, 1];
        out.extend_from_slice(&le(12));
        out.extend_from_slice(&le(12 + item.len()));
        out.extend_from_slice(item);
        out
    }

    /// A game folder whose one shape, id 1, is `sod`.
    fn game(sod: &[u8]) -> GameFiles {
        let mut game = GameFiles::default();
        game.add("SHAPES.RES", res_file(0x00, sod)).unwrap();
        game
    }

    fn film(all: Option<&[u8]>, drawn: Drawn) -> FilmBytes {
        FilmBytes {
            flm: MINIMAL_FLM.to_vec(),
            all: all.map(<[u8]>::to_vec),
            drawn,
        }
    }

    /// Why actor 1's `shape` cannot be swapped on `film`, with `game` and `models`.
    fn refusal(
        film: &FilmBytes,
        game: &GameFiles,
        models: Option<&OpenModels>,
        shape: u16,
    ) -> &'static str {
        alternate(
            film,
            game,
            models,
            &scene(),
            PlayerLook::Classic,
            ACTOR,
            shape,
        )
        .expect_err("refused")
    }

    #[test]
    fn a_film_on_its_own_shapes_swaps_to_the_open_model() {
        let film = film(Some(MINIMAL_ALL), Drawn::Own);
        let game = GameFiles::default();
        assert_eq!(shown(&film, &game, None, 1), Version::Game);
        let to = alternate(
            &film,
            &game,
            Some(&models(&[1])),
            &scene(),
            PlayerLook::Classic,
            ACTOR,
            1,
        )
        .unwrap();
        assert_eq!((to.target, to.shape), (ACTOR, 1));
        assert_eq!(to.ir.name, "OPEN_MODEL_0001");
        assert_eq!(to.stream, None);
    }

    #[test]
    fn a_film_on_the_open_models_swaps_to_the_shape_of_its_archive_or_game_folder() {
        let models = models(&[1]);
        let folder = game(MINIMAL_SOD);
        let none = GameFiles::default();
        for (all, files) in [(Some(MINIMAL_ALL), &none), (None, &folder)] {
            let film = film(all, Drawn::Open);
            assert_eq!(shown(&film, files, None, 1), Version::Open);
            let to = alternate(
                &film,
                files,
                Some(&models),
                &scene(),
                PlayerLook::Modern,
                OverrideTarget::Placement(0),
                1,
            )
            .unwrap();
            assert_eq!(to.ir.name, "MODEL_0001.SOD");
            assert_eq!(
                to.stream,
                Some(("MODEL_0001.SOD".to_owned(), MINIMAL_SOD.to_vec()))
            );
        }
    }

    #[test]
    fn a_custom_shape_of_a_film_on_the_open_models_shows_the_games_and_swaps_to_none() {
        let film = film(Some(MINIMAL_ALL), Drawn::Open);
        let game = GameFiles::default();
        let stock = models(&[1]);
        let others = models(&[2]);
        assert_eq!(shown(&film, &game, Some(&stock), 1), Version::Open);
        assert_eq!(shown(&film, &game, Some(&others), 1), Version::Game);
        assert_eq!(shown(&film, &game, Some(&others), 3), Version::Open);
        assert_eq!(refusal(&film, &game, Some(&others), 1), NOT_COVERED);
    }

    #[test]
    fn a_film_on_the_game_folder_shows_the_game_shape_only_where_the_folder_holds_it() {
        let film = film(None, Drawn::Game);
        let folder = game(MINIMAL_SOD);
        assert_eq!(shown(&film, &folder, None, 1), Version::Game);
        assert_eq!(shown(&film, &folder, None, 2), Version::Open);
        let models = models(&[1, 2]);
        assert_eq!(refusal(&film, &folder, Some(&models), 2), NOT_HELD);
    }

    /// A film on the game's shapes is not redrawn for a new pack order, so the swap goes here.
    #[test]
    fn new_open_models_drop_the_swap() {
        let film = film(Some(MINIMAL_ALL), Drawn::Own);
        let game = GameFiles::default();
        let mut held = Some(models(&[1]));
        let mut scene = scene();
        let to = alternate(
            &film,
            &game,
            held.as_ref(),
            &scene,
            PlayerLook::Classic,
            ACTOR,
            1,
        )
        .unwrap();
        scene.set_override(Some(to));
        assert!(scene.active_override().is_some(), "the swap is drawn");
        assert!(replace_open_models(
            &mut held,
            models(&[2]),
            Some(&mut scene)
        ));
        assert_eq!(scene.active_override(), None);
        assert!(held.as_ref().unwrap().lookup(2, Role::Actor).is_some());
        assert!(!replace_open_models(
            &mut held,
            models(&[1]),
            Some(&mut scene)
        ));
        assert!(!replace_open_models(&mut held, models(&[1]), None));
    }

    #[test]
    fn a_swap_is_refused_with_its_reason() {
        let none = GameFiles::default();
        let own = film(Some(MINIMAL_ALL), Drawn::Own);
        let open = film(Some(MINIMAL_ALL), Drawn::Open);
        let script = film(None, Drawn::Open);
        let models = models(&[1, 2, EXPLOSION]);
        let some = Some(&models);
        assert_eq!(refusal(&own, &none, None, 1), MODELS_LOADING);
        assert_eq!(refusal(&own, &none, some, 3), NOT_COVERED);
        assert_eq!(refusal(&script, &none, some, 1), NEEDS_FILES);
        assert_eq!(refusal(&open, &none, some, 2), NOT_HELD);
        assert_eq!(refusal(&script, &game(&[0x0C, 0]), some, 1), NOT_HELD);
        assert_eq!(refusal(&script, &game(BARE_SOD), some, 1), EMPTY);
    }

    #[test]
    fn a_shape_of_anchor_points_or_screen_images_is_refused_either_way() {
        let none = GameFiles::default();
        let models = models(&[1, EXPLOSION]);
        let tap = write_all(&[(1, TAP_SOD)]).unwrap();
        let blast = write_all(&[(EXPLOSION, MINIMAL_SOD)]).unwrap();
        for drawn in [Drawn::Own, Drawn::Open] {
            let some = Some(&models);
            assert_eq!(refusal(&film(Some(&tap), drawn), &none, some, 1), ANCHORED);
            assert_eq!(
                refusal(&film(Some(&blast), drawn), &none, some, EXPLOSION),
                SPRITES
            );
        }
    }
}
