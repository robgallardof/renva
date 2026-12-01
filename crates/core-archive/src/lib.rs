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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_zip_and_rejects_zip_slip() {
        assert!(!is_safe_archive_path("../secret.txt"));
        assert!(sanitize_entry_name("../evil.txt").is_err());

        let zip = create_zip(
            &[
                ArchiveFileInput {
                    name: "docs/hello.txt".into(),
                    bytes: b"hello renva".to_vec(),
                },
                ArchiveFileInput {
                    name: "data.json".into(),
                    bytes: br#"{"ok":true}"#.to_vec(),
                },
            ],
            6,
        )
        .unwrap();

        let listed = list_zip(&zip).unwrap();
        assert_eq!(listed.len(), 2);
        assert!(listed.iter().all(|e| e.safe_path));

        let extracted = extract_zip(&zip, 1024 * 1024).unwrap();
        assert_eq!(extracted[0].bytes, b"hello renva");
        assert_eq!(extracted[1].name, "data.json");
    }
}
