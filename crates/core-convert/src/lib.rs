use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use renva_core_archive::{
    brotli_compress, brotli_decompress, create_tar, create_tar_br, create_tar_gz, create_zip,
    extract_tar, extract_tar_br, extract_tar_gz, extract_zip, gzip_compress, gzip_decompress,
    ArchiveFileInput,
};
use renva_core_docs::{
    build_xlsx_from_table, extract_docx_text, extract_epub_text, extract_ods_table,
    extract_odt_text, extract_pptx_text, extract_xlsx_table, format_value_to_data, html_to_text,
    json_to_table, markdown_to_docx, markdown_to_html, parse_data_format, parse_data_to_value,
    rtf_to_text, table_to_html, table_to_json, table_to_markdown, text_to_rtf, wrap_html_document,
    DataFormat,
};
use renva_core_domain::{detect_file_kind, kind_metadata, FileKind};
use renva_core_image::{
    convert_image, image_to_html_wrapper, image_to_svg_wrapper, ImageFormatTarget,
    ImageTransformOptions,
};
use renva_core_pdf::{extract_pdf_text, images_to_pdf, pdf_to_docx, text_to_pdf};
use serde::{Deserialize, Serialize};

const MAX_EXTRACT_BYTES: usize = 200 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UniversalConvertOptions {
    #[serde(default = "default_quality")]
    pub quality: u8,
    #[serde(default = "default_pretty")]
    pub pretty: bool,
    #[serde(default = "default_svg_scale")]
    pub svg_scale: f32,
    #[serde(default = "default_compression")]
    pub compression_level: u8,
}

impl Default for UniversalConvertOptions {
    fn default() -> Self {
        Self {
            quality: 85,
            pretty: true,
            svg_scale: 2.0,
            compression_level: 6,
        }
    }
}

fn default_quality() -> u8 {
    85
}
fn default_pretty() -> bool {
    true
}
fn default_svg_scale() -> f32 {
    2.0
}
fn default_compression() -> u8 {
    6
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UniversalConvertOutput {
    pub bytes: Vec<u8>,
    pub mime: String,
    pub extension: String,
    pub source_kind: FileKind,
    pub original_size: usize,
    pub output_size: usize,
    pub warnings: Vec<String>,
}

fn file_stem(filename: &str) -> &str {
    let base = filename.rsplit(['/', '\\']).next().unwrap_or(filename);
    if let Some(stripped) = base.strip_suffix(".tar.gz") {
        return stripped;
    }
    base.rsplit_once('.').map(|(s, _)| s).unwrap_or(base)
}

fn is_image_kind(kind: FileKind) -> bool {
    matches!(
        kind,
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
            | FileKind::Hdr
    )
}

fn kind_to_data_format(kind: FileKind) -> Option<DataFormat> {
    match kind {
        FileKind::Json => Some(DataFormat::Json),
        FileKind::Yaml => Some(DataFormat::Yaml),
        FileKind::Toml => Some(DataFormat::Toml),
        FileKind::Xml => Some(DataFormat::Xml),
        FileKind::Csv => Some(DataFormat::Csv),
        FileKind::Tsv => Some(DataFormat::Tsv),
        FileKind::Ini => Some(DataFormat::Ini),
        FileKind::Env => Some(DataFormat::Env),
        FileKind::Ndjson => Some(DataFormat::Ndjson),
        _ => None,
    }
}

fn ext_mime(ext: &str) -> &'static str {
    match ext {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "tiff" => "image/tiff",
        "tga" => "image/x-tga",
        "qoi" => "image/qoi",
        "ppm" | "pnm" => "image/x-portable-anymap",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "html" => "text/html",
        "md" => "text/markdown",
        "txt" | "b64" | "hex" | "ini" | "env" => "text/plain",
        "rtf" => "application/rtf",
        "json" => "application/json",
        "yaml" | "yml" => "application/yaml",
        "toml" => "application/toml",
        "xml" => "application/xml",
        "csv" => "text/csv",
        "tsv" => "text/tab-separated-values",
        "jsonl" => "application/x-ndjson",
        "zip" => "application/zip",
        "tar" => "application/x-tar",
        "tar.gz" | "tgz" | "gz" => "application/gzip",
        "tar.br" => "application/x-tar+br",
        "br" => "application/x-brotli",
        _ => "application/octet-stream",
    }
}

fn make_output(
    bytes: Vec<u8>,
    ext: &str,
    source_kind: FileKind,
    original_size: usize,
    warnings: Vec<String>,
) -> UniversalConvertOutput {
    UniversalConvertOutput {
        output_size: bytes.len(),
        bytes,
        mime: ext_mime(ext).to_string(),
        extension: ext.to_string(),
        source_kind,
        original_size,
        warnings,
    }
}

fn extract_document_text(
    input: &[u8],
    kind: FileKind,
    warnings: &mut Vec<String>,
) -> Result<String, String> {
    match kind {
        FileKind::Pdf => {
            let extracted = extract_pdf_text(input)?;
            warnings.extend(extracted.warnings);
            Ok(extracted.pages.join("\n\n"))
        }
        FileKind::Docx => {
            warnings
                .push("Converted DOCX text locally; complex Office styling is simplified.".into());
            extract_docx_text(input)
        }
        FileKind::Pptx => {
            warnings
                .push("Extracted slide text from PPTX; slide layouts are not preserved.".into());
            extract_pptx_text(input)
        }
        FileKind::Odt => {
            warnings.push("Converted ODT text locally; complex styling is simplified.".into());
            extract_odt_text(input)
        }
        FileKind::Epub => {
            warnings.push("Extracted chapter text from EPUB locally.".into());
            extract_epub_text(input)
        }
        FileKind::Rtf => {
            let s = String::from_utf8_lossy(input);
            Ok(rtf_to_text(&s))
        }
        FileKind::Html => {
            let s = String::from_utf8_lossy(input);
            Ok(html_to_text(&s))
        }
        FileKind::Markdown | FileKind::Text => Ok(String::from_utf8_lossy(input).into_owned()),
        _ => Err(format!("Cannot extract document text from {kind:?}")),
    }
}

pub fn convert_file(
    input: &[u8],
    filename: &str,
    target_ext_raw: &str,
    options: &UniversalConvertOptions,
) -> Result<UniversalConvertOutput, String> {
    if input.is_empty() {
        return Err("Input file is empty".into());
    }
    let detected = detect_file_kind(input, Some(filename));
    let kind = detected.kind;
    let target = target_ext_raw
        .trim()
        .trim_start_matches('.')
        .to_ascii_lowercase();
    let target = match target.as_str() {
        "jpeg" => "jpg",
        "yml" => "yaml",
        "tgz" => "tar.gz",
        "ndjson" => "jsonl",
        "pnm" => "ppm",
        "tif" => "tiff",
        "markdown" => "md",
        "htm" => "html",
        other => other,
    };
    let stem = file_stem(filename);
    let mut warnings = Vec::new();

    // 1. Universal wrappers (valid for any source file)
    if target == "b64" {
        let (mime, _, _) = kind_metadata(kind);
        let uri = format!("data:{mime};base64,{}", BASE64.encode(input));
        return Ok(make_output(
            uri.into_bytes(),
            "txt",
            kind,
            input.len(),
            warnings,
        ));
    }
    if target == "hex" {
        let mut hex = String::with_capacity(input.len() * 2);
        for b in input {
            use std::fmt::Write as _;
            let _ = write!(&mut hex, "{b:02x}");
        }
        return Ok(make_output(
            hex.into_bytes(),
            "txt",
            kind,
            input.len(),
            warnings,
        ));
    }
    if target == "zip"
        && !matches!(
            kind,
            FileKind::Tar | FileKind::TarGz | FileKind::TarBr | FileKind::Gzip | FileKind::Brotli
        )
    {
        let out = create_zip(
            &[ArchiveFileInput {
                name: filename.rsplit(['/', '\\']).next().unwrap_or("file").into(),
                bytes: input.to_vec(),
            }],
            options.compression_level,
        )?;
        return Ok(make_output(out, "zip", kind, input.len(), warnings));
    }
    if target == "gz"
        && !matches!(
            kind,
            FileKind::Zip | FileKind::Tar | FileKind::TarGz | FileKind::TarBr
        )
    {
        let out = gzip_compress(input, options.compression_level)?;
        return Ok(make_output(out, "gz", kind, input.len(), warnings));
    }
    if target == "br"
        && !matches!(
            kind,
            FileKind::Zip | FileKind::Tar | FileKind::TarGz | FileKind::TarBr
        )
    {
        let out = brotli_compress(input, u32::from(options.compression_level.clamp(1, 11)))?;
        return Ok(make_output(out, "br", kind, input.len(), warnings));
    }

    // 2. Archive <-> Archive conversions
    if matches!(
        kind,
        FileKind::Zip
            | FileKind::Tar
            | FileKind::TarGz
            | FileKind::TarBr
            | FileKind::Gzip
            | FileKind::Brotli
    ) {
        if matches!(kind, FileKind::Gzip | FileKind::Brotli) {
            let raw = if kind == FileKind::Gzip {
                gzip_decompress(input, MAX_EXTRACT_BYTES)?
            } else {
                brotli_decompress(input, MAX_EXTRACT_BYTES)?
            };
            if target == "zip" {
                let inner_name = if stem.is_empty() { "file.bin" } else { stem };
                let zip = create_zip(
                    &[ArchiveFileInput {
                        name: inner_name.into(),
                        bytes: raw,
                    }],
                    options.compression_level,
                )?;
                return Ok(make_output(zip, "zip", kind, input.len(), warnings));
            }
            let out_ext = if target == "txt" { "txt" } else { "bin" };
            return Ok(make_output(raw, out_ext, kind, input.len(), warnings));
        }
        let entries = match kind {
            FileKind::Zip => extract_zip(input, MAX_EXTRACT_BYTES)?,
            FileKind::Tar => extract_tar(input, MAX_EXTRACT_BYTES)?,
            FileKind::TarGz => extract_tar_gz(input, MAX_EXTRACT_BYTES)?,
            FileKind::TarBr => extract_tar_br(input, MAX_EXTRACT_BYTES)?,
            _ => unreachable!(),
        };
        let bytes = match target {
            "zip" => create_zip(&entries, options.compression_level)?,
            "tar" => create_tar(&entries)?,
            "tar.gz" => create_tar_gz(&entries, options.compression_level)?,
            "tar.br" => create_tar_br(&entries, u32::from(options.compression_level.clamp(1, 11)))?,
            "gz" => gzip_compress(input, options.compression_level)?,
            "br" => brotli_compress(input, u32::from(options.compression_level.clamp(1, 11)))?,
            _ => return Err(format!("Unsupported archive conversion to .{target}")),
        };
        return Ok(make_output(bytes, target, kind, input.len(), warnings));
    }

    // 3. Images -> Images / PDF / SVG / HTML
    if is_image_kind(kind) {
        if let Some(img_target) = ImageFormatTarget::from_extension(target) {
            let converted = convert_image(
                input,
                &ImageTransformOptions {
                    target_format: img_target,
                    quality: options.quality,
                    svg_scale: options.svg_scale,
                    ..Default::default()
                },
            )?;
            return Ok(UniversalConvertOutput {
                bytes: converted.bytes,
                mime: converted.mime,
                extension: converted.extension,
                source_kind: kind,
                original_size: input.len(),
                output_size: converted.output_size,
                warnings: converted.warnings,
            });
        }
        if target == "pdf" {
            let img_bytes = if kind == FileKind::Svg {
                convert_image(
                    input,
                    &ImageTransformOptions {
                        target_format: ImageFormatTarget::Png,
                        quality: options.quality,
                        svg_scale: options.svg_scale,
                        ..Default::default()
                    },
                )?
                .bytes
            } else {
                input.to_vec()
            };
            let pdf = images_to_pdf(&[img_bytes.as_slice()])?;
            return Ok(make_output(pdf, "pdf", kind, input.len(), warnings));
        }
        if target == "svg" {
            warnings.push("Embedded raster image inside standalone SVG container.".into());
            let svg = image_to_svg_wrapper(input)?;
            return Ok(make_output(svg, "svg", kind, input.len(), warnings));
        }
        if target == "html" {
            let html = image_to_html_wrapper(input, stem)?;
            return Ok(make_output(html, "html", kind, input.len(), warnings));
        }
        return Err(format!("Cannot convert image .{:?} to .{target}", kind));
    }

    // 4. Spreadsheets (XLSX / ODS) -> CSV / TSV / JSON / YAML / XML / XLSX / HTML / MD / PDF / TXT
    if matches!(kind, FileKind::Xlsx | FileKind::Ods) {
        let (headers, rows) = if kind == FileKind::Xlsx {
            extract_xlsx_table(input)?
        } else {
            extract_ods_table(input)?
        };
        let value = table_to_json(&headers, &rows);
        if target == "xlsx" {
            let xlsx = build_xlsx_from_table(&headers, &rows)?;
            return Ok(make_output(xlsx, "xlsx", kind, input.len(), warnings));
        }
        if target == "html" {
            let html = table_to_html(&headers, &rows, stem);
            return Ok(make_output(
                html.into_bytes(),
                "html",
                kind,
                input.len(),
                warnings,
            ));
        }
        if target == "md" {
            let md = table_to_markdown(&headers, &rows);
            return Ok(make_output(
                md.into_bytes(),
                "md",
                kind,
                input.len(),
                warnings,
            ));
        }
        if target == "txt" {
            let txt = format_value_to_data(&value, DataFormat::Tsv, false)?;
            return Ok(make_output(
                txt.into_bytes(),
                "txt",
                kind,
                input.len(),
                warnings,
            ));
        }
        if target == "pdf" {
            let md = table_to_markdown(&headers, &rows);
            let pdf = text_to_pdf(&md, Some(stem))?;
            return Ok(make_output(pdf, "pdf", kind, input.len(), warnings));
        }
        if let Ok(df) = parse_data_format(target) {
            let out = format_value_to_data(&value, df, options.pretty)?;
            return Ok(make_output(
                out.into_bytes(),
                target,
                kind,
                input.len(),
                warnings,
            ));
        }
        return Err(format!("Cannot convert spreadsheet to .{target}"));
    }

    // 5. Structured Data (JSON / YAML / TOML / XML / CSV / TSV / INI / ENV / NDJSON)
    if let Some(src_df) = kind_to_data_format(kind) {
        let text =
            std::str::from_utf8(input).map_err(|_| "Structured data file is not valid UTF-8")?;
        let value = parse_data_to_value(text, src_df)?;
        if let Ok(dst_df) = parse_data_format(target) {
            let out = format_value_to_data(&value, dst_df, options.pretty)?;
            return Ok(make_output(
                out.into_bytes(),
                target,
                kind,
                input.len(),
                warnings,
            ));
        }
        if target == "xlsx" {
            let (headers, rows) = json_to_table(&value)?;
            let xlsx = build_xlsx_from_table(&headers, &rows)?;
            return Ok(make_output(xlsx, "xlsx", kind, input.len(), warnings));
        }
        if target == "html" {
            let html = match json_to_table(&value) {
                Ok((h, r)) => table_to_html(&h, &r, stem),
                Err(_) => {
                    let pretty_json = format_value_to_data(&value, DataFormat::Json, true)?;
                    wrap_html_document(
                        &format!("<pre>{}</pre>", pretty_json.replace('<', "&lt;")),
                        stem,
                    )
                }
            };
            return Ok(make_output(
                html.into_bytes(),
                "html",
                kind,
                input.len(),
                warnings,
            ));
        }
        if target == "md" {
            let md = match json_to_table(&value) {
                Ok((h, r)) => table_to_markdown(&h, &r),
                Err(_) => format!(
                    "```json\n{}\n```\n",
                    format_value_to_data(&value, DataFormat::Json, true)?
                ),
            };
            return Ok(make_output(
                md.into_bytes(),
                "md",
                kind,
                input.len(),
                warnings,
            ));
        }
        if target == "pdf" {
            let rendered = format_value_to_data(&value, DataFormat::Yaml, true)
                .unwrap_or_else(|_| text.to_string());
            let pdf = text_to_pdf(&rendered, Some(stem))?;
            return Ok(make_output(pdf, "pdf", kind, input.len(), warnings));
        }
        if target == "txt" {
            let out = format_value_to_data(&value, DataFormat::Json, true)?;
            return Ok(make_output(
                out.into_bytes(),
                "txt",
                kind,
                input.len(),
                warnings,
            ));
        }
        return Err(format!(
            "Cannot convert data format .{:?} to .{target}",
            kind
        ));
    }

    // 6. PDF & Office & Markup Documents
    if matches!(
        kind,
        FileKind::Pdf
            | FileKind::Docx
            | FileKind::Pptx
            | FileKind::Odt
            | FileKind::Epub
            | FileKind::Rtf
            | FileKind::Markdown
            | FileKind::Html
            | FileKind::Text
    ) {
        if kind == FileKind::Pdf && target == "docx" {
            let docx = pdf_to_docx(input, Some(stem))?;
            return Ok(make_output(
                docx.bytes,
                "docx",
                kind,
                input.len(),
                docx.warnings,
            ));
        }
        let text = extract_document_text(input, kind, &mut warnings)?;
        return match target {
            "txt" => Ok(make_output(
                text.into_bytes(),
                "txt",
                kind,
                input.len(),
                warnings,
            )),
            "md" => Ok(make_output(
                text.into_bytes(),
                "md",
                kind,
                input.len(),
                warnings,
            )),
            "html" => {
                let fragment = if kind == FileKind::Html {
                    String::from_utf8_lossy(input).into_owned()
                } else {
                    markdown_to_html(&text)
                };
                let doc = if fragment.to_ascii_lowercase().contains("<html") {
                    fragment
                } else {
                    wrap_html_document(&fragment, stem)
                };
                Ok(make_output(
                    doc.into_bytes(),
                    "html",
                    kind,
                    input.len(),
                    warnings,
                ))
            }
            "pdf" => {
                let pdf = text_to_pdf(&text, Some(stem))?;
                Ok(make_output(pdf, "pdf", kind, input.len(), warnings))
            }
            "docx" => {
                let docx = markdown_to_docx(&text, Some(stem))?;
                Ok(make_output(docx, "docx", kind, input.len(), warnings))
            }
            "rtf" => {
                let rtf = text_to_rtf(&text);
                Ok(make_output(rtf, "rtf", kind, input.len(), warnings))
            }
            _ => Err(format!("Cannot convert document .{:?} to .{target}", kind)),
        };
    }

    Err(format!(
        "Conversion from .{:?} to .{target} is not supported in this runtime",
        kind
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_across_all_major_format_families() {
        let opts = UniversalConvertOptions::default();

        // SVG -> QOI and SVG -> PDF
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><rect width="32" height="32" fill="#c9f081"/></svg>"##;
        let qoi = convert_file(svg, "icon.svg", "qoi", &opts).unwrap();
        assert_eq!(
            detect_file_kind(&qoi.bytes, Some("icon.qoi")).kind,
            FileKind::Qoi
        );
        let pdf = convert_file(svg, "icon.svg", "pdf", &opts).unwrap();
        assert_eq!(
            detect_file_kind(&pdf.bytes, Some("icon.pdf")).kind,
            FileKind::Pdf
        );

        // CSV -> XLSX -> JSON -> XML -> MD -> DOCX -> TXT
        let csv = b"name,score\nAna,98\nLuis,95\n";
        let xlsx = convert_file(csv, "scores.csv", "xlsx", &opts).unwrap();
        assert_eq!(
            detect_file_kind(&xlsx.bytes, Some("scores.xlsx")).kind,
            FileKind::Xlsx
        );

        let json = convert_file(&xlsx.bytes, "scores.xlsx", "json", &opts).unwrap();
        let json_str = std::str::from_utf8(&json.bytes).unwrap();
        assert!(json_str.contains("Ana"));

        let xml = convert_file(&json.bytes, "scores.json", "xml", &opts).unwrap();
        assert!(std::str::from_utf8(&xml.bytes)
            .unwrap()
            .contains("<name>Ana</name>"));

        let md = convert_file(&xlsx.bytes, "scores.xlsx", "md", &opts).unwrap();
        let docx = convert_file(&md.bytes, "scores.md", "docx", &opts).unwrap();
        assert_eq!(
            detect_file_kind(&docx.bytes, Some("scores.docx")).kind,
            FileKind::Docx
        );

        let txt = convert_file(&docx.bytes, "scores.docx", "txt", &opts).unwrap();
        assert!(std::str::from_utf8(&txt.bytes).unwrap().contains("Ana"));

        // ZIP -> TAR.GZ -> TAR
        let zip = convert_file(csv, "scores.csv", "zip", &opts).unwrap();
        let tgz = convert_file(&zip.bytes, "scores.zip", "tar.gz", &opts).unwrap();
        let tar = convert_file(&tgz.bytes, "scores.tar.gz", "tar", &opts).unwrap();
        assert_eq!(
            detect_file_kind(&tar.bytes, Some("scores.tar")).kind,
            FileKind::Tar
        );
    }
}
