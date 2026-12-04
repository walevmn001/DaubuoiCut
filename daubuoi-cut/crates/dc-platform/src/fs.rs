//! Tiện ích file I/O, ghi **nguyên tử** để không hỏng dữ liệu (`ENGINE_SPEC §1.4`).

use dc_foundation::Result;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

/// Ghi `bytes` ra `path` theo cách nguyên tử: ghi file tạm → fsync → rename.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let tmp = path.with_extension(format!(
        "{}.tmp{}",
        path.extension().and_then(|e| e.to_str()).unwrap_or(""),
        std::process::id()
    ));
    {
        let mut f = File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    // rename nguyên tử trên cùng filesystem.
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Đọc toàn bộ file thành `String`.
pub fn read_to_string(path: &Path) -> Result<String> {
    Ok(fs::read_to_string(path)?)
}

/// Ghi giá trị ra JSON (pretty) theo cách nguyên tử.
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let s = serde_json::to_string_pretty(value)?;
    atomic_write(path, s.as_bytes())
}

/// Đọc JSON thành giá trị `T`.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let s = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&s)?)
}

/// Thông tin thống kê tệp (dùng để phát hiện thay đổi/relink).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileStat {
    pub size: u64,
    pub mtime_ms: i64,
}

/// Lấy `size` + `mtime` (ms từ epoch) của tệp.
pub fn stat(path: &Path) -> Result<FileStat> {
    let md = fs::metadata(path)?;
    let mtime_ms = md
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    Ok(FileStat {
        size: md.len(),
        mtime_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Sample {
        a: u32,
        b: String,
    }

    fn tmpdir(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("dc_test_{}_{}", tag, std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn atomic_write_then_read() {
        let d = tmpdir("atomic");
        let p = d.join("x.txt");
        atomic_write(&p, b"hello").unwrap();
        assert_eq!(read_to_string(&p).unwrap(), "hello");
        // ghi đè
        atomic_write(&p, b"world!").unwrap();
        assert_eq!(read_to_string(&p).unwrap(), "world!");
    }

    #[test]
    fn json_roundtrip() {
        let d = tmpdir("json");
        let p = d.join("s.json");
        let v = Sample { a: 1, b: "hi".into() };
        write_json(&p, &v).unwrap();
        let back: Sample = read_json(&p).unwrap();
        assert_eq!(v, back);
    }
}
