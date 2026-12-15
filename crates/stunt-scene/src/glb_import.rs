//! Reading a `.glb` and the images it references through an [`OpenAssets`] source, as
//! `gltf::import` reads them from disk (issue #2135).

use crate::LoadError;
use crate::assets::{OpenAssets, normalise};

/// A glTF document with its buffers' bytes and its images decoded.
pub type Import = (gltf::Document, Vec<Vec<u8>>, Vec<Texture>);

/// A decoded image: 8-bit RGB or RGBA texels row by row, or, for any other layout, its bytes
/// with `channels` 0, which nothing samples.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Texture {
    /// Width in texels.
    pub width: u32,
    /// Height in texels.
    pub height: u32,
    /// 3 for RGB, 4 for RGBA, 0 for a layout the fitter does not sample.
    pub channels: usize,
    /// The texel bytes, `channels` per texel.
    pub pixels: Vec<u8>,
}

/// Imports the `.glb` at `key`: its `BIN` chunk as the buffer, and each image from a buffer
/// view or a URI relative to the file's folder (percent-decoded), decoded as PNG.
///
/// # Errors
/// Names `key` when the file is absent, does not parse, or references a buffer or image that
/// is absent, a `data:` or other scheme URI, or an image that does not decode.
pub fn import(assets: &OpenAssets<'_>, key: &str) -> Result<Import, LoadError> {
    let at = |message: String| LoadError::at(key.to_owned(), LoadError::message(message));
    let bytes = assets.bytes(key)?.ok_or_else(|| {
        LoadError::Asset(crate::AssetError::NotFound {
            key: key.to_owned(),
        })
    })?;
    let gltf::Gltf { document, mut blob } = gltf::Gltf::from_slice(&bytes)
        .map_err(|e| LoadError::at(key.to_owned(), LoadError::message(e.to_string())))?;
    let folder = key.rsplit_once('/').map_or("", |(dir, _)| dir);
    // A `data:` URI's bytes, or the asset a relative URI names.
    let uri_bytes = |uri: &str| -> Result<Vec<u8>, LoadError> {
        if let Some(rest) = uri.strip_prefix("data:") {
            let payload = rest.split_once(";base64,").map_or(rest, |(_, b)| b);
            return base64(payload).ok_or_else(|| at("bad base64 in a data: URI".to_owned()));
        }
        if uri.contains(':') {
            return Err(at(format!("unsupported URI scheme in {uri:?}")));
        }
        let k = normalise(&format!("{folder}/{}", percent_decode(uri)));
        assets
            .bytes(&k)?
            .ok_or_else(|| LoadError::Asset(crate::AssetError::NotFound { key: k.clone() }))
    };
    let mut buffers = Vec::new();
    for buffer in document.buffers() {
        let data = match buffer.source() {
            gltf::buffer::Source::Bin => blob
                .take()
                .ok_or_else(|| at("missing BIN chunk".to_owned()))?,
            gltf::buffer::Source::Uri(uri) => uri_bytes(uri)?,
        };
        if data.len() < buffer.length() {
            return Err(at(format!("buffer {} too short", buffer.index())));
        }
        buffers.push(data);
    }
    let mut images = Vec::new();
    for image in document.images() {
        let encoded: Vec<u8> = match image.source() {
            gltf::image::Source::View { view, .. } => {
                let data = buffers
                    .get(view.buffer().index())
                    .ok_or_else(|| at("image view names no buffer".to_owned()))?;
                data.get(view.offset()..view.offset() + view.length())
                    .ok_or_else(|| at("image view out of range".to_owned()))?
                    .to_vec()
            }
            gltf::image::Source::Uri { uri, .. } => uri_bytes(uri)?,
        };
        images.push(
            decode_png(encoded)
                .map_err(|e| LoadError::at(key.to_owned(), LoadError::message(e.to_string())))?,
        );
    }
    Ok((document, buffers, images))
}

/// Most decoded images [`decode_png`] keeps per thread; past it the memo starts over.
const DECODED_MEMO: usize = 64;

thread_local! {
    /// Decoded images by their encoded bytes: a kit's models share one colormap, which would
    /// otherwise decode once per model (#2135).
    static DECODED: std::cell::RefCell<std::collections::HashMap<Vec<u8>, Texture>> =
        std::cell::RefCell::default();
}

/// The PNG `encoded` decoded, memoised per thread by its bytes.
fn decode_png(encoded: Vec<u8>) -> Result<Texture, image::ImageError> {
    if let Some(hit) = DECODED.with_borrow(|memo| memo.get(&encoded).cloned()) {
        return Ok(hit);
    }
    let decoded = texture(image::load_from_memory_with_format(
        &encoded,
        image::ImageFormat::Png,
    )?);
    DECODED.with_borrow_mut(|memo| {
        if memo.len() >= DECODED_MEMO {
            memo.clear();
        }
        memo.insert(encoded, decoded.clone());
    });
    Ok(decoded)
}

/// `image` as a [`Texture`], RGB and RGBA kept as decoded, as `gltf::import` keeps them.
pub fn texture(image: image::DynamicImage) -> Texture {
    let channels = match &image {
        image::DynamicImage::ImageRgb8(_) => 3,
        image::DynamicImage::ImageRgba8(_) => 4,
        _ => 0,
    };
    Texture {
        width: image.width(),
        height: image.height(),
        channels,
        pixels: image.into_bytes(),
    }
}

/// `uri` with its `%XX` escapes decoded; an invalid escape is kept as written.
fn percent_decode(uri: &str) -> String {
    let bytes = uri.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        if let (b'%', Some(v)) = (b, hex) {
            out.push(v);
            i += 3;
        } else {
            out.push(b);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Standard base64 `text` decoded, padding optional; `None` on any other character.
fn base64(text: &str) -> Option<Vec<u8>> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in text.trim_end_matches('=').bytes() {
        acc = ((acc << 6) | u32::from(value(c)?)) & 0xFFFF;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(u8::try_from((acc >> bits) & 0xFF).ok()?);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_decode_and_bad_ones_stay() {
        assert_eq!(percent_decode("a%20b%2"), "a b%2");
        assert_eq!(normalise("x/Models/../Textures/c.png"), "x/Textures/c.png");
    }

    #[test]
    fn base64_decodes_with_or_without_padding() {
        assert_eq!(base64("aGk=").as_deref(), Some(&b"hi"[..]));
        assert_eq!(base64("aGk").as_deref(), Some(&b"hi"[..]));
        assert_eq!(base64("aGVsbG8gd29ybGQ="), Some(b"hello world".to_vec()));
        assert_eq!(base64("a*"), None);
    }
}
