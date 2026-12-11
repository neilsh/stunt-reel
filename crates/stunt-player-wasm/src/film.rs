//! Looks, the kit, and a film's scene built from bytes.

use stunt_core::contracts::palette::MODE_13H_PALETTE;
use stunt_core::credits::{ClipRect, CreditLines, draw_credits};
use stunt_core::flm::FilmTimeline;
use stunt_core::font::PFont;
use stunt_core::island::PlayerIsland;
use stunt_core::island_palette::IslandPalette;
use stunt_core::scene::{FilmScene, SceneInputs, SceneReport, ShapeSource};
use stunt_core::world::SceneryTree;
use stunt_render::{Explosions, Look, ModernEffects, RenderOptions, Smoke};
use stunt_scene::assemble::{
    AssemblyLog, Island, NamedBytes, SceneFiles, ShapeFiles, assemble, parse_film,
};
use stunt_scene::island_features::OpenModels;
use stunt_scene::{AssetSource as _, MemSource};

/// How many times `PLAYONE`'s scenery detail the modern look draws, as `stuntreel --look modern`.
pub const MODERN_SCENERY_DETAIL: u8 = 32;

/// The kit's island and font, read once from the kit zip.
#[derive(Debug)]
pub struct Kit {
    source: MemSource,
    island: PlayerIsland,
    font: PFont,
}

/// Why the kit or a film could not be loaded.
#[derive(Debug, thiserror::Error)]
pub enum PlayerError {
    /// The kit zip, or a file in it, could not be read.
    #[error("kit: {0}")]
    Kit(String),
    /// The film or its shapes could not be read.
    #[error("film: {0}")]
    Film(String),
    /// The film draws on open models, which the page has not handed over yet.
    #[error("the open models are still loading")]
    NoOpenModels,
}

/// A loaded film's bytes and which shapes it draws.
#[derive(Debug, Clone)]
pub struct FilmBytes {
    /// The `.FLM` script.
    pub flm: Vec<u8>,
    /// Its own `.ALL` archive, when it came with one.
    pub all: Option<Vec<u8>>,
    /// Whether it draws on the open models rather than its own archive; always so without one.
    pub open: bool,
}

impl FilmBytes {
    /// A film with its archive `all`, drawn on the open models when `open`.
    #[must_use]
    pub fn with_archive(flm: Vec<u8>, all: Vec<u8>, open: bool) -> Self {
        Self {
            flm,
            all: Some(all),
            open,
        }
    }

    /// A script without an archive, which draws on the open models.
    #[must_use]
    pub fn script(flm: Vec<u8>) -> Self {
        Self {
            flm,
            all: None,
            open: true,
        }
    }

    /// The shapes it draws: its archive, or `models`.
    ///
    /// # Errors
    /// [`PlayerError::NoOpenModels`] when it draws on open models and `models` is `None`.
    pub fn shapes<'a>(
        &'a self,
        models: Option<&'a OpenModels>,
    ) -> Result<FilmShapes<'a>, PlayerError> {
        match (&self.all, self.open) {
            (Some(all), false) => Ok(FilmShapes::Archive(all)),
            _ => models
                .map(FilmShapes::Open)
                .ok_or(PlayerError::NoOpenModels),
        }
    }
}

fn kit_error(error: impl std::fmt::Display) -> PlayerError {
    PlayerError::Kit(error.to_string())
}

impl Kit {
    /// Reads `PLAYONE.EXE`'s island and `PFONT.BIN` from the kit zip `bytes`.
    ///
    /// # Errors
    /// [`PlayerError::Kit`] when the zip is unreadable or lacks either file.
    pub fn from_zip(bytes: &[u8]) -> Result<Self, PlayerError> {
        let source = MemSource::from_zip(bytes).map_err(kit_error)?;
        let need = |key: &str| {
            source
                .read(key)
                .map_err(kit_error)?
                .map(std::borrow::Cow::into_owned)
                .ok_or_else(|| PlayerError::Kit(format!("no {key} in the kit")))
        };
        let island = PlayerIsland::from_exe(&need("PLAYONE.EXE")?).map_err(kit_error)?;
        let font = PFont::parse(&need("PFONT.BIN")?).map_err(kit_error)?;
        Ok(Self {
            source,
            island,
            font,
        })
    }

    /// The kit film `name` (such as `CTRY`): its `.FLM` and `.ALL` bytes from `VAULT/`.
    ///
    /// # Errors
    /// [`PlayerError::Kit`] when the kit holds no such film.
    pub fn film(&self, name: &str) -> Result<(Vec<u8>, Vec<u8>), PlayerError> {
        let read = |ext: &str| {
            let key = format!("VAULT/{name}.{ext}");
            self.source
                .read(&key)
                .map_err(kit_error)?
                .map(std::borrow::Cow::into_owned)
                .ok_or_else(|| PlayerError::Kit(format!("no {key} in the kit")))
        };
        Ok((read("FLM")?, read("ALL")?))
    }

    /// The scene of the film `flm` on the kit island, its shapes from `shapes`, built for
    /// `look`: painted actors for the classic look, the modern look's scenery detail and effect
    /// assets, and the font the diagnostic labels draw with.
    ///
    /// # Errors
    /// [`PlayerError::Film`] when the film or its archive is unreadable.
    pub fn scene(
        &self,
        flm: &[u8],
        shapes: FilmShapes<'_>,
        look: PlayerLook,
    ) -> Result<FilmScene, PlayerError> {
        let film_error = |error: &dyn std::fmt::Display| PlayerError::Film(error.to_string());
        let scene = match shapes {
            FilmShapes::Archive(all) => {
                let timeline = FilmTimeline::from_bytes(flm).map_err(|e| film_error(&e))?;
                let inputs = SceneInputs {
                    film: &[],
                    shapes: Some(ShapeSource::Archive(all)),
                    anchors: Some(&self.island.anchor_table),
                    map: None,
                    scenery: Some(SceneryTree::Image(&self.island.tree)),
                    scenery_detail: look.scenery_detail(),
                    paint_actors: look == PlayerLook::Classic,
                    open_models: None,
                    open_model_props: &[],
                    open_model_scenery: &[],
                    open_hills: &[],
                };
                let (scene, _report) =
                    FilmScene::load_with_timeline(timeline, &inputs).map_err(|e| film_error(&e))?;
                scene.drawn_only()
            }
            FilmShapes::Open(models) => {
                let timeline = parse_film(&NamedBytes {
                    name: "the film".to_owned(),
                    bytes: flm.to_vec(),
                })
                .map_err(|e| film_error(&e))?;
                let files = SceneFiles {
                    timeline,
                    shapes: ShapeFiles::None,
                    island: Island {
                        anchors: Some(self.island.anchor_table.clone()),
                        map: None,
                        scenery: Some(self.island.tree.clone()),
                        from_player: true,
                    },
                    open_models: Some(models),
                    kit: true,
                    scenery_detail: look.scenery_detail(),
                    paint_actors: look == PlayerLook::Classic,
                };
                assemble(files, &mut QuietLog)
                    .map_err(|e| film_error(&e))?
                    .scene
            }
        };
        let scene = scene.with_font(self.font.clone());
        Ok(if look == PlayerLook::Modern {
            scene.with_blasts().with_smoke().with_impacts()
        } else {
            scene
        })
    }
}

/// Where a film's shapes come from.
#[derive(Debug, Clone, Copy)]
pub enum FilmShapes<'a> {
    /// The film's own `.ALL` archive, the original look.
    Archive(&'a [u8]),
    /// The open models, for a film without its `.ALL` or by choice (D12): every shape, the
    /// island's included, draws as its stand-in, in the open models' palette.
    Open(&'a OpenModels),
}

/// Assembly's progress, which the page does not show.
struct QuietLog;

impl AssemblyLog for QuietLog {
    fn single_model(&mut self, _name: &str, _timeline: &FilmTimeline) {}
    fn res_shapes(&mut self, _count: usize, _dir: &str) {}
    fn loaded(&mut self, _scene: &FilmScene, _report: &SceneReport, _anchors: Option<&str>) {}
}

/// The credits raster's width: `PLAYONE`'s 320-column Mode 13h page.
pub const CREDITS_WIDTH: usize = 320;
/// The credits raster's height: the 200-row page, which the 4:3 frame shows whole (`[I6]`).
pub const CREDITS_HEIGHT: usize = 200;

/// `lines` as 320x200 RGBA rows, in `PLAYONE.EXE`'s glyphs, ink and shadow.
///
/// Ink 255 over a colour 0 shadow, in the colours of the palette `island` recolours; every
/// other pixel is transparent. The text is centred over all 200 rows, as a render without
/// `--viewport-rows` centres it, not in `PLAYONE`'s 185-row view
/// (`research/formats/auxiliary/pfont.md` section 4).
#[must_use]
pub fn credits_rgba(font: &PFont, island: Option<&IslandPalette>, lines: &CreditLines) -> Vec<u8> {
    let palette = island.map_or(MODE_13H_PALETTE, |island| island.apply(&MODE_13H_PALETTE));
    let mut rgba = vec![0; CREDITS_WIDTH * CREDITS_HEIGHT * 4];
    let rect = ClipRect {
        left: 0,
        top: 0,
        right: 319,
        bottom: 199,
    };
    draw_credits(font, lines, rect, &mut |x, y, index| {
        let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
            return;
        };
        if x >= CREDITS_WIDTH || y >= CREDITS_HEIGHT {
            return;
        }
        let Some(&(r, g, b)) = palette.get(usize::from(index)) else {
            return;
        };
        let at = (y * CREDITS_WIDTH + x) * 4;
        if let Some(pixel) = rgba.get_mut(at..at + 4) {
            pixel.copy_from_slice(&[r, g, b, 255]);
        }
    });
    rgba
}

/// The player's three looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerLook {
    /// The game's own Mode 13h look.
    Classic,
    /// The modern look with `stuntreel --look modern`'s default finish.
    Modern,
    /// The diagnostic look, objects labelled.
    Diagnostic,
}

/// The modern look's quality preset: what the page's Quality select chooses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Quality {
    /// Detail, bloom and antialiasing off, for weak GPUs.
    Low,
    /// The look as `stuntreel --look modern` defaults it. The default.
    #[default]
    Standard,
    /// Standard plus opt-in sun shadows and clouds.
    High,
}

impl Quality {
    /// The preset named `name` (`low`, `standard` or `high`, lowercase only), if any.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "low" => Some(Self::Low),
            "standard" => Some(Self::Standard),
            "high" => Some(Self::High),
            _ => None,
        }
    }
}

impl PlayerLook {
    /// The look named `name` (`classic`, `modern` or `diagnostic`), if any.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "classic" => Some(Self::Classic),
            "modern" => Some(Self::Modern),
            "diagnostic" => Some(Self::Diagnostic),
            _ => None,
        }
    }

    /// How many times `PLAYONE`'s scenery detail this look draws.
    #[must_use]
    pub fn scenery_detail(self) -> u8 {
        if self == Self::Modern {
            MODERN_SCENERY_DETAIL
        } else {
            1
        }
    }

    /// The render options: the modern look's finish as `stuntreel --look modern` defaults it,
    /// without its opt-in sun shadows and clouds. `quality` changes only the modern look's
    /// effects; the classic and diagnostic looks ignore it.
    #[must_use]
    pub fn options(self, quality: Quality) -> RenderOptions {
        let modern = self == Self::Modern;
        let mut options = RenderOptions {
            look: match self {
                Self::Classic => Look::Mode13h,
                Self::Modern => Look::Modern,
                Self::Diagnostic => Look::Diagnostic,
            },
            effects: ModernEffects {
                grade: modern,
                vignette: modern,
                detail: modern,
                antialias: modern,
                bloom: modern,
                smoke: if modern {
                    Smoke::Billboards
                } else {
                    Smoke::Cels
                },
                explosions: if modern {
                    Explosions::TexturedFacets
                } else {
                    Explosions::Cels
                },
                dust: modern,
                ..ModernEffects::default()
            },
            labels: self == Self::Diagnostic,
            ..RenderOptions::default()
        };
        if modern {
            match quality {
                Quality::Low => {
                    options.effects.detail = false;
                    options.effects.bloom = false;
                    options.effects.antialias = false;
                }
                Quality::Standard => {}
                Quality::High => {
                    options.effects.sun_shadows = true;
                    options.effects.clouds = true;
                }
            }
        }
        options
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_parse_by_name() {
        assert_eq!(PlayerLook::parse("classic"), Some(PlayerLook::Classic));
        assert_eq!(PlayerLook::parse("modern"), Some(PlayerLook::Modern));
        assert_eq!(
            PlayerLook::parse("diagnostic"),
            Some(PlayerLook::Diagnostic)
        );
        assert_eq!(PlayerLook::parse("Modern"), None);
    }

    #[test]
    fn only_the_modern_look_takes_the_finish_and_detail() {
        let modern = PlayerLook::Modern.options(Quality::Standard);
        assert_eq!(modern.look, Look::Modern);
        assert!(modern.effects.bloom && modern.effects.antialias && !modern.effects.sun_shadows);
        assert_eq!(modern.effects.smoke, Smoke::Billboards);
        assert_eq!(PlayerLook::Modern.scenery_detail(), MODERN_SCENERY_DETAIL);
        for look in [PlayerLook::Classic, PlayerLook::Diagnostic] {
            assert_eq!(
                look.options(Quality::Standard).effects,
                ModernEffects::default()
            );
            assert_eq!(look.scenery_detail(), 1);
        }
        assert!(PlayerLook::Diagnostic.options(Quality::Standard).labels);
        assert!(!PlayerLook::Classic.options(Quality::Standard).labels);
    }

    #[test]
    fn classic_and_diagnostic_ignore_the_quality() {
        for look in [PlayerLook::Classic, PlayerLook::Diagnostic] {
            let low = look.options(Quality::Low);
            assert_eq!(low, look.options(Quality::Standard));
            assert_eq!(low, look.options(Quality::High));
        }
    }

    #[test]
    fn high_adds_the_modern_looks_sun_shadows_and_clouds() {
        let standard = PlayerLook::Modern.options(Quality::Standard);
        let high = PlayerLook::Modern.options(Quality::High);
        assert!(!standard.effects.sun_shadows && !standard.effects.clouds);
        assert!(high.effects.sun_shadows && high.effects.clouds);
    }

    #[test]
    fn low_turns_off_the_modern_looks_detail_bloom_and_antialias() {
        let mut standard = PlayerLook::Modern.options(Quality::Standard);
        let low = PlayerLook::Modern.options(Quality::Low);
        assert!(!low.effects.detail && !low.effects.bloom && !low.effects.antialias);
        standard.effects.detail = false;
        standard.effects.bloom = false;
        standard.effects.antialias = false;
        assert_eq!(low.effects, standard.effects);
    }

    #[test]
    fn qualities_parse_by_name() {
        assert_eq!(Quality::parse("low"), Some(Quality::Low));
        assert_eq!(Quality::parse("standard"), Some(Quality::Standard));
        assert_eq!(Quality::parse("high"), Some(Quality::High));
        assert_eq!(Quality::parse("High"), None);
        assert_eq!(Quality::parse(""), None);
        assert_eq!(Quality::default(), Quality::Standard);
    }

    #[test]
    fn credits_draw_ink_over_a_shadow_on_a_transparent_page() {
        let font = PFont::parse(include_bytes!(
            "../../../tests/fixtures/synthetic_pfont.bin"
        ))
        .unwrap();
        let rgba = credits_rgba(&font, None, &CreditLines::new(*b"IL", *b"1"));
        assert_eq!(rgba.len(), CREDITS_WIDTH * CREDITS_HEIGHT * 4);
        let pixels: Vec<&[u8]> = rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] == 255)
            .map(|p| &p[..])
            .collect();
        let ink = MODE_13H_PALETTE[255];
        let shadow = MODE_13H_PALETTE[0];
        assert!(
            pixels.iter().any(|p| p[..3] == [ink.0, ink.1, ink.2]),
            "no ink drawn"
        );
        assert!(
            pixels
                .iter()
                .any(|p| p[..3] == [shadow.0, shadow.1, shadow.2]),
            "no shadow drawn"
        );
        assert!(
            rgba.as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[3] == 0 || p[3] == 255)
        );
        // Nothing to draw leaves the page transparent.
        let blank = credits_rgba(&font, None, &CreditLines::new(Vec::new(), Vec::new()));
        assert!(blank.iter().all(|&byte| byte == 0));
    }

    /// A kit with an empty island and the synthetic font, as no `PLAYONE.EXE` is committed.
    fn bare_kit() -> Kit {
        Kit {
            source: MemSource::new(),
            island: PlayerIsland {
                tree: Vec::new(),
                anchor_table: Vec::new(),
                build: "synthetic",
            },
            font: PFont::parse(include_bytes!(
                "../../../tests/fixtures/synthetic_pfont.bin"
            ))
            .unwrap(),
        }
    }

    /// Open models with a bare island and no props or cels, in a palette of their own.
    fn bare_open_models() -> OpenModels {
        OpenModels {
            features: stunt_scene::island_features::parse_island_features(
                "[coast]\ncentre = [0, 0]\nradius = 10\n",
            )
            .unwrap(),
            props: Vec::new(),
            shapes: Vec::new(),
            hills: Vec::new(),
            cels: std::collections::HashMap::new(),
            palette: IslandPalette::new(&[(90, 140, 60), (200, 200, 190)]),
        }
    }

    const MINIMAL_FLM: &[u8] = include_bytes!("../../../tests/fixtures/synthetic_minimal.flm");
    const MINIMAL_ALL: &[u8] = include_bytes!("../../../tests/fixtures/synthetic_minimal.all");

    #[test]
    fn a_script_without_an_archive_loads_on_the_open_models_in_every_look() {
        let kit = bare_kit();
        let models = bare_open_models();
        let film = FilmBytes::script(MINIMAL_FLM.to_vec());
        for look in [
            PlayerLook::Classic,
            PlayerLook::Modern,
            PlayerLook::Diagnostic,
        ] {
            let scene = kit
                .scene(&film.flm, film.shapes(Some(&models)).unwrap(), look)
                .unwrap();
            assert!(scene.timeline().total_ticks() > 0);
            assert!(scene.font().is_some(), "labels and credits need the font");
            assert!(
                scene.island_palette().is_some(),
                "open models draw in their own palette"
            );
        }
    }

    #[test]
    fn a_script_waits_for_the_open_models() {
        let film = FilmBytes::script(MINIMAL_FLM.to_vec());
        assert!(matches!(film.shapes(None), Err(PlayerError::NoOpenModels)));
    }

    #[test]
    fn a_film_with_its_archive_draws_it_unless_switched_to_open_models() {
        let models = bare_open_models();
        let own = FilmBytes::with_archive(MINIMAL_FLM.to_vec(), MINIMAL_ALL.to_vec(), false);
        assert!(matches!(own.shapes(None), Ok(FilmShapes::Archive(_))));
        let open = FilmBytes {
            open: true,
            ..own.clone()
        };
        assert!(matches!(open.shapes(None), Err(PlayerError::NoOpenModels)));
        assert!(matches!(
            open.shapes(Some(&models)),
            Ok(FilmShapes::Open(_))
        ));
        let scene = bare_kit()
            .scene(&own.flm, own.shapes(None).unwrap(), PlayerLook::Classic)
            .unwrap();
        assert!(
            scene.island_palette().is_none(),
            "its own shapes keep the game's palette"
        );
    }

    #[test]
    fn a_script_that_is_not_a_film_is_refused() {
        let error = bare_kit()
            .scene(
                b"nope",
                FilmShapes::Open(&bare_open_models()),
                PlayerLook::Classic,
            )
            .unwrap_err();
        assert!(matches!(error, PlayerError::Film(_)), "{error}");
    }

    #[test]
    fn a_kit_that_is_not_a_zip_is_refused() {
        assert!(matches!(
            Kit::from_zip(b"not a zip"),
            Err(PlayerError::Kit(_))
        ));
    }
}
