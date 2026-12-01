use image::{
    codecs::{jpeg::JpegEncoder, png::PngEncoder},
    imageops::FilterType,
    DynamicImage, ImageEncoder, ImageFormat,
};
use serde::{Deserialize, Serialize};
use std::io::Cursor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImageFormatTarget {
    Png,
    Jpeg,
    Webp,
    Bmp,
    Ico,
    Gif,
}

impl ImageFormatTarget {
    pub fn mime(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
            Self::Bmp => "image/bmp",
            Self::Ico => "image/x-icon",
            Self::Gif => "image/gif",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Webp => "webp",
            Self::Bmp => "bmp",
            Self::Ico => "ico",
            Self::Gif => "gif",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageTransformOptions {
    pub target_format: ImageFormatTarget,
    #[serde(default = "default_quality")]
    pub quality: u8,
    pub max_width: Option<u32>,
    pub max_height: Option<u32>,
    #[serde(default)]
    pub rotate_degrees: u16,
    #[serde(default)]
    pub flip_horizontal: bool,
    #[serde(default)]
    pub flip_vertical: bool,
    #[serde(default)]
    pub grayscale: bool,
}

fn default_quality() -> u8 {
    85
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageOutput {
    pub bytes: Vec<u8>,
    pub mime: String,
    pub extension: String,
    pub width: u32,
    pub height: u32,
    pub original_size: usize,
    pub output_size: usize,
    pub metadata_stripped: bool,
    pub warnings: Vec<String>,
}

pub fn convert_image(input: &[u8], options: &ImageTransformOptions) -> Result<ImageOutput, String> {
    if input.is_empty() {
        return Err("Input image is empty".into());
    }
    let mut img =
        image::load_from_memory(input).map_err(|e| format!("Could not decode image: {e}"))?;
    let mut warnings = Vec::new();

    img = match options.rotate_degrees % 360 {
        0 => img,
        90 => img.rotate90(),
        180 => img.rotate180(),
        270 => img.rotate270(),
        other => {
            warnings.push(format!(
                "Rotation {other}° rounded; only 0°, 90°, 180°, and 270° are supported."
            ));
            img
        }
    };

    if options.flip_horizontal {
        img = img.fliph();
    }
    if options.flip_vertical {
        img = img.flipv();
    }
    if options.grayscale {
        img = DynamicImage::ImageLuma8(img.to_luma8());
    }

    if let (Some(mw), Some(mh)) = (options.max_width, options.max_height) {
        if mw > 0 && mh > 0 && (img.width() > mw || img.height() > mh) {
            img = img.resize(mw, mh, FilterType::Lanczos3);
        }
    } else if let Some(mw) = options.max_width {
        if mw > 0 && img.width() > mw {
            img = img.resize(mw, u32::MAX, FilterType::Lanczos3);
        }
    } else if let Some(mh) = options.max_height {
        if mh > 0 && img.height() > mh {
            img = img.resize(u32::MAX, mh, FilterType::Lanczos3);
        }
    }

    if options.target_format == ImageFormatTarget::Ico && (img.width() > 256 || img.height() > 256)
    {
        img = img.resize(256, 256, FilterType::Lanczos3);
        warnings.push("ICO format supports up to 256×256 px; image was scaled down.".into());
    }

    let width = img.width();
    let height = img.height();
    let mut out = Vec::new();

    match options.target_format {
        ImageFormatTarget::Png => {
            let rgba = img.to_rgba8();
            let encoder = PngEncoder::new(&mut out);
            encoder
                .write_image(&rgba, width, height, image::ExtendedColorType::Rgba8)
                .map_err(|e| format!("PNG encode failed: {e}"))?;
        }
        ImageFormatTarget::Jpeg => {
            let quality = options.quality.clamp(1, 100);
            if img.color().has_alpha() {
                warnings.push(
                    "JPEG does not support transparency; transparent areas were flattened.".into(),
                );
            }
            let rgb = img.to_rgb8();
            let mut encoder = JpegEncoder::new_with_quality(&mut out, quality);
            encoder
                .encode(&rgb, width, height, image::ExtendedColorType::Rgb8)
                .map_err(|e| format!("JPEG encode failed: {e}"))?;
        }
        ImageFormatTarget::Webp => {
            let mut cursor = Cursor::new(&mut out);
            img.write_to(&mut cursor, ImageFormat::WebP)
                .map_err(|e| format!("WebP encode failed: {e}"))?;
        }
        ImageFormatTarget::Bmp => {
            let mut cursor = Cursor::new(&mut out);
            img.write_to(&mut cursor, ImageFormat::Bmp)
                .map_err(|e| format!("BMP encode failed: {e}"))?;
        }
        ImageFormatTarget::Ico => {
            let mut cursor = Cursor::new(&mut out);
            img.write_to(&mut cursor, ImageFormat::Ico)
                .map_err(|e| format!("ICO encode failed: {e}"))?;
        }
        ImageFormatTarget::Gif => {
            let mut cursor = Cursor::new(&mut out);
            img.write_to(&mut cursor, ImageFormat::Gif)
                .map_err(|e| format!("GIF encode failed: {e}"))?;
        }
    }

    Ok(ImageOutput {
        output_size: out.len(),
        bytes: out,
        mime: options.target_format.mime().to_string(),
        extension: options.target_format.extension().to_string(),
        width,
        height,
        original_size: input.len(),
        metadata_stripped: true,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};
    use renva_core_domain::{detect_file_kind, FileKind};

    fn sample_png(w: u32, h: u32) -> Vec<u8> {
        let img = RgbaImage::from_fn(w, h, |x, y| {
            Rgba([(x % 255) as u8, (y % 255) as u8, 180, 255])
        });
        let mut out = Vec::new();
        DynamicImage::ImageRgba8(img)
            .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .unwrap();
        out
    }

    #[test]
    fn converts_png_to_jpeg_webp_and_ico_with_resize() {
        let png = sample_png(400, 200);
        let jpg = convert_image(
            &png,
            &ImageTransformOptions {
                target_format: ImageFormatTarget::Jpeg,
                quality: 80,
                max_width: Some(200),
                max_height: None,
                rotate_degrees: 90,
                flip_horizontal: false,
                flip_vertical: false,
                grayscale: false,
            },
        )
        .unwrap();
        assert_eq!(detect_file_kind(&jpg.bytes, None).kind, FileKind::Jpeg);
        assert_eq!((jpg.width, jpg.height), (200, 400));

        let webp = convert_image(
            &png,
            &ImageTransformOptions {
                target_format: ImageFormatTarget::Webp,
                quality: 85,
                max_width: None,
                max_height: None,
                rotate_degrees: 0,
                flip_horizontal: false,
                flip_vertical: false,
                grayscale: false,
            },
        )
        .unwrap();
        assert_eq!(detect_file_kind(&webp.bytes, None).kind, FileKind::Webp);

        let ico = convert_image(
            &png,
            &ImageTransformOptions {
                target_format: ImageFormatTarget::Ico,
                quality: 85,
                max_width: None,
                max_height: None,
                rotate_degrees: 0,
                flip_horizontal: false,
                flip_vertical: false,
                grayscale: false,
            },
        )
        .unwrap();
        assert_eq!(detect_file_kind(&ico.bytes, None).kind, FileKind::Ico);
        assert!(ico.width <= 256 && ico.height <= 256);
        assert!(!ico.warnings.is_empty());
    }
}
