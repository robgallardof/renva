use lopdf::{dictionary, Document, Object, ObjectId, Stream};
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageRotation {
    pub page: u32,
    pub degrees: i32,
}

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

    let to_delete: Vec<u32> = (1..=total).filter(|p| !pages_1_based.contains(p)).collect();
    if !to_delete.is_empty() {
        doc.delete_pages(&to_delete);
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

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
    use std::io::Cursor;

    fn sample_png(w: u32, h: u32) -> Vec<u8> {
        let img = RgbaImage::from_fn(w, h, |_, _| Rgba([120, 180, 140, 255]));
        let mut out = Vec::new();
        DynamicImage::ImageRgba8(img)
            .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .unwrap();
        out
    }

    #[test]
    fn creates_merges_and_extracts_pdf_pages() {
        let img1 = sample_png(120, 80);
        let img2 = sample_png(90, 90);
        let pdf1 = images_to_pdf(&[&img1]).unwrap();
        let pdf2 = images_to_pdf(&[&img2, &img1]).unwrap();

        assert_eq!(inspect_pdf(&pdf1).unwrap().page_count, 1);
        assert_eq!(inspect_pdf(&pdf2).unwrap().page_count, 2);

        let merged = merge_pdfs(&[&pdf1, &pdf2]).unwrap();
        assert_eq!(inspect_pdf(&merged).unwrap().page_count, 3);

        let extracted = extract_and_rotate_pages(
            &merged,
            &[1, 3],
            &[PageRotation {
                page: 1,
                degrees: 90,
            }],
        )
        .unwrap();
        assert_eq!(inspect_pdf(&extracted).unwrap().page_count, 2);
    }
}
