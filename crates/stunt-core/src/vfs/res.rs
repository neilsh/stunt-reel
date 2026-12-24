//! Parser for `.RES` archive containers.
//!
//! Reference specification: `# [FMT-RES-HEADER]`, `[fmt res]`, `RIPRES.C`.
//! Governed by architectural invariant:
//! - `[I8]` Uppercase DOS 8.3 filename normalization

use crate::contracts::vfs::{ArchiveFormat, VfsArchive, VfsEntry};
use crate::reader::ByteReader;
use crate::vfs::{VfsError, check_non_decreasing, offset_add, offset_u32};

/// The raw split of a `.RES` container: its `res_index` and every data region.
///
/// Region 0 is kept: a prop archive's name table, or a scenery archive's first payload.
/// Item `n` of the archive, in the sense of a `.ALL` chunk id, is region `n - 1`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResRegions<'a> {
    /// Byte `0x0002` of the file (`res_index` in `research/formats/res.ksy`).
    pub index: u8,
    /// `data[ofs[i]..ofs[i+1]]` for every adjacent pair of table offsets, in table order.
    pub regions: Vec<&'a [u8]>,
}

/// Splits a `.RES` container into its `res_index` and raw data regions.
///
/// Applies the header and offset-table checks of [`parse_res`] and nothing else: no region
/// is named or classified. A table with fewer than two offsets yields no regions.
///
/// # Errors
/// The same as [`parse_res`].
pub fn res_regions(data: &[u8]) -> Result<ResRegions<'_>, VfsError> {
    if data.len() < 8 {
        return Err(VfsError::UnexpectedEof {
            expected: 8,
            actual: data.len(),
        });
    }

    if let &[m0, m1, ..] = data
        && [m0, m1] != *b"RS"
    {
        return Err(VfsError::InvalidMagic {
            expected: "RS",
            actual: [m0, m1],
        });
    }

    let mut head = ByteReader::at(data, 2);
    let index = head.read_u8()?;
    let _item_count = head.read_u8()?;
    let ofs0 = head.read_u32_le()? as usize;

    if ofs0 < 8 {
        return Err(VfsError::InvalidOffsetTable {
            reason: format!("ofs[0] ({ofs0}) must be >= 8"),
        });
    }

    if ofs0 > data.len() {
        return Err(VfsError::UnexpectedEof {
            expected: ofs0,
            actual: data.len(),
        });
    }

    if !ofs0.is_multiple_of(4) {
        return Err(VfsError::InvalidOffsetTable {
            reason: format!("ofs[0] ({ofs0}) is not 4-byte aligned"),
        });
    }

    // `ofs0 >= 8`, so the quotient is at least 2.
    let n = (ofs0 / 4).saturating_sub(1);
    if n < 2 {
        // Table does not have enough offsets to bound a single region
        return Ok(ResRegions {
            index,
            regions: Vec::new(),
        });
    }

    let mut offsets = Vec::with_capacity(n);
    let mut table = ByteReader::at(data, 4);
    for _ in 0..n {
        offsets.push(table.read_u32_le()? as usize);
    }

    // Offset table integrity checks
    for &off in &offsets {
        if off > data.len() {
            return Err(VfsError::UnexpectedEof {
                expected: off,
                actual: data.len(),
            });
        }
    }

    check_non_decreasing(&offsets)?;

    // Bounds and order were checked above, so `get` only fails on a broken invariant.
    let regions = offsets
        .iter()
        .zip(offsets.iter().skip(1))
        .map(|(&start, &end)| {
            data.get(start..end).ok_or(VfsError::UnexpectedEof {
                expected: end,
                actual: data.len(),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(ResRegions { index, regions })
}

/// The null-separated strings of a name table, or none when one is not printable ASCII.
///
/// Every NUL-terminated string is one entry, empty ones included, so each keeps its position.
/// Region 0 of a prop archive is the table; string `N` names region `N` (`research/formats/res.md` § 3.1).
fn name_strings(name_slice: &[u8]) -> Vec<String> {
    let mut segments: Vec<&[u8]> = name_slice.split(|&b| b == 0).collect();
    // A terminator ends its string; it does not start another.
    if segments.last().is_some_and(|s| s.is_empty()) {
        segments.pop();
    }
    segments
        .into_iter()
        .map(|segment| {
            segment
                .iter()
                .all(|&b| b.is_ascii_graphic() || b == b' ')
                .then(|| segment.iter().map(|&b| char::from(b)).collect())
        })
        .collect::<Option<Vec<String>>>()
        .unwrap_or_default()
}

/// The name strings of a split `.RES` container, string 0 (the category title) included.
///
/// String `N` names region `N`, so a shape id `(index << 8) | (N + 1)` is named by `names[N]`.
/// An archive with no name table (a scenery archive) gives an empty list.
#[must_use]
pub fn res_names(regions: &ResRegions<'_>) -> Vec<String> {
    regions
        .regions
        .first()
        .map_or_else(Vec::new, |name_slice| name_strings(name_slice))
}

/// The retail file stem of a `.RES` index (`research/formats/res.md` § 3.3), or `None` for an index it does not list.
#[must_use]
pub fn res_archive_stem(index: u8) -> Option<&'static str> {
    Some(match index {
        0x01 => "GAME",
        0x02 => "SCENERY1",
        0x03 => "SCENERY2",
        0x04 => "SCENERY3",
        0x05 => "SCENERY4",
        0x06 => "SCENERY5",
        0x07 => "SCENERY6",
        0x1F => "FASTSPR",
        0x3A => "PRODTOOL",
        0x3B => "ACTORS",
        0x3C => "LETTERS",
        0x3D => "MARKERS",
        0x3E => "MILITARY",
        0x3F => "MISCELLA",
        0x40 => "STRUCTUR",
        0x41 => "VEHICLES",
        0x7F => "PLANES",
        0x80 => "SPRITES",
        0x81 => "ANIMS",
        0x90 => "SCENES",
        0xBF => "DIALOG",
        _ => return None,
    })
}

/// Unpacks a `.RES` container archive into an in-memory [`VfsArchive`].
///
/// Layout: `research/formats/res.ksy` (`[FMT-RES-HEADER]`).
///
/// # Parser policy
/// - Only `ofs[0]` and the offset table are trusted, as checked by [`res_regions`]; `item_count`
///   is ignored (`res_index` is not used here).
/// - Region 0 is the null-separated ASCII name table; its string 0 is the category title, so
///   payload $i$ (region $i + 1$) takes string $i + 1$ (`research/formats/res.md` § 3.1).
/// - Names are trimmed and upper-cased. A payload with no string, an empty one, or any non-ASCII
///   name table gets `format!("{i:04X}.BIN")`.
///
/// # Errors
/// - [`VfsError::UnexpectedEof`] if `data` is shorter than 8 bytes, `ofs[0]` or any table
///   offset points past the end of `data`, or the offset table is cut short.
/// - [`VfsError::InvalidMagic`] if `data` does not begin with `b"RS"`.
/// - [`VfsError::InvalidOffsetTable`] if `ofs[0]` is below 8 or not 4-byte aligned, the
///   offsets are not non-decreasing, or a payload starts past `u32::MAX`.
pub fn parse_res(data: &[u8]) -> Result<VfsArchive, VfsError> {
    let split = res_regions(data)?;
    // Region 0 is the name table; each later region is one payload. Regions are contiguous
    // from ofs[0], which the split has already checked.
    let Some((&name_slice, payloads)) = split.regions.split_first() else {
        return Ok(VfsArchive::new(ArchiveFormat::Res));
    };
    let mut start = offset_add(
        ByteReader::at(data, 4).read_u32_le()? as usize,
        name_slice.len(),
    )?;

    let names = name_strings(name_slice);

    let mut archive = VfsArchive::new(ArchiveFormat::Res);

    for (i, &payload) in payloads.iter().enumerate() {
        let name = if let Some(raw_name) = i.checked_add(1).and_then(|n| names.get(n)) {
            let trimmed = raw_name.trim();
            if trimmed.is_empty() {
                format!("{i:04X}.BIN")
            } else {
                trimmed.to_ascii_uppercase()
            }
        } else {
            format!("{i:04X}.BIN")
        };

        let entry = VfsEntry {
            name,
            data: payload.to_vec(),
            source_offset: offset_u32(start)?,
            was_compressed: false,
        };
        start = offset_add(start, payload.len())?;
        archive.insert(entry);
    }

    Ok(archive)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_strings_keep_the_position_of_an_empty_string() {
        assert_eq!(name_strings(b"A B\0\0C\0"), ["A B", "", "C"]);
        assert_eq!(name_strings(b"A\0C"), ["A", "C"]);
        assert_eq!(name_strings(b"A\0\0"), ["A", ""]);
        assert_eq!(name_strings(b"\0"), [""]);
        assert!(name_strings(b"").is_empty());
    }

    #[test]
    fn name_strings_are_empty_when_any_string_is_not_printable_ascii() {
        for table in [&b"A\0\xC9\0"[..], b"A\0B\n\0", b"\x80", b"A\0B\t"] {
            assert!(name_strings(table).is_empty(), "{table:?}");
        }
    }
}
