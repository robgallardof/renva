use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileKind {
    // Images
    Png,
    Jpeg,
    Webp,
    Gif,
    Bmp,
    Ico,
    Tiff,
    Svg,
    Tga,
    Qoi,
    Pnm,
    Dds,
    Hdr,
    // Documents & Office
    Pdf,
    Docx,
    Xlsx,
    Pptx,
    Odt,
    Ods,
    Epub,
    Rtf,
    Markdown,
    Html,
    Text,
    // Structured Data & Config
    Json,
    Yaml,
    Toml,
    Xml,
    Csv,
    Tsv,
    Ini,
    Env,
    Ndjson,
    // Archives
    Zip,
    Tar,
    TarGz,
    TarBr,
    Gzip,
    Brotli,
    // Audio & Video
    Mp3,
    Wav,
    Ogg,
    Flac,
    M4a,
    Mp4,
    Webm,
    Mov,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToolAction {
    ImageConvert,
    ImageCompress,
    ImageResize,
    PdfMerge,
    PdfOrganize,
    PdfToImages,
    ImagesToPdf,
    ArchiveCreate,
    ArchiveInspect,
    DataConvert,
    MarkdownToHtml,
    HashFile,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedFile {
    pub kind: FileKind,
    pub mime: &'static str,
    pub extension: &'static str,
    pub category: &'static str,
    pub size_bytes: usize,
    pub sha256: String,
    pub suggested_tools: Vec<ToolAction>,
    pub supported_targets: Vec<&'static str>,
    pub extension_mismatch: bool,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub fn kind_metadata(kind: FileKind) -> (&'static str, &'static str, &'static str) {
    match kind {
        FileKind::Png => ("image/png", "png", "image"),
        FileKind::Jpeg => ("image/jpeg", "jpg", "image"),
        FileKind::Webp => ("image/webp", "webp", "image"),
        FileKind::Gif => ("image/gif", "gif", "image"),
        FileKind::Bmp => ("image/bmp", "bmp", "image"),
        FileKind::Ico => ("image/x-icon", "ico", "image"),
        FileKind::Tiff => ("image/tiff", "tiff", "image"),
        FileKind::Svg => ("image/svg+xml", "svg", "image"),
        FileKind::Tga => ("image/x-tga", "tga", "image"),
        FileKind::Qoi => ("image/qoi", "qoi", "image"),
        FileKind::Pnm => ("image/x-portable-anymap", "ppm", "image"),
        FileKind::Dds => ("image/vnd-ms.dds", "dds", "image"),
        FileKind::Hdr => ("image/vnd.radiance", "hdr", "image"),
        FileKind::Pdf => ("application/pdf", "pdf", "document"),
        FileKind::Docx => (
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "docx",
            "document",
        ),
        FileKind::Xlsx => (
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "xlsx",
            "spreadsheet",
        ),
        FileKind::Pptx => (
            "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            "pptx",
            "document",
        ),
        FileKind::Odt => ("application/vnd.oasis.opendocument.text", "odt", "document"),
        FileKind::Ods => (
            "application/vnd.oasis.opendocument.spreadsheet",
            "ods",
            "spreadsheet",
        ),
        FileKind::Epub => ("application/epub+zip", "epub", "document"),
        FileKind::Rtf => ("application/rtf", "rtf", "document"),
        FileKind::Markdown => ("text/markdown", "md", "document"),
        FileKind::Html => ("text/html", "html", "document"),
        FileKind::Text => ("text/plain", "txt", "document"),
        FileKind::Json => ("application/json", "json", "data"),
        FileKind::Yaml => ("application/yaml", "yaml", "data"),
        FileKind::Toml => ("application/toml", "toml", "data"),
        FileKind::Xml => ("application/xml", "xml", "data"),
        FileKind::Csv => ("text/csv", "csv", "data"),
        FileKind::Tsv => ("text/tab-separated-values", "tsv", "data"),
        FileKind::Ini => ("text/plain", "ini", "data"),
        FileKind::Env => ("text/plain", "env", "data"),
        FileKind::Ndjson => ("application/x-ndjson", "jsonl", "data"),
        FileKind::Zip => ("application/zip", "zip", "archive"),
        FileKind::Tar => ("application/x-tar", "tar", "archive"),
        FileKind::TarGz => ("application/gzip", "tar.gz", "archive"),
        FileKind::TarBr => ("application/x-tar+br", "tar.br", "archive"),
        FileKind::Gzip => ("application/gzip", "gz", "archive"),
        FileKind::Brotli => ("application/x-brotli", "br", "archive"),
        FileKind::Mp3 => ("audio/mpeg", "mp3", "audio"),
        FileKind::Wav => ("audio/wav", "wav", "audio"),
        FileKind::Ogg => ("audio/ogg", "ogg", "audio"),
        FileKind::Flac => ("audio/flac", "flac", "audio"),
        FileKind::M4a => ("audio/mp4", "m4a", "audio"),
        FileKind::Mp4 => ("video/mp4", "mp4", "video"),
        FileKind::Webm => ("video/webm", "webm", "video"),
        FileKind::Mov => ("video/quicktime", "mov", "video"),
        FileKind::Unknown => ("application/octet-stream", "bin", "other"),
    }
}

fn contains_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || needle.len() > haystack.len() {
        return false;
    }
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn inspect_zip_subtype(bytes: &[u8], ext_kind: Option<FileKind>) -> FileKind {
    // Inspect the ZIP directory / local file headers for Office & Ebook signatures.
    let probe_len = bytes.len().min(65536);
    let head = &bytes[..probe_len];
    let tail = if bytes.len() > 65536 {
        &bytes[bytes.len() - 65536..]
    } else {
        head
    };
    let has = |needle: &[u8]| contains_subslice(head, needle) || contains_subslice(tail, needle);

    if has(b"application/epub+zip") {
        return FileKind::Epub;
    }
    if has(b"application/vnd.oasis.opendocument.text") {
        return FileKind::Odt;
    }
    if has(b"application/vnd.oasis.opendocument.spreadsheet") {
        return FileKind::Ods;
    }
    if has(b"word/document.xml") {
        return FileKind::Docx;
    }
    if has(b"xl/workbook.xml") || has(b"xl/worksheets/") {
        return FileKind::Xlsx;
    }
    if has(b"ppt/presentation.xml") || has(b"ppt/slides/") {
        return FileKind::Pptx;
    }
    if let Some(
        k @ (FileKind::Docx
        | FileKind::Xlsx
        | FileKind::Pptx
        | FileKind::Odt
        | FileKind::Ods
        | FileKind::Epub),
    ) = ext_kind
    {
        return k;
    }
    FileKind::Zip
}

fn detect_binary_magic(bytes: &[u8], ext_kind: Option<FileKind>) -> Option<FileKind> {
    if bytes.len() >= 8 && bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Some(FileKind::Png);
    }
    if bytes.len() >= 3 && bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some(FileKind::Jpeg);
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(FileKind::Webp);
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE" {
        return Some(FileKind::Wav);
    }
    if bytes.len() >= 6 && (bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a")) {
        return Some(FileKind::Gif);
    }
    if bytes.len() >= 2 && bytes.starts_with(b"BM") {
        return Some(FileKind::Bmp);
    }
    if bytes.len() >= 4 && bytes.starts_with(&[0x00, 0x00, 0x01, 0x00]) {
        return Some(FileKind::Ico);
    }
    if bytes.len() >= 4
        && (bytes.starts_with(&[0x49, 0x49, 0x2A, 0x00])
            || bytes.starts_with(&[0x4D, 0x4D, 0x00, 0x2A]))
    {
        return Some(FileKind::Tiff);
    }
    if bytes.len() >= 4 && bytes.starts_with(b"qoif") {
        return Some(FileKind::Qoi);
    }
    if bytes.len() >= 4 && bytes.starts_with(b"DDS ") {
        return Some(FileKind::Dds);
    }
    if bytes.len() >= 10 && bytes.starts_with(b"#?RADIANCE") {
        return Some(FileKind::Hdr);
    }
    if bytes.len() >= 3
        && bytes[0] == b'P'
        && matches!(bytes[1], b'1'..=b'7')
        && bytes[2].is_ascii_whitespace()
    {
        return Some(FileKind::Pnm);
    }
    if bytes.len() >= 5 && bytes.starts_with(b"%PDF-") {
        return Some(FileKind::Pdf);
    }
    if bytes.len() >= 4
        && (bytes.starts_with(&[0x50, 0x4B, 0x03, 0x04])
            || bytes.starts_with(&[0x50, 0x4B, 0x05, 0x06]))
    {
        return Some(inspect_zip_subtype(bytes, ext_kind));
    }
    if bytes.len() >= 2 && bytes.starts_with(&[0x1F, 0x8B]) {
        return Some(if ext_kind == Some(FileKind::TarGz) {
            FileKind::TarGz
        } else {
            FileKind::Gzip
        });
    }
    if bytes.len() >= 263 && &bytes[257..262] == b"ustar" {
        return Some(FileKind::Tar);
    }
    if bytes.len() >= 4 && bytes.starts_with(b"OggS") {
        return Some(FileKind::Ogg);
    }
    if bytes.len() >= 4 && bytes.starts_with(b"fLaC") {
        return Some(FileKind::Flac);
    }
    if bytes.len() >= 3
        && (bytes.starts_with(b"ID3") || (bytes[0] == 0xFF && (bytes[1] & 0xE0) == 0xE0))
    {
        return Some(FileKind::Mp3);
    }
    if bytes.len() >= 4 && bytes.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        return Some(FileKind::Webm);
    }
    if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        let brand = &bytes[8..12];
        if brand == b"M4A " || ext_kind == Some(FileKind::M4a) {
            return Some(FileKind::M4a);
        }
        if brand == b"qt  " || ext_kind == Some(FileKind::Mov) {
            return Some(FileKind::Mov);
        }
        return Some(FileKind::Mp4);
    }
    if ext_kind == Some(FileKind::Tga) && bytes.len() >= 18 {
        return Some(FileKind::Tga);
    }
    if matches!(ext_kind, Some(FileKind::Brotli | FileKind::TarBr)) {
        return ext_kind;
    }
    None
}

fn kind_from_filename(filename: &str) -> Option<FileKind> {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        return Some(FileKind::TarGz);
    }
    if lower.ends_with(".tar.br") {
        return Some(FileKind::TarBr);
    }
    let ext = lower.rsplit('.').next()?;
    match ext {
        "png" => Some(FileKind::Png),
        "jpg" | "jpeg" => Some(FileKind::Jpeg),
        "webp" => Some(FileKind::Webp),
        "gif" => Some(FileKind::Gif),
        "bmp" => Some(FileKind::Bmp),
        "ico" => Some(FileKind::Ico),
        "tif" | "tiff" => Some(FileKind::Tiff),
        "svg" => Some(FileKind::Svg),
        "tga" => Some(FileKind::Tga),
        "qoi" => Some(FileKind::Qoi),
        "pnm" | "ppm" | "pgm" | "pbm" => Some(FileKind::Pnm),
        "dds" => Some(FileKind::Dds),
        "hdr" => Some(FileKind::Hdr),
        "pdf" => Some(FileKind::Pdf),
        "docx" => Some(FileKind::Docx),
        "xlsx" => Some(FileKind::Xlsx),
        "pptx" => Some(FileKind::Pptx),
        "odt" => Some(FileKind::Odt),
        "ods" => Some(FileKind::Ods),
        "epub" => Some(FileKind::Epub),
        "rtf" => Some(FileKind::Rtf),
        "zip" => Some(FileKind::Zip),
        "tar" => Some(FileKind::Tar),
        "gz" | "gzip" => Some(FileKind::Gzip),
        "br" | "brotli" => Some(FileKind::Brotli),
        "json" => Some(FileKind::Json),
        "yml" | "yaml" => Some(FileKind::Yaml),
        "xml" => Some(FileKind::Xml),
        "csv" => Some(FileKind::Csv),
        "tsv" => Some(FileKind::Tsv),
        "toml" => Some(FileKind::Toml),
        "ini" | "cfg" => Some(FileKind::Ini),
        "env" => Some(FileKind::Env),
        "jsonl" | "ndjson" => Some(FileKind::Ndjson),
        "md" | "markdown" => Some(FileKind::Markdown),
        "htm" | "html" => Some(FileKind::Html),
        "txt" | "log" => Some(FileKind::Text),
        "mp3" => Some(FileKind::Mp3),
        "wav" => Some(FileKind::Wav),
        "ogg" | "oga" => Some(FileKind::Ogg),
        "flac" => Some(FileKind::Flac),
        "m4a" | "aac" => Some(FileKind::M4a),
        "mp4" => Some(FileKind::Mp4),
        "webm" => Some(FileKind::Webm),
        "mov" => Some(FileKind::Mov),
        _ => None,
    }
}

fn detect_text_kind(bytes: &[u8], ext_kind: Option<FileKind>) -> (FileKind, bool) {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return (FileKind::Unknown, false);
    };
    let trimmed = text.trim_start_matches('\u{FEFF}').trim_start();
    let lower_prefix: String = trimmed
        .chars()
        .take(96)
        .collect::<String>()
        .to_ascii_lowercase();
    if lower_prefix.starts_with("{\\rtf") {
        return (FileKind::Rtf, true);
    }
    if lower_prefix.starts_with("<svg")
        || (lower_prefix.starts_with("<?xml") && text.contains("<svg"))
    {
        return (FileKind::Svg, true);
    }
    if lower_prefix.starts_with("<!doctype html") || lower_prefix.starts_with("<html") {
        return (FileKind::Html, true);
    }
    if lower_prefix.starts_with("<?xml") {
        return (FileKind::Xml, true);
    }
    if let Some(kind) = ext_kind {
        if matches!(
            kind,
            FileKind::Json
                | FileKind::Yaml
                | FileKind::Xml
                | FileKind::Csv
                | FileKind::Tsv
                | FileKind::Toml
                | FileKind::Ini
                | FileKind::Env
                | FileKind::Ndjson
                | FileKind::Markdown
                | FileKind::Html
                | FileKind::Svg
                | FileKind::Rtf
                | FileKind::Text
        ) {
            return (kind, false);
        }
    }
    if (trimmed.starts_with('{') && trimmed.ends_with('}'))
        || (trimmed.starts_with('[') && trimmed.ends_with(']'))
    {
        return (FileKind::Json, true);
    }
    (FileKind::Text, false)
}

pub fn suggested_tools_for(kind: FileKind) -> Vec<ToolAction> {
    match kind {
        FileKind::Png
        | FileKind::Jpeg
        | FileKind::Webp
        | FileKind::Gif
        | FileKind::Bmp
        | FileKind::Ico
        | FileKind::Tiff
        | FileKind::Tga
        | FileKind::Qoi
        | FileKind::Pnm
        | FileKind::Dds
        | FileKind::Hdr => vec![
            ToolAction::ImageConvert,
            ToolAction::ImageCompress,
            ToolAction::ImageResize,
            ToolAction::ImagesToPdf,
            ToolAction::ArchiveCreate,
            ToolAction::HashFile,
        ],
        FileKind::Svg => vec![
            ToolAction::ImageConvert,
            ToolAction::ImagesToPdf,
            ToolAction::ArchiveCreate,
            ToolAction::HashFile,
        ],
        FileKind::Pdf => vec![
            ToolAction::PdfOrganize,
            ToolAction::PdfMerge,
            ToolAction::PdfToImages,
            ToolAction::ArchiveCreate,
            ToolAction::HashFile,
        ],
        FileKind::Zip | FileKind::Tar | FileKind::TarGz => {
            vec![ToolAction::ArchiveInspect, ToolAction::HashFile]
        }
        FileKind::Json
        | FileKind::Yaml
        | FileKind::Csv
        | FileKind::Tsv
        | FileKind::Toml
        | FileKind::Xml
        | FileKind::Ini
        | FileKind::Env
        | FileKind::Ndjson
        | FileKind::Xlsx
        | FileKind::Ods => vec![
            ToolAction::DataConvert,
            ToolAction::ArchiveCreate,
            ToolAction::HashFile,
        ],
        FileKind::Markdown
        | FileKind::Html
        | FileKind::Docx
        | FileKind::Pptx
        | FileKind::Odt
        | FileKind::Epub
        | FileKind::Rtf => vec![
            ToolAction::MarkdownToHtml,
            ToolAction::ArchiveCreate,
            ToolAction::HashFile,
        ],
        _ => vec![ToolAction::ArchiveCreate, ToolAction::HashFile],
    }
}

pub fn supported_targets_for(kind: FileKind) -> Vec<&'static str> {
    let (_, current_ext, _) = kind_metadata(kind);
    let list: &[&str] = match kind {
        FileKind::Png
        | FileKind::Jpeg
        | FileKind::Webp
        | FileKind::Gif
        | FileKind::Bmp
        | FileKind::Ico
        | FileKind::Tiff
        | FileKind::Svg
        | FileKind::Tga
        | FileKind::Qoi
        | FileKind::Pnm
        | FileKind::Dds
        | FileKind::Hdr => &[
            "webp", "png", "jpg", "gif", "bmp", "ico", "tiff", "tga", "qoi", "ppm", "pdf", "svg",
            "html", "b64", "zip", "gz", "br",
        ],
        FileKind::Pdf => &[
            "png", "jpg", "webp", "docx", "txt", "md", "html", "rtf", "zip", "gz", "br",
        ],
        FileKind::Docx
        | FileKind::Pptx
        | FileKind::Odt
        | FileKind::Epub
        | FileKind::Rtf
        | FileKind::Markdown
        | FileKind::Html
        | FileKind::Text => &[
            "pdf", "docx", "html", "md", "txt", "rtf", "b64", "zip", "gz", "br",
        ],
        FileKind::Xlsx | FileKind::Ods => &[
            "csv", "tsv", "json", "yaml", "xml", "xlsx", "html", "md", "pdf", "txt", "zip", "gz",
            "br",
        ],
        FileKind::Json
        | FileKind::Yaml
        | FileKind::Toml
        | FileKind::Xml
        | FileKind::Csv
        | FileKind::Tsv
        | FileKind::Ini
        | FileKind::Env
        | FileKind::Ndjson => &[
            "json", "yaml", "toml", "xml", "csv", "tsv", "ini", "env", "jsonl", "xlsx", "html",
            "md", "pdf", "txt", "zip", "gz", "br",
        ],
        FileKind::Zip | FileKind::Tar | FileKind::TarGz | FileKind::TarBr => {
            &["zip", "tar", "tar.gz", "tar.br", "gz", "br", "b64"]
        }
        FileKind::Gzip | FileKind::Brotli => &["bin", "txt", "zip", "b64"],
        FileKind::Mp3 | FileKind::Wav | FileKind::Ogg | FileKind::Flac | FileKind::M4a => {
            &["wav", "aiff", "raw", "b64", "zip", "gz", "br"]
        }
        FileKind::Mp4 | FileKind::Webm | FileKind::Mov => {
            &["wav", "png", "jpg", "webp", "b64", "zip", "gz", "br"]
        }
        FileKind::Unknown => &["zip", "gz", "br", "b64", "hex"],
    };
    list.iter()
        .copied()
        .filter(|ext| *ext != current_ext)
        .collect()
}

pub fn detect_file_kind(bytes: &[u8], filename: Option<&str>) -> DetectedFile {
    let ext_kind = filename.and_then(kind_from_filename);
    let binary_kind = detect_binary_magic(bytes, ext_kind);
    let (kind, strong_signature) = match binary_kind {
        Some(k) => (k, true),
        None => detect_text_kind(bytes, ext_kind),
    };
    let extension_mismatch = match (strong_signature, ext_kind) {
        (true, Some(declared)) => declared != kind,
        _ => false,
    };
    let (mime, extension, category) = kind_metadata(kind);
    DetectedFile {
        kind,
        mime,
        extension,
        category,
        size_bytes: bytes.len(),
        sha256: sha256_hex(bytes),
        suggested_tools: suggested_tools_for(kind),
        supported_targets: supported_targets_for(kind),
        extension_mismatch,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_magic_bytes_even_when_extension_lies() {
        let png_header = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0];
        let detected = detect_file_kind(&png_header, Some("photo.jpg"));
        assert_eq!(detected.kind, FileKind::Png);
        assert!(detected.extension_mismatch);
        assert!(detected.supported_targets.contains(&"webp"));
        assert!(detected.supported_targets.contains(&"pdf"));

        let svg = b"<svg xmlns='http://www.w3.org/2000/svg'></svg>";
        let svg_as_jpg = detect_file_kind(svg, Some("fake.jpg"));
        assert_eq!(svg_as_jpg.kind, FileKind::Svg);
        assert!(svg_as_jpg.extension_mismatch);
    }

    #[test]
    fn detects_pdf_office_and_archive_formats() {
        let pdf = b"%PDF-1.7\n1 0 obj<<>>endobj\n%%EOF";
        let detected = detect_file_kind(pdf, Some("contract.pdf"));
        assert_eq!(detected.kind, FileKind::Pdf);
        assert!(!detected.extension_mismatch);
        assert_eq!(detected.sha256.len(), 64);
        assert!(detected.supported_targets.contains(&"docx"));

        let fake_docx = b"PK\x03\x04....word/document.xml....";
        assert_eq!(
            detect_file_kind(fake_docx, Some("file.zip")).kind,
            FileKind::Docx
        );

        let fake_xlsx = b"PK\x03\x04....xl/workbook.xml....";
        assert_eq!(detect_file_kind(fake_xlsx, None).kind, FileKind::Xlsx);
    }

    #[test]
    fn detects_svg_and_json_text_formats() {
        assert_eq!(
            detect_file_kind(
                b"<svg xmlns='http://www.w3.org/2000/svg'></svg>",
                Some("logo.svg")
            )
            .kind,
            FileKind::Svg
        );
        assert_eq!(
            detect_file_kind(br#"{"ok":true}"#, Some("data.json")).kind,
            FileKind::Json
        );
    }
}
