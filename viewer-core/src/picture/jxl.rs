//! JPEG XL, read with the pure-Rust jxl-oxide.

use image::{DynamicImage, ImageBuffer, RgbaImage};
use jxl_oxide::{AllocTracker, EnumColourEncoding, JxlImage, RenderingIntent};

use super::LoadError;

pub(crate) struct JxlDecoded {
    pub pixels: RgbaImage,
    pub has_alpha: bool,
    /// The file has more frames than the one decoded.
    pub animated: bool,
}

/// First frame as 8-bit sRGB RGBA (orientation applied by jxl-oxide).
pub(crate) fn decode_jxl(bytes: &[u8]) -> Result<JxlDecoded, LoadError> {
    let err = |e: Box<dyn std::error::Error + Send + Sync>| LoadError::Decode(e.to_string());
    // The tracker bounds jxl-oxide's internal buffers; the header check below gives the output buffer a clear error.
    let tracker = AllocTracker::with_limit(usize::try_from(super::MAX_DECODE_BYTES).unwrap_or(usize::MAX));
    let mut image = JxlImage::builder().alloc_tracker(tracker).read(bytes).map_err(err)?;
    super::reserve(&mut 0, super::rgba_bytes(image.width(), image.height()))?;
    if image.num_loaded_keyframes() == 0 {
        return Err(LoadError::Decode("JPEG XL: no complete frame".into()));
    }
    image.request_color_encoding(EnumColourEncoding::srgb(RenderingIntent::Relative));
    let render = image.render_frame(0).map_err(err)?;
    let mut stream = render.stream();
    let (w, h, channels) = (stream.width(), stream.height(), stream.channels());
    let mut buf = vec![0u8; w as usize * h as usize * channels as usize];
    stream.write_to_buffer(&mut buf);
    let img = match channels {
        1 => ImageBuffer::from_raw(w, h, buf).map(DynamicImage::ImageLuma8),
        2 => ImageBuffer::from_raw(w, h, buf).map(DynamicImage::ImageLumaA8),
        3 => ImageBuffer::from_raw(w, h, buf).map(DynamicImage::ImageRgb8),
        4 => ImageBuffer::from_raw(w, h, buf).map(DynamicImage::ImageRgba8),
        _ => None,
    };
    let img = img.ok_or_else(|| LoadError::Decode(format!("JPEG XL: unsupported channel count {channels}")))?;
    Ok(JxlDecoded {
        pixels: img.into_rgba8(),
        has_alpha: channels % 2 == 0,
        animated: image.num_loaded_keyframes() > 1,
    })
}
