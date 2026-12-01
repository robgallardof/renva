use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use serde::{Deserialize, Serialize};
use std::io::{Cursor, Read, Write};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveEntryInfo {
    pub name: String,
    pub compressed_size: u64,
    pub uncompressed_size: u64,
    pub is_dir: bool,
    pub safe_path: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveFileInput {
    pub name: String,
    pub bytes: Vec<u8>,
}

pub fn is_safe_archive_path(raw: &str) -> bool {
    if raw.is_empty() || raw.starts_with('/') || raw.starts_with('\\') {
        return false;
    }
    if raw.as_bytes().get(1) == Some(&b':') {
        return false;
    }
    for segment in raw.split(['/', '\\']) {
        if segment == ".." {
            return false;
        }
    }
    true
}

pub fn sanitize_entry_name(raw: &str) -> Result<String, String> {
    let normalized = raw.replace('\\', "/");
    let parts: Vec<&str> = normalized
        .split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .collect();
    if parts.is_empty() || parts.contains(&"..") || parts[0].contains(':') {
        return Err(format!("Unsafe archive entry path rejected: {raw}"));
    }
    Ok(parts.join("/"))
}

pub fn list_zip(bytes: &[u8]) -> Result<Vec<ArchiveEntryInfo>, String> {
    let mut archive =
        ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("Invalid ZIP archive: {e}"))?;
    let mut entries = Vec::with_capacity(archive.len());
    for i in 0..archive.len() {
        let file = archive
            .by_index(i)
            .map_err(|e| format!("Could not read ZIP entry #{i}: {e}"))?;
        let name = file.name().to_string();
        entries.push(ArchiveEntryInfo {
            safe_path: is_safe_archive_path(&name),
            is_dir: file.is_dir(),
            compressed_size: file.compressed_size(),
            uncompressed_size: file.size(),
            name,
        });
    }
    Ok(entries)
}

pub fn create_zip(entries: &[ArchiveFileInput], compression_level: u8) -> Result<Vec<u8>, String> {
    if entries.is_empty() {
        return Err("Provide at least one file to archive".into());
    }
    let mut buffer = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut buffer);
        let options = if compression_level == 0 {
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored)
        } else {
            SimpleFileOptions::default()
                .compression_method(CompressionMethod::Deflated)
                .compression_level(Some(i64::from(compression_level.clamp(1, 9))))
        };
        for entry in entries {
            let safe_name = sanitize_entry_name(&entry.name)?;
            writer
                .start_file(&safe_name, options)
                .map_err(|e| format!("Could not write {safe_name}: {e}"))?;
            writer
                .write_all(&entry.bytes)
                .map_err(|e| format!("Could not write bytes for {safe_name}: {e}"))?;
        }
        writer
            .finish()
            .map_err(|e| format!("Could not finalize ZIP: {e}"))?;
    }
    Ok(buffer.into_inner())
}

pub fn extract_zip(bytes: &[u8], max_total_bytes: usize) -> Result<Vec<ArchiveFileInput>, String> {
    let mut archive =
        ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("Invalid ZIP archive: {e}"))?;
    let mut out = Vec::new();
    let mut total_bytes: usize = 0;

    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| format!("Could not read ZIP entry #{i}: {e}"))?;
        if file.is_dir() {
            continue;
        }
        let name = file.name().to_string();
        if !is_safe_archive_path(&name) {
            return Err(format!("Blocked unsafe ZIP path (Zip Slip): {name}"));
        }
        let mut content = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            let n = file
                .read(&mut chunk)
                .map_err(|e| format!("Failed reading {name}: {e}"))?;
            if n == 0 {
                break;
            }
            total_bytes = total_bytes.saturating_add(n);
            if total_bytes > max_total_bytes {
                return Err("Archive exceeds the maximum safe extraction size".into());
            }
            content.extend_from_slice(&chunk[..n]);
        }
        out.push(ArchiveFileInput {
            name,
            bytes: content,
        });
    }
    Ok(out)
}

pub fn gzip_compress(bytes: &[u8], level: u8) -> Result<Vec<u8>, String> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::new(u32::from(level.clamp(0, 9))));
    encoder
        .write_all(bytes)
        .map_err(|e| format!("GZIP compress failed: {e}"))?;
    encoder
        .finish()
        .map_err(|e| format!("GZIP finalize failed: {e}"))
}

pub fn gzip_decompress(bytes: &[u8], max_total_bytes: usize) -> Result<Vec<u8>, String> {
    let mut decoder = GzDecoder::new(Cursor::new(bytes));
    let mut out = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        let n = decoder
            .read(&mut chunk)
            .map_err(|e| format!("Invalid GZIP stream: {e}"))?;
        if n == 0 {
            break;
        }
        if out.len().saturating_add(n) > max_total_bytes {
            return Err("Decompressed GZIP exceeds safe extraction limit".into());
        }
        out.extend_from_slice(&chunk[..n]);
    }
    Ok(out)
}

pub fn create_tar(entries: &[ArchiveFileInput]) -> Result<Vec<u8>, String> {
    if entries.is_empty() {
        return Err("Provide at least one file to pack into TAR".into());
    }
    let mut builder = tar::Builder::new(Vec::new());
    for entry in entries {
        let safe_name = sanitize_entry_name(&entry.name)?;
        let mut header = tar::Header::new_gnu();
        header.set_size(entry.bytes.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder
            .append_data(&mut header, &safe_name, Cursor::new(&entry.bytes))
            .map_err(|e| format!("Could not add {safe_name} to TAR: {e}"))?;
    }
    builder
        .into_inner()
        .map_err(|e| format!("Could not finalize TAR: {e}"))
}

pub fn extract_tar(bytes: &[u8], max_total_bytes: usize) -> Result<Vec<ArchiveFileInput>, String> {
    let mut archive = tar::Archive::new(Cursor::new(bytes));
    let entries = archive
        .entries()
        .map_err(|e| format!("Invalid TAR archive: {e}"))?;
    let mut out = Vec::new();
    let mut total_bytes: usize = 0;

    for entry_res in entries {
        let mut entry = entry_res.map_err(|e| format!("Could not read TAR entry: {e}"))?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let path = entry
            .path()
            .map_err(|e| format!("Invalid TAR entry path: {e}"))?
            .to_string_lossy()
            .into_owned();
        if !is_safe_archive_path(&path) {
            return Err(format!("Blocked unsafe TAR path (Zip Slip): {path}"));
        }
        let mut content = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            let n = entry
                .read(&mut chunk)
                .map_err(|e| format!("Failed reading TAR entry {path}: {e}"))?;
            if n == 0 {
                break;
            }
            total_bytes = total_bytes.saturating_add(n);
            if total_bytes > max_total_bytes {
                return Err("TAR archive exceeds maximum safe extraction size".into());
            }
            content.extend_from_slice(&chunk[..n]);
        }
        out.push(ArchiveFileInput {
            name: path,
            bytes: content,
        });
    }
    Ok(out)
}

pub fn create_tar_gz(entries: &[ArchiveFileInput], level: u8) -> Result<Vec<u8>, String> {
    let tar_bytes = create_tar(entries)?;
    gzip_compress(&tar_bytes, level)
}

pub fn extract_tar_gz(
    bytes: &[u8],
    max_total_bytes: usize,
) -> Result<Vec<ArchiveFileInput>, String> {
    let tar_bytes = gzip_decompress(bytes, max_total_bytes)?;
    extract_tar(&tar_bytes, max_total_bytes)
}

/// Super-compresses arbitrary bytes using pure-Rust Brotli (level 1–11).
pub fn brotli_compress(bytes: &[u8], quality: u32) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let q = quality.clamp(1, 11);
    {
        let mut writer = brotli::CompressorWriter::new(&mut out, 4096, q, 22);
        writer
            .write_all(bytes)
            .map_err(|e| format!("Brotli compress failed: {e}"))?;
        writer
            .flush()
            .map_err(|e| format!("Brotli flush failed: {e}"))?;
    }
    Ok(out)
}

pub fn brotli_decompress(bytes: &[u8], max_total_bytes: usize) -> Result<Vec<u8>, String> {
    let mut reader = brotli::Decompressor::new(Cursor::new(bytes), 4096);
    let mut out = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        let n = reader
            .read(&mut chunk)
            .map_err(|e| format!("Invalid Brotli stream: {e}"))?;
        if n == 0 {
            break;
        }
        if out.len().saturating_add(n) > max_total_bytes {
            return Err("Decompressed Brotli exceeds safe extraction limit".into());
        }
        out.extend_from_slice(&chunk[..n]);
    }
    Ok(out)
}

pub fn create_tar_br(entries: &[ArchiveFileInput], quality: u32) -> Result<Vec<u8>, String> {
    let tar_bytes = create_tar(entries)?;
    brotli_compress(&tar_bytes, quality)
}

pub fn extract_tar_br(
    bytes: &[u8],
    max_total_bytes: usize,
) -> Result<Vec<ArchiveFileInput>, String> {
    let tar_bytes = brotli_decompress(bytes, max_total_bytes)?;
    extract_tar(&tar_bytes, max_total_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_zip_tar_targz_and_rejects_zip_slip() {
        assert!(!is_safe_archive_path("../secret.txt"));
        assert!(sanitize_entry_name("../evil.txt").is_err());

        let inputs = vec![
            ArchiveFileInput {
                name: "docs/hello.txt".into(),
                bytes: b"hello renva".to_vec(),
            },
            ArchiveFileInput {
                name: "data.json".into(),
                bytes: br#"{"ok":true}"#.to_vec(),
            },
        ];

        let zip = create_zip(&inputs, 6).unwrap();
        let listed = list_zip(&zip).unwrap();
        assert_eq!(listed.len(), 2);
        assert!(listed.iter().all(|e| e.safe_path));
        let extracted = extract_zip(&zip, 1024 * 1024).unwrap();
        assert_eq!(extracted[0].bytes, b"hello renva");

        let tgz = create_tar_gz(&extracted, 6).unwrap();
        let from_tgz = extract_tar_gz(&tgz, 1024 * 1024).unwrap();
        assert_eq!(from_tgz.len(), 2);
        assert_eq!(from_tgz[1].name, "data.json");

        let gz = gzip_compress(b"compress me", 6).unwrap();
        assert_eq!(gzip_decompress(&gz, 1024).unwrap(), b"compress me");

        let br = brotli_compress(b"super compress renva renva renva!", 6).unwrap();
        assert_eq!(
            brotli_decompress(&br, 1024).unwrap(),
            b"super compress renva renva renva!"
        );

        let tbr = create_tar_br(&extracted, 6).unwrap();
        let from_tbr = extract_tar_br(&tbr, 1024 * 1024).unwrap();
        assert_eq!(from_tbr.len(), 2);
        assert_eq!(from_tbr[0].bytes, b"hello renva");
    }
}
