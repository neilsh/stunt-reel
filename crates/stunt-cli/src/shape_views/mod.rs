//! `stuntreel shape-views`: orthographic top, side, front, back and iso views of an archive's shapes.
//!
//! Every `MODEL_%04X.SOD` shape (or those `--shapes` names) is decoded as
//! `export-gltf --shape` decodes it, then drawn alone at the origin through
//! [`Renderer::offscreen`] with the actor pipeline: back-face culling, the palette, the
//! default sun. Each view is a true orthographic projection framed to the shape's bounds:
//!
//! - top looks down −y with the nose (+z) up the page;
//! - side looks from −x with the nose to the right;
//! - front looks from +z;
//! - back looks from −z, so a sign's far face reads the right way round;
//! - iso looks from (+x, +y, +z), a three-quarter view that shows depth the others hide.
//!
//! The output directory gets one `<ID>.png` per shape, its views side by side with a strip
//! under each naming the shape's hex id and the view, and `manifest.json`, which records
//! each shape's geometry hash so two runs can be compared shape by shape, and with
//! `--open-models` a hash of the island palette the views draw in. `--hash-only` writes
//! that manifest alone, without opening a renderer.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use clap::{CommandFactory as _, Parser, ValueEnum};
use glam::Vec3;
use serde::Serialize;
use sha2::{Digest as _, Sha256};
use stunt_core::contracts::{PaletteControls, ShapeExtent, SodModelIr, VERTEX_FLAG_PRESHADED};
use stunt_core::flm::FilmTimeline;
use stunt_core::island_palette::IslandPalette;
use stunt_core::scene::{
    ActorDraw, DrawSource, FilmScene, SceneFrame, ViewCamera, decode_archive_shapes,
};
use stunt_core::sod::{AngleBank, ShadeLight};
use stunt_render::{
    Atmosphere, CameraController, Look, ModernEffects, Offscreen, Projection, RenderError,
    RenderOptions, Renderer,
};

use crate::page_slot::PageSlot;
use crate::scene::read_anchor_table;

/// `shape-views` options as clap parses them.
#[derive(Debug, Parser)]
#[command(
    bin_name = "stuntreel shape-views",
    about = "Draw orthographic top, side, front, back and iso views of an archive's shapes"
)]
struct Options {
    /// Archive holding the MODEL_%04X.SOD shapes
    #[arg(long, value_name = "X.ALL")]
    archive: PathBuf,
    /// Hex shape ids (0x optional), comma-separated, A..=B for a range; or a file of them,
    /// one or more per line, MODEL_%04X.SOD names allowed, `#` starts a comment
    /// [default: every shape in the archive]
    #[arg(long, value_name = "IDS|FILE")]
    shapes: Option<String>,
    /// Views to draw, left to right
    #[arg(
        long,
        value_name = "VIEW,...",
        value_delimiter = ',',
        default_value = "top,side,front"
    )]
    views: Vec<View>,
    /// Edge of one square view tile, in pixels
    #[arg(long, value_name = "PX", default_value_t = 256, value_parser = clap::value_parser!(u32).range(16..=4096))]
    tile: u32,
    /// How the views are shaded; modern is bare, with none of the film's finishes (no
    /// grade, vignette, detail, antialias, bloom, fog or haze)
    #[arg(long, value_name = "LOOK", default_value = "mode13h")]
    look: LookArg,
    /// Directory searched first for ANCHORPT.DAT
    #[arg(long, value_name = "DIR", value_parser = crate::scene::parse_existing_dir)]
    sidata: Option<PathBuf>,
    /// Draw each shape as its open model in the committed `data/open` (a `props/` row, else
    /// its shapes.csv catch-all box, lifted as scenery); a shape with neither keeps its geometry
    #[arg(long = "open-models", alias = "stand-in")]
    open_models: bool,
    /// With --open-models: the shape packs to draw from, comma-separated, first wins
    /// (default the shared order, as stuntreel --packs)
    #[arg(long, value_name = "PACK,...", requires = "open_models", value_parser = clap::value_parser!(stunt_scene::PackOrder))]
    packs: Option<stunt_scene::PackOrder>,
    /// Write only manifest.json: no images, and no renderer
    #[arg(long = "hash-only")]
    hash_only: bool,
    /// Output directory for one PNG per shape (named by its hex id) and manifest.json
    #[arg(long, value_name = "DIR")]
    out: PathBuf,
}

/// Help text for `stuntreel shape-views`, also listed under the main `--help`.
pub(crate) fn usage() -> String {
    Options::command().render_help().to_string()
}

/// One orthographic view of a shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Serialize)]
#[serde(rename_all = "lowercase")]
enum View {
    /// Looks down −y, the nose (+z) up the page.
    Top,
    /// Looks from −x, the nose to the right.
    Side,
    /// Looks from +z.
    Front,
    /// Looks from −z.
    Back,
    /// Looks from (+x, +y, +z), the eye on the shape's near, right, upper corner.
    Iso,
}

/// The `--look` choices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum LookArg {
    Mode13h,
    Modern,
}

/// The renderer options `--look` selects, every modern finish off. A view's eye sits 100 bounding
/// radii from its shape, so the film's fog and haze would fade a shape past 80 m whole (#3046):
/// a modern view has its atmosphere off, as a sheet has no distance to fade over.
fn render_options(look: LookArg) -> RenderOptions {
    let (look, effects) = match look {
        LookArg::Mode13h => (Look::Mode13h, ModernEffects::default()),
        LookArg::Modern => (
            Look::Modern,
            ModernEffects {
                atmosphere: Atmosphere::Off,
                ..ModernEffects::default()
            },
        ),
    };
    RenderOptions {
        look,
        effects,
        ..RenderOptions::default()
    }
}

/// Tilt of the top view's eye toward −z, in radians: the renderer's look-at keeps world +y
/// up, which is undefined looking straight down, and this resolves it to +z.
const TOP_TILT: f32 = 1e-4;

/// Margin around the shape's bounds in each tile, as a fraction of the larger extent.
const FRAME_MARGIN: f32 = 1.08;

/// Eye distance in bounding radii. The projection is parallel either way; the distance
/// matters to the shape's facing gates, which this keeps within 0.01 rad of a view from
/// infinity.
const EYE_DISTANCE_RADII: f32 = 100.0;

impl View {
    /// Unit direction from the shape's centre to the eye.
    fn eye_direction(self) -> Vec3 {
        match self {
            Self::Top => Vec3::new(0.0, 1.0, -TOP_TILT).normalize(),
            Self::Side => Vec3::NEG_X,
            Self::Front => Vec3::Z,
            Self::Back => Vec3::NEG_Z,
            Self::Iso => Vec3::ONE.normalize(),
        }
    }

    /// The bounds axes that run across and up the tile.
    fn screen_axes(self) -> [usize; 2] {
        match self {
            Self::Top => [0, 2],
            Self::Side => [2, 1],
            Self::Front | Self::Back => [0, 1],
            Self::Iso => unreachable!("the iso view frames its projected corners"),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Side => "side",
            Self::Front => "front",
            Self::Back => "back",
            Self::Iso => "iso",
        }
    }

    /// Half the larger screen extent of a box of `size` seen from this view.
    fn half_extent(self, size: Vec3) -> f32 {
        let half = if self == Self::Iso {
            // The box's corners project to a hexagon, so each screen axis spans the sum of the
            // box's sizes weighted by that axis' components.
            let forward = -self.eye_direction();
            let right = forward.cross(Vec3::Y).normalize();
            let up = right.cross(forward);
            let span = |axis: Vec3| axis.abs().dot(size);
            span(right).max(span(up)) / 2.0
        } else {
            let [across, up] = self.screen_axes();
            size[across].max(size[up]) / 2.0
        };
        half.max(0.05)
    }

    /// An orthographic camera on a square tile framed to `extent`, looking along this view.
    fn camera(self, extent: &ShapeExtent) -> CameraController {
        let min = Vec3::from_array(extent.min);
        let max = Vec3::from_array(extent.max);
        let centre = (min + max) / 2.0;
        let size = max - min;
        let half_height = self.half_extent(size) * FRAME_MARGIN;
        let radius = (size.length() / 2.0).max(0.05);
        let distance = radius * EYE_DISTANCE_RADII;
        let eye = centre + self.eye_direction() * distance;
        let mut camera = CameraController::default();
        camera.set_authored_transform(ViewCamera {
            eye: eye.to_array(),
            target: centre.to_array(),
            fov_degrees: 0.0,
            roll_radians: 0.0,
            view_matrix: None,
        });
        camera.projection = Projection::Orthographic { half_height };
        camera.aspect_ratio = 1.0;
        camera.near_clip = distance - radius * 1.01;
        camera.far_clip = distance + radius * 1.01;
        camera
    }
}

/// Parses `--shapes`: a file of ids when `spec` names one, otherwise the ids themselves.
fn parse_shape_spec(spec: &str) -> Result<Vec<u16>, String> {
    let path = Path::new(spec);
    let text = if path.is_file() {
        fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?
    } else {
        spec.to_string()
    };
    let mut ids = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or_default();
        for token in line.split([',', ' ', '\t']).filter(|t| !t.is_empty()) {
            if let Some((lo, hi)) = token.split_once("..=") {
                let (lo, hi) = (parse_hex_id(lo)?, parse_hex_id(hi)?);
                if lo > hi {
                    return Err(format!("empty shape range {token:?}"));
                }
                ids.extend(lo..=hi);
            } else {
                ids.push(parse_hex_id(token)?);
            }
        }
    }
    if ids.is_empty() {
        return Err(format!("--shapes {spec:?} names no shapes"));
    }
    ids.sort_unstable();
    ids.dedup();
    Ok(ids)
}

/// Parses one hex shape id: `7F02`, `0x7F02` or `MODEL_7F02.SOD`, any case.
fn parse_hex_id(token: &str) -> Result<u16, String> {
    let upper = token.to_ascii_uppercase();
    let bare = upper.strip_prefix("MODEL_").unwrap_or(&upper);
    let bare = bare.strip_suffix(".SOD").unwrap_or(bare);
    let bare = bare.strip_prefix("0X").unwrap_or(bare);
    u16::from_str_radix(bare, 16).map_err(|e| format!("invalid hex shape id {token:?}: {e}"))
}

/// SHA-256 of what the renderer draws of `model`: its vertices, triangle indices and
/// nodes (transforms, visibility gates, mesh slices). The name and decode record are left
/// out, so a hash changes only when the geometry does.
///
/// # Errors
///
/// The nodes fail to serialise, so the hash cannot cover them.
fn geometry_hash(model: &SodModelIr) -> Result<String, serde_json::Error> {
    let mut hasher = Sha256::new();
    for vertex in &model.vertices {
        for value in vertex.position.iter().chain(&vertex.normal) {
            hasher.update(value.to_bits().to_le_bytes());
        }
        // The pre-shaded mark changes no pixel of the parity look this hash stands for.
        hasher.update([
            vertex.palette_index,
            vertex.flags & !VERTEX_FLAG_PRESHADED,
            vertex.scenery_class,
        ]);
    }
    hasher.update(b"indices");
    for index in &model.indices {
        hasher.update(index.to_le_bytes());
    }
    hasher.update(b"nodes");
    hasher.update(serde_json::to_vec(&model.nodes)?);
    hasher.update(b"roots");
    for root in &model.root_nodes {
        hasher.update(root.0.to_le_bytes());
    }
    Ok(hex_digest(hasher))
}

/// SHA-256 of `island`'s anchors, which a shape's geometry hash does not cover.
///
/// # Errors
///
/// The palette fails to serialise.
fn palette_hash(island: &IslandPalette) -> Result<String, serde_json::Error> {
    let mut hasher = Sha256::new();
    hasher.update(serde_json::to_vec(island)?);
    Ok(hex_digest(hasher))
}

fn hex_digest(hasher: Sha256) -> String {
    hasher
        .finalize()
        .iter()
        .fold(String::with_capacity(64), |mut hex, b| {
            let _ = write!(hex, "{b:02x}");
            hex
        })
}

/// `manifest.json`: what one run drew, keyed by shape id.
#[derive(Debug, Serialize)]
struct Manifest {
    archive: String,
    views: Vec<View>,
    tile_px: u32,
    /// [`palette_hash`] of the island palette the open models snapped to; absent without
    /// `--open-models`.
    #[serde(skip_serializing_if = "Option::is_none")]
    island_palette_hash: Option<String>,
    shapes: Vec<ShapeEntry>,
}

/// One shape's row of `manifest.json`.
#[derive(Debug, Default, Serialize)]
struct ShapeEntry {
    /// Four-digit uppercase hex id.
    id: String,
    /// [`geometry_hash`]; absent when the shape failed to decode.
    #[serde(skip_serializing_if = "Option::is_none")]
    geometry_hash: Option<String>,
    vertices: usize,
    triangles: usize,
    /// The `<ID>.png` file; absent for a shape with no vertices or none decoded.
    #[serde(skip_serializing_if = "Option::is_none")]
    image: Option<String>,
    /// Where a partial decode stopped.
    #[serde(skip_serializing_if = "Option::is_none")]
    stop: Option<String>,
    /// Why the shape failed to decode.
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

/// A failure of the subcommand. `Render` (no adapter, say) is kept apart so tests can
/// skip on it.
#[derive(Debug)]
enum ViewsError {
    Render(RenderError),
    Other(String),
}

impl From<String> for ViewsError {
    fn from(message: String) -> Self {
        Self::Other(message)
    }
}

/// Runs the subcommand and reports what it wrote.
pub(crate) fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let argv = std::iter::once("stuntreel shape-views".to_string()).chain(args);
    let options = Options::try_parse_from(argv).unwrap_or_else(|e| e.exit());
    let manifest = draw_views(&options).map_err(|e| match e {
        ViewsError::Render(e) => format!("renderer: {e}"),
        ViewsError::Other(message) => message,
    })?;
    let drawn = manifest.shapes.iter().filter(|s| s.image.is_some()).count();
    let failed = manifest.shapes.iter().filter(|s| s.error.is_some()).count();
    let partial = manifest.shapes.iter().filter(|s| s.stop.is_some()).count();
    let done = if options.hash_only {
        format!("hashed {}", manifest.shapes.len() - failed)
    } else {
        format!("drew {drawn}")
    };
    println!(
        "[stuntreel] {done} of {} shapes to {} ({failed} failed to decode, {partial} partial)",
        manifest.shapes.len(),
        options.out.display()
    );
    Ok(())
}

/// Decodes the selected shapes, writes `manifest.json` and, unless `--hash-only`, their
/// images, and returns the manifest.
fn draw_views(options: &Options) -> Result<Manifest, ViewsError> {
    let (shapes, errors, island) = load_shapes(options)?;
    fs::create_dir_all(&options.out)
        .map_err(|e| format!("create {}: {e}", options.out.display()))?;
    let island_palette_hash = island
        .as_ref()
        .map(palette_hash)
        .transpose()
        .map_err(|e| format!("hash the island palette: {e}"))?;
    let drawn_views: &[View] = if options.hash_only {
        &[]
    } else {
        &options.views
    };
    let entries = draw_shapes(
        shapes,
        &errors,
        island,
        drawn_views,
        options.tile,
        options.look,
        &options.out,
    )?;
    let manifest = Manifest {
        archive: options.archive.display().to_string(),
        views: options.views.clone(),
        tile_px: options.tile,
        island_palette_hash,
        shapes: entries,
    };
    let path = options.out.join("manifest.json");
    let mut json =
        serde_json::to_string_pretty(&manifest).map_err(|e| format!("serialize manifest: {e}"))?;
    json.push('\n');
    fs::write(&path, json).map_err(|e| format!("write {}: {e}", path.display()))?;
    Ok(manifest)
}

/// The selected shapes that decoded, why each selected one that did not failed, and the
/// island palette they draw in when open models replaced them.
type Selection = (
    BTreeMap<u16, SodModelIr>,
    BTreeMap<u16, String>,
    Option<IslandPalette>,
);

/// Decodes the archive and keeps the shapes `--shapes` names (all of them without it).
fn load_shapes(options: &Options) -> Result<Selection, ViewsError> {
    let archive = &options.archive;
    let bytes = fs::read(archive).map_err(|e| format!("read {}: {e}", archive.display()))?;
    let anchors = read_anchor_table(options.sidata.as_deref(), archive)?;
    let decoded = decode_archive_shapes(&bytes, &anchors, ShadeLight::default())
        .map_err(|e| format!("parse {}: {e}", archive.display()))?;
    let mut shapes: BTreeMap<u16, SodModelIr> = decoded.shapes.into_iter().collect();
    let mut errors: BTreeMap<u16, String> = decoded
        .skipped
        .iter()
        .filter_map(|chunk| {
            let upper = chunk.name.to_ascii_uppercase();
            let id = parse_hex_id(upper.strip_prefix("MODEL_")?).ok()?;
            Some((id, chunk.error.to_string()))
        })
        .collect();
    if let Some(spec) = &options.shapes {
        let ids = parse_shape_spec(spec)?;
        let missing: Vec<String> = ids
            .iter()
            .filter(|id| !shapes.contains_key(id) && !errors.contains_key(id))
            .map(|id| format!("{id:04X}"))
            .collect();
        if !missing.is_empty() {
            return Err(
                format!("{} has no shape {}", archive.display(), missing.join(", ")).into(),
            );
        }
        shapes.retain(|id, _| ids.contains(id));
        errors.retain(|id, _| ids.contains(id));
    }
    let island = if options.open_models {
        swap_in_open_models(
            &crate::island_features::default_dir(),
            &options.packs.clone().unwrap_or_default(),
            &mut shapes,
        )?
    } else {
        None
    };
    Ok((shapes, errors, island))
}

/// Replaces each shape with the open model `dir` draws it as on the kit island
/// ([`crate::island_features::OpenModels::lookup`] as scenery: a `props/` row, else the
/// `shapes.csv` catch-all box); a shape with neither, or a blank row, keeps its game geometry.
/// Returns the island palette the open models snapped their colours to, which the views must
/// draw in, as a film does: in the game's palette a snapped index can be another hue (#2062).
fn swap_in_open_models(
    dir: &Path,
    order: &stunt_scene::PackOrder,
    shapes: &mut BTreeMap<u16, SodModelIr>,
) -> Result<Option<IslandPalette>, ViewsError> {
    let open_model = crate::island_features::read_open_models(dir, order)?;
    for (&id, shape) in shapes.iter_mut() {
        if let Some(prop) = open_model.lookup(id, crate::island_features::Role::Scenery) {
            *shape = stunt_core::world::open_model_shape(&prop);
        }
    }
    Ok(open_model.palette)
}

/// The scene the views draw `shapes` from, in `island`'s palette when given.
fn views_scene(shapes: BTreeMap<u16, SodModelIr>, island: Option<IslandPalette>) -> FilmScene {
    let scene = FilmScene::new(
        FilmTimeline::new(vec![], vec![]),
        shapes.into_iter().collect(),
        None,
    );
    match island {
        Some(island) => scene.with_island_palette(island),
        None => scene,
    }
}

/// Draws each shape's `views` in `look`, and in `island`'s palette when given, into
/// `out/<ID>.png` and returns the manifest rows of the shapes and the failed decodes, by id.
/// With no `views` it draws nothing and opens no renderer.
fn draw_shapes(
    shapes: BTreeMap<u16, SodModelIr>,
    errors: &BTreeMap<u16, String>,
    island: Option<IslandPalette>,
    views: &[View],
    tile: u32,
    look: LookArg,
    out: &Path,
) -> Result<Vec<ShapeEntry>, ViewsError> {
    let mut entries: BTreeMap<u16, ShapeEntry> = errors
        .iter()
        .map(|(id, error)| {
            let entry = ShapeEntry {
                id: format!("{id:04X}"),
                error: Some(error.clone()),
                ..ShapeEntry::default()
            };
            (*id, entry)
        })
        .collect();
    let ids: Vec<u16> = shapes.keys().copied().collect();
    let mut scene = views_scene(shapes, island);
    let sink = PageSlot::default();
    let mut renderer = None;
    for id in ids {
        let Some(model) = scene.shape(id) else {
            continue;
        };
        let mut entry = ShapeEntry {
            id: format!("{id:04X}"),
            geometry_hash: Some(
                geometry_hash(model).map_err(|e| format!("hash shape {id:04X}: {e}"))?,
            ),
            vertices: model.vertices.len(),
            triangles: model.indices.len() / 3,
            stop: model.decode().and_then(|record| record.stop).map(|stop| {
                format!(
                    "0x{:04X} opcode 0x{:04X} ({})",
                    stop.offset, stop.opcode, stop.reason
                )
            }),
            ..ShapeEntry::default()
        };
        if let Some(extent) = model.extent().filter(|_| !views.is_empty()) {
            let renderer = match &mut renderer {
                Some(renderer) => renderer,
                None => renderer.insert(
                    Renderer::offscreen(
                        &mut scene,
                        Offscreen::new(tile, tile).edge_to_edge(),
                        Box::new(sink.clone()),
                        render_options(look),
                    )
                    .map_err(ViewsError::Render)?,
                ),
            };
            let mut sheet = Sheet::new(tile, views.len());
            for (column, view) in views.iter().enumerate() {
                let camera = view.camera(&extent);
                let frame = SceneFrame {
                    tick: 0.0,
                    view: camera.authored,
                    lens: stunt_core::contracts::DEFAULT_CAMERA_LENS,
                    world: false,
                    actors: vec![ActorDraw {
                        source: DrawSource::Origin,
                        shape_id: id,
                        world_matrix: glam::Mat4::IDENTITY.to_cols_array(),
                        rotation: None,
                        position: [0.0; 3],
                        state_mask: 0,
                        distance: 0.0,
                        shadow_matrix: None,
                        still_shadow_matrix: None,
                        shadow_only: false,
                        culled: false,
                        light: ShadeLight::default(),
                        bank: AngleBank::REST,
                    }],
                    sprites: Vec::new(),
                    blasts: Vec::new(),
                    smoke: Vec::new(),
                    impacts: Vec::new(),
                    view_facing: Vec::new(),
                    palette: PaletteControls::default(),
                    credits: None,
                    terrain_ranks: Vec::new(),
                    paint_order: Vec::new(),
                    giant_shadows: Vec::new(),
                    spin: stunt_core::scene::SpinClock::default(),
                };
                renderer
                    .draw(&frame, Some(&camera))
                    .map_err(ViewsError::Render)?;
                let page = sink
                    .take()
                    .ok_or_else(|| format!("shape {id:04X}: the renderer produced no page"))?;
                let label = format!("{id:04X} {}", view.name()).to_ascii_uppercase();
                sheet.put_tile(column, page.rgba(), &label);
            }
            let name = format!("{id:04X}.png");
            let path = out.join(&name);
            sheet
                .image
                .save(&path)
                .map_err(|e| format!("write {}: {e}", path.display()))?;
            entry.image = Some(name);
        }
        entries.insert(id, entry);
    }
    Ok(entries.into_values().collect())
}

/// Height in pixels of the label strip under each tile.
const LABEL_STRIP: u32 = 14;

/// Integer scale of the 3x5 label glyphs.
const GLYPH_SCALE: u32 = 2;

/// One shape's views side by side, each over a label strip.
struct Sheet {
    image: image::RgbaImage,
    tile: u32,
}

impl Sheet {
    fn new(tile: u32, columns: usize) -> Self {
        let columns = u32::try_from(columns).unwrap_or(u32::MAX);
        Self {
            image: image::RgbaImage::from_pixel(
                tile * columns,
                tile + LABEL_STRIP,
                image::Rgba([0, 0, 0, 255]),
            ),
            tile,
        }
    }

    /// Copies a `tile`x`tile` RGBA page into `column` and writes `label` under it.
    fn put_tile(&mut self, column: usize, rgba: &[u8], label: &str) {
        let left = u32::try_from(column).unwrap_or(u32::MAX) * self.tile;
        for (i, [r, g, b, _]) in (0u32..).zip(rgba.as_chunks::<4>().0) {
            let (x, y) = (left + i % self.tile, i / self.tile);
            if y < self.tile {
                self.image.put_pixel(x, y, image::Rgba([*r, *g, *b, 255]));
            }
        }
        let top = self.tile + (LABEL_STRIP - 5 * GLYPH_SCALE) / 2;
        for (left, ch) in (0u32..)
            .map(|n| left + 3 + n * 4 * GLYPH_SCALE)
            .zip(label.chars())
        {
            let bits = glyph(ch);
            for (row, col) in (0..5u32).flat_map(|row| (0..3u32).map(move |col| (row, col))) {
                if bits & (1 << (14 - 3 * row - col)) != 0 {
                    self.fill_square(left + col * GLYPH_SCALE, top + row * GLYPH_SCALE);
                }
            }
        }
    }

    /// Paints a white `GLYPH_SCALE` square at `(x, y)`, clipped to the sheet.
    fn fill_square(&mut self, x: u32, y: u32) {
        for (dx, dy) in (0..GLYPH_SCALE).flat_map(|dx| (0..GLYPH_SCALE).map(move |dy| (dx, dy))) {
            if x + dx < self.image.width() && y + dy < self.image.height() {
                self.image
                    .put_pixel(x + dx, y + dy, image::Rgba([255, 255, 255, 255]));
            }
        }
    }
}

/// A 3x5 glyph as five 3-bit rows, top row in the high bits; blank for characters it lacks.
fn glyph(ch: char) -> u16 {
    let rows: [u16; 5] = match ch {
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        '3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b001, 0b001, 0b001],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
        'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        'C' => [0b011, 0b100, 0b100, 0b100, 0b011],
        'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'K' => [0b101, 0b101, 0b110, 0b101, 0b101],
        'N' => [0b101, 0b111, 0b111, 0b101, 0b101],
        'O' => [0b010, 0b101, 0b101, 0b101, 0b010],
        'P' => [0b110, 0b101, 0b110, 0b100, 0b100],
        'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
        'S' => [0b011, 0b100, 0b010, 0b001, 0b110],
        'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        _ => [0; 5],
    };
    rows.iter().fold(0, |acc, row| (acc << 3) | row)
}

#[cfg(test)]
mod tests;
