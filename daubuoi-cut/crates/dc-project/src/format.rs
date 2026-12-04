//! Định dạng lưu trữ project (`ENGINE_SPEC §1.2`): thư mục `.dbcutwork` và bundle `.dbcut`.

use crate::document::ProjectDocument;
use crate::migration::MigrationRegistry;
use dc_foundation::{DcError, Result};
use dc_platform::fs;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::Path;

/// Tên file project trong working dir và bundle.
pub const PROJECT_FILE: &str = "project.json";
/// Tên file manifest trong bundle.
pub const MANIFEST_FILE: &str = "manifest.json";
/// Đuôi bundle.
pub const BUNDLE_EXT: &str = "dbcut";
/// Đuôi working project (thư mục).
pub const WORKDIR_EXT: &str = "dbcutwork";

/// Manifest của bundle `.dbcut`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleManifest {
    pub format_version: u32,
    pub app_version: String,
    /// SHA-256 hex của `project.json` (phát hiện hỏng).
    pub checksum: String,
    #[serde(default)]
    pub created_ms: i64,
    #[serde(default)]
    pub embedded_media: bool,
}

/// SHA-256 hex của một buffer (dùng cho `manifest.checksum`).
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

/// Ghi project dạng **working dir** `<dir>/` (tạo `project.json` + `cache/` + `autosave/`).
pub fn save_workdir(doc: &ProjectDocument, dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir.join("cache"))?;
    std::fs::create_dir_all(dir.join("autosave"))?;
    fs::write_json(&dir.join(PROJECT_FILE), doc)?;
    Ok(())
}

/// Đọc project từ **working dir** (áp migration nếu cần).
pub fn load_workdir(dir: &Path, registry: &MigrationRegistry) -> Result<ProjectDocument> {
    let path = dir.join(PROJECT_FILE);
    let mut value: serde_json::Value = fs::read_json(&path)?;
    registry.migrate_document(&mut value)?;
    let doc: ProjectDocument = serde_json::from_value(value)?;
    doc.validate()?;
    Ok(doc)
}

/// Ghi project dạng **bundle `.dbcut`** (ZIP: manifest + project.json).
pub fn save_bundle(doc: &ProjectDocument, path: &Path) -> Result<()> {
    let json = serde_json::to_vec_pretty(doc)?;
    let manifest = BundleManifest {
        format_version: doc.format_version,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        checksum: sha256_hex(&json),
        created_ms: crate::document::now_ms(),
        embedded_media: false,
    };
    let manifest_json = serde_json::to_vec_pretty(&manifest)?;

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let file = std::fs::File::create(path)?;
    let mut zw = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zw.start_file(MANIFEST_FILE, opts)
        .map_err(|e| DcError::Other(format!("zip manifest lỗi: {e}")))?;
    zw.write_all(&manifest_json)?;
    zw.start_file(PROJECT_FILE, opts)
        .map_err(|e| DcError::Other(format!("zip project lỗi: {e}")))?;
    zw.write_all(&json)?;
    zw.finish()
        .map_err(|e| DcError::Other(format!("zip finish lỗi: {e}")))?;
    Ok(())
}

/// Đọc project từ **bundle `.dbcut`** (kiểm checksum, áp migration).
pub fn load_bundle(path: &Path, registry: &MigrationRegistry) -> Result<ProjectDocument> {
    let file = std::fs::File::open(path)?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| DcError::Other(format!("mở bundle lỗi: {e}")))?;

    let mut manifest_bytes = Vec::new();
    archive
        .by_name(MANIFEST_FILE)
        .map_err(|e| DcError::NotFound(format!("thiếu {MANIFEST_FILE}: {e}")))?
        .read_to_end(&mut manifest_bytes)?;
    let manifest: BundleManifest = serde_json::from_slice(&manifest_bytes)?;

    let mut json = Vec::new();
    archive
        .by_name(PROJECT_FILE)
        .map_err(|e| DcError::NotFound(format!("thiếu {PROJECT_FILE}: {e}")))?
        .read_to_end(&mut json)?;

    let actual = sha256_hex(&json);
    if actual != manifest.checksum {
        return Err(DcError::Other(format!(
            "checksum bundle không khớp (mong {} != {})",
            manifest.checksum, actual
        )));
    }

    let mut value: serde_json::Value = serde_json::from_slice(&json)?;
    registry.migrate_document(&mut value)?;
    let doc: ProjectDocument = serde_json::from_value(value)?;
    doc.validate()?;
    Ok(doc)
}

/// Tự nhận dạng theo đường dẫn: thư mục ⇒ working dir; đuôi `.dbcut` ⇒ bundle.
pub fn load_any(path: &Path, registry: &MigrationRegistry) -> Result<ProjectDocument> {
    if path.is_dir() {
        load_workdir(path, registry)
    } else {
        load_bundle(path, registry)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::FORMAT_VERSION;

    fn tmpdir(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("dc_format_{}_{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn sample_doc() -> ProjectDocument {
        ProjectDocument::new("Bundle Test")
    }

    #[test]
    fn workdir_roundtrip_and_creates_subdirs() {
        let d = tmpdir("work");
        let doc = sample_doc();
        save_workdir(&doc, &d).unwrap();
        assert!(d.join(PROJECT_FILE).exists());
        assert!(d.join("cache").is_dir());
        assert!(d.join("autosave").is_dir());
        let back = load_workdir(&d, &MigrationRegistry::with_defaults()).unwrap();
        assert_eq!(doc, back);
    }

    #[test]
    fn bundle_roundtrip() {
        let d = tmpdir("bundle");
        let p = d.join(format!("proj.{BUNDLE_EXT}"));
        let doc = sample_doc();
        save_bundle(&doc, &p).unwrap();
        assert!(p.exists());
        let back = load_bundle(&p, &MigrationRegistry::with_defaults()).unwrap();
        assert_eq!(doc, back);
    }

    #[test]
    fn bundle_manifest_checksum_matches_project_json() {
        let d = tmpdir("bundle_ck");
        let p = d.join(format!("proj.{BUNDLE_EXT}"));
        save_bundle(&sample_doc(), &p).unwrap();
        let file = std::fs::File::open(&p).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        let mut mb = Vec::new();
        archive.by_name(MANIFEST_FILE).unwrap().read_to_end(&mut mb).unwrap();
        let manifest: BundleManifest = serde_json::from_slice(&mb).unwrap();
        let mut jb = Vec::new();
        archive.by_name(PROJECT_FILE).unwrap().read_to_end(&mut jb).unwrap();
        assert_eq!(manifest.checksum, sha256_hex(&jb));
        assert_eq!(manifest.format_version, FORMAT_VERSION);
    }

    #[test]
    fn load_any_dispatches_by_type() {
        let d = tmpdir("any");
        let doc = sample_doc();
        save_workdir(&doc, &d).unwrap();
        let dir_doc = load_any(&d, &MigrationRegistry::with_defaults()).unwrap();
        assert_eq!(doc, dir_doc);

        let p = d.join(format!("x.{BUNDLE_EXT}"));
        save_bundle(&doc, &p).unwrap();
        let bundle_doc = load_any(&p, &MigrationRegistry::with_defaults()).unwrap();
        assert_eq!(doc, bundle_doc);
    }

    #[test]
    fn checksum_mismatch_is_detected() {
        let d = tmpdir("tamper");
        let p = d.join(format!("x.{BUNDLE_EXT}"));
        // Tạo bundle thủ công với checksum SAI ⇒ load phải báo lỗi.
        let doc = sample_doc();
        let json = serde_json::to_vec_pretty(&doc).unwrap();
        let manifest = BundleManifest {
            format_version: doc.format_version,
            app_version: "0.0.0".into(),
            checksum: "deadbeef".into(), // sai chủ ý
            created_ms: 0,
            embedded_media: false,
        };
        let file = std::fs::File::create(&p).unwrap();
        let mut zw = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        zw.start_file(MANIFEST_FILE, opts).unwrap();
        zw.write_all(&serde_json::to_vec(&manifest).unwrap()).unwrap();
        zw.start_file(PROJECT_FILE, opts).unwrap();
        zw.write_all(&json).unwrap();
        zw.finish().unwrap();

        assert!(load_bundle(&p, &MigrationRegistry::with_defaults()).is_err());
    }
}
