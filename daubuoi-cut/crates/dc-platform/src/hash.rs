//! Băm nội dung tệp (content-addressed) dùng **BLAKE3** (`ENGINE_SPEC §3.1`).
//!
//! Media pool định danh asset theo **hash nội dung** để dedupe và relink khi file
//! di chuyển. Việc đọc file thuộc tầng platform (side-effect tập trung, `§0.3`).

use dc_foundation::Result;
use std::io::Read;
use std::path::Path;

/// Băm một buffer byte → hex BLAKE3 (64 ký tự).
pub fn hash_bytes(data: &[u8]) -> String {
    blake3::hash(data).to_hex().to_string()
}

/// Băm nội dung tệp theo luồng (không nạp toàn bộ vào RAM).
pub fn hash_file(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize().to_hex().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn hash_is_deterministic_and_length_64() {
        let a = hash_bytes(b"hello");
        let b = hash_bytes(b"hello");
        assert_eq!(a, b);
        assert_eq!(a.len(), 64);
        assert_ne!(a, hash_bytes(b"world"));
    }

    #[test]
    fn hash_file_matches_bytes() {
        let d = std::env::temp_dir().join(format!("dc_hash_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("a.bin");
        let mut f = std::fs::File::create(&p).unwrap();
        f.write_all(b"content-1234").unwrap();
        f.sync_all().unwrap();
        assert_eq!(hash_file(&p).unwrap(), hash_bytes(b"content-1234"));
    }
}
