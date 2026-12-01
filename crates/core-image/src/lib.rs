use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use image::{
    codecs::{
        jpeg::JpegEncoder,
        png::{CompressionType, FilterType as PngFilterType, PngEncoder},
    },
    imageops::FilterType,
    DynamicImage, ImageEncoder, ImageFormat, RgbImage, RgbaImage,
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
    Tiff,
    Tga,
    Qoi,
    Pnm,
}

impl ImageFormatTarget {
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_ascii_lowercase().as_str() {
            "png" => Some(Self::Png),
            "jpg" | "jpeg" => Some(Self::Jpeg),
            "webp" => Some(Self::Webp),
            "bmp" => Some(Self::Bmp),
            "ico" => Some(Self::Ico),
            "gif" => Some(Self::Gif),
            "tif" | "tiff" => Some(Self::Tiff),
            "tga" => Some(Self::Tga),
            "qoi" => Some(Self::Qoi),
            "pnm" | "ppm" => Some(Self::Pnm),
            _ => None,
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
            Self::Bmp => "image/bmp",
            Self::Ico => "image/x-icon",
            Self::Gif => "image/gif",
            Self::Tiff => "image/tiff",
            Self::Tga => "image/x-tga",
            Self::Qoi => "image/qoi",
            Self::Pnm => "image/x-portable-anymap",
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
            Self::Tiff => "tiff",
            Self::Tga => "tga",
            Self::Qoi => "qoi",
            Self::Pnm => "ppm",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CompressionMode {
    Lossless,
    #[default]
    Balanced,
    Max,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CropRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageTransformOptions {
    pub target_format: ImageFormatTarget,
    #[serde(default = "default_quality")]
    pub quality: u8,
    #[serde(default)]
    pub compression_mode: CompressionMode,
    #[serde(default)]
    pub target_max_kb: Option<u32>,
    pub max_width: Option<u32>,
    pub max_height: Option<u32>,
    #[serde(default = "default_true")]
    pub preserve_aspect: bool,
    #[serde(default)]
    pub scale_factor: Option<f32>,
    pub crop: Option<CropRect>,
    #[serde(default)]
    pub rotate_degrees: u16,
    #[serde(default)]
    pub flip_horizontal: bool,
    #[serde(default)]
    pub flip_vertical: bool,
    #[serde(default)]
    pub grayscale: bool,
    #[serde(default)]
    pub auto_enhance: bool,
    #[serde(default)]
    pub sharpen: u8,
    #[serde(default)]
    pub denoise: u8,
    #[serde(default)]
    pub brightness: i32,
    #[serde(default)]
    pub contrast: f32,
    #[serde(default)]
    pub saturation: i32,
    #[serde(default)]
    pub background_hex: Option<String>,
    #[serde(default = "default_svg_scale")]
    pub svg_scale: f32,
}

impl Default for ImageTransformOptions {
    fn default() -> Self {
        Self {
            target_format: ImageFormatTarget::Png,
            quality: 85,
            compression_mode: CompressionMode::Balanced,
            target_max_kb: None,
            max_width: None,
            max_height: None,
            preserve_aspect: true,
            scale_factor: None,
            crop: None,
            rotate_degrees: 0,
            flip_horizontal: false,
            flip_vertical: false,
            grayscale: false,
            auto_enhance: false,
            sharpen: 0,
            denoise: 0,
            brightness: 0,
            contrast: 0.0,
            saturation: 0,
            background_hex: None,
            svg_scale: 2.0,
        }
    }
}

fn default_quality() -> u8 {
    85
}

fn default_svg_scale() -> f32 {
    2.0
}

fn default_true() -> bool {
    true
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaviconAsset {
    pub name: String,
    pub mime: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageMetadataEntry {
    pub group: String,
    pub tag: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageMetadataReport {
    pub format: String,
    pub width: u32,
    pub height: u32,
    pub color_type: String,
    pub has_alpha: bool,
    pub file_size: usize,
    pub has_exif: bool,
    pub camera: Option<String>,
    pub date_taken: Option<String>,
    pub gps_coordinates: Option<String>,
    pub entries: Vec<ImageMetadataEntry>,
}

fn parse_png_text_chunks(bytes: &[u8]) -> Vec<ImageMetadataEntry> {
    let mut entries = Vec::new();
    if bytes.len() < 8 || !bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return entries;
    }
    let mut pos = 8usize;
    while pos + 12 <= bytes.len() {
        let len = u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]])
            as usize;
        let kind = &bytes[pos + 4..pos + 8];
        let data_start = pos + 8;
        let data_end = data_start.saturating_add(len);
        if data_end + 4 > bytes.len() {
            break;
        }
        let data = &bytes[data_start..data_end];
        if kind == b"tEXt" {
            if let Some(nul) = data.iter().position(|&b| b == 0) {
                let key = String::from_utf8_lossy(&data[..nul]).to_string();
                let val = String::from_utf8_lossy(&data[nul + 1..]).to_string();
                if !key.is_empty() && !val.is_empty() {
                    entries.push(ImageMetadataEntry {
                        group: "PNG tEXt".into(),
                        tag: key,
                        value: val.chars().take(240).collect(),
                    });
                }
            }
        } else if kind == b"pHYs" && data.len() == 9 {
            let x_ppm = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
            let y_ppm = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
            if data[8] == 1 && x_ppm > 0 && y_ppm > 0 {
                let dpi_x = (f64::from(x_ppm) * 0.0254).round() as u32;
                let dpi_y = (f64::from(y_ppm) * 0.0254).round() as u32;
                entries.push(ImageMetadataEntry {
                    group: "PNG pHYs".into(),
                    tag: "Resolution".into(),
                    value: format!("{dpi_x} × {dpi_y} DPI"),
                });
            }
        }
        if kind == b"IEND" {
            break;
        }
        pos = data_end + 4;
    }
    entries
}

fn dms_to_decimal(field: &exif::Field) -> Option<f64> {
    if let exif::Value::Rational(ref vals) = field.value {
        if vals.len() >= 3 && vals[0].denom != 0 && vals[1].denom != 0 && vals[2].denom != 0 {
            let d = f64::from(vals[0].num) / f64::from(vals[0].denom);
            let m = f64::from(vals[1].num) / f64::from(vals[1].denom);
            let s = f64::from(vals[2].num) / f64::from(vals[2].denom);
            return Some(d + m / 60.0 + s / 3600.0);
        }
    }
    None
}

/// Extracts real image dimensions, color type, PNG chunks, and full EXIF/GPS/Camera metadata.
pub fn inspect_image_metadata(input: &[u8]) -> Result<ImageMetadataReport, String> {
    if input.is_empty() {
        return Err("Input image is empty".into());
    }
    let detected = renva_core_domain::detect_file_kind(input, None);
    let (img, _) = decode_any_image(input, 1.0)?;
    let color = img.color();
    let mut entries = parse_png_text_chunks(input);

    let mut has_exif = false;
    let mut make: Option<String> = None;
    let mut model: Option<String> = None;
    let mut date_taken: Option<String> = None;
    let mut gps_lat: Option<f64> = None;
    let mut gps_lat_ref: Option<String> = None;
    let mut gps_lon: Option<f64> = None;
    let mut gps_lon_ref: Option<String> = None;

    let mut cursor = Cursor::new(input);
    if let Ok(exif_data) = exif::Reader::new().read_from_container(&mut cursor) {
        has_exif = true;
        for field in exif_data.fields() {
            let tag_name = field.tag.to_string();
            let val_str = field
                .display_value()
                .with_unit(&exif_data)
                .to_string()
                .trim_matches('"')
                .to_string();
            match field.tag {
                exif::Tag::Make => make = Some(val_str.clone()),
                exif::Tag::Model => model = Some(val_str.clone()),
                exif::Tag::DateTimeOriginal | exif::Tag::DateTime => {
                    if date_taken.is_none() {
                        date_taken = Some(val_str.clone());
                    }
                }
                exif::Tag::GPSLatitude => gps_lat = dms_to_decimal(field),
                exif::Tag::GPSLatitudeRef => gps_lat_ref = Some(val_str.clone()),
                exif::Tag::GPSLongitude => gps_lon = dms_to_decimal(field),
                exif::Tag::GPSLongitudeRef => gps_lon_ref = Some(val_str.clone()),
                _ => {}
            }
            if !val_str.is_empty() && entries.len() < 120 {
                entries.push(ImageMetadataEntry {
                    group: format!("EXIF {:?}", field.ifd_num),
                    tag: tag_name,
                    value: val_str.chars().take(240).collect(),
                });
            }
        }
    }

    let camera = match (make, model) {
        (Some(mk), Some(md)) => {
            if md
                .to_ascii_lowercase()
                .starts_with(&mk.to_ascii_lowercase())
            {
                Some(md)
            } else {
                Some(format!("{mk} {md}"))
            }
        }
        (Some(mk), None) => Some(mk),
        (None, Some(md)) => Some(md),
        (None, None) => None,
    };

    let gps_coordinates = match (gps_lat, gps_lon) {
        (Some(mut lat), Some(mut lon)) => {
            if gps_lat_ref.as_deref().is_some_and(|r| r.starts_with('S')) {
                lat = -lat.abs();
            }
            if gps_lon_ref.as_deref().is_some_and(|r| r.starts_with('W')) {
                lon = -lon.abs();
            }
            Some(format!("{lat:.6}, {lon:.6}"))
        }
        _ => None,
    };

    Ok(ImageMetadataReport {
        format: detected.extension.to_ascii_uppercase(),
        width: img.width(),
        height: img.height(),
        color_type: format!("{color:?}"),
        has_alpha: color.has_alpha(),
        file_size: input.len(),
        has_exif,
        camera,
        date_taken,
        gps_coordinates,
        entries,
    })
}

/// TinyPNG-style 8-bit indexed palette PNG super-compressor using pure-Rust NeuQuant.
fn encode_png_quantized(img: &DynamicImage) -> Result<Vec<u8>, String> {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let raw = rgba.as_raw();
    let nq = color_quant::NeuQuant::new(10, 256, raw);

    let mut palette_rgb = Vec::with_capacity(256 * 3);
    let mut trns = Vec::with_capacity(256);
    let color_map = nq.color_map_rgba();
    let mut has_transparency = false;
    for chunk in color_map.chunks_exact(4) {
        palette_rgb.extend_from_slice(&chunk[..3]);
        trns.push(chunk[3]);
        if chunk[3] < 255 {
            has_transparency = true;
        }
    }

    let mut indices = Vec::with_capacity((w * h) as usize);
    for px in raw.chunks_exact(4) {
        indices.push(nq.index_of(px) as u8);
    }

    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, w, h);
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Best);
        encoder.set_filter(png::FilterType::NoFilter);
        encoder.set_palette(palette_rgb);
        if has_transparency {
            encoder.set_trns(trns);
        }
        let mut writer = encoder
            .write_header()
            .map_err(|e| format!("Indexed PNG header failed: {e}"))?;
        writer
            .write_image_data(&indices)
            .map_err(|e| format!("Indexed PNG encode failed: {e}"))?;
    }
    Ok(out)
}

fn looks_like_svg(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    let trimmed = text.trim_start_matches('\u{FEFF}').trim_start();
    let prefix: String = trimmed
        .chars()
        .take(128)
        .collect::<String>()
        .to_ascii_lowercase();
    prefix.starts_with("<svg") || (prefix.starts_with("<?xml") && text.contains("<svg"))
}

fn rasterize_svg(input: &[u8], scale: f32) -> Result<DynamicImage, String> {
    let opts = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(input, &opts)
        .map_err(|e| format!("Could not parse SVG: {e}"))?;
    let clamped_scale = if scale.is_finite() {
        scale.clamp(0.25, 8.0)
    } else {
        2.0
    };
    let size = tree.size();
    let width = ((size.width() * clamped_scale).ceil() as u32).clamp(1, 8192);
    let height = ((size.height() * clamped_scale).ceil() as u32).clamp(1, 8192);

    let mut pixmap =
        tiny_skia::Pixmap::new(width, height).ok_or("Could not allocate raster buffer for SVG")?;
    let sx = width as f32 / size.width().max(1.0);
    let sy = height as f32 / size.height().max(1.0);
    let transform = tiny_skia::Transform::from_scale(sx, sy);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    let raw = pixmap.data();
    let mut unpremul = Vec::with_capacity(raw.len());
    for px in raw.chunks_exact(4) {
        let a = px[3];
        if a == 0 {
            unpremul.extend_from_slice(&[0, 0, 0, 0]);
        } else if a == 255 {
            unpremul.extend_from_slice(px);
        } else {
            let af = f32::from(a) / 255.0;
            unpremul.push((f32::from(px[0]) / af).min(255.0) as u8);
            unpremul.push((f32::from(px[1]) / af).min(255.0) as u8);
            unpremul.push((f32::from(px[2]) / af).min(255.0) as u8);
            unpremul.push(a);
        }
    }
    let rgba = RgbaImage::from_raw(width, height, unpremul)
        .ok_or("Failed building RGBA buffer from SVG")?;
    Ok(DynamicImage::ImageRgba8(rgba))
}

fn decode_any_image(input: &[u8], svg_scale: f32) -> Result<(DynamicImage, bool), String> {
    if looks_like_svg(input) {
        return Ok((rasterize_svg(input, svg_scale)?, true));
    }
    if let Ok(img) = image::load_from_memory(input) {
        return Ok((img, false));
    }
    if let Ok(img) = image::load_from_memory_with_format(input, ImageFormat::Tga) {
        return Ok((img, false));
    }
    Err("Could not decode image format".into())
}

fn parse_bg_hex(hex: Option<&str>) -> [u8; 3] {
    let Some(raw) = hex else {
        return [255, 255, 255];
    };
    let clean = raw.trim().trim_start_matches('#');
    if clean.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&clean[0..2], 16),
            u8::from_str_radix(&clean[2..4], 16),
            u8::from_str_radix(&clean[4..6], 16),
        ) {
            return [r, g, b];
        }
    }
    [255, 255, 255]
}

fn flatten_onto_background(img: &DynamicImage, bg: [u8; 3]) -> RgbImage {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut rgb = RgbImage::new(w, h);
    for (x, y, px) in rgba.enumerate_pixels() {
        let a = f32::from(px[3]) / 255.0;
        let inv = 1.0 - a;
        let r = (f32::from(px[0]) * a + f32::from(bg[0]) * inv).round() as u8;
        let g = (f32::from(px[1]) * a + f32::from(bg[1]) * inv).round() as u8;
        let b = (f32::from(px[2]) * a + f32::from(bg[2]) * inv).round() as u8;
        rgb.put_pixel(x, y, image::Rgb([r, g, b]));
    }
    rgb
}

/// Pure-Rust mathematically lossless PNG encoder using optimal channel packing
/// (L8 / La8 / Rgb8 / Rgba8) + Best deflate + Adaptive row filtering.
fn encode_png_optimal(img: &DynamicImage, compression: CompressionType) -> Result<Vec<u8>, String> {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut has_alpha = false;
    let mut is_gray = true;

    for px in rgba.pixels() {
        if px[3] != 255 {
            has_alpha = true;
        }
        if px[0] != px[1] || px[1] != px[2] {
            is_gray = false;
        }
        if has_alpha && !is_gray {
            break;
        }
    }

    let mut out = Vec::new();
    let encoder = PngEncoder::new_with_quality(&mut out, compression, PngFilterType::Adaptive);
    match (has_alpha, is_gray) {
        (false, true) => {
            let luma: Vec<u8> = rgba.pixels().map(|p| p[0]).collect();
            encoder
                .write_image(&luma, w, h, image::ExtendedColorType::L8)
                .map_err(|e| format!("PNG encode failed: {e}"))?;
        }
        (true, true) => {
            let mut la = Vec::with_capacity((w * h * 2) as usize);
            for p in rgba.pixels() {
                la.push(p[0]);
                la.push(p[3]);
            }
            encoder
                .write_image(&la, w, h, image::ExtendedColorType::La8)
                .map_err(|e| format!("PNG encode failed: {e}"))?;
        }
        (false, false) => {
            let mut rgb = Vec::with_capacity((w * h * 3) as usize);
            for p in rgba.pixels() {
                rgb.extend_from_slice(&[p[0], p[1], p[2]]);
            }
            encoder
                .write_image(&rgb, w, h, image::ExtendedColorType::Rgb8)
                .map_err(|e| format!("PNG encode failed: {e}"))?;
        }
        (true, false) => {
            encoder
                .write_image(&rgba, w, h, image::ExtendedColorType::Rgba8)
                .map_err(|e| format!("PNG encode failed: {e}"))?;
        }
    }
    Ok(out)
}

fn encode_jpeg_bytes(rgb: &RgbImage, quality: u8) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut out, quality.clamp(1, 100));
    encoder
        .encode(
            rgb,
            rgb.width(),
            rgb.height(),
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| format!("JPEG encode failed: {e}"))?;
    Ok(out)
}

/// Edge-preserving 3×3 bilateral-style denoise filter to smooth JPEG artifacts
/// without blurring crisp HD edges.
fn apply_edge_preserving_denoise(img: &DynamicImage, strength: u8) -> DynamicImage {
    let strength = strength.min(100);
    if strength == 0 {
        return img.clone();
    }
    let src = img.to_rgba8();
    let (w, h) = src.dimensions();
    if w < 3 || h < 3 {
        return img.clone();
    }
    let mix = f32::from(strength) / 100.0;
    let range_sigma = 14.0 + mix * 38.0;
    let inv_two_sigma_sq = 1.0 / (2.0 * range_sigma * range_sigma);
    let mut dst = src.clone();

    for y in 1..(h - 1) {
        for x in 1..(w - 1) {
            let center = src.get_pixel(x, y);
            let mut sum = [0.0f32; 3];
            let mut w_sum = 0.0f32;

            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let nb = src.get_pixel((x as i32 + dx) as u32, (y as i32 + dy) as u32);
                    let dr = f32::from(nb[0]) - f32::from(center[0]);
                    let dg = f32::from(nb[1]) - f32::from(center[1]);
                    let db = f32::from(nb[2]) - f32::from(center[2]);
                    let dist_sq = dr * dr + dg * dg + db * db;
                    let spatial = if dx == 0 && dy == 0 { 2.0 } else { 1.0 };
                    let weight = spatial * (-dist_sq * inv_two_sigma_sq).exp();
                    sum[0] += f32::from(nb[0]) * weight;
                    sum[1] += f32::from(nb[1]) * weight;
                    sum[2] += f32::from(nb[2]) * weight;
                    w_sum += weight;
                }
            }
            if w_sum > 0.0 {
                let r = (f32::from(center[0]) * (1.0 - mix) + (sum[0] / w_sum) * mix)
                    .clamp(0.0, 255.0) as u8;
                let g = (f32::from(center[1]) * (1.0 - mix) + (sum[1] / w_sum) * mix)
                    .clamp(0.0, 255.0) as u8;
                let b = (f32::from(center[2]) * (1.0 - mix) + (sum[2] / w_sum) * mix)
                    .clamp(0.0, 255.0) as u8;
                dst.put_pixel(x, y, image::Rgba([r, g, b, center[3]]));
            }
        }
    }
    DynamicImage::ImageRgba8(dst)
}

/// Auto-levels contrast stretch (1%–99% luminance clamp) + gentle vibrance boost.
fn apply_auto_enhance_levels(img: &DynamicImage) -> DynamicImage {
    let mut rgba = img.to_rgba8();
    let total = rgba.pixels().filter(|p| p[3] > 0).count();
    if total == 0 {
        return img.clone();
    }

    let mut hist = [0usize; 256];
    for p in rgba.pixels() {
        if p[3] == 0 {
            continue;
        }
        let lum = (0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2]))
            .round()
            .clamp(0.0, 255.0) as usize;
        hist[lum] += 1;
    }

    let low_cut = total / 100;
    let high_cut = total.saturating_sub(total / 100);
    let mut acc = 0usize;
    let mut lo = 0u8;
    let mut hi = 255u8;
    for (v, count) in hist.iter().enumerate() {
        acc += *count;
        if acc >= low_cut {
            lo = v as u8;
            break;
        }
    }
    acc = 0;
    for (v, count) in hist.iter().enumerate() {
        acc += *count;
        if acc >= high_cut {
            hi = v as u8;
            break;
        }
    }

    let span = f32::from(hi.saturating_sub(lo));
    let stretch = span > 16.0 && (lo > 4 || hi < 251);
    let sat_factor = 1.12f32;

    for p in rgba.pixels_mut() {
        if p[3] == 0 {
            continue;
        }
        let mut r = f32::from(p[0]);
        let mut g = f32::from(p[1]);
        let mut b = f32::from(p[2]);
        if stretch {
            r = ((r - f32::from(lo)) * 255.0 / span).clamp(0.0, 255.0);
            g = ((g - f32::from(lo)) * 255.0 / span).clamp(0.0, 255.0);
            b = ((b - f32::from(lo)) * 255.0 / span).clamp(0.0, 255.0);
        }
        let gray = 0.299 * r + 0.587 * g + 0.114 * b;
        p[0] = (gray + (r - gray) * sat_factor).clamp(0.0, 255.0) as u8;
        p[1] = (gray + (g - gray) * sat_factor).clamp(0.0, 255.0) as u8;
        p[2] = (gray + (b - gray) * sat_factor).clamp(0.0, 255.0) as u8;
    }

    DynamicImage::ImageRgba8(rgba).unsharpen(1.1, 4)
}

fn apply_saturation(img: &DynamicImage, saturation: i32) -> DynamicImage {
    let clamped = saturation.clamp(-100, 100);
    if clamped == 0 {
        return img.clone();
    }
    let factor = 1.0 + (clamped as f32) / 100.0;
    let mut rgba = img.to_rgba8();
    for p in rgba.pixels_mut() {
        let r = f32::from(p[0]);
        let g = f32::from(p[1]);
        let b = f32::from(p[2]);
        let gray = 0.299 * r + 0.587 * g + 0.114 * b;
        p[0] = (gray + (r - gray) * factor).clamp(0.0, 255.0) as u8;
        p[1] = (gray + (g - gray) * factor).clamp(0.0, 255.0) as u8;
        p[2] = (gray + (b - gray) * factor).clamp(0.0, 255.0) as u8;
    }
    DynamicImage::ImageRgba8(rgba)
}

pub fn convert_image(input: &[u8], options: &ImageTransformOptions) -> Result<ImageOutput, String> {
    if input.is_empty() {
        return Err("Input image is empty".into());
    }
    let (mut img, was_svg) = decode_any_image(input, options.svg_scale)?;
    let mut warnings = Vec::new();
    if was_svg {
        warnings.push("SVG vector rasterized locally to pixel format.".into());
    }

    if let Some(crop) = options.crop {
        if crop.width > 0 && crop.height > 0 && crop.x < img.width() && crop.y < img.height() {
            let cw = crop.width.min(img.width() - crop.x);
            let ch = crop.height.min(img.height() - crop.y);
            img = img.crop_imm(crop.x, crop.y, cw, ch);
        } else {
            warnings.push("Crop rectangle was out of bounds and skipped.".into());
        }
    }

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

    // 1. Optional denoise BEFORE upscaling so compression noise isn't amplified
    if options.denoise > 0 {
        img = apply_edge_preserving_denoise(&img, options.denoise);
    }

    // 2. Scale / HD Upscale (Lanczos3 + crisp post-upscale edge recovery)
    if let Some(factor) = options.scale_factor {
        if factor.is_finite() && (factor - 1.0).abs() > 0.01 {
            let clamped = factor.clamp(0.1, 4.0);
            let new_w = ((img.width() as f32 * clamped).round() as u32).clamp(1, 8192);
            let new_h = ((img.height() as f32 * clamped).round() as u32).clamp(1, 8192);
            img = img.resize_exact(new_w, new_h, FilterType::Lanczos3);
            if clamped > 1.05 && options.sharpen == 0 && !options.auto_enhance {
                // Gentle post-upscale unsharp mask keeps HD edges crisp
                img = img.unsharpen(0.9, 3);
            }
        }
    }

    // 3. Explicit dimension resize (preserve aspect or exact)
    if let (Some(mw), Some(mh)) = (options.max_width, options.max_height) {
        if mw > 0 && mh > 0 {
            if options.preserve_aspect {
                if img.width() > mw || img.height() > mh {
                    img = img.resize(mw, mh, FilterType::Lanczos3);
                }
            } else {
                img = img.resize_exact(mw.min(8192), mh.min(8192), FilterType::Lanczos3);
            }
        }
    } else if let Some(mw) = options.max_width {
        if mw > 0 && (img.width() > mw || !options.preserve_aspect) {
            img = img.resize(mw.min(8192), u32::MAX, FilterType::Lanczos3);
        }
    } else if let Some(mh) = options.max_height {
        if mh > 0 && (img.height() > mh || !options.preserve_aspect) {
            img = img.resize(u32::MAX, mh.min(8192), FilterType::Lanczos3);
        }
    }

    // 4. HD Auto Enhance + Manual Tone/Sharpness adjustments
    if options.auto_enhance {
        img = apply_auto_enhance_levels(&img);
    }
    if options.brightness != 0 {
        img = img.brighten(options.brightness.clamp(-100, 100));
    }
    if options.contrast.is_finite() && options.contrast.abs() > 0.1 {
        img = img.adjust_contrast(options.contrast.clamp(-80.0, 80.0));
    }
    if options.saturation != 0 {
        img = apply_saturation(&img, options.saturation);
    }
    if options.sharpen > 0 {
        let sigma = 0.6 + (f32::from(options.sharpen.min(100)) / 100.0) * 2.0;
        img = img.unsharpen(sigma, 3);
    }
    if options.grayscale {
        img = DynamicImage::ImageLuma8(img.to_luma8());
    }

    if options.target_format == ImageFormatTarget::Ico && (img.width() > 256 || img.height() > 256)
    {
        img = img.resize(256, 256, FilterType::Lanczos3);
        warnings.push("ICO format supports up to 256×256 px; image was scaled down.".into());
    }

    let width = img.width();
    let height = img.height();
    let mut out = Vec::new();
    let bg = parse_bg_hex(options.background_hex.as_deref());

    match options.target_format {
        ImageFormatTarget::Png => {
            if options.compression_mode == CompressionMode::Max {
                let quantized = encode_png_quantized(&img)?;
                let lossless = encode_png_optimal(&img, CompressionType::Best)?;
                if quantized.len() < lossless.len() {
                    out = quantized;
                    warnings.push(
                        "Super-compressed PNG using 256-color smart palette quantization (TinyPNG style).".into(),
                    );
                } else {
                    out = lossless;
                }
            } else {
                let level = match options.compression_mode {
                    CompressionMode::Lossless => CompressionType::Best,
                    _ => CompressionType::Default,
                };
                out = encode_png_optimal(&img, level)?;
            }
        }
        ImageFormatTarget::Jpeg => {
            if img.color().has_alpha() {
                warnings.push(
                    "JPEG does not support transparency; transparent areas were blended onto the selected background color.".into(),
                );
            }
            let rgb = flatten_onto_background(&img, bg);
            let effective_quality = match options.compression_mode {
                CompressionMode::Lossless => options.quality.max(96).min(100),
                CompressionMode::Balanced => options.quality.clamp(1, 100),
                CompressionMode::Max => options.quality.min(72).max(20),
            };

            if let Some(max_kb) = options.target_max_kb.filter(|kb| *kb > 0) {
                let target_bytes = (max_kb as usize) * 1024;
                let mut lo = 15u8;
                let mut hi = effective_quality;
                let mut best = encode_jpeg_bytes(&rgb, lo)?;
                while lo <= hi {
                    let mid = lo + (hi - lo) / 2;
                    let candidate = encode_jpeg_bytes(&rgb, mid)?;
                    if candidate.len() <= target_bytes {
                        best = candidate;
                        lo = mid.saturating_add(1);
                    } else if mid == 0 {
                        break;
                    } else {
                        hi = mid - 1;
                    }
                }
                if best.len() > target_bytes {
                    warnings.push(format!(
                        "Smallest JPEG at quality 15 is {} KB (above {max_kb} KB target); consider reducing resolution.",
                        (best.len() + 1023) / 1024
                    ));
                }
                out = best;
            } else {
                out = encode_jpeg_bytes(&rgb, effective_quality)?;
            }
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
        ImageFormatTarget::Tiff => {
            let mut cursor = Cursor::new(&mut out);
            img.write_to(&mut cursor, ImageFormat::Tiff)
                .map_err(|e| format!("TIFF encode failed: {e}"))?;
        }
        ImageFormatTarget::Tga => {
            let mut cursor = Cursor::new(&mut out);
            img.write_to(&mut cursor, ImageFormat::Tga)
                .map_err(|e| format!("TGA encode failed: {e}"))?;
        }
        ImageFormatTarget::Qoi => {
            let rgba = img.to_rgba8();
            let mut cursor = Cursor::new(&mut out);
            DynamicImage::ImageRgba8(rgba)
                .write_to(&mut cursor, ImageFormat::Qoi)
                .map_err(|e| format!("QOI encode failed: {e}"))?;
        }
        ImageFormatTarget::Pnm => {
            let rgb = flatten_onto_background(&img, bg);
            let mut cursor = Cursor::new(&mut out);
            DynamicImage::ImageRgb8(rgb)
                .write_to(&mut cursor, ImageFormat::Pnm)
                .map_err(|e| format!("PNM encode failed: {e}"))?;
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

pub fn image_to_svg_wrapper(input: &[u8]) -> Result<Vec<u8>, String> {
    let (img, _) = decode_any_image(input, 2.0)?;
    let png = encode_png_optimal(&img, CompressionType::Best)?;
    let b64 = BASE64.encode(&png);
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="0 0 {} {}">
  <image width="100%" height="100%" href="data:image/png;base64,{}" />
</svg>
"#,
        img.width(),
        img.height(),
        img.width(),
        img.height(),
        b64
    );
    Ok(svg.into_bytes())
}

pub fn image_to_html_wrapper(input: &[u8], title: &str) -> Result<Vec<u8>, String> {
    let (img, _) = decode_any_image(input, 2.0)?;
    let png = encode_png_optimal(&img, CompressionType::Best)?;
    let b64 = BASE64.encode(&png);
    let safe_title = title.replace('<', "&lt;").replace('>', "&gt;");
    let html = format!(
        r#"<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>{safe_title}</title></head>
<body style="margin:0;display:grid;place-items:center;min-height:100vh;background:#111;">
  <img src="data:image/png;base64,{b64}" width="{}" height="{}" alt="{safe_title}" style="max-width:100%;height:auto;" />
</body>
</html>
"#,
        img.width(),
        img.height()
    );
    Ok(html.into_bytes())
}

pub fn generate_favicon_pack(input: &[u8], app_name: &str) -> Result<Vec<FaviconAsset>, String> {
    if input.is_empty() {
        return Err("Input image is empty".into());
    }
    let (img, _) = decode_any_image(input, 4.0)?;
    let mut assets = Vec::new();

    for (name, size) in [
        ("favicon-16x16.png", 16u32),
        ("favicon-32x32.png", 32u32),
        ("apple-touch-icon.png", 180u32),
        ("icon-192.png", 192u32),
        ("icon-512.png", 512u32),
    ] {
        let resized = img.resize_exact(size, size, FilterType::Lanczos3);
        assets.push(FaviconAsset {
            name: name.into(),
            mime: "image/png".into(),
            bytes: encode_png_optimal(&resized, CompressionType::Best)?,
        });
    }

    let ico_img = img.resize_exact(32, 32, FilterType::Lanczos3);
    let mut ico_bytes = Vec::new();
    ico_img
        .write_to(&mut Cursor::new(&mut ico_bytes), ImageFormat::Ico)
        .map_err(|e| format!("ICO encode failed: {e}"))?;
    assets.push(FaviconAsset {
        name: "favicon.ico".into(),
        mime: "image/x-icon".into(),
        bytes: ico_bytes,
    });

    let safe_name = app_name.trim().replace('"', "");
    let label = if safe_name.is_empty() {
        "App"
    } else {
        &safe_name
    };
    let manifest = format!(
        "{{\n  \"name\": \"{label}\",\n  \"short_name\": \"{label}\",\n  \"icons\": [\n    {{ \"src\": \"/icon-192.png\", \"sizes\": \"192x192\", \"type\": \"image/png\" }},\n    {{ \"src\": \"/icon-512.png\", \"sizes\": \"512x512\", \"type\": \"image/png\" }}\n  ],\n  \"display\": \"standalone\"\n}}\n"
    );
    assets.push(FaviconAsset {
        name: "site.webmanifest".into(),
        mime: "application/manifest+json".into(),
        bytes: manifest.into_bytes(),
    });

    Ok(assets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;
    use renva_core_domain::{detect_file_kind, FileKind};

    fn sample_png(w: u32, h: u32) -> Vec<u8> {
        let img = RgbaImage::from_fn(w, h, |x, y| {
            Rgba([
                ((x * 3) % 200 + 20) as u8,
                ((y * 3) % 200 + 20) as u8,
                160,
                255,
            ])
        });
        encode_png_optimal(&DynamicImage::ImageRgba8(img), CompressionType::Fast).unwrap()
    }

    #[test]
    fn converts_png_across_extended_formats() {
        let png = sample_png(64, 48);
        for (target, expected_kind) in [
            (ImageFormatTarget::Jpeg, FileKind::Jpeg),
            (ImageFormatTarget::Tiff, FileKind::Tiff),
            (ImageFormatTarget::Qoi, FileKind::Qoi),
            (ImageFormatTarget::Pnm, FileKind::Pnm),
            (ImageFormatTarget::Tga, FileKind::Tga),
        ] {
            let out = convert_image(
                &png,
                &ImageTransformOptions {
                    target_format: target,
                    ..Default::default()
                },
            )
            .unwrap();
            let filename = format!("out.{}", out.extension);
            assert_eq!(
                detect_file_kind(&out.bytes, Some(&filename)).kind,
                expected_kind
            );
        }
    }

    #[test]
    fn lossless_png_upscale_hd_enhance_and_target_kb() {
        let png = sample_png(64, 48);
        let lossless = convert_image(
            &png,
            &ImageTransformOptions {
                target_format: ImageFormatTarget::Png,
                compression_mode: CompressionMode::Lossless,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!((lossless.width, lossless.height), (64, 48));
        assert!(lossless.output_size <= png.len());

        let upscaled = convert_image(
            &png,
            &ImageTransformOptions {
                target_format: ImageFormatTarget::Png,
                scale_factor: Some(2.0),
                auto_enhance: true,
                denoise: 25,
                sharpen: 35,
                saturation: 15,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!((upscaled.width, upscaled.height), (128, 96));

        let capped_jpg = convert_image(
            &upscaled.bytes,
            &ImageTransformOptions {
                target_format: ImageFormatTarget::Jpeg,
                target_max_kb: Some(4),
                background_hex: Some("#ffffff".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(capped_jpg.output_size <= 4 * 1024);
    }

    #[test]
    fn rasterizes_svg_and_generates_favicon_pack() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64"><rect width="64" height="64" rx="12" fill="#c9f081"/></svg>"##;
        let png = convert_image(
            svg,
            &ImageTransformOptions {
                target_format: ImageFormatTarget::Png,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(detect_file_kind(&png.bytes, None).kind, FileKind::Png);
        assert_eq!((png.width, png.height), (128, 128));

        let pack = generate_favicon_pack(svg, "Renva").unwrap();
        assert_eq!(pack.len(), 7);
        assert!(pack.iter().any(|a| a.name == "favicon.ico"));
        assert!(pack.iter().any(|a| a.name == "site.webmanifest"));
    }

    #[test]
    fn inspects_real_metadata_and_super_compresses_png_with_palette() {
        let png = sample_png(128, 128);
        let report = inspect_image_metadata(&png).unwrap();
        assert_eq!(report.format, "PNG");
        assert_eq!((report.width, report.height), (128, 128));
        assert!(!report.has_exif);

        let super_png = convert_image(
            &png,
            &ImageTransformOptions {
                target_format: ImageFormatTarget::Png,
                compression_mode: CompressionMode::Max,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(detect_file_kind(&super_png.bytes, None).kind, FileKind::Png);
        assert!(super_png.output_size <= png.len());
    }
}
