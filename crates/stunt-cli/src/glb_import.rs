//! Reading a `.glb` and the images it references through an [`OpenAssets`] source, as
//! `gltf::import` reads them from disk (issue #2135).

use crate::assets::{OpenAssets, normalise};

/// A glTF document with its buffers' bytes and its images decoded.
pub(crate) type Import = (gltf::Document, Vec<Vec<u8>>, Vec<gltf::image::Data>);

/// Imports the `.glb` at `key`: its `BIN` chunk as the buffer, and each image from a buffer
/// view or a URI relative to the file's folder (percent-decoded), decoded as PNG.
///
/// # Errors
/// Names `key` when the file is absent, does not parse, or references a buffer or image that
/// is absent, a `data:` or other scheme URI, or an image that does not decode.
pub(crate) fn import(assets: &OpenAssets<'_>, key: &str) -> Result<Import, String> {
    let at = |e: &dyn std::fmt::Display| format!("{key}: {e}");
    let bytes = assets
        .bytes(key)?
        .ok_or_else(|| format!("{key}: not found"))?;
    let gltf::Gltf { document, mut blob } = gltf::Gltf::from_slice(&bytes).map_err(|e| at(&e))?;
    let folder = key.rsplit_once('/').map_or("", |(dir, _)| dir);
    let uri_key = |uri: &str| -> Result<String, String> {
        if uri.contains(':') {
            return Err(at(&format!("unsupported URI scheme in {uri:?}")));
        }
        Ok(normalise(&format!("{folder}/{}", percent_decode(uri))))
    };
    let mut buffers = Vec::new();
    for buffer in document.buffers() {
        let data = match buffer.source() {
            gltf::buffer::Source::Bin => blob.take().ok_or_else(|| at(&"missing BIN chunk"))?,
            gltf::buffer::Source::Uri(uri) => {
                let k = uri_key(uri)?;
                assets.bytes(&k)?.ok_or_else(|| format!("{k}: not found"))?
            }
        };
        if data.len() < buffer.length() {
            return Err(at(&format!("buffer {} too short", buffer.index())));
        }
        buffers.push(data);
    }
    let mut images = Vec::new();
    for image in document.images() {
        let encoded: Vec<u8> = match image.source() {
            gltf::image::Source::View { view, .. } => {
                let data = buffers
                    .get(view.buffer().index())
                    .ok_or_else(|| at(&"image view names no buffer"))?;
                data.get(view.offset()..view.offset() + view.length())
                    .ok_or_else(|| at(&"image view out of range"))?
                    .to_vec()
            }
            gltf::image::Source::Uri { uri, .. } => {
                let k = uri_key(uri)?;
                assets.bytes(&k)?.ok_or_else(|| format!("{k}: not found"))?
            }
        };
        let decoded = image::load_from_memory_with_format(&encoded, image::ImageFormat::Png)
            .map_err(|e| at(&e))?;
        images.push(image_data(decoded));
    }
    Ok((document, buffers, images))
}

/// `image` in glTF's layout, as `gltf::import` gives it; a layout it has no format for keeps
/// its bytes as `R8`, which nothing here samples.
fn image_data(image: image::DynamicImage) -> gltf::image::Data {
    use gltf::image::Format;
    let format = match &image {
        image::DynamicImage::ImageLumaA8(_) => Format::R8G8,
        image::DynamicImage::ImageRgb8(_) => Format::R8G8B8,
        image::DynamicImage::ImageRgba8(_) => Format::R8G8B8A8,
        image::DynamicImage::ImageLuma16(_) => Format::R16,
        image::DynamicImage::ImageLumaA16(_) => Format::R16G16,
        image::DynamicImage::ImageRgb16(_) => Format::R16G16B16,
        image::DynamicImage::ImageRgba16(_) => Format::R16G16B16A16,
        image::DynamicImage::ImageRgb32F(_) => Format::R32G32B32FLOAT,
        image::DynamicImage::ImageRgba32F(_) => Format::R32G32B32A32FLOAT,
        _ => Format::R8,
    };
    let (width, height) = (image.width(), image.height());
    gltf::image::Data {
        format,
        width,
        height,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_decode_and_bad_ones_stay() {
        assert_eq!(percent_decode("a%20b%2"), "a b%2");
        assert_eq!(normalise("x/Models/../Textures/c.png"), "x/Textures/c.png");
    }
}
