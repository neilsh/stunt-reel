//! Shape labels for the diagnostic look: the name and archive item behind a shape id.
//!
//! A prop archive's name table names its regions (`research/formats/res.md` § 3.1), so a shape
//! id `(index << 8) | item` has the name at string `item - 1`. Scenery archives have no names.

use std::collections::HashMap;

use crate::vfs::{ResRegions, res_archive_stem, res_names};

/// Shape names read from prop `.RES` archives, keyed by shape id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShapeNames {
    names: HashMap<u16, String>,
}

impl ShapeNames {
    /// Names every region of each prop archive (index above `0x0F`) that has a name string.
    ///
    /// String 0, the category title, names no shape: region 0 is the name table itself.
    #[must_use]
    pub fn from_regions(archives: &[ResRegions<'_>]) -> Self {
        let mut names = HashMap::new();
        for archive in archives.iter().filter(|archive| archive.index > 0x0F) {
            for (region, name) in res_names(archive).into_iter().enumerate().skip(1) {
                let Some(item) = region.checked_add(1).and_then(|n| u8::try_from(n).ok()) else {
                    break;
                };
                let trimmed = name.trim();
                if !trimmed.is_empty() {
                    let id = (u16::from(archive.index) << 8) | u16::from(item);
                    names.insert(id, trimmed.to_ascii_uppercase());
                }
            }
        }
        Self { names }
    }

    /// The upper-cased name of a shape id, when its archive names it.
    #[must_use]
    pub fn name(&self, id: u16) -> Option<&str> {
        self.names.get(&id).map(String::as_str)
    }
}

/// The two label lines of a shape id: its name when known, then `ARCHIVE #N`.
///
/// `N` is the region index (`item - 1`), the number the research notes use. An index the
/// retail catalog does not list reads `RES 0xNN #N`.
#[must_use]
pub fn label_lines(id: u16, names: &ShapeNames) -> (Option<String>, String) {
    let index = (id >> 8) as u8;
    let number = (id & 0xFF).saturating_sub(1);
    let archive =
        res_archive_stem(index).map_or_else(|| format!("RES 0x{index:02X}"), str::to_string);
    (
        names.name(id).map(str::to_string),
        format!("{archive} #{number}"),
    )
}
