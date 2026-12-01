use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileKind {
    Png,
    Jpeg,
    Webp,
    Gif,
    Bmp,
    Ico,
    Tiff,
    Svg,
    Pdf,
    Zip,
    Gzip,
    Json,
    Yaml,
    Xml,
    Csv,
    Toml,
    Markdown,
    Html,
    Text,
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
    pub size_bytes: usize,
    pub sha256: String,
    pub suggested_tools: Vec<ToolAction>,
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

pub fn kind_metadata(kind: FileKind) -> (&'static str, &'static str) {
    match kind {
        FileKind::Png => ("image/png", "png"),
        FileKind::Jpeg => ("image/jpeg", "jpg"),
        FileKind::Webp => ("image/webp", "webp"),
        FileKind::Gif => ("image/gif", "gif"),
        FileKind::Bmp => ("image/bmp", "bmp"),
        FileKind::Ico => ("image/x-icon", "ico"),
        FileKind::Tiff => ("image/tiff", "tiff"),
        FileKind::Svg => ("image/svg+xml", "svg"),
        FileKind::Pdf => ("application/pdf", "pdf"),
        FileKind::Zip => ("application/zip", "zip"),
        FileKind::Gzip => ("application/gzip", "gz"),
        FileKind::Json => ("application/json", "json"),
        FileKind::Yaml => ("application/yaml", "yaml"),
        FileKind::Xml => ("application/xml", "xml"),
        FileKind::Csv => ("text/csv", "csv"),
        FileKind::Toml => ("application/toml", "toml"),
        FileKind::Markdown => ("text/markdown", "md"),
        FileKind::Html => ("text/html", "html"),
        FileKind::Text => ("text/plain", "txt"),
        FileKind::Unknown => ("application/octet-stream", "bin"),
    }
}

fn detect_binary_magic(bytes: &[u8]) -> Option<FileKind> {
    if bytes.len() >= 8 && bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Some(FileKind::Png);
    }
    if bytes.len() >= 3 && bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some(FileKind::Jpeg);
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(FileKind::Webp);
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
    if bytes.len() >= 5 && bytes.starts_with(b"%PDF-") {
        return Some(FileKind::Pdf);
    }
    if bytes.len() >= 4
        && (bytes.starts_with(&[0x50, 0x4B, 0x03, 0x04])
            || bytes.starts_with(&[0x50, 0x4B, 0x05, 0x06]))
    {
        return Some(FileKind::Zip);
    }
    if bytes.len() >= 2 && bytes.starts_with(&[0x1F, 0x8B]) {
        return Some(FileKind::Gzip);
    }
    None
}

fn kind_from_extension(ext: &str) -> Option<FileKind> {
    match ext.to_ascii_lowercase().as_str() {
        "png" => Some(FileKind::Png),
        "jpg" | "jpeg" => Some(FileKind::Jpeg),
        "webp" => Some(FileKind::Webp),
        "gif" => Some(FileKind::Gif),
        "bmp" => Some(FileKind::Bmp),
        "ico" => Some(FileKind::Ico),
        "tif" | "tiff" => Some(FileKind::Tiff),
        "svg" => Some(FileKind::Svg),
        "pdf" => Some(FileKind::Pdf),
        "zip" => Some(FileKind::Zip),
        "gz" | "gzip" => Some(FileKind::Gzip),
        "json" => Some(FileKind::Json),
        "yml" | "yaml" => Some(FileKind::Yaml),
        "xml" => Some(FileKind::Xml),
        "csv" => Some(FileKind::Csv),
        "toml" => Some(FileKind::Toml),
        "md" | "markdown" => Some(FileKind::Markdown),
        "htm" | "html" => Some(FileKind::Html),
        "txt" => Some(FileKind::Text),
        _ => None,
    }
}

fn detect_text_kind(bytes: &[u8], ext_kind: Option<FileKind>) -> FileKind {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return FileKind::Unknown;
    };
    let trimmed = text.trim_start_matches('\u{FEFF}').trim_start();
    let lower_prefix: String = trimmed
        .chars()
        .take(64)
        .collect::<String>()
        .to_ascii_lowercase();
    if lower_prefix.starts_with("<svg")
        || (lower_prefix.starts_with("<?xml") && text.contains("<svg"))
    {
        return FileKind::Svg;
    }
    if lower_prefix.starts_with("<!doctype html") || lower_prefix.starts_with("<html") {
        return FileKind::Html;
    }
    if lower_prefix.starts_with("<?xml") {
        return FileKind::Xml;
    }
    if let Some(kind) = ext_kind {
        if matches!(
            kind,
            FileKind::Json
                | FileKind::Yaml
                | FileKind::Xml
                | FileKind::Csv
                | FileKind::Toml
                | FileKind::Markdown
                | FileKind::Html
                | FileKind::Svg
                | FileKind::Text
        ) {
            return kind;
        }
    }
    if (trimmed.starts_with('{') && trimmed.ends_with('}'))
        || (trimmed.starts_with('[') && trimmed.ends_with(']'))
    {
        return FileKind::Json;
    }
    FileKind::Text
}

pub fn suggested_tools_for(kind: FileKind) -> Vec<ToolAction> {
    match kind {
        FileKind::Png
        | FileKind::Jpeg
        | FileKind::Webp
        | FileKind::Gif
        | FileKind::Bmp
        | FileKind::Ico
        | FileKind::Tiff => vec![
            ToolAction::ImageConvert,
            ToolAction::ImageCompress,
            ToolAction::ImageResize,
            ToolAction::ImagesToPdf,
            ToolAction::ArchiveCreate,
            ToolAction::HashFile,
        ],
        FileKind::Svg => vec![
            ToolAction::ImageConvert,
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
        FileKind::Zip => vec![ToolAction::ArchiveInspect, ToolAction::HashFile],
        FileKind::Json | FileKind::Yaml | FileKind::Csv | FileKind::Toml | FileKind::Xml => vec![
            ToolAction::DataConvert,
            ToolAction::ArchiveCreate,
            ToolAction::HashFile,
        ],
        FileKind::Markdown => vec![
            ToolAction::MarkdownToHtml,
            ToolAction::ArchiveCreate,
            ToolAction::HashFile,
        ],
        _ => vec![ToolAction::ArchiveCreate, ToolAction::HashFile],
    }
}

pub fn detect_file_kind(bytes: &[u8], filename: Option<&str>) -> DetectedFile {
    let ext_kind = filename
        .and_then(|name| name.rsplit('.').next())
        .and_then(kind_from_extension);
    let binary_kind = detect_binary_magic(bytes);
    let kind = binary_kind.unwrap_or_else(|| detect_text_kind(bytes, ext_kind));
    let extension_mismatch = match (binary_kind, ext_kind) {
        (Some(actual), Some(declared)) => actual != declared,
        _ => false,
    };
    let (mime, extension) = kind_metadata(kind);
    DetectedFile {
        kind,
        mime,
        extension,
        size_bytes: bytes.len(),
        sha256: sha256_hex(bytes),
        suggested_tools: suggested_tools_for(kind),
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
        assert!(detected.suggested_tools.contains(&ToolAction::ImageConvert));
    }

    #[test]
    fn detects_pdf_and_computes_sha256() {
        let pdf = b"%PDF-1.7\n1 0 obj<<>>endobj\n%%EOF";
        let detected = detect_file_kind(pdf, Some("contract.pdf"));
        assert_eq!(detected.kind, FileKind::Pdf);
        assert!(!detected.extension_mismatch);
        assert_eq!(detected.sha256.len(), 64);
        assert!(detected.suggested_tools.contains(&ToolAction::PdfMerge));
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
