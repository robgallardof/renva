use renva_core_archive::{
    create_zip as core_create_zip, extract_zip as core_extract_zip, list_zip as core_list_zip,
    ArchiveEntryInfo, ArchiveFileInput,
};
use renva_core_docs::{
    convert_data as core_convert_data, markdown_to_html as core_markdown_to_html, parse_data_format,
};
use renva_core_domain::{detect_file_kind, DetectedFile};
use renva_core_image::{convert_image as core_convert_image, ImageOutput, ImageTransformOptions};
use renva_core_pdf::{
    extract_and_rotate_pages, images_to_pdf as core_images_to_pdf, inspect_pdf as core_inspect_pdf,
    merge_pdfs as core_merge_pdfs, PageRotation, PdfInfo,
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
fn inspect_pdf(bytes: Vec<u8>) -> Result<PdfInfo, String> {
    core_inspect_pdf(&bytes)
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

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            detect_file,
            convert_image,
            inspect_pdf,
            merge_pdfs,
            extract_pdf_pages,
            images_to_pdf,
            list_zip,
            create_zip,
            extract_zip,
            convert_data,
            markdown_to_html,
        ])
        .run(tauri::generate_context!())
        .expect("Renva failed to start");
}
