//! LZEXE 0.91 unpacking: the load image a packed DOS executable such as `PLAYONE.EXE` holds.
//!
//! A port of `python/stunt_reel/unlzexe.py`'s `unpack`, without the relocation table, which
//! nothing here reads (`research/formats/concepts/compression.md`).

/// The 0.91 loader's code at `CS:000E` (`push es; push cs; pop ds; mov cx,[000C]; ...`).
/// Patch #3 builds carry it one byte later, after a `push ax`.
const LOADER_CODE: [u8; 23] = [
    0x06, 0x0e, 0x1f, 0x8b, 0x0e, 0x0c, 0x00, 0x8b, 0xf1, 0x4e, 0x89, 0xf7, 0x8c, 0xdb, 0x03, 0x1e,
    0x0a, 0x00, 0x8e, 0xc3, 0xfd, 0xf3, 0xa4,
];
/// The loader code's usual offset from the loader's start.
const LOADER_ENTRY: usize = 0x0E;
/// `push ax`, the byte a Patch #3 build puts before the loader code.
const PUSH_AX: u8 = 0x50;

/// An unpacked load image and the stack segment its loader sets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LzexeImage {
    /// The load image, without an MZ header.
    pub image: Vec<u8>,
    /// The initial `SS` the loader sets, in paragraphs from the image's start.
    pub ss: u16,
}

/// Why an executable could not be unpacked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum LzexeError {
    /// No `LZ91` signature at `0x1C`.
    #[error("not an LZEXE 0.91 executable")]
    NotLzexe,
    /// The loader code was not found.
    #[error("no LZEXE 0.91 loader found")]
    NoLoader,
    /// The file ended inside the header, the loader or the compressed stream.
    #[error("truncated LZEXE 0.91 executable")]
    Truncated,
    /// A back-reference reaches before the start of the output.
    #[error("LZEXE back-reference before the start of the output")]
    BadReference,
}

/// Unpacks an LZEXE 0.91 executable.
///
/// # Errors
///
/// [`LzexeError`] for a file that is not LZEXE 0.91 or is cut short or corrupt.
pub fn unpack(exe: &[u8]) -> Result<LzexeImage, LzexeError> {
    if exe.get(0x1C..0x20) != Some(b"LZ91".as_slice()) {
        return Err(LzexeError::NotLzexe);
    }
    let hdr_par = usize::from(word(exe, 8)?);
    let cs = usize::from(word(exe, 0x16)?);
    let start = hdr_par.checked_mul(16).ok_or(LzexeError::Truncated)?;
    let loader = find_loader(exe, start, cs)?;
    let ss = word(exe, loader.checked_add(6).ok_or(LzexeError::Truncated)?)?;
    let image = decompress(exe, start)?;
    Ok(LzexeImage { image, ss })
}

/// The little-endian word at `at`.
fn word(d: &[u8], at: usize) -> Result<u16, LzexeError> {
    let end = at.checked_add(2).ok_or(LzexeError::Truncated)?;
    d.get(at..end)
        .and_then(|b| b.first_chunk::<2>())
        .map(|b| u16::from_le_bytes(*b))
        .ok_or(LzexeError::Truncated)
}

/// Whether the loader code sits in `d` with the loader starting at `start`, at its usual
/// entry or one byte later after a `push ax`.
fn loader_at(d: &[u8], start: usize) -> bool {
    let code_at = |at: usize| {
        at.checked_add(LOADER_CODE.len())
            .and_then(|end| d.get(at..end))
            == Some(LOADER_CODE.as_slice())
    };
    let Some(usual) = start.checked_add(LOADER_ENTRY) else {
        return false;
    };
    code_at(usual) || (d.get(usual) == Some(&PUSH_AX) && usual.checked_add(1).is_some_and(code_at))
}

/// The loader's file offset: at the entry `CS`, else the one paragraph that holds it.
fn find_loader(d: &[u8], body: usize, cs: usize) -> Result<usize, LzexeError> {
    let at = cs
        .checked_mul(16)
        .and_then(|c| c.checked_add(body))
        .ok_or(LzexeError::NoLoader)?;
    if loader_at(d, at) {
        return Ok(at);
    }
    let mut from = body;
    while let Some(found) = d
        .get(from..)
        .and_then(|rest| {
            rest.windows(LOADER_CODE.len())
                .position(|w| w == LOADER_CODE)
        })
        .and_then(|p| p.checked_add(from))
    {
        for entry in [LOADER_ENTRY, LOADER_ENTRY.saturating_add(1)] {
            if let Some(start) = found.checked_sub(entry)
                && start >= body
                && (start.wrapping_sub(body)) % 16 == 0
                && loader_at(d, start)
            {
                return Ok(start);
            }
        }
        from = found.saturating_add(1);
    }
    Err(LzexeError::NoLoader)
}

/// The LZ91 bit stream's reader: a 16-bit buffer refilled from the byte stream.
struct Bits<'a> {
    d: &'a [u8],
    p: usize,
    buf: u16,
    count: u8,
}

impl Bits<'_> {
    fn byte(&mut self) -> Result<u8, LzexeError> {
        let b = *self.d.get(self.p).ok_or(LzexeError::Truncated)?;
        self.p = self.p.saturating_add(1);
        Ok(b)
    }

    fn bit(&mut self) -> Result<bool, LzexeError> {
        let b = self.buf & 1 == 1;
        self.count = self.count.saturating_sub(1);
        if self.count == 0 {
            self.buf = word(self.d, self.p)?;
            self.p = self.p.saturating_add(2);
            self.count = 16;
        } else {
            self.buf >>= 1;
        }
        Ok(b)
    }
}

/// Runs the LZ91 bit stream that begins at `start`.
fn decompress(d: &[u8], start: usize) -> Result<Vec<u8>, LzexeError> {
    let mut s = Bits {
        d,
        p: start.saturating_add(2),
        buf: word(d, start)?,
        count: 16,
    };
    let mut o: Vec<u8> = Vec::new();
    loop {
        if s.bit()? {
            o.push(s.byte()?);
            continue;
        }
        let (back, length) = if s.bit()? {
            let lo = usize::from(s.byte()?);
            let hi = usize::from(s.byte()?);
            // A 13-bit distance: `lo`, then `hi`'s top five bits, counted back from 0x2000.
            let back = 0x2000usize.saturating_sub(lo | ((hi & !0x07) << 5));
            let mut length = (hi & 0x07).saturating_add(2);
            if length == 2 {
                length = usize::from(s.byte()?);
                if length == 0 {
                    break;
                }
                if length == 1 {
                    continue;
                }
                length = length.saturating_add(1);
            }
            (back, length)
        } else {
            let hi = usize::from(s.bit()?);
            let lo = usize::from(s.bit()?);
            let length = ((hi << 1) | lo).saturating_add(2);
            (256usize.saturating_sub(usize::from(s.byte()?)), length)
        };
        let from = o.len().checked_sub(back).ok_or(LzexeError::BadReference)?;
        for k in 0..length {
            let b = *o
                .get(from.checked_add(k).ok_or(LzexeError::BadReference)?)
                .ok_or(LzexeError::BadReference)?;
            o.push(b);
        }
    }
    Ok(o)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Packs `literals` as an LZ91 stream of literal bits only, then a copy of `copy` bytes
    /// from `back` bytes before the end, then the end marker.
    fn stream(literals: &[u8], back: u8, copy: u8) -> Vec<u8> {
        // Bits, in order: 1 per literal; then 0,0,hi,lo for a short copy; then 0,1 and a
        // long-form end (`hi & 7 == 0`, length byte 0).
        let mut bits: Vec<bool> = literals.iter().map(|_| true).collect();
        let short = copy.checked_sub(2).expect("copy of 2..=5");
        bits.extend([false, false, short & 2 != 0, short & 1 != 0]);
        bits.extend([false, true]);
        // Bytes the stream reads between bit words, in the order it reads them.
        let mut bytes: Vec<u8> = literals.to_vec();
        bytes.push(0u8.wrapping_sub(back));
        bytes.extend([0, 0, 0]);
        // Lay out: first word of bits, then bytes; this test needs fewer than 16 bits plus
        // the refill, so it puts all bits in the first word and pads a spare word after.
        assert!(bits.len() < 16);
        let mut w = 0u16;
        for (i, &b) in bits.iter().enumerate() {
            if b {
                w |= 1 << i;
            }
        }
        let mut out = w.to_le_bytes().to_vec();
        out.extend(bytes);
        out
    }

    #[test]
    fn decompress_copies_literals_and_back_references() {
        let d = stream(b"ab", 2, 3);
        assert_eq!(decompress(&d, 0).unwrap(), b"ababa");
    }

    #[test]
    fn decompress_refuses_a_reference_before_the_start() {
        let d = stream(b"a", 4, 2);
        assert_eq!(decompress(&d, 0), Err(LzexeError::BadReference));
    }

    #[test]
    fn unpack_refuses_a_plain_executable() {
        let mut exe = vec![0u8; 0x40];
        exe[..2].copy_from_slice(b"MZ");
        assert_eq!(unpack(&exe), Err(LzexeError::NotLzexe));
    }

    #[test]
    fn unpack_finds_the_loader_and_its_stack_segment() {
        // Header of 2 paragraphs, body = stream, loader paragraph-aligned after it at CS.
        let body = stream(b"xy", 1, 2);
        let mut exe = vec![0u8; 0x20];
        exe[..2].copy_from_slice(b"MZ");
        exe[8..10].copy_from_slice(&2u16.to_le_bytes());
        exe[0x1C..0x20].copy_from_slice(b"LZ91");
        exe.extend(&body);
        while !exe.len().is_multiple_of(16) {
            exe.push(0);
        }
        let cs = u16::try_from((exe.len() - 0x20) / 16).unwrap();
        exe[0x16..0x18].copy_from_slice(&cs.to_le_bytes());
        let mut loader = vec![0u8; LOADER_ENTRY];
        loader[6..8].copy_from_slice(&0x1234u16.to_le_bytes());
        loader.extend(LOADER_CODE);
        exe.extend(loader);
        let unpacked = unpack(&exe).unwrap();
        assert_eq!(unpacked.image, b"xyyy");
        assert_eq!(unpacked.ss, 0x1234);
    }
}
