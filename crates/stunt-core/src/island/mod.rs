//! The island as `PLAYONE.EXE` holds it: the scenery tree and the authored anchor table in
//! its unpacked load image (ADR 0067; `research/formats/auxiliary/scenery.md` and
//! `anchorpt.md` section 1).
//!
//! [`PlayerIsland::from_exe`] is the whole interface: it unpacks the executable and returns
//! the tree, as [`crate::world::SceneryTree::Image`] reads it, and the anchor table.

pub mod lzexe;

pub use lzexe::{LzexeError, LzexeImage, unpack};

/// Bytes per anchor record.
const ANCHOR_RECORD: usize = 28;
/// Anchor records the game images hold (`anchorpt.md` section 1).
const ANCHOR_RECORDS: usize = 231;

/// A `PLAYONE` build whose anchor table has been located, by its unpacked image length.
struct KnownBuild {
    /// The unpacked load image's length in bytes.
    image_len: usize,
    /// Image offset of anchor record 0.
    anchors: usize,
    /// The build's name, for messages.
    name: &'static str,
}

/// The builds whose image offsets are recorded in `research/formats/auxiliary/anchorpt.md`
/// section 1 and `scenery.md` section 1.
const KNOWN_BUILDS: [KnownBuild; 2] = [
    KnownBuild {
        image_len: 200_524,
        anchors: 0x15D44,
        name: "unpatched",
    },
    KnownBuild {
        image_len: 192_028,
        anchors: 0x14BF4,
        name: "Patch #3",
    },
];

/// The island read from a `PLAYONE.EXE`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerIsland {
    /// The scenery tree, 16-bit words from the stack segment to the image's end.
    pub tree: Vec<u8>,
    /// The 231 authored anchor records, 28 bytes each, as `ANCHORPT.DAT` lays them out
    /// ([`crate::anchor::parse_anchor_table`] reads them).
    pub anchor_table: Vec<u8>,
    /// Which build the image is, for messages.
    pub build: &'static str,
}

/// Why a `PLAYONE.EXE` gave no island.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PlayerIslandError {
    /// The executable did not unpack.
    #[error("unpack: {0}")]
    Unpack(#[from] LzexeError),
    /// The image is not a build whose tables are located.
    #[error("unknown PLAYONE build: neither the unpatched nor the Patch #3 image")]
    UnknownBuild,
    /// The stack segment or anchor table lies past the image's end.
    #[error("PLAYONE image too short for its tables")]
    Truncated,
}

impl PlayerIsland {
    /// Unpacks `exe` and reads its island.
    ///
    /// # Errors
    ///
    /// [`PlayerIslandError`] for an executable that does not unpack or is not a known build.
    pub fn from_exe(exe: &[u8]) -> Result<Self, PlayerIslandError> {
        Self::from_image(&unpack(exe)?)
    }

    /// Reads the island from an unpacked image.
    ///
    /// # Errors
    ///
    /// [`PlayerIslandError::UnknownBuild`] for an image of no known length, and
    /// [`PlayerIslandError::Truncated`] when its tables lie past its end.
    pub fn from_image(unpacked: &LzexeImage) -> Result<Self, PlayerIslandError> {
        let image = &unpacked.image;
        let build = KNOWN_BUILDS
            .iter()
            .find(|b| b.image_len == image.len())
            .ok_or(PlayerIslandError::UnknownBuild)?;
        let tree_start = usize::from(unpacked.ss).saturating_mul(16);
        let tree = image
            .get(tree_start..)
            .filter(|t| !t.is_empty())
            .ok_or(PlayerIslandError::Truncated)?;
        let table_end = ANCHOR_RECORDS
            .checked_mul(ANCHOR_RECORD)
            .and_then(|len| len.checked_add(build.anchors))
            .ok_or(PlayerIslandError::Truncated)?;
        let table = image
            .get(build.anchors..table_end)
            .ok_or(PlayerIslandError::Truncated)?;
        Ok(Self {
            tree: tree.to_vec(),
            anchor_table: table.to_vec(),
            build: build.name,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anchor::{AnchorPoint, parse_anchor_table};

    fn image(len: usize, ss: u16) -> LzexeImage {
        let mut image = vec![0u8; len];
        // Anchor 0 of the unpatched table: x = 7, y = -3, z = 9.
        image[0x15D44..0x15D46].copy_from_slice(&7i16.to_le_bytes());
        image[0x15D46..0x15D48].copy_from_slice(&(-3i16).to_le_bytes());
        image[0x15D48..0x15D4A].copy_from_slice(&9i16.to_le_bytes());
        LzexeImage { image, ss }
    }

    #[test]
    fn from_image_reads_the_tree_and_anchors_of_a_known_build() {
        let island = PlayerIsland::from_image(&image(200_524, 0x2286)).unwrap();
        assert_eq!(island.tree.len(), 200_524 - 0x22860);
        let anchors = parse_anchor_table(&island.anchor_table);
        assert_eq!(anchors.len(), 231);
        assert_eq!(anchors[0], AnchorPoint { x: 7, y: -3, z: 9 });
        assert_eq!(island.build, "unpatched");
    }

    #[test]
    fn from_image_refuses_an_unknown_build() {
        assert_eq!(
            PlayerIsland::from_image(&image(200_600, 0x2286)),
            Err(PlayerIslandError::UnknownBuild)
        );
    }

    #[test]
    fn from_image_refuses_a_stack_segment_past_the_end() {
        assert_eq!(
            PlayerIsland::from_image(&image(200_524, 0xFFFF)),
            Err(PlayerIslandError::Truncated)
        );
    }
}
