use std::collections::HashMap;
use stunt_core::contracts::MODE_13H_PALETTE;
use stunt_core::island_palette::{IslandPalette, oklab};
use stunt_core::world::OpenModelMesh;
use stunt_gen::colour::{Colour, swatch};

/// How far, in palette entries, a Gouraud ramp reaches each side of its face's own entry.
const RAMP_REACH: u8 = 5;

/// The widest ramp a Gouraud face snapped to palette `index` can shade along, among the entries
/// of nearly that colour: a palette holds some colours twice, once alone and once inside a ramp.
pub(super) fn gouraud_ramp(index: u8, snap: &[(u8, u8, u8); 256]) -> [u8; 2] {
    let own = snap.get(usize::from(index)).copied().unwrap_or_default();
    let close = |i: &u8| {
        let other = snap.get(usize::from(*i)).copied().unwrap_or_default();
        [(own.0, other.0), (own.1, other.1), (own.2, other.2)]
            .iter()
            .all(|&(a, b)| a.abs_diff(b) <= RAMP_TWIN)
    };
    (0..=u8::MAX)
        .take(SNAP_ENTRIES)
        .filter(close)
        .map(|i| ramp_around(i, snap))
        .max_by_key(|&[low, high]| high - low)
        .unwrap_or([index; 2])
}

/// The most a channel may differ for two palette entries to count as one colour.
const RAMP_TWIN: u8 = 8;

/// The ends of the ramp a Gouraud face snapped to palette `index` shades along.
///
/// The ramp grows from `index` over neighbouring entries of `snap` while each is a darker (below)
/// or lighter (above) shade of the face's own colour: a palette's groups are not all even ramps.
pub(super) fn ramp_around(index: u8, snap: &[(u8, u8, u8); 256]) -> [u8; 2] {
    let colour = |i: u8| {
        let (r, g, b) = snap.get(usize::from(i)).copied().unwrap_or_default();
        [f32::from(r), f32::from(g), f32::from(b)]
    };
    let luma = |[r, g, b]: [f32; 3]| 0.299 * r + 0.587 * g + 0.114 * b;
    let hue = |c: [f32; 3]| c.map(|v| v / (c[0] + c[1] + c[2]).max(1.0));
    let own = colour(index);
    let shade = |i: u8| {
        let ratio = luma(colour(i)) / luma(own).max(1.0);
        let drift = hue(colour(i)).into_iter().zip(hue(own));
        (0.7..=1.35).contains(&ratio) && drift.map(|(a, b)| (a - b).abs()).all(|d| d <= 0.04)
    };
    let mut low = index;
    while let Some(next) = low.checked_sub(1)
        && index - next <= RAMP_REACH
        && shade(next)
        && luma(colour(next)) <= luma(colour(low))
    {
        low = next;
    }
    let mut high = index;
    while let Some(next) = high.checked_add(1)
        && usize::from(next) < SNAP_ENTRIES
        && next - index <= RAMP_REACH
        && shade(next)
        && luma(colour(next)) >= luma(colour(high))
    {
        high = next;
    }
    [low, high]
}

/// The palette entry of [`swatch::SIGNAL_ORANGE`], an effect colour at or above
/// [`SNAP_ENTRIES`].
pub(super) const SIGNAL_ORANGE_ENTRY: u8 = 202;

/// The palette entry of [`swatch::SEA`], the island's water, at or above [`SNAP_ENTRIES`].
const SEA_ENTRY: u8 = 208;

/// The swatches with an entry of their own.
const OWN_ENTRIES: [(Colour, u8); 2] = [
    (swatch::SIGNAL_ORANGE, SIGNAL_ORANGE_ENTRY),
    (swatch::SEA, SEA_ENTRY),
];

/// Snaps `mesh`'s triangles to `snap` and recolours its corner colours to `island`.
///
/// Night-lit faces stay as they are. A face wholly in [`swatch::SIGNAL_ORANGE`] takes
/// `SIGNAL_ORANGE_ENTRY`, one wholly in [`swatch::SEA`] takes `SEA_ENTRY`, and either keeps its
/// corner colours.
pub(super) fn snap_recipe_mesh(
    mut mesh: OpenModelMesh,
    yaw: u8,
    snap: &[(u8, u8, u8); 256],
    island: Option<&IslandPalette>,
) -> OpenModelMesh {
    let mut recoloured = HashMap::new();
    let mut smooth = mesh.smooth.iter_mut().peekable();
    for (triangle, ((_, index), colours)) in mesh
        .triangles
        .iter_mut()
        .zip(&mut mesh.corner_colours)
        .enumerate()
    {
        let shaded = smooth.next_if(|s| s.triangle == triangle);
        if stunt_core::world::is_night_face(*index) {
            continue;
        }
        let own = OWN_ENTRIES
            .iter()
            .find(|(swatch, _)| colours.iter().all(|c| *c == swatch.0));
        if let Some(&(_, entry)) = own {
            *index = entry;
            if let Some(shaded) = shaded {
                shaded.ramp = [entry; 2];
            }
            continue;
        }
        let mean = colours
            .iter()
            .fold([0.0f32; 3], |[r, g, b], &[cr, cg, cb]| {
                [
                    r + f32::from(cr) / 3.0,
                    g + f32::from(cg) / 3.0,
                    b + f32::from(cb) / 3.0,
                ]
            });
        *index = nearest_index_in(mean, snap, 0, SNAP_ENTRIES);
        if let Some(shaded) = shaded {
            shaded.ramp = gouraud_ramp(*index, snap);
        }
        if let Some(island) = island {
            for c in colours.iter_mut() {
                let (r, g, b) = *recoloured
                    .entry(*c)
                    .or_insert_with(|| island.recolour((c[0], c[1], c[2])));
                *c = [r, g, b];
            }
        }
    }
    mesh.yaw_quarters = yaw % 4;
    mesh
}

/// How much a palette entry's loss of chroma against the texel counts beyond plain `OKLab`
/// distance, so a saturated texel keeps its colour rather than snapping to a grey of equal
/// lightness (issue #1865).
const CHROMA_LOSS_WEIGHT: f32 = 2.0;

/// The palette entries a model snaps to: the scene ramps below 200.
///
/// Entries from 200 hold effect colours (orange, magenta, yellow), the sky gradient (224-238,
/// which a film's night fade rewrites) and the interface's, so a texel snapped there drew orange
/// or sky blue (issue #1928).
/// A recipe face wholly in [`swatch::SIGNAL_ORANGE`] (issue #2952) or [`swatch::SEA`] (issue
/// #3450) is the exception.
pub const SNAP_ENTRIES: usize = 200;

/// The [`MODE_13H_PALETTE`] index below [`SNAP_ENTRIES`] nearest `rgb` (0-255 sRGB per channel).
///
/// Nearest in `OKLab`, a palette entry less saturated than `rgb` counting its chroma loss again
/// by `CHROMA_LOSS_WEIGHT`; a tie takes the lowest index.
#[must_use]
pub fn nearest_index(rgb: [f32; 3]) -> u8 {
    nearest_index_in(rgb, &MODE_13H_PALETTE, 0, SNAP_ENTRIES)
}

/// The palette index nearest `rgb`, as `nearest_index` picks, among every entry from
/// `first` on.
///
/// So a sprite cel's pixel never lands on the transparent index 0; a cel may take the
/// effect colours a model may not.
#[must_use]
pub fn nearest_index_from(rgb: [f32; 3], palette: &[(u8, u8, u8); 256], first: usize) -> u8 {
    nearest_index_in(rgb, palette, first, palette.len())
}

/// The index of `palette` in `1..SNAP_ENTRIES` nearest `rgb` (0-255 sRGB per channel).
///
/// Leaves out transparent index 0 and the effect, sky and interface entries from
/// [`SNAP_ENTRIES`] on.
#[must_use]
pub fn nearest_scene_index(rgb: [f32; 3], palette: &[(u8, u8, u8); 256]) -> u8 {
    nearest_index_in(rgb, palette, 1, SNAP_ENTRIES)
}

/// The index of `palette` nearest `rgb` among the entries `first..end`, memoised per thread
/// with each palette entry's `OKLab`: converting every entry for every snapped triangle was nine
/// tenths of the open-model load, and most triangles repeat a colour (issue #2135).
pub(super) fn nearest_index_in(
    rgb: [f32; 3],
    palette: &[(u8, u8, u8); 256],
    first: usize,
    end: usize,
) -> u8 {
    thread_local! {
        static SNAP: std::cell::RefCell<Option<Snapper>> = const { std::cell::RefCell::new(None) };
    }
    SNAP.with_borrow_mut(|cached| {
        let snapper = match cached {
            Some(s) if s.palette == *palette => s,
            _ => cached.insert(Snapper::new(palette)),
        };
        *snapper
            .memo
            .entry((rgb.map(f32::to_bits), first, end))
            .or_insert_with(|| snapper_search(&snapper.lab, rgb, first, end))
    })
}

/// A palette's entries in `OKLab` with their chroma, and the snaps already made against it.
struct Snapper {
    palette: [(u8, u8, u8); 256],
    lab: Vec<[f32; 4]>,
    memo: HashMap<([u32; 3], usize, usize), u8, std::hash::BuildHasherDefault<MemoHasher>>,
}

/// A fast, non-cryptographic hasher (the `FxHash` multiply-rotate mix) for the snap memo, whose keys
/// are the texel's colour bits and palette range: `SipHash` on every triangle was most of the memo's
/// cost (issue #2463). Only the memo's speed depends on it, never a snap's index.
#[derive(Default)]
struct MemoHasher(u64);

impl MemoHasher {
    const SEED: u64 = 0x51_7c_c1_b7_27_22_0a_95;

    fn add(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(Self::SEED);
    }
}

impl std::hash::Hasher for MemoHasher {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.add(u64::from(b));
        }
    }

    fn write_u32(&mut self, i: u32) {
        self.add(u64::from(i));
    }

    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

impl Snapper {
    fn new(palette: &[(u8, u8, u8); 256]) -> Self {
        let lab = palette
            .iter()
            .map(|&(r, g, b)| lab_chroma([f32::from(r), f32::from(g), f32::from(b)]))
            .collect();
        Self {
            palette: *palette,
            lab,
            memo: HashMap::default(),
        }
    }
}

/// The index among `lab[first..end]` nearest `rgb`, counting chroma loss by
/// [`CHROMA_LOSS_WEIGHT`].
fn snapper_search(lab: &[[f32; 4]], rgb: [f32; 3], first: usize, end: usize) -> u8 {
    let rgb_lab = lab_chroma(rgb);
    let dist = |&(_, entry): &(usize, &[f32; 4])| snap_cost(*entry, rgb_lab);
    lab.iter()
        .enumerate()
        .take(end)
        .skip(first)
        .min_by(|x, y| dist(x).total_cmp(&dist(y)))
        .and_then(|(i, _)| u8::try_from(i).ok())
        .unwrap_or(0)
}

/// `rgb` (0-255 sRGB) as `[l, a, b, chroma]` in `OKLab`.
fn lab_chroma(rgb: [f32; 3]) -> [f32; 4] {
    let [l, a, b] = oklab(rgb);
    [l, a, b, a.hypot(b)]
}

/// The squared cost of snapping a colour `rgb_lab` to palette entry `lab` (both
/// `[l, a, b, chroma]`): their `OKLab` distance squared, plus the chroma the colour loses,
/// squared and weighted by [`CHROMA_LOSS_WEIGHT`].
fn snap_cost(lab: [f32; 4], rgb_lab: [f32; 4]) -> f32 {
    let [l2, a2, b2, chroma2] = lab;
    let [l, a, b, chroma] = rgb_lab;
    let loss = (chroma - chroma2).max(0.0);
    let d = [l - l2, a - a2, b - b2];
    CHROMA_LOSS_WEIGHT.mul_add(loss * loss, d[0] * d[0] + d[1] * d[1] + d[2] * d[2])
}

/// The entry of its own that `rgb` (0-255 sRGB) has, if any.
#[cfg(test)]
fn own_entry(rgb: [f32; 3]) -> Option<u8> {
    OWN_ENTRIES
        .iter()
        .find(|(swatch, _)| rgb.map(f32::to_bits) == swatch.0.map(|c| f32::from(c).to_bits()))
        .map(|&(_, entry)| entry)
}

/// How far `rgb` (0-255 sRGB) lies from the palette entry a model snaps it to: the square root
/// of the least [`snap_cost`] over the entries below [`SNAP_ENTRIES`]; `0` for a swatch with an
/// entry of its own.
#[cfg(test)]
pub(crate) fn snap_distance(rgb: [f32; 3], palette: &[(u8, u8, u8); 256]) -> f32 {
    if own_entry(rgb).is_some() {
        return 0.0;
    }
    let rgb_lab = lab_chroma(rgb);
    palette[..SNAP_ENTRIES]
        .iter()
        .map(|&(r, g, b)| {
            snap_cost(
                lab_chroma([f32::from(r), f32::from(g), f32::from(b)]),
                rgb_lab,
            )
        })
        .fold(f32::INFINITY, f32::min)
        .sqrt()
}

/// The index among the entries a model snaps to that is nearest `rgb` (0-255 sRGB).
#[cfg(test)]
pub(crate) fn snap_index(rgb: [f32; 3], palette: &[(u8, u8, u8); 256]) -> usize {
    if let Some(entry) = own_entry(rgb) {
        return usize::from(entry);
    }
    let rgb_lab = lab_chroma(rgb);
    palette[..SNAP_ENTRIES]
        .iter()
        .enumerate()
        .map(|(i, &(r, g, b))| {
            (
                i,
                snap_cost(
                    lab_chroma([f32::from(r), f32::from(g), f32::from(b)]),
                    rgb_lab,
                ),
            )
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(0, |(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_and_white_map_to_their_palette_entries() {
        assert_eq!(
            MODE_13H_PALETTE[usize::from(nearest_index([0.0, 0.0, 0.0]))],
            (0, 0, 0)
        );
        let (r, g, b) = MODE_13H_PALETTE[usize::from(nearest_index([255.0, 255.0, 255.0]))];
        assert!(r > 240 && g > 240 && b > 240);
    }

    #[test]
    fn a_model_skips_the_effect_colours_a_cel_may_take() {
        let magenta = [252.0, 0.0, 252.0];
        assert_eq!(nearest_index(magenta), 30);
        assert_eq!(MODE_13H_PALETTE.get(30), Some(&(248, 108, 176)));
        assert_eq!(nearest_index_from(magenta, &MODE_13H_PALETTE, 0), 209);
        assert_eq!(MODE_13H_PALETTE.get(209), Some(&(252, 0, 252)));
    }

    #[test]
    fn an_exact_or_near_entry_below_200_is_taken_at_its_lowest_index() {
        assert_eq!(nearest_index([128.0, 64.0, 32.0]), 133);
        assert_eq!(nearest_index([120.0, 56.0, 24.0]), 133);
        assert_eq!(MODE_13H_PALETTE.get(133), Some(&(120, 56, 24)));
        // Indices 14, 39 and 214 all hold (116, 104, 104).
        for i in [14, 39, 214] {
            assert_eq!(MODE_13H_PALETTE.get(i), Some(&(116, 104, 104)));
        }
        assert_eq!(nearest_index([116.0, 104.0, 104.0]), 14);
    }

    #[test]
    fn a_saturated_green_keeps_its_colour() {
        // Kenney's roof green snapped by RGB distance to a grey-green of equal lightness.
        let i = nearest_index([97.0, 203.0, 139.0]);
        let (r, g, b) = MODE_13H_PALETTE
            .get(usize::from(i))
            .copied()
            .unwrap_or_default();
        assert!(
            g > r && g > b && u16::from(g) > u16::from(b) + 40,
            "{i}: {r},{g},{b}"
        );
    }

    #[test]
    fn a_pure_red_stays_red() {
        let i = nearest_index([255.0, 0.0, 0.0]);
        let (r, g, b) = MODE_13H_PALETTE
            .get(usize::from(i))
            .copied()
            .unwrap_or_default();
        assert!(r > 150 && g < 100 && b < 100, "{i}: {r},{g},{b}");
    }

    #[test]
    fn a_gouraud_ramp_stops_where_the_palette_stops_being_a_shade() {
        let mut snap = [(0, 0, 0); 256];
        for (i, v) in [(10, 80), (11, 90), (12, 100), (13, 110), (14, 120)] {
            snap[i] = (v, v, v / 2);
        }
        // Too light at 15, and another hue below 10.
        snap[15] = (216, 198, 146);
        snap[9] = (40, 40, 120);
        assert_eq!(ramp_around(12, &snap), [10, 14]);
        assert_eq!(ramp_around(10, &snap), [10, 12]);
        // A lone copy of 12's colour takes 12's ramp.
        snap[100] = snap[12];
        assert_eq!(gouraud_ramp(100, &snap), [10, 14]);
    }

    #[test]
    fn only_own_entry_swatches_reach_an_entry_above_the_ramps() {
        use stunt_core::world::SmoothTriangle;
        use stunt_gen::colour::swatch;
        let mut mesh = OpenModelMesh::default();
        for &(_, colour) in swatch::ALL {
            mesh.triangles.push(([[0.0; 3]; 3], 0));
            mesh.corner_colours.push([colour.0; 3]);
        }
        let smooth_orange = mesh.triangles.len();
        mesh.triangles.push(([[0.0; 3]; 3], 0));
        mesh.corner_colours.push([swatch::SIGNAL_ORANGE.0; 3]);
        mesh.smooth.push(SmoothTriangle {
            triangle: smooth_orange,
            normals: [[0.0, 1.0, 0.0]; 3],
            ramp: [0; 2],
        });
        let island = crate::island_features::parse_palette("anchors = [[96, 178, 80]]")
            .expect("parses")
            .expect("has anchors");
        let snap = island.apply(&MODE_13H_PALETTE);
        let after = snap_recipe_mesh(mesh, 0, &snap, Some(&island));
        assert_eq!(after.smooth[0].ramp, [SIGNAL_ORANGE_ENTRY; 2]);
        for (&(name, colour), ((_, index), corners)) in swatch::ALL
            .iter()
            .zip(after.triangles.iter().zip(&after.corner_colours))
        {
            if let Some(&(_, entry)) = OWN_ENTRIES.iter().find(|(own, _)| *own == colour) {
                assert_eq!(*index, entry, "{name}");
                assert_eq!(*corners, [colour.0; 3], "{name} keeps its colour");
            } else {
                assert!(usize::from(*index) < SNAP_ENTRIES, "{name} took {index}");
            }
        }
        for (swatch, entry) in OWN_ENTRIES {
            assert_eq!(MODE_13H_PALETTE[usize::from(entry)], swatch.0.into());
        }
    }
}
