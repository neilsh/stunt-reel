//! Smoke columns as the modern look's particle smoke sees them: each slot whose shape draws
//! `SMOKE.BIN`'s cels, a column of sprites swept by the film clock (selector `0x10`,
//! `research/playone-exe/sod-animate.md` § 2), with the ground under it and the solids round it.
//!
//! A column has no age: its cels loop from the clock for as long as the slot stands, so the
//! particles that replace them are a steady stream drawn from the tick alone (`[I4]`).
//! `docs/modern-look-particles.md` describes the rules.

use crate::contracts::ShapeSprite;

use super::blast::{BlastGround, BlastSolid};
use super::frame::DrawSource;

/// The bank word `SMOKE.BIN`'s cels follow: the film clock times 4,096 (`smokevar`).
pub const SMOKE_SELECTOR: u16 = 0x10;

/// `SMOKE.BIN`'s four cels, which each of its sprites sweeps in its own rotation.
pub const SMOKE_CELS: [u16; 4] = [0x1F11, 0x1F12, 0x1F13, 0x1F14];

/// Whether `sprite` is a puff of a smoke column: a table of `SMOKE.BIN`'s four cels, in any
/// order, swept by the clock word. Shape `0x7E49`'s eight-frame table, also swept by the
/// clock, is not one.
#[must_use]
pub fn is_smoke(sprite: &ShapeSprite) -> bool {
    sprite.selector == SMOKE_SELECTOR
        && sprite.frames.len() == SMOKE_CELS.len()
        && SMOKE_CELS.iter().all(|cel| sprite.frames.contains(cel))
}

/// One puff of a [`SmokeDraw`]: one of its slot's smoke sprites.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SmokePuff {
    /// The sprite's index among its shape's [`crate::contracts::shape::SodModelIr::sprites`].
    pub ordinal: u16,
    /// The cel's centre in world `[I1]` metres.
    pub centre: [f32; 3],
    /// The cel's side in metres.
    pub size: f32,
}

/// One smoke column of a [`super::SceneFrame`]: every smoke sprite of one slot.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeDraw {
    /// The slot whose shape draws it.
    pub source: DrawSource,
    /// Index into [`super::SceneFrame::actors`] of that slot's draw.
    pub actor: usize,
    /// Its puffs from the lowest centre to the highest, a tie in shape order.
    pub puffs: Vec<SmokePuff>,
    /// The column's foot, in world `[I1]` metres: its lowest puff's centre.
    pub foot: [f32; 3],
    /// Its side in metres: the larger of its height, foot to top puff, and its largest puff.
    pub size: f32,
    /// The ground round the foot.
    pub ground: BlastGround,
    /// The placements' and view-facing props' solids within [`super::BLAST_SOLID_REACH`] sizes
    /// of the foot, what it rises from left out ([`super::blast_solids`]); no actor is one.
    pub solids: Vec<BlastSolid>,
    /// The extent boxes of the actors beside the column ([`super::beside`]) that the walk
    /// paints before its slot: the game draws its cels over them.
    pub earlier: Vec<BlastSolid>,
    /// The extent boxes of the actors the walk paints after its slot.
    pub later: Vec<BlastSolid>,
    /// [`Self::solids`] and those along the line to the film camera's eye; empty without an
    /// [`Self::earlier`] actor.
    pub sight: Vec<BlastSolid>,
}

/// A smoke column's puffs and extent ([`smoke_column`]).
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeColumn {
    /// The puffs from the lowest centre to the highest.
    pub puffs: Vec<SmokePuff>,
    /// The lowest puff's centre, in world `[I1]` metres.
    pub foot: [f32; 3],
    /// The side in metres: the larger of the height, foot to top puff, and the largest puff.
    pub size: f32,
}

/// The puffs of one column, sorted from the lowest centre to the highest (stable, so a tie
/// keeps shape order), with the column's foot and side; `None` when `puffs` is empty.
#[must_use]
pub fn smoke_column(mut puffs: Vec<SmokePuff>) -> Option<SmokeColumn> {
    puffs.sort_by(|a, b| a.centre[1].total_cmp(&b.centre[1]));
    let foot = puffs.first()?.centre;
    let top = puffs.last()?.centre;
    let height = foot
        .iter()
        .zip(top)
        .map(|(a, b)| (b - a) * (b - a))
        .sum::<f32>()
        .sqrt();
    let widest = puffs.iter().map(|p| p.size).fold(0.0, f32::max);
    Some(SmokeColumn {
        puffs,
        foot,
        size: height.max(widest),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::VisibilityCondition;

    fn sprite(selector: u16, frames: Vec<u16>) -> ShapeSprite {
        ShapeSprite {
            anchor: [0.0; 3],
            size: 1.0,
            selector,
            frames,
            visibility: VisibilityCondition::Always,
        }
    }

    #[test]
    fn smoke_is_smoke_bins_four_cels_on_the_clock_word() {
        assert!(is_smoke(&sprite(
            0x10,
            vec![0x1F13, 0x1F14, 0x1F11, 0x1F12]
        )));
        // An explosion's table, the clock's eight-frame 0x7E49 table and a single cel are not.
        assert!(!is_smoke(&sprite(0x16, SMOKE_CELS.to_vec())));
        assert!(!is_smoke(&sprite(0x10, (0x1F11..0x1F19).collect())));
        assert!(!is_smoke(&sprite(0x10, vec![0x1F11])));
        assert!(!is_smoke(&sprite(
            0x10,
            vec![0x1F11, 0x1F11, 0x1F12, 0x1F13]
        )));
    }

    #[test]
    fn a_column_runs_from_its_lowest_puff_and_spans_its_height() {
        let puff = |ordinal, y, size| SmokePuff {
            ordinal,
            centre: [1.0, y, 2.0],
            size,
        };
        let SmokeColumn { puffs, foot, size } = smoke_column(vec![
            puff(0, 0.2, 0.5),
            puff(2, 6.0, 0.4),
            puff(1, 3.0, 2.0),
        ])
        .expect("a column");
        assert_eq!(
            puffs.iter().map(|p| p.ordinal).collect::<Vec<_>>(),
            [0, 1, 2]
        );
        assert_eq!(foot, [1.0, 0.2, 2.0]);
        assert!((size - 5.8).abs() < 1e-5);
        let SmokeColumn { size, .. } = smoke_column(vec![puff(0, 0.0, 3.0)]).expect("one puff");
        assert_eq!(size, 3.0);
        assert!(smoke_column(Vec::new()).is_none());
    }
}
