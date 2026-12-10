//! Looks, the kit, and a film's scene built from bytes.

use stunt_core::contracts::palette::MODE_13H_PALETTE;
use stunt_core::credits::{ClipRect, CreditLines, draw_credits};
use stunt_core::flm::FilmTimeline;
use stunt_core::font::PFont;
use stunt_core::island::PlayerIsland;
use stunt_core::island_palette::IslandPalette;
use stunt_core::scene::{FilmScene, SceneInputs, ShapeSource};
use stunt_core::world::SceneryTree;
use stunt_render::{Explosions, Look, ModernEffects, RenderOptions, Smoke};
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

    /// The scene of the film `flm` with its own shape archive `all` on the kit island, built
    /// for `look`: painted actors for the classic look, the modern look's scenery detail and
    /// effect assets, and the font the diagnostic labels draw with.
    ///
    /// # Errors
    /// [`PlayerError::Film`] when the film or its archive is unreadable.
    pub fn scene(
        &self,
        flm: &[u8],
        all: &[u8],
        look: PlayerLook,
    ) -> Result<FilmScene, PlayerError> {
        let film_error = |error: &dyn std::fmt::Display| PlayerError::Film(error.to_string());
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
        let scene = scene.drawn_only().with_font(self.font.clone());
        Ok(if look == PlayerLook::Modern {
            scene.with_blasts().with_smoke().with_impacts()
        } else {
            scene
        })
    }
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
    /// without its opt-in sun shadows and clouds.
    #[must_use]
    pub fn options(self) -> RenderOptions {
        let modern = self == Self::Modern;
        RenderOptions {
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
        }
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
        let modern = PlayerLook::Modern.options();
        assert_eq!(modern.look, Look::Modern);
        assert!(modern.effects.bloom && modern.effects.antialias && !modern.effects.sun_shadows);
        assert_eq!(modern.effects.smoke, Smoke::Billboards);
        assert_eq!(PlayerLook::Modern.scenery_detail(), MODERN_SCENERY_DETAIL);
        for look in [PlayerLook::Classic, PlayerLook::Diagnostic] {
            assert_eq!(look.options().effects, ModernEffects::default());
            assert_eq!(look.scenery_detail(), 1);
        }
        assert!(PlayerLook::Diagnostic.options().labels);
        assert!(!PlayerLook::Classic.options().labels);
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

    #[test]
    fn a_kit_that_is_not_a_zip_is_refused() {
        assert!(matches!(
            Kit::from_zip(b"not a zip"),
            Err(PlayerError::Kit(_))
        ));
    }
}
