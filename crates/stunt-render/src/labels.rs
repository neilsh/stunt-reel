//! Object labels of the diagnostic look: which objects get one, where it goes, and its pixels.
//!
//! Everything here is CPU work on Mode 13h view pixels (320x200, the view's own raster, whatever
//! the page size); the renderer draws the image it returns over the scene
//! (`renderer/labels.rs`). Labels never touch the index, layer or shape planes.

use std::cmp::Ordering;

use glam::{Mat4, Vec3, Vec4};
use stunt_core::font::PFont;
use stunt_core::scene::{ShapeNames, label_lines};

use crate::renderer::{MODE13H_HEIGHT, MODE13H_WIDTH};

/// Width of the label image, in view pixels: the Mode 13h raster (a test pins it).
const VIEW_W: i32 = 320;
/// Height of the label image, in view pixels.
const VIEW_H: i32 = 200;
/// Half the image's size, the scale from normalised device coordinates to view pixels.
const HALF_W: f32 = 160.0;
const HALF_H: f32 = 100.0;

/// An object smaller than this on screen, in view pixels across, gets no label.
pub(crate) const MIN_DIAMETER: f32 = 12.0;
/// The most labels a frame carries.
pub(crate) const MAX_LABELS: usize = 12;
/// Rows of a glyph (`stunt_core::font::GLYPH_ROWS`, which a test pins).
const GLYPH_H: i32 = 8;
/// Rows from one label line's top to the next's.
const LINE_PITCH: i32 = GLYPH_H + 1;
/// Free pixels kept between two labels.
const MARGIN: i32 = 1;

/// An object that may be labelled: its bounding sphere projected into the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Candidate {
    /// The object's shape id, which names the label.
    pub(crate) shape: u16,
    /// True for a film actor, which is labelled before any prop or scenery.
    pub(crate) actor: bool,
    /// The sphere's centre in view pixels.
    pub(crate) centre: [f32; 2],
    /// The sphere's half width and half height in view pixels.
    pub(crate) half: [f32; 2],
}

impl Candidate {
    /// Projects the sphere of `radius` metres about `centre` (world metres) through
    /// `rotation_proj`, the camera uniform's eye-relative matrix, seen from `eye`.
    ///
    /// `None` when the sphere holds the eye or lies behind it, or its centre is outside the view.
    pub(crate) fn project(
        shape: u16,
        actor: bool,
        centre: Vec3,
        radius: f32,
        eye: Vec3,
        rotation_proj: &Mat4,
    ) -> Option<Self> {
        let relative = centre - eye;
        if relative.length() <= radius {
            return None;
        }
        let clip = *rotation_proj * Vec4::from((relative, 1.0));
        if clip.w <= 0.0 {
            return None;
        }
        let (x, y) = (clip.x / clip.w, clip.y / clip.w);
        if !(-1.0..=1.0).contains(&x) || !(-1.0..=1.0).contains(&y) {
            return None;
        }
        Some(Self {
            shape,
            actor,
            centre: [(x + 1.0) * HALF_W, (1.0 - y) * HALF_H],
            half: [
                radius * rotation_proj.x_axis.x.abs() / clip.w * HALF_W,
                radius * rotation_proj.y_axis.y.abs() / clip.w * HALF_H,
            ],
        })
    }

    /// The sphere's width in view pixels.
    fn diameter(&self) -> f32 {
        self.half[0] * 2.0
    }

    /// Labelling order: actors first, then the larger sphere, then shape and place, so the
    /// same candidates always lay out the same.
    fn order(&self, other: &Self) -> Ordering {
        other
            .actor
            .cmp(&self.actor)
            .then(other.diameter().total_cmp(&self.diameter()))
            .then(self.shape.cmp(&other.shape))
            .then(self.centre[0].total_cmp(&other.centre[0]))
            .then(self.centre[1].total_cmp(&other.centre[1]))
    }
}

/// A label's place in the view: pixels `x0..x1` by `y0..y1`, and its lines of text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PlacedLabel {
    pub(crate) x0: i32,
    pub(crate) y0: i32,
    pub(crate) x1: i32,
    pub(crate) y1: i32,
    /// Each line with its left edge.
    pub(crate) lines: Vec<(String, i32)>,
}

impl PlacedLabel {
    fn overlaps(&self, other: &Self) -> bool {
        self.x0 - MARGIN < other.x1
            && other.x0 - MARGIN < self.x1
            && self.y0 - MARGIN < other.y1
            && other.y0 - MARGIN < self.y1
    }

    fn inside_view(&self) -> bool {
        self.x0 >= 0 && self.y0 >= 0 && self.x1 <= VIEW_W && self.y1 <= VIEW_H
    }
}

/// The text of a label as font bytes: the glyphs the font has, `?` for the rest.
fn text_bytes(line: &str) -> Vec<u8> {
    line.chars()
        .map(|c| u8::try_from(c).ok().filter(u8::is_ascii).unwrap_or(b'?'))
        .collect()
}

/// Picks and places the labels of `candidates`: at most [`MAX_LABELS`], one per shape, none whose sphere is
/// under [`MIN_DIAMETER`] across or taller than the view, each above its sphere, else below it,
/// else over it, and none overlapping another or leaving the view.
pub(crate) fn layout(
    candidates: &[Candidate],
    font: &PFont,
    names: &ShapeNames,
) -> Vec<PlacedLabel> {
    let mut ordered: Vec<&Candidate> = candidates
        .iter()
        .filter(|c| c.diameter() >= MIN_DIAMETER && c.half[1] * 2.0 <= HALF_H * 2.0)
        .collect();
    ordered.sort_by(|a, b| a.order(b));
    let mut placed: Vec<PlacedLabel> = Vec::new();
    let mut named: Vec<u16> = Vec::new();
    for candidate in ordered {
        if placed.len() == MAX_LABELS {
            break;
        }
        // One label per shape: its largest object, since the label says the same elsewhere.
        if named.contains(&candidate.shape) {
            continue;
        }
        let (name, archive) = label_lines(candidate.shape, names);
        let texts: Vec<String> = name.into_iter().chain([archive]).collect();
        let widths: Vec<i32> = texts
            .iter()
            .map(|t| font.text_width(&text_bytes(t)))
            .collect();
        let width = widths.iter().copied().max().unwrap_or(0) + 1;
        let height = (i32::from(texts.len() > 1)) * LINE_PITCH + GLYPH_H;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "view pixels lie far inside i32; the rounding is the point"
        )]
        let (cx, cy, hy) = (
            candidate.centre[0].round() as i32,
            candidate.centre[1].round() as i32,
            candidate.half[1].round() as i32,
        );
        let x0 = (cx - width / 2).clamp(0, (VIEW_W - width).max(0));
        for y0 in [cy - hy - MARGIN - height, cy + hy + MARGIN, cy - height / 2] {
            let label = PlacedLabel {
                x0,
                y0,
                x1: x0 + width,
                y1: y0 + height,
                lines: texts
                    .iter()
                    .zip(&widths)
                    .map(|(text, w)| (text.clone(), x0 + (width - 1 - w) / 2))
                    .collect(),
            };
            if label.inside_view() && placed.iter().all(|other| !label.overlaps(other)) {
                placed.push(label);
                named.push(candidate.shape);
                break;
            }
        }
    }
    placed
}

/// The labels as a 320x200 RGBA image of view pixels: white ink with a black shadow one pixel
/// to its right, fully transparent elsewhere.
pub(crate) fn rasterise(labels: &[PlacedLabel], font: &PFont) -> Vec<u8> {
    let mut pixels = vec![0u8; MODE13H_WIDTH * MODE13H_HEIGHT * 4];
    let mut put = |x: i32, y: i32, rgb: u8| {
        if let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y))
            && x < MODE13H_WIDTH
            && y < MODE13H_HEIGHT
            && let Some(texel) = pixels.get_mut((y * MODE13H_WIDTH + x) * 4..)
            && let Some(texel) = texel.get_mut(..4)
        {
            texel.copy_from_slice(&[rgb, rgb, rgb, 255]);
        }
    };
    for label in labels {
        for (rgb, dx) in [(0, 1), (255, 0)] {
            for ((text, x), row) in label.lines.iter().zip((0..).map(|n| n * LINE_PITCH)) {
                font.draw_text(&text_bytes(text), x + dx, label.y0 + row, &mut |px, py| {
                    put(px, py, rgb);
                });
            }
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A font whose every glyph is 6 wide and blank, so labels have a realistic width.
    fn font() -> PFont {
        let mut bytes = vec![6u8; 128];
        bytes.resize(stunt_core::font::PFONT_BYTES, 0);
        PFont::parse(&bytes).expect("font")
    }

    /// The synthetic `PFONT.BIN`, which has ink for `I`, `L`, `1` only.
    fn inked_font() -> PFont {
        PFont::parse(include_bytes!(
            "../../../tests/fixtures/synthetic_pfont.bin"
        ))
        .expect("synthetic font")
    }

    fn at(shape: u16, actor: bool, x: f32, y: f32, diameter: f32) -> Candidate {
        Candidate {
            shape,
            actor,
            centre: [x, y],
            half: [diameter / 2.0, diameter / 2.0],
        }
    }

    #[test]
    fn the_label_image_is_the_mode13h_raster() {
        assert_eq!(usize::try_from(VIEW_W), Ok(MODE13H_WIDTH));
        assert_eq!(usize::try_from(VIEW_H), Ok(MODE13H_HEIGHT));
        assert_eq!(usize::try_from(GLYPH_H), Ok(stunt_core::font::GLYPH_ROWS));
    }

    #[test]
    fn a_sphere_holding_the_eye_or_behind_it_or_off_screen_is_dropped() {
        // A 90 degree square projection looking down -z.
        let proj = Mat4::from_cols_array(&[
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, -1.0, -1.0, 0.0, 0.0, -0.2, 0.0,
        ]);
        let eye = Vec3::ZERO;
        let ahead = |z: f32, x: f32, r: f32| {
            Candidate::project(1, false, Vec3::new(x, 0.0, z), r, eye, &proj)
        };
        let seen = ahead(-10.0, 0.0, 1.0).expect("ahead and in view");
        assert_eq!(seen.centre, [160.0, 100.0]);
        assert!((seen.half[0] - 16.0).abs() < 1e-3, "{:?}", seen.half);
        assert!(ahead(-0.5, 0.0, 1.0).is_none(), "the sphere holds the eye");
        assert!(ahead(10.0, 0.0, 1.0).is_none(), "behind the eye");
        assert!(ahead(-10.0, 30.0, 1.0).is_none(), "centre outside the view");
    }

    #[test]
    fn a_candidate_under_twelve_pixels_or_taller_than_the_view_is_dropped() {
        let names = ShapeNames::default();
        let placed = layout(
            &[
                at(1, false, 100.0, 100.0, 11.9),
                at(2, false, 200.0, 100.0, 12.0),
                at(3, false, 160.0, 100.0, 201.0),
            ],
            &font(),
            &names,
        );
        assert_eq!(placed.len(), 1);
        assert_eq!(placed[0].lines[0].0, "RES 0x00 #1");
    }

    #[test]
    fn at_most_twelve_labels_never_overlap_and_stay_inside_the_view() {
        let names = ShapeNames::default();
        let candidates: Vec<Candidate> = (0..60u16)
            .map(|n| {
                at(
                    0x0300 + n,
                    n % 7 == 0,
                    f32::from(n % 10) * 31.0 + 8.0,
                    f32::from(n / 10) * 30.0 + 20.0,
                    14.0 + f32::from(n % 5),
                )
            })
            .collect();
        let placed = layout(&candidates, &font(), &names);
        assert!(!placed.is_empty() && placed.len() <= MAX_LABELS);
        for (n, label) in placed.iter().enumerate() {
            assert!(label.inside_view(), "{label:?}");
            for other in &placed[n + 1..] {
                assert!(!label.overlaps(other), "{label:?} overlaps {other:?}");
            }
        }
    }

    #[test]
    fn a_shape_is_labelled_once_on_its_largest_object() {
        let names = ShapeNames::default();
        let placed = layout(
            &[
                at(0x0302, false, 60.0, 100.0, 20.0),
                at(0x0302, false, 200.0, 100.0, 30.0),
            ],
            &font(),
            &names,
        );
        assert_eq!(placed.len(), 1);
        assert!(placed[0].x0 > 100, "{:?}", placed[0]);
    }

    #[test]
    fn the_same_candidates_lay_out_the_same_in_any_order() {
        let names = ShapeNames::default();
        let mut candidates: Vec<Candidate> = (0..20u16)
            .map(|n| {
                at(
                    0x0300 + n,
                    false,
                    f32::from(n) * 15.0 + 10.0,
                    100.0,
                    20.0 + f32::from(n % 3),
                )
            })
            .collect();
        let first = layout(&candidates, &font(), &names);
        candidates.reverse();
        assert_eq!(layout(&candidates, &font(), &names), first);
    }

    #[test]
    fn a_label_sits_above_its_sphere_with_the_name_over_the_archive() {
        let names = ShapeNames::default();
        let placed = layout(&[at(0x0302, false, 160.0, 100.0, 40.0)], &font(), &names);
        let label = &placed[0];
        assert!(label.y1 <= 100 - 20, "above the sphere: {label:?}");
        assert_eq!(label.lines.len(), 1, "scenery has one line");
        assert_eq!(label.lines[0].0, "SCENERY2 #1");
    }

    /// A prop archive at `index` whose name table holds `names`, with one payload per name.
    fn prop_archive(index: u8, names: &[&str]) -> Vec<u8> {
        let table: Vec<u8> = names.iter().flat_map(|n| n.bytes().chain([0])).collect();
        let to_u32 = |n: usize| u32::try_from(n).expect("a small test archive");
        let first = to_u32(4 * (names.len() + 3));
        let mut offsets = vec![first, first + to_u32(table.len())];
        for n in 0..names.len() {
            offsets.push(offsets[1] + to_u32(4 * (n + 1)));
        }
        let mut data = vec![b'R', b'S', index, 0];
        data.extend(offsets.iter().flat_map(|o| o.to_le_bytes()));
        data.extend(table);
        data.extend(vec![0u8; 4 * names.len()]);
        data
    }

    #[test]
    fn a_named_shape_gets_two_lines_the_name_over_its_archive_item() {
        let data = prop_archive(0x3E, &["Military", "Bad Guy", "Boom Mike"]);
        let regions = stunt_core::vfs::res_regions(&data).expect("archive splits");
        let names = ShapeNames::from_regions(&[regions]);
        let placed = layout(&[at(0x3E02, false, 160.0, 100.0, 40.0)], &font(), &names);
        let lines: Vec<&str> = placed[0].lines.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(lines, ["BAD GUY", "MILITARY #1"]);
        assert_eq!(placed[0].y1 - placed[0].y0, LINE_PITCH + GLYPH_H);
    }

    #[test]
    fn rasterised_ink_is_opaque_white_with_a_black_shadow() {
        let font = inked_font();
        let label = PlacedLabel {
            x0: 10,
            y0: 10,
            x1: 40,
            y1: 18,
            lines: vec![("I".to_string(), 10)],
        };
        let pixels = rasterise(&[label], &font);
        let alpha = |x: usize, y: usize| pixels[(y * MODE13H_WIDTH + x) * 4 + 3];
        let texels = pixels.as_chunks::<4>().0;
        let ink = texels
            .iter()
            .filter(|p| **p == [255, 255, 255, 255])
            .count();
        let shadow = texels.iter().filter(|p| **p == [0, 0, 0, 255]).count();
        assert!(ink > 0 && shadow > 0, "ink {ink}, shadow {shadow}");
        assert_eq!(alpha(0, 0), 0);
    }
}
