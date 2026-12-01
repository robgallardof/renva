use lopdf::{dictionary, Document, Object, ObjectId, Stream, StringFormat};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfInfo {
    pub page_count: usize,
    pub version: String,
    pub encrypted: bool,
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub size_bytes: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfMetadataPatch {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    #[serde(default)]
    pub strip_all: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfCompressOutput {
    pub bytes: Vec<u8>,
    pub original_size: usize,
    pub output_size: usize,
    pub recompressed_images: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfTextExtraction {
    pub page_count: usize,
    pub pages: Vec<String>,
    pub likely_scanned: bool,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfDocxOutput {
    pub bytes: Vec<u8>,
    pub page_count: usize,
    pub likely_scanned: bool,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageRotation {
    pub page: u32,
    pub degrees: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextAnnotation {
    pub page: u32,
    pub x_norm: f32,
    pub y_norm: f32,
    pub text: String,
    #[serde(default = "default_font_size")]
    pub font_size: f32,
    #[serde(default = "default_text_color")]
    pub color_hex: String,
}

fn default_font_size() -> f32 {
    16.0
}

fn default_text_color() -> String {
    "#111111".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RectAnnotation {
    pub page: u32,
    pub x_norm: f32,
    pub y_norm: f32,
    pub w_norm: f32,
    pub h_norm: f32,
    #[serde(default = "default_rect_color")]
    pub color_hex: String,
    #[serde(default)]
    pub redact: bool,
}

fn default_rect_color() -> String {
    "#ffe066".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StrokeAnnotation {
    pub page: u32,
    pub points: Vec<[f32; 2]>,
    #[serde(default = "default_text_color")]
    pub color_hex: String,
    #[serde(default = "default_stroke_width")]
    pub width: f32,
}

fn default_stroke_width() -> f32 {
    2.5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatermarkOptions {
    pub text: String,
    #[serde(default = "default_watermark_size")]
    pub font_size: f32,
    #[serde(default = "default_watermark_color")]
    pub color_hex: String,
}

fn default_watermark_size() -> f32 {
    44.0
}

fn default_watermark_color() -> String {
    "#999999".into()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfEditRequest {
    #[serde(default)]
    pub texts: Vec<TextAnnotation>,
    #[serde(default)]
    pub rects: Vec<RectAnnotation>,
    #[serde(default)]
    pub strokes: Vec<StrokeAnnotation>,
    pub watermark: Option<WatermarkOptions>,
    #[serde(default)]
    pub add_page_numbers: bool,
}

fn read_info_string(doc: &Document, key: &[u8]) -> Option<String> {
    let info_id = doc.trailer.get(b"Info").ok()?.as_reference().ok()?;
    let dict = doc.get_dictionary(info_id).ok()?;
    let obj = dict.get(key).ok()?;
    match obj {
        Object::String(bytes, _) => {
            let text = String::from_utf8_lossy(bytes).trim().to_string();
            if text.is_empty() {
                None
            } else {
                Some(text)
            }
        }
        _ => None,
    }
}

fn parse_hex_rgb(hex: &str) -> (f32, f32, f32) {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&clean[0..2], 16),
            u8::from_str_radix(&clean[2..4], 16),
            u8::from_str_radix(&clean[4..6], 16),
        ) {
            return (
                f32::from(r) / 255.0,
                f32::from(g) / 255.0,
                f32::from(b) / 255.0,
            );
        }
    }
    (0.08, 0.08, 0.08)
}

fn pdf_escape_latin1(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let mapped = match ch {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ñ' => 'n',
            'Á' | 'À' | 'Ä' => 'A',
            'É' | 'È' | 'Ë' => 'E',
            'Í' | 'Ì' | 'Ï' => 'I',
            'Ó' | 'Ò' | 'Ö' => 'O',
            'Ú' | 'Ù' | 'Ü' => 'U',
            'Ñ' => 'N',
            '—' | '–' => '-',
            c if c.is_ascii() && !c.is_ascii_control() => c,
            _ => ' ',
        };
        match mapped {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            other => out.push(other),
        }
    }
    out
}

fn page_dimensions(doc: &Document, page_id: ObjectId) -> (f32, f32) {
    let mut current = Some(page_id);
    while let Some(id) = current {
        if let Ok(dict) = doc.get_dictionary(id) {
            if let Ok(Object::Array(box_arr)) = dict.get(b"MediaBox") {
                if box_arr.len() == 4 {
                    let num = |o: &Object| match o {
                        Object::Real(v) => Some(*v),
                        Object::Integer(v) => Some(*v as f32),
                        _ => None,
                    };
                    if let (Some(x0), Some(y0), Some(x1), Some(y1)) = (
                        num(&box_arr[0]),
                        num(&box_arr[1]),
                        num(&box_arr[2]),
                        num(&box_arr[3]),
                    ) {
                        return ((x1 - x0).abs().max(72.0), (y1 - y0).abs().max(72.0));
                    }
                }
            }
            current = dict.get(b"Parent").ok().and_then(|o| o.as_reference().ok());
        } else {
            break;
        }
    }
    (595.0, 842.0)
}

pub fn inspect_pdf(bytes: &[u8]) -> Result<PdfInfo, String> {
    let doc = Document::load_mem(bytes).map_err(|e| format!("Invalid PDF: {e}"))?;
    Ok(PdfInfo {
        page_count: doc.get_pages().len(),
        version: doc.version.clone(),
        encrypted: doc.is_encrypted(),
        title: read_info_string(&doc, b"Title"),
        author: read_info_string(&doc, b"Author"),
        subject: read_info_string(&doc, b"Subject"),
        size_bytes: bytes.len(),
    })
}

pub fn update_pdf_metadata(bytes: &[u8], patch: &PdfMetadataPatch) -> Result<Vec<u8>, String> {
    let mut doc = Document::load_mem(bytes).map_err(|e| format!("Invalid PDF: {e}"))?;
    if doc.is_encrypted() {
        return Err("PDF is encrypted; unlock it before editing metadata.".into());
    }
    if patch.strip_all {
        doc.trailer.remove(b"Info");
    } else {
        let mut dict = dictionary! {};
        if let Some(title) = patch
            .title
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            dict.set(
                "Title",
                Object::String(title.as_bytes().to_vec(), StringFormat::Literal),
            );
        }
        if let Some(author) = patch
            .author
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            dict.set(
                "Author",
                Object::String(author.as_bytes().to_vec(), StringFormat::Literal),
            );
        }
        if let Some(subject) = patch
            .subject
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            dict.set(
                "Subject",
                Object::String(subject.as_bytes().to_vec(), StringFormat::Literal),
            );
        }
        let info_id = doc.add_object(Object::Dictionary(dict));
        doc.trailer.set("Info", info_id);
    }
    doc.compress();
    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| format!("Could not save PDF metadata: {e}"))?;
    Ok(out)
}

pub fn merge_pdfs(inputs: &[&[u8]]) -> Result<Vec<u8>, String> {
    if inputs.is_empty() {
        return Err("Provide at least one PDF to merge".into());
    }
    let mut max_id: u32 = 1;
    let mut documents_pages: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut documents_objects: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut merged = Document::with_version("1.5");

    for (idx, raw) in inputs.iter().enumerate() {
        let mut doc = Document::load_mem(raw)
            .map_err(|e| format!("PDF #{} could not be read: {e}", idx + 1))?;
        if doc.is_encrypted() {
            return Err(format!(
                "PDF #{} is encrypted; unlock it before merging.",
                idx + 1
            ));
        }
        doc.renumber_objects_with(max_id);
        max_id = doc.max_id + 1;

        for (_, object_id) in doc.get_pages() {
            if let Ok(obj) = doc.get_object(object_id) {
                documents_pages.insert(object_id, obj.to_owned());
            }
        }
        documents_objects.extend(doc.objects);
    }

    let mut catalog_object: Option<(ObjectId, Object)> = None;
    let mut pages_object: Option<(ObjectId, Object)> = None;

    for (object_id, object) in documents_objects {
        match object.type_name().unwrap_or(b"") {
            b"Catalog" => {
                catalog_object = Some((
                    if let Some((id, _)) = catalog_object {
                        id
                    } else {
                        object_id
                    },
                    object,
                ));
            }
            b"Pages" => {
                if let Ok(dictionary) = object.as_dict() {
                    let mut dictionary = dictionary.clone();
                    if let Some((_, ref existing)) = pages_object {
                        if let Ok(old_dict) = existing.as_dict() {
                            dictionary.extend(old_dict);
                        }
                    }
                    pages_object = Some((
                        if let Some((id, _)) = pages_object {
                            id
                        } else {
                            object_id
                        },
                        Object::Dictionary(dictionary),
                    ));
                }
            }
            b"Page" | b"Outlines" | b"Outline" => {}
            _ => {
                merged.objects.insert(object_id, object);
            }
        }
    }

    let (pages_id, pages_obj) = pages_object.ok_or("Merged PDF has no page tree")?;
    let (catalog_id, catalog_obj) = catalog_object.ok_or("Merged PDF has no catalog")?;

    for (page_id, object) in &documents_pages {
        if let Ok(dictionary) = object.as_dict() {
            let mut dictionary = dictionary.clone();
            dictionary.set("Parent", pages_id);
            merged
                .objects
                .insert(*page_id, Object::Dictionary(dictionary));
        }
    }

    if let Ok(dictionary) = pages_obj.as_dict() {
        let mut dictionary = dictionary.clone();
        dictionary.set("Count", documents_pages.len() as u32);
        dictionary.set(
            "Kids",
            documents_pages
                .keys()
                .map(|id| Object::Reference(*id))
                .collect::<Vec<_>>(),
        );
        merged
            .objects
            .insert(pages_id, Object::Dictionary(dictionary));
    }

    if let Ok(dictionary) = catalog_obj.as_dict() {
        let mut dictionary = dictionary.clone();
        dictionary.set("Pages", pages_id);
        dictionary.remove(b"Outlines");
        merged
            .objects
            .insert(catalog_id, Object::Dictionary(dictionary));
    }

    merged.trailer.set("Root", catalog_id);
    merged.max_id = merged.objects.len() as u32;
    merged.renumber_objects();
    merged.adjust_zero_pages();
    merged.compress();

    let mut out = Vec::new();
    merged
        .save_to(&mut out)
        .map_err(|e| format!("Could not save merged PDF: {e}"))?;
    Ok(out)
}

/// Extracts, reorders (preserving exact sequence in `pages_1_based`), and rotates pages.
pub fn extract_and_rotate_pages(
    input: &[u8],
    pages_1_based: &[u32],
    rotations: &[PageRotation],
) -> Result<Vec<u8>, String> {
    if pages_1_based.is_empty() {
        return Err("Select at least one page".into());
    }
    let mut doc = Document::load_mem(input).map_err(|e| format!("Invalid PDF: {e}"))?;
    if doc.is_encrypted() {
        return Err("PDF is encrypted; unlock it first.".into());
    }
    let all_pages = doc.get_pages();
    let total = all_pages.len() as u32;
    for &p in pages_1_based {
        if p == 0 || p > total {
            return Err(format!("Page {p} is out of range (1..={total})"));
        }
    }

    for rot in rotations {
        if let Some(&page_id) = all_pages.get(&rot.page) {
            if let Ok(dict) = doc.get_dictionary_mut(page_id) {
                let current = dict
                    .get(b"Rotate")
                    .ok()
                    .and_then(|o| o.as_i64().ok())
                    .unwrap_or(0);
                let next = (current + rot.degrees as i64).rem_euclid(360);
                dict.set("Rotate", next);
            }
        }
    }

    // Rebuild root Pages tree Kids array in the exact user-specified order.
    let catalog_id = doc
        .trailer
        .get(b"Root")
        .and_then(|o| o.as_reference())
        .map_err(|_| "PDF catalog missing")?;
    let pages_root_id = doc
        .get_dictionary(catalog_id)
        .and_then(|d| d.get(b"Pages"))
        .and_then(|o| o.as_reference())
        .map_err(|_| "PDF Pages root missing")?;

    let mut ordered_kids = Vec::with_capacity(pages_1_based.len());
    for &p in pages_1_based {
        let page_id = *all_pages
            .get(&p)
            .ok_or_else(|| format!("Page {p} missing"))?;
        if let Ok(page_dict) = doc.get_dictionary_mut(page_id) {
            page_dict.set("Parent", pages_root_id);
        }
        ordered_kids.push(Object::Reference(page_id));
    }

    if let Ok(root_pages) = doc.get_dictionary_mut(pages_root_id) {
        root_pages.set("Kids", ordered_kids);
        root_pages.set("Count", pages_1_based.len() as i64);
    }

    doc.prune_objects();
    doc.compress();

    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| format!("Could not save PDF: {e}"))?;
    Ok(out)
}

pub fn images_to_pdf(images: &[&[u8]]) -> Result<Vec<u8>, String> {
    if images.is_empty() {
        return Err("Provide at least one image".into());
    }
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let mut kid_refs = Vec::new();

    for (idx, raw) in images.iter().enumerate() {
        let decoded = image::load_from_memory(raw)
            .map_err(|e| format!("Image #{} could not be decoded: {e}", idx + 1))?;
        let rgb = decoded.to_rgb8();
        let (w, h) = rgb.dimensions();

        let mut jpeg_bytes = Vec::new();
        {
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg_bytes, 90);
            enc.encode(&rgb, w, h, image::ExtendedColorType::Rgb8)
                .map_err(|e| format!("Image #{} encode failed: {e}", idx + 1))?;
        }

        let image_stream = Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Image",
                "Width" => w as i64,
                "Height" => h as i64,
                "ColorSpace" => "DeviceRGB",
                "BitsPerComponent" => 8,
                "Filter" => "DCTDecode",
            },
            jpeg_bytes,
        );
        let image_id = doc.add_object(image_stream);

        let content_ops = format!("q\n{w} 0 0 {h} 0 0 cm\n/Im0 Do\nQ\n");
        let content_id = doc.add_object(Stream::new(dictionary! {}, content_ops.into_bytes()));

        let resources = dictionary! {
            "XObject" => dictionary! {
                "Im0" => image_id,
            },
        };
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), (w as i64).into(), (h as i64).into()],
            "Resources" => resources,
            "Contents" => content_id,
        });
        kid_refs.push(Object::Reference(page_id));
    }

    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kid_refs.clone(),
            "Count" => kid_refs.len() as i64,
        }),
    );

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| format!("Could not save PDF: {e}"))?;
    Ok(out)
}

pub fn compress_pdf(input: &[u8], image_quality: u8) -> Result<PdfCompressOutput, String> {
    let mut doc = Document::load_mem(input).map_err(|e| format!("Invalid PDF: {e}"))?;
    if doc.is_encrypted() {
        return Err("PDF is encrypted; unlock it before compressing.".into());
    }
    let quality = image_quality.clamp(20, 95);
    let mut recompressed_images = 0usize;
    let mut warnings = Vec::new();

    let ids: Vec<ObjectId> = doc.objects.keys().copied().collect();
    for id in ids {
        let Some(Object::Stream(stream)) = doc.objects.get_mut(&id) else {
            continue;
        };
        let is_image = stream
            .dict
            .get(b"Subtype")
            .ok()
            .and_then(|o| o.as_name().ok())
            == Some(b"Image".as_slice());
        let is_dct = stream
            .dict
            .get(b"Filter")
            .ok()
            .and_then(|o| o.as_name().ok())
            == Some(b"DCTDecode".as_slice());
        if !is_image || !is_dct {
            continue;
        }
        if let Ok(decoded) = image::load_from_memory(&stream.content) {
            let rgb = decoded.to_rgb8();
            let (w, h) = rgb.dimensions();
            let mut next_jpeg = Vec::new();
            let mut enc =
                image::codecs::jpeg::JpegEncoder::new_with_quality(&mut next_jpeg, quality);
            if enc
                .encode(&rgb, w, h, image::ExtendedColorType::Rgb8)
                .is_ok()
                && next_jpeg.len() < stream.content.len()
            {
                stream.set_plain_content(next_jpeg);
                stream.dict.set("Filter", "DCTDecode");
                stream.dict.set("ColorSpace", "DeviceRGB");
                stream.dict.set("BitsPerComponent", 8);
                stream.dict.set("Width", w as i64);
                stream.dict.set("Height", h as i64);
                recompressed_images += 1;
            }
        }
    }

    doc.prune_objects();
    doc.compress();

    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| format!("Could not save compressed PDF: {e}"))?;

    if out.len() >= input.len() {
        warnings.push(
            "PDF streams were already tightly compressed; size reduction was minimal.".into(),
        );
    }

    Ok(PdfCompressOutput {
        output_size: out.len(),
        bytes: out,
        original_size: input.len(),
        recompressed_images,
        warnings,
    })
}

pub fn extract_pdf_text(bytes: &[u8]) -> Result<PdfTextExtraction, String> {
    let doc = Document::load_mem(bytes).map_err(|e| format!("Invalid PDF: {e}"))?;
    if doc.is_encrypted() {
        return Err("PDF is encrypted; unlock it before extracting text.".into());
    }
    let page_nums: Vec<u32> = doc.get_pages().keys().copied().collect();
    let mut pages = Vec::with_capacity(page_nums.len());
    let mut total_chars = 0usize;

    for p in &page_nums {
        let extracted = doc.extract_text(&[*p]).unwrap_or_default();
        let cleaned = extracted.trim().to_string();
        total_chars += cleaned.len();
        pages.push(cleaned);
    }

    let likely_scanned = !page_nums.is_empty() && total_chars < page_nums.len() * 12;
    let mut warnings = Vec::new();
    if likely_scanned {
        warnings.push(
            "Very little selectable text found. This PDF appears to be scanned/image-only and would require OCR for full text extraction."
                .into(),
        );
    }

    Ok(PdfTextExtraction {
        page_count: page_nums.len(),
        pages,
        likely_scanned,
        warnings,
    })
}

pub fn pdf_to_docx(bytes: &[u8], title: Option<&str>) -> Result<PdfDocxOutput, String> {
    let extracted = extract_pdf_text(bytes)?;
    let mut warnings = extracted.warnings;
    warnings.push(
        "PDF-to-DOCX preserves extracted text and page breaks locally; complex multi-column magazine layouts may differ."
            .into(),
    );
    let docx_bytes = renva_core_docs::build_docx_from_pages(&extracted.pages, title)?;
    Ok(PdfDocxOutput {
        bytes: docx_bytes,
        page_count: extracted.page_count,
        likely_scanned: extracted.likely_scanned,
        warnings,
    })
}

pub fn text_to_pdf(text: &str, title: Option<&str>) -> Result<Vec<u8>, String> {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let bold_font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica-Bold",
    });

    // Build wrapped lines with font size metadata.
    let mut lines: Vec<(String, f32, bool)> = Vec::new();
    if let Some(t) = title.map(str::trim).filter(|s| !s.is_empty()) {
        lines.push((t.to_string(), 18.0, true));
        lines.push((String::new(), 11.0, false));
    }

    for raw in text.lines() {
        let trimmed = raw.trim_end();
        let (content, size, bold) = if let Some(rest) = trimmed.strip_prefix("# ") {
            (rest.trim(), 16.0, true)
        } else if let Some(rest) = trimmed.strip_prefix("## ") {
            (rest.trim(), 13.5, true)
        } else if let Some(rest) = trimmed.strip_prefix("### ") {
            (rest.trim(), 12.0, true)
        } else {
            (trimmed, 11.0, false)
        };

        if content.is_empty() {
            lines.push((String::new(), 11.0, false));
            continue;
        }
        let max_chars = ((495.0 / (size * 0.52)) as usize).max(24);
        let mut current = String::new();
        for word in content.split_whitespace() {
            if !current.is_empty() && current.len() + 1 + word.len() > max_chars {
                lines.push((current, size, bold));
                current = word.to_string();
            } else {
                if !current.is_empty() {
                    current.push(' ');
                }
                current.push_str(word);
            }
        }
        if !current.is_empty() {
            lines.push((current, size, bold));
        }
    }
    if lines.is_empty() {
        lines.push((String::new(), 11.0, false));
    }

    let mut kid_refs = Vec::new();
    let mut idx = 0usize;
    while idx < lines.len() {
        let mut ops = String::from("0.1 0.1 0.1 rg\n");
        let mut y = 785.0f32;
        while idx < lines.len() && y >= 55.0 {
            let (ref line, size, bold) = lines[idx];
            if !line.is_empty() {
                let font_key = if bold { "F2" } else { "F1" };
                let escaped = pdf_escape_latin1(line);
                ops.push_str(&format!(
                    "BT /{font_key} {size:.1} Tf 50 {y:.1} Td ({escaped}) Tj ET\n"
                ));
            }
            y -= size * 1.45;
            idx += 1;
        }
        let content_id = doc.add_object(Stream::new(dictionary! {}, ops.into_bytes()));
        let resources = dictionary! {
            "Font" => dictionary! {
                "F1" => font_id,
                "F2" => bold_font_id,
            },
        };
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            "Resources" => resources,
            "Contents" => content_id,
        });
        kid_refs.push(Object::Reference(page_id));
    }

    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kid_refs.clone(),
            "Count" => kid_refs.len() as i64,
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);
    doc.compress();

    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| format!("Could not build PDF: {e}"))?;
    Ok(out)
}

pub fn apply_pdf_annotations(bytes: &[u8], edits: &PdfEditRequest) -> Result<Vec<u8>, String> {
    let mut doc = Document::load_mem(bytes).map_err(|e| format!("Invalid PDF: {e}"))?;
    if doc.is_encrypted() {
        return Err("PDF is encrypted; unlock it before editing.".into());
    }

    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let gs_translucent_id = doc.add_object(dictionary! {
        "Type" => "ExtGState",
        "ca" => 0.35,
        "CA" => 0.35,
    });
    let gs_opaque_id = doc.add_object(dictionary! {
        "Type" => "ExtGState",
        "ca" => 1.0,
        "CA" => 1.0,
    });

    let pages = doc.get_pages();
    let total_pages = pages.len();

    for (page_num, page_id) in pages {
        let (pw, ph) = page_dimensions(&doc, page_id);
        let mut overlay = String::new();

        // 1. Watermark across every page
        if let Some(ref wm) = edits.watermark {
            let trimmed = wm.text.trim();
            if !trimmed.is_empty() {
                let (r, g, b) = parse_hex_rgb(&wm.color_hex);
                let escaped = pdf_escape_latin1(trimmed);
                let sz = wm.font_size.clamp(12.0, 96.0);
                let cx = pw * 0.22;
                let cy = ph * 0.42;
                overlay.push_str(&format!(
                    "q /RenvaGS gs {r:.3} {g:.3} {b:.3} rg BT /RenvaFont {sz:.1} Tf 0.866 0.5 -0.5 0.866 {cx:.1} {cy:.1} Tm ({escaped}) Tj ET Q\n"
                ));
            }
        }

        // 2. Highlights & redactions on this page
        for rect in edits.rects.iter().filter(|r| r.page == page_num) {
            let x = rect.x_norm.clamp(0.0, 1.0) * pw;
            let w = rect.w_norm.clamp(0.0, 1.0) * pw;
            let h = rect.h_norm.clamp(0.0, 1.0) * ph;
            let y = ph - (rect.y_norm.clamp(0.0, 1.0) * ph) - h;
            if rect.redact {
                overlay.push_str(&format!(
                    "q /RenvaGSOpaque gs 0 0 0 rg {x:.2} {y:.2} {w:.2} {h:.2} re f Q\n"
                ));
            } else {
                let (r, g, b) = parse_hex_rgb(&rect.color_hex);
                overlay.push_str(&format!(
                    "q /RenvaGS gs {r:.3} {g:.3} {b:.3} rg {x:.2} {y:.2} {w:.2} {h:.2} re f Q\n"
                ));
            }
        }

        // 3. Freehand strokes / signatures on this page
        for stroke in edits.strokes.iter().filter(|s| s.page == page_num) {
            if stroke.points.len() < 2 {
                continue;
            }
            let (r, g, b) = parse_hex_rgb(&stroke.color_hex);
            let lw = stroke.width.clamp(0.5, 24.0);
            overlay.push_str(&format!(
                "q /RenvaGSOpaque gs 1 J 1 j {lw:.2} w {r:.3} {g:.3} {b:.3} RG "
            ));
            for (i, pt) in stroke.points.iter().enumerate() {
                let x = pt[0].clamp(0.0, 1.0) * pw;
                let y = ph - (pt[1].clamp(0.0, 1.0) * ph);
                if i == 0 {
                    overlay.push_str(&format!("{x:.2} {y:.2} m "));
                } else {
                    overlay.push_str(&format!("{x:.2} {y:.2} l "));
                }
            }
            overlay.push_str("S Q\n");
        }

        // 4. Text annotations on this page
        for txt in edits.texts.iter().filter(|t| t.page == page_num) {
            let trimmed = txt.text.trim();
            if trimmed.is_empty() {
                continue;
            }
            let (r, g, b) = parse_hex_rgb(&txt.color_hex);
            let sz = txt.font_size.clamp(6.0, 96.0);
            let x = txt.x_norm.clamp(0.0, 1.0) * pw;
            let y = (ph - txt.y_norm.clamp(0.0, 1.0) * ph - sz).max(4.0);
            let escaped = pdf_escape_latin1(trimmed);
            overlay.push_str(&format!(
                "q /RenvaGSOpaque gs {r:.3} {g:.3} {b:.3} rg BT /RenvaFont {sz:.1} Tf {x:.2} {y:.2} Td ({escaped}) Tj ET Q\n"
            ));
        }

        // 5. Page numbers
        if edits.add_page_numbers {
            let label = format!("{page_num} / {total_pages}");
            let x = (pw * 0.5) - (label.len() as f32 * 2.8);
            overlay.push_str(&format!(
                "q /RenvaGSOpaque gs 0.35 0.35 0.35 rg BT /RenvaFont 10 Tf {x:.2} 22 Td ({label}) Tj ET Q\n"
            ));
        }

        if overlay.is_empty() {
            continue;
        }

        // Ensure page Resources dictionary has our Font and ExtGState entries.
        let existing_res_id = doc
            .get_dictionary(page_id)
            .ok()
            .and_then(|d| d.get(b"Resources").ok())
            .and_then(|o| o.as_reference().ok());

        let mut res_dict = if let Some(rid) = existing_res_id {
            doc.get_dictionary(rid)
                .cloned()
                .unwrap_or_else(|_| dictionary! {})
        } else {
            doc.get_dictionary(page_id)
                .ok()
                .and_then(|d| d.get(b"Resources").ok())
                .and_then(|o| o.as_dict().ok())
                .cloned()
                .unwrap_or_else(|| dictionary! {})
        };

        let mut fonts_dict = match res_dict.get(b"Font") {
            Ok(Object::Dictionary(d)) => d.clone(),
            Ok(Object::Reference(r)) => doc
                .get_dictionary(*r)
                .cloned()
                .unwrap_or_else(|_| dictionary! {}),
            _ => dictionary! {},
        };
        fonts_dict.set("RenvaFont", font_id);
        res_dict.set("Font", Object::Dictionary(fonts_dict));

        let mut gs_dict = match res_dict.get(b"ExtGState") {
            Ok(Object::Dictionary(d)) => d.clone(),
            Ok(Object::Reference(r)) => doc
                .get_dictionary(*r)
                .cloned()
                .unwrap_or_else(|_| dictionary! {}),
            _ => dictionary! {},
        };
        gs_dict.set("RenvaGS", gs_translucent_id);
        gs_dict.set("RenvaGSOpaque", gs_opaque_id);
        res_dict.set("ExtGState", Object::Dictionary(gs_dict));

        let overlay_id = doc.add_object(Stream::new(dictionary! {}, overlay.into_bytes()));

        if let Ok(page_dict) = doc.get_dictionary_mut(page_id) {
            page_dict.set("Resources", Object::Dictionary(res_dict));
            let next_contents = match page_dict.get(b"Contents").ok().cloned() {
                Some(Object::Reference(existing_id)) => Object::Array(vec![
                    Object::Reference(existing_id),
                    Object::Reference(overlay_id),
                ]),
                Some(Object::Array(mut arr)) => {
                    arr.push(Object::Reference(overlay_id));
                    Object::Array(arr)
                }
                _ => Object::Reference(overlay_id),
            };
            page_dict.set("Contents", next_contents);
        }
    }

    doc.compress();
    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| format!("Could not save annotated PDF: {e}"))?;
    Ok(out)
}

const PDF_PAD_BYTES: [u8; 32] = [
    0x28, 0xBF, 0x4E, 0x5E, 0x4E, 0x75, 0x8A, 0x41, 0x64, 0x00, 0x4E, 0x56, 0xFF, 0xFA, 0x01, 0x08,
    0x2E, 0x2E, 0x00, 0xB6, 0xD0, 0x68, 0x3E, 0x80, 0x2F, 0x0C, 0xA9, 0xFE, 0x64, 0x53, 0x69, 0x7A,
];

fn rc4_apply(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut s = [0u8; 256];
    for (i, slot) in s.iter_mut().enumerate() {
        *slot = i as u8;
    }
    let mut j: u8 = 0;
    for i in 0..256 {
        j = j.wrapping_add(s[i]).wrapping_add(key[i % key.len()]);
        s.swap(i, j as usize);
    }
    let mut i: u8 = 0;
    let mut j: u8 = 0;
    let mut out = Vec::with_capacity(data.len());
    for &b in data {
        i = i.wrapping_add(1);
        j = j.wrapping_add(s[i as usize]);
        s.swap(i as usize, j as usize);
        let k = s[s[i as usize].wrapping_add(s[j as usize]) as usize];
        out.push(b ^ k);
    }
    out
}

fn pad_pdf_password(password: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    let len = password.len().min(32);
    out[..len].copy_from_slice(&password[..len]);
    if len < 32 {
        out[len..].copy_from_slice(&PDF_PAD_BYTES[..32 - len]);
    }
    out
}

fn aes128_cbc_encrypt_object(
    file_key: &[u8; 16],
    file_id: &[u8; 16],
    obj_id: ObjectId,
    plaintext: &[u8],
) -> Vec<u8> {
    use aes::cipher::{block_padding::Pkcs7, BlockEncryptMut, KeyIvInit};
    use md5::{Digest as _, Md5};

    let mut key_input = Vec::with_capacity(25);
    key_input.extend_from_slice(file_key);
    key_input.extend_from_slice(&obj_id.0.to_le_bytes()[..3]);
    key_input.extend_from_slice(&obj_id.1.to_le_bytes()[..2]);
    key_input.extend_from_slice(b"sAlT");
    let obj_key = Md5::digest(&key_input);

    let mut iv_hasher = Md5::new();
    iv_hasher.update(file_id);
    iv_hasher.update(obj_id.0.to_le_bytes());
    iv_hasher.update(obj_id.1.to_le_bytes());
    iv_hasher.update(b"RenvaAESIV");
    let iv = iv_hasher.finalize();

    type Aes128CbcEnc = cbc::Encryptor<aes::Aes128>;
    let cipher = Aes128CbcEnc::new((&obj_key[..]).into(), (&iv[..]).into());
    let ciphertext = cipher.encrypt_padded_vec_mut::<Pkcs7>(plaintext);

    let mut out = Vec::with_capacity(16 + ciphertext.len());
    out.extend_from_slice(&iv);
    out.extend_from_slice(&ciphertext);
    out
}

/// Encrypts a PDF with PDF 1.6 standard AES-128-CBC (V=4, R=4, CFM=AESV2).
pub fn encrypt_pdf(
    bytes: &[u8],
    user_password: &str,
    owner_password: Option<&str>,
) -> Result<Vec<u8>, String> {
    use md5::{Digest as _, Md5};
    use sha2::Sha256;

    if user_password.is_empty() {
        return Err("Provide a non-empty password to protect the PDF.".into());
    }
    let mut doc = Document::load_mem(bytes).map_err(|e| format!("Invalid PDF: {e}"))?;
    if doc.is_encrypted() {
        return Err("PDF is already encrypted; unlock it first before changing passwords.".into());
    }
    doc.compress();

    // Deterministic unique 16-byte file ID derived from document bytes + password
    let mut id_hasher = Sha256::new();
    id_hasher.update(bytes);
    id_hasher.update(user_password.as_bytes());
    let id_digest = id_hasher.finalize();
    let mut file_id = [0u8; 16];
    file_id.copy_from_slice(&id_digest[..16]);

    let user_bytes = user_password.as_bytes();
    let owner_bytes = owner_password
        .filter(|s| !s.is_empty())
        .map(str::as_bytes)
        .unwrap_or(user_bytes);

    // Algorithm 3.3: Compute /O (owner password hash, 32 bytes)
    let mut owner_key_digest = Md5::digest(pad_pdf_password(owner_bytes));
    for _ in 0..50 {
        owner_key_digest = Md5::digest(owner_key_digest);
    }
    let mut o_val = rc4_apply(&owner_key_digest[..16], &pad_pdf_password(user_bytes));
    let mut temp_key = [0u8; 16];
    for i in 1u8..=19 {
        for (idx, b) in owner_key_digest[..16].iter().enumerate() {
            temp_key[idx] = b ^ i;
        }
        o_val = rc4_apply(&temp_key, &o_val);
    }

    // Permissions: allow high-quality printing and content extraction, deny modification
    let permissions: i32 = -1852;

    // Algorithm 3.2: Compute 16-byte file encryption key
    let mut key_buf = Vec::with_capacity(96);
    key_buf.extend_from_slice(&pad_pdf_password(user_bytes));
    key_buf.extend_from_slice(&o_val);
    key_buf.extend_from_slice(&(permissions as u32).to_le_bytes());
    key_buf.extend_from_slice(&file_id);
    let mut digest = Md5::digest(&key_buf);
    for _ in 0..50 {
        digest = Md5::digest(&digest[..16]);
    }
    let mut file_key = [0u8; 16];
    file_key.copy_from_slice(&digest[..16]);

    // Algorithm 3.5: Compute /U (user password hash, 32 bytes)
    let mut u_hasher = Md5::new();
    u_hasher.update(PDF_PAD_BYTES);
    u_hasher.update(file_id);
    let mut u_val = rc4_apply(&file_key, &u_hasher.finalize());
    for i in 1u8..=19 {
        for (idx, b) in file_key.iter().enumerate() {
            temp_key[idx] = b ^ i;
        }
        u_val = rc4_apply(&temp_key, &u_val);
    }
    u_val.extend_from_slice(&PDF_PAD_BYTES[..16]);

    let info_id = doc
        .trailer
        .get(b"Info")
        .ok()
        .and_then(|o| o.as_reference().ok());

    for (&obj_id, obj) in doc.objects.iter_mut() {
        match obj {
            Object::Stream(stream) => {
                let enc = aes128_cbc_encrypt_object(&file_key, &file_id, obj_id, &stream.content);
                stream.set_content(enc);
            }
            Object::String(content, format) => {
                *content = aes128_cbc_encrypt_object(&file_key, &file_id, obj_id, content);
                *format = lopdf::StringFormat::Hexadecimal;
            }
            Object::Dictionary(dict) if Some(obj_id) == info_id => {
                for (_, val) in dict.iter_mut() {
                    if let Object::String(content, format) = val {
                        *content = aes128_cbc_encrypt_object(&file_key, &file_id, obj_id, content);
                        *format = lopdf::StringFormat::Hexadecimal;
                    }
                }
            }
            _ => {}
        }
    }

    let encrypt_id = doc.add_object(dictionary! {
        "Filter" => "Standard",
        "V" => 4,
        "R" => 4,
        "Length" => 128,
        "O" => Object::String(o_val, lopdf::StringFormat::Hexadecimal),
        "U" => Object::String(u_val, lopdf::StringFormat::Hexadecimal),
        "P" => i64::from(permissions),
        "EncryptMetadata" => true,
        "CF" => dictionary! {
            "StdCF" => dictionary! {
                "AuthEvent" => "DocOpen",
                "CFM" => "AESV2",
                "Length" => 16,
            },
        },
        "StmF" => "StdCF",
        "StrF" => "StdCF",
    });

    doc.version = "1.6".into();
    doc.reference_table.cross_reference_type = lopdf::xref::XrefType::CrossReferenceTable;
    doc.trailer.set("Encrypt", encrypt_id);
    doc.trailer.set(
        "ID",
        Object::Array(vec![
            Object::String(file_id.to_vec(), lopdf::StringFormat::Hexadecimal),
            Object::String(file_id.to_vec(), lopdf::StringFormat::Hexadecimal),
        ]),
    );

    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| format!("Could not save encrypted PDF: {e}"))?;
    Ok(out)
}

/// Unlocks an encrypted PDF using the supplied user password and returns an unencrypted PDF.
pub fn decrypt_pdf(bytes: &[u8], password: &str) -> Result<Vec<u8>, String> {
    let mut doc = Document::load_mem(bytes).map_err(|e| format!("Invalid PDF: {e}"))?;
    if !doc.is_encrypted() {
        return Err("This PDF is not password-protected.".into());
    }
    // Skip unencrypted XRef streams so lopdf does not try to AES-decrypt them.
    doc.objects
        .retain(|_, obj| obj.type_name().ok() != Some(b"XRef"));
    doc.reference_table.cross_reference_type = lopdf::xref::XrefType::CrossReferenceTable;
    doc.decrypt(password)
        .map_err(|e| format!("Could not unlock PDF (check password or encryption version): {e}"))?;
    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| format!("Could not save unlocked PDF: {e}"))?;
    Ok(out)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfSplitPage {
    pub page: u32,
    pub name: String,
    pub bytes: Vec<u8>,
}

/// Splits every page of a PDF into its own standalone 1-page PDF (iLovePDF Split-All parity).
pub fn split_pdf_all(bytes: &[u8]) -> Result<Vec<PdfSplitPage>, String> {
    let info = inspect_pdf(bytes)?;
    if info.encrypted {
        return Err("PDF is encrypted; unlock it before splitting.".into());
    }
    let mut pages = Vec::with_capacity(info.page_count);
    for page_num in 1..=(info.page_count as u32) {
        let single = extract_and_rotate_pages(bytes, &[page_num], &[])?;
        pages.push(PdfSplitPage {
            page: page_num,
            name: format!("page-{page_num}.pdf"),
            bytes: single,
        });
    }
    Ok(pages)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractedPdfImage {
    pub name: String,
    pub mime: String,
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
}

/// Extracts original embedded images (JPEG / FlateDecode RGB/Gray) directly from a PDF without loss.
pub fn extract_pdf_images(bytes: &[u8]) -> Result<Vec<ExtractedPdfImage>, String> {
    let doc = Document::load_mem(bytes).map_err(|e| format!("Invalid PDF: {e}"))?;
    if doc.is_encrypted() {
        return Err("PDF is encrypted; unlock it before extracting images.".into());
    }

    let mut extracted = Vec::new();
    let mut index = 0usize;

    for obj in doc.objects.values() {
        let Object::Stream(stream) = obj else {
            continue;
        };
        if stream
            .dict
            .get(b"Subtype")
            .ok()
            .and_then(|o| o.as_name().ok())
            != Some(b"Image".as_slice())
        {
            continue;
        }
        let w = stream
            .dict
            .get(b"Width")
            .ok()
            .and_then(|o| o.as_i64().ok())
            .unwrap_or(0) as u32;
        let h = stream
            .dict
            .get(b"Height")
            .ok()
            .and_then(|o| o.as_i64().ok())
            .unwrap_or(0) as u32;
        if w == 0 || h == 0 {
            continue;
        }

        let filter_name = stream
            .dict
            .get(b"Filter")
            .ok()
            .and_then(|o| o.as_name().ok());

        if filter_name == Some(b"DCTDecode".as_slice()) {
            index += 1;
            extracted.push(ExtractedPdfImage {
                name: format!("image-{index}.jpg"),
                mime: "image/jpeg".into(),
                width: w,
                height: h,
                bytes: stream.content.clone(),
            });
            continue;
        }

        if let Ok(raw) = stream.decompressed_content() {
            let cs = stream
                .dict
                .get(b"ColorSpace")
                .ok()
                .and_then(|o| o.as_name().ok());
            let mut png_bytes = Vec::new();
            let encoded_ok = if cs == Some(b"DeviceRGB".as_slice())
                && raw.len() == (w as usize) * (h as usize) * 3
            {
                image::RgbImage::from_raw(w, h, raw)
                    .and_then(|rgb| {
                        image::DynamicImage::ImageRgb8(rgb)
                            .write_to(
                                &mut std::io::Cursor::new(&mut png_bytes),
                                image::ImageFormat::Png,
                            )
                            .ok()
                    })
                    .is_some()
            } else if cs == Some(b"DeviceGray".as_slice())
                && raw.len() == (w as usize) * (h as usize)
            {
                image::GrayImage::from_raw(w, h, raw)
                    .and_then(|gray| {
                        image::DynamicImage::ImageLuma8(gray)
                            .write_to(
                                &mut std::io::Cursor::new(&mut png_bytes),
                                image::ImageFormat::Png,
                            )
                            .ok()
                    })
                    .is_some()
            } else {
                false
            };

            if encoded_ok && !png_bytes.is_empty() {
                index += 1;
                extracted.push(ExtractedPdfImage {
                    name: format!("image-{index}.png"),
                    mime: "image/png".into(),
                    width: w,
                    height: h,
                    bytes: png_bytes,
                });
            }
        }
    }

    Ok(extracted)
}

/// Repairs and cleans a PDF by pruning orphaned objects, rebuilding the cross-reference table, and compressing streams.
pub fn repair_pdf(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut doc = Document::load_mem(bytes).map_err(|e| format!("Invalid PDF: {e}"))?;
    if doc.is_encrypted() {
        return Err("PDF is encrypted; unlock it before repairing.".into());
    }
    doc.prune_objects();
    doc.renumber_objects();
    doc.compress();
    doc.reference_table.cross_reference_type = lopdf::xref::XrefType::CrossReferenceTable;
    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| format!("Could not save repaired PDF: {e}"))?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
    use std::io::Cursor;

    fn sample_png(w: u32, h: u32) -> Vec<u8> {
        let img = RgbaImage::from_fn(w, h, |x, y| {
            Rgba([(x % 255) as u8, (y % 255) as u8, 140, 255])
        });
        let mut out = Vec::new();
        DynamicImage::ImageRgba8(img)
            .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .unwrap();
        out
    }

    #[test]
    fn creates_merges_reorders_edits_metadata_and_compresses_pdf() {
        let img1 = sample_png(240, 160);
        let img2 = sample_png(180, 180);
        let pdf1 = images_to_pdf(&[&img1]).unwrap();
        let pdf2 = images_to_pdf(&[&img2, &img1]).unwrap();

        let merged = merge_pdfs(&[&pdf1, &pdf2]).unwrap();
        assert_eq!(inspect_pdf(&merged).unwrap().page_count, 3);

        let reordered = extract_and_rotate_pages(
            &merged,
            &[3, 1],
            &[PageRotation {
                page: 1,
                degrees: 90,
            }],
        )
        .unwrap();
        assert_eq!(inspect_pdf(&reordered).unwrap().page_count, 2);

        let with_meta = update_pdf_metadata(
            &reordered,
            &PdfMetadataPatch {
                title: Some("Renva Report".into()),
                author: Some("Roberto".into()),
                subject: None,
                strip_all: false,
            },
        )
        .unwrap();
        assert_eq!(
            inspect_pdf(&with_meta).unwrap().title.as_deref(),
            Some("Renva Report")
        );

        let compressed = compress_pdf(&with_meta, 55).unwrap();
        assert!(compressed.output_size > 0);
        assert_eq!(inspect_pdf(&compressed.bytes).unwrap().page_count, 2);
    }

    #[test]
    fn builds_text_pdf_extracts_to_docx_and_applies_visual_annotations() {
        let pdf = text_to_pdf(
            "# Quarterly Plan\n\nRenva converts documents 100% locally.",
            Some("Plan"),
        )
        .unwrap();
        let extracted = extract_pdf_text(&pdf).unwrap();
        assert_eq!(extracted.page_count, 1);
        assert!(extracted.pages[0].contains("Renva"));

        let docx = pdf_to_docx(&pdf, Some("Plan")).unwrap();
        assert!(!docx.bytes.is_empty());
        assert!(!docx.likely_scanned);

        let annotated = apply_pdf_annotations(
            &pdf,
            &PdfEditRequest {
                texts: vec![TextAnnotation {
                    page: 1,
                    x_norm: 0.2,
                    y_norm: 0.3,
                    text: "Approved".into(),
                    font_size: 18.0,
                    color_hex: "#2d7a36".into(),
                }],
                rects: vec![RectAnnotation {
                    page: 1,
                    x_norm: 0.1,
                    y_norm: 0.5,
                    w_norm: 0.3,
                    h_norm: 0.05,
                    color_hex: "#ffe066".into(),
                    redact: false,
                }],
                strokes: vec![StrokeAnnotation {
                    page: 1,
                    points: vec![[0.2, 0.7], [0.4, 0.72], [0.5, 0.68]],
                    color_hex: "#111111".into(),
                    width: 2.0,
                }],
                watermark: Some(WatermarkOptions {
                    text: "CONFIDENTIAL".into(),
                    font_size: 40.0,
                    color_hex: "#888888".into(),
                }),
                add_page_numbers: true,
            },
        )
        .unwrap();
        assert_eq!(inspect_pdf(&annotated).unwrap().page_count, 1);
    }

    #[test]
    fn encrypts_and_decrypts_pdf_with_aes128() {
        let pdf = text_to_pdf("Confidential Renva Document", Some("Secret")).unwrap();
        let locked = encrypt_pdf(&pdf, "renva-pass-2026", Some("owner-999")).unwrap();
        assert!(inspect_pdf(&locked).unwrap().encrypted);
        assert!(decrypt_pdf(&locked, "wrong-pass").is_err());

        let unlocked = decrypt_pdf(&locked, "renva-pass-2026").unwrap();
        assert!(!inspect_pdf(&unlocked).unwrap().encrypted);
        let text = extract_pdf_text(&unlocked).unwrap();
        assert!(text.pages[0].contains("Confidential"));

        // Verify split_pdf_all, extract_pdf_images, and repair_pdf
        let img = sample_png(96, 64);
        let two_page_pdf = images_to_pdf(&[&img, &img]).unwrap();
        let split = split_pdf_all(&two_page_pdf).unwrap();
        assert_eq!(split.len(), 2);
        assert_eq!(split[0].name, "page-1.pdf");
        assert_eq!(inspect_pdf(&split[1].bytes).unwrap().page_count, 1);

        let extracted_imgs = extract_pdf_images(&two_page_pdf).unwrap();
        assert_eq!(extracted_imgs.len(), 2);
        assert_eq!(
            (extracted_imgs[0].width, extracted_imgs[0].height),
            (96, 64)
        );

        let repaired = repair_pdf(&two_page_pdf).unwrap();
        assert_eq!(inspect_pdf(&repaired).unwrap().page_count, 2);
    }
}
