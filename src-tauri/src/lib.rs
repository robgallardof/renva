use renva_core_archive::{
    create_zip as core_create_zip, extract_zip as core_extract_zip, list_zip as core_list_zip,
    ArchiveEntryInfo, ArchiveFileInput,
};
use renva_core_codec::{
    base64_decode_to_bytes, compute_hashes as core_compute_hashes,
    decode_jwt_offline as core_decode_jwt, inspect_unicode as core_inspect_unicode,
    transform_text as core_transform_text, CodecDirection, CodecKind, JwtDecoded, MultiHashOutput,
    UnicodeCharInfo,
};
use renva_core_convert::{
    convert_file as core_convert_file, UniversalConvertOptions, UniversalConvertOutput,
};
use renva_core_docs::{
    convert_data as core_convert_data, markdown_to_docx as core_markdown_to_docx,
    markdown_to_html as core_markdown_to_html, parse_data_format,
};
use renva_core_domain::{detect_file_kind, DetectedFile};
use renva_core_image::{
    convert_image as core_convert_image, generate_favicon_pack as core_generate_favicon_pack,
    inspect_image_metadata as core_inspect_image_metadata, FaviconAsset, ImageMetadataReport,
    ImageOutput, ImageTransformOptions,
};
use renva_core_pdf::{
    apply_pdf_annotations as core_apply_pdf_annotations, compress_pdf as core_compress_pdf,
    decrypt_pdf as core_decrypt_pdf, encrypt_pdf as core_encrypt_pdf, extract_and_rotate_pages,
    extract_pdf_images as core_extract_pdf_images, extract_pdf_text as core_extract_pdf_text,
    images_to_pdf as core_images_to_pdf, inspect_pdf as core_inspect_pdf,
    merge_pdfs as core_merge_pdfs, pdf_to_docx as core_pdf_to_docx, repair_pdf as core_repair_pdf,
    split_pdf_all as core_split_pdf_all, text_to_pdf as core_text_to_pdf,
    update_pdf_metadata as core_update_pdf_metadata, ExtractedPdfImage, PageRotation,
    PdfCompressOutput, PdfDocxOutput, PdfEditRequest, PdfInfo, PdfMetadataPatch, PdfSplitPage,
    PdfTextExtraction,
};

#[tauri::command]
fn detect_file(bytes: Vec<u8>, filename: Option<String>) -> DetectedFile {
    detect_file_kind(&bytes, filename.as_deref())
}

#[tauri::command]
fn convert_image(bytes: Vec<u8>, options: ImageTransformOptions) -> Result<ImageOutput, String> {
    core_convert_image(&bytes, &options)
}

#[tauri::command]
fn generate_favicon_pack(bytes: Vec<u8>, app_name: String) -> Result<Vec<FaviconAsset>, String> {
    core_generate_favicon_pack(&bytes, &app_name)
}

#[tauri::command]
fn inspect_pdf(bytes: Vec<u8>) -> Result<PdfInfo, String> {
    core_inspect_pdf(&bytes)
}

#[tauri::command]
fn update_pdf_metadata(bytes: Vec<u8>, patch: PdfMetadataPatch) -> Result<Vec<u8>, String> {
    core_update_pdf_metadata(&bytes, &patch)
}

#[tauri::command]
fn merge_pdfs(files: Vec<Vec<u8>>) -> Result<Vec<u8>, String> {
    let slices: Vec<&[u8]> = files.iter().map(|b| b.as_slice()).collect();
    core_merge_pdfs(&slices)
}

#[tauri::command]
fn extract_pdf_pages(
    bytes: Vec<u8>,
    pages: Vec<u32>,
    rotations: Vec<PageRotation>,
) -> Result<Vec<u8>, String> {
    extract_and_rotate_pages(&bytes, &pages, &rotations)
}

#[tauri::command]
fn images_to_pdf(files: Vec<Vec<u8>>) -> Result<Vec<u8>, String> {
    let slices: Vec<&[u8]> = files.iter().map(|b| b.as_slice()).collect();
    core_images_to_pdf(&slices)
}

#[tauri::command]
fn compress_pdf(bytes: Vec<u8>, image_quality: u8) -> Result<PdfCompressOutput, String> {
    core_compress_pdf(&bytes, image_quality)
}

#[tauri::command]
fn extract_pdf_text(bytes: Vec<u8>) -> Result<PdfTextExtraction, String> {
    core_extract_pdf_text(&bytes)
}

#[tauri::command]
fn pdf_to_docx(bytes: Vec<u8>, title: Option<String>) -> Result<PdfDocxOutput, String> {
    core_pdf_to_docx(&bytes, title.as_deref())
}

#[tauri::command]
fn text_to_pdf(text: String, title: Option<String>) -> Result<Vec<u8>, String> {
    core_text_to_pdf(&text, title.as_deref())
}

#[tauri::command]
fn apply_pdf_annotations(bytes: Vec<u8>, edits: PdfEditRequest) -> Result<Vec<u8>, String> {
    core_apply_pdf_annotations(&bytes, &edits)
}

#[tauri::command]
fn encrypt_pdf(
    bytes: Vec<u8>,
    user_password: String,
    owner_password: Option<String>,
) -> Result<Vec<u8>, String> {
    core_encrypt_pdf(&bytes, &user_password, owner_password.as_deref())
}

#[tauri::command]
fn decrypt_pdf(bytes: Vec<u8>, password: String) -> Result<Vec<u8>, String> {
    core_decrypt_pdf(&bytes, &password)
}

#[tauri::command]
fn list_zip(bytes: Vec<u8>) -> Result<Vec<ArchiveEntryInfo>, String> {
    core_list_zip(&bytes)
}

#[tauri::command]
fn create_zip(entries: Vec<ArchiveFileInput>, compression_level: u8) -> Result<Vec<u8>, String> {
    core_create_zip(&entries, compression_level)
}

#[tauri::command]
fn extract_zip(bytes: Vec<u8>, max_total_bytes: usize) -> Result<Vec<ArchiveFileInput>, String> {
    core_extract_zip(&bytes, max_total_bytes)
}

#[tauri::command]
fn convert_data(input: String, from: String, to: String, pretty: bool) -> Result<String, String> {
    let from_fmt = parse_data_format(&from)?;
    let to_fmt = parse_data_format(&to)?;
    core_convert_data(&input, from_fmt, to_fmt, pretty)
}

#[tauri::command]
fn markdown_to_html(input: String) -> String {
    core_markdown_to_html(&input)
}

#[tauri::command]
fn markdown_to_docx(input: String, title: Option<String>) -> Result<Vec<u8>, String> {
    core_markdown_to_docx(&input, title.as_deref())
}

#[tauri::command]
fn convert_file(
    bytes: Vec<u8>,
    filename: String,
    target_ext: String,
    options: UniversalConvertOptions,
) -> Result<UniversalConvertOutput, String> {
    core_convert_file(&bytes, &filename, &target_ext, &options)
}

#[tauri::command]
fn inspect_image_metadata(bytes: Vec<u8>) -> Result<ImageMetadataReport, String> {
    core_inspect_image_metadata(&bytes)
}

#[tauri::command]
fn split_pdf_all(bytes: Vec<u8>) -> Result<Vec<PdfSplitPage>, String> {
    core_split_pdf_all(&bytes)
}

#[tauri::command]
fn extract_pdf_images(bytes: Vec<u8>) -> Result<Vec<ExtractedPdfImage>, String> {
    core_extract_pdf_images(&bytes)
}

#[tauri::command]
fn repair_pdf(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    core_repair_pdf(&bytes)
}

#[tauri::command]
fn transform_codec(
    input: String,
    codec: CodecKind,
    direction: CodecDirection,
) -> Result<String, String> {
    core_transform_text(&input, codec, direction)
}

#[tauri::command]
fn compute_hashes(bytes: Vec<u8>) -> MultiHashOutput {
    core_compute_hashes(&bytes)
}

#[tauri::command]
fn inspect_unicode(input: String) -> Vec<UnicodeCharInfo> {
    core_inspect_unicode(&input)
}

#[tauri::command]
fn decode_jwt(token: String) -> Result<JwtDecoded, String> {
    core_decode_jwt(&token)
}

#[tauri::command]
fn base64_to_bytes(input: String) -> Result<Vec<u8>, String> {
    base64_decode_to_bytes(&input)
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            detect_file,
            convert_image,
            inspect_image_metadata,
            generate_favicon_pack,
            inspect_pdf,
            update_pdf_metadata,
            merge_pdfs,
            extract_pdf_pages,
            split_pdf_all,
            extract_pdf_images,
            repair_pdf,
            images_to_pdf,
            compress_pdf,
            extract_pdf_text,
            pdf_to_docx,
            text_to_pdf,
            apply_pdf_annotations,
            encrypt_pdf,
            decrypt_pdf,
            list_zip,
            create_zip,
            extract_zip,
            convert_data,
            markdown_to_html,
            markdown_to_docx,
            convert_file,
            transform_codec,
            compute_hashes,
            inspect_unicode,
            decode_jwt,
            base64_to_bytes,
        ])
        .run(tauri::generate_context!())
        .expect("Renva failed to start");
}
