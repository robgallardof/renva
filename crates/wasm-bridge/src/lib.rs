use js_sys::{Array, Uint8Array};
use renva_core_archive::{create_zip, extract_zip, list_zip, ArchiveFileInput};
use renva_core_convert::{convert_file as core_convert_file, UniversalConvertOptions};
use renva_core_docs::{convert_data, markdown_to_docx, markdown_to_html, parse_data_format};
use renva_core_domain::{detect_file_kind, sha256_hex};
use renva_core_image::{convert_image, generate_favicon_pack, ImageTransformOptions};
use renva_core_pdf::{
    apply_pdf_annotations, compress_pdf, decrypt_pdf, encrypt_pdf, extract_and_rotate_pages,
    extract_pdf_text, images_to_pdf, inspect_pdf, merge_pdfs, pdf_to_docx, text_to_pdf,
    update_pdf_metadata, PageRotation, PdfEditRequest, PdfMetadataPatch,
};
use wasm_bindgen::prelude::*;

fn to_js_err(err: impl ToString) -> JsValue {
    JsValue::from_str(&err.to_string())
}

#[wasm_bindgen]
pub fn detect_file(bytes: &[u8], filename: Option<String>) -> Result<JsValue, JsValue> {
    let detected = detect_file_kind(bytes, filename.as_deref());
    serde_wasm_bindgen::to_value(&detected).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn sha256_bytes(bytes: &[u8]) -> String {
    sha256_hex(bytes)
}

#[wasm_bindgen]
pub fn convert_image_wasm(bytes: &[u8], options_json: &str) -> Result<JsValue, JsValue> {
    let options: ImageTransformOptions = serde_json::from_str(options_json)
        .map_err(|e| to_js_err(format!("Invalid options: {e}")))?;
    let output = convert_image(bytes, &options).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&output).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn generate_favicon_pack_wasm(bytes: &[u8], app_name: &str) -> Result<JsValue, JsValue> {
    let assets = generate_favicon_pack(bytes, app_name).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&assets).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn inspect_pdf_wasm(bytes: &[u8]) -> Result<JsValue, JsValue> {
    let info = inspect_pdf(bytes).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&info).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn update_pdf_metadata_wasm(bytes: &[u8], patch_json: &str) -> Result<Vec<u8>, JsValue> {
    let patch: PdfMetadataPatch = serde_json::from_str(patch_json).map_err(to_js_err)?;
    update_pdf_metadata(bytes, &patch).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn merge_pdfs_wasm(files: Array) -> Result<Vec<u8>, JsValue> {
    let mut buffers: Vec<Vec<u8>> = Vec::with_capacity(files.length() as usize);
    for i in 0..files.length() {
        let arr = Uint8Array::new(&files.get(i));
        buffers.push(arr.to_vec());
    }
    let slices: Vec<&[u8]> = buffers.iter().map(|b| b.as_slice()).collect();
    merge_pdfs(&slices).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn extract_pdf_pages_wasm(
    bytes: &[u8],
    pages: &[u32],
    rotations_json: &str,
) -> Result<Vec<u8>, JsValue> {
    let rotations: Vec<PageRotation> = serde_json::from_str(rotations_json).map_err(to_js_err)?;
    extract_and_rotate_pages(bytes, pages, &rotations).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn images_to_pdf_wasm(files: Array) -> Result<Vec<u8>, JsValue> {
    let mut buffers: Vec<Vec<u8>> = Vec::with_capacity(files.length() as usize);
    for i in 0..files.length() {
        let arr = Uint8Array::new(&files.get(i));
        buffers.push(arr.to_vec());
    }
    let slices: Vec<&[u8]> = buffers.iter().map(|b| b.as_slice()).collect();
    images_to_pdf(&slices).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn compress_pdf_wasm(bytes: &[u8], image_quality: u8) -> Result<JsValue, JsValue> {
    let output = compress_pdf(bytes, image_quality).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&output).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn extract_pdf_text_wasm(bytes: &[u8]) -> Result<JsValue, JsValue> {
    let extracted = extract_pdf_text(bytes).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&extracted).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn pdf_to_docx_wasm(bytes: &[u8], title: Option<String>) -> Result<JsValue, JsValue> {
    let output = pdf_to_docx(bytes, title.as_deref()).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&output).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn text_to_pdf_wasm(text: &str, title: Option<String>) -> Result<Vec<u8>, JsValue> {
    text_to_pdf(text, title.as_deref()).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn apply_pdf_annotations_wasm(bytes: &[u8], edits_json: &str) -> Result<Vec<u8>, JsValue> {
    let edits: PdfEditRequest = serde_json::from_str(edits_json).map_err(to_js_err)?;
    apply_pdf_annotations(bytes, &edits).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn encrypt_pdf_wasm(
    bytes: &[u8],
    user_password: &str,
    owner_password: Option<String>,
) -> Result<Vec<u8>, JsValue> {
    encrypt_pdf(bytes, user_password, owner_password.as_deref()).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn decrypt_pdf_wasm(bytes: &[u8], password: &str) -> Result<Vec<u8>, JsValue> {
    decrypt_pdf(bytes, password).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn list_zip_wasm(bytes: &[u8]) -> Result<JsValue, JsValue> {
    let entries = list_zip(bytes).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&entries).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn create_zip_wasm(entries_js: JsValue, compression_level: u8) -> Result<Vec<u8>, JsValue> {
    let entries: Vec<ArchiveFileInput> =
        serde_wasm_bindgen::from_value(entries_js).map_err(to_js_err)?;
    create_zip(&entries, compression_level).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn extract_zip_wasm(bytes: &[u8], max_total_bytes: usize) -> Result<JsValue, JsValue> {
    let files = extract_zip(bytes, max_total_bytes).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&files).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn convert_data_wasm(
    input: &str,
    from: &str,
    to: &str,
    pretty: bool,
) -> Result<String, JsValue> {
    let from_fmt = parse_data_format(from).map_err(to_js_err)?;
    let to_fmt = parse_data_format(to).map_err(to_js_err)?;
    convert_data(input, from_fmt, to_fmt, pretty).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn markdown_to_html_wasm(input: &str) -> String {
    markdown_to_html(input)
}

#[wasm_bindgen]
pub fn markdown_to_docx_wasm(input: &str, title: Option<String>) -> Result<Vec<u8>, JsValue> {
    markdown_to_docx(input, title.as_deref()).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn convert_file_wasm(
    bytes: &[u8],
    filename: &str,
    target_ext: &str,
    options_json: &str,
) -> Result<JsValue, JsValue> {
    let options: UniversalConvertOptions = if options_json.trim().is_empty() {
        UniversalConvertOptions::default()
    } else {
        serde_json::from_str(options_json)
            .map_err(|e| to_js_err(format!("Invalid options: {e}")))?
    };
    let output = core_convert_file(bytes, filename, target_ext, &options).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&output).map_err(to_js_err)
}
