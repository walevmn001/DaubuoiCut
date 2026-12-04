//! Cấu hình engine (có thể lưu/đọc JSON).

use dc_foundation::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::fs;

/// Mức log cấu hình được.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevelSetting {
    Off,
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl LogLevelSetting {
    pub fn as_str(self) -> &'static str {
        match self {
            LogLevelSetting::Off => "off",
            LogLevelSetting::Error => "error",
            LogLevelSetting::Warn => "warn",
            LogLevelSetting::Info => "info",
            LogLevelSetting::Debug => "debug",
            LogLevelSetting::Trace => "trace",
        }
    }
}

/// Cấu hình engine (giá trị mặc định kế thừa `ENGINE_SPEC §1.4`, `PRODUCT_SPEC §3`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EngineConfig {
    /// Bật/tắt logging.
    pub logging_enabled: bool,
    /// Mức log.
    pub log_level: LogLevelSetting,
    /// Debounce autosave (ms) — mặc định 800 ms như Classic.
    pub autosave_debounce_ms: u64,
    /// Số luồng worker tối đa (0 = tự tính theo số core).
    pub worker_threads: usize,
    /// Quota cache (byte) — 0 = không giới hạn.
    pub cache_quota_bytes: u64,
    /// Đường dẫn ffmpeg (mặc định dò trong PATH).
    pub ffmpeg_path: String,
    /// Đường dẫn ffprobe (mặc định dò trong PATH).
    pub ffprobe_path: String,
}

impl Default for EngineConfig {
    fn default() -> Self {
        EngineConfig {
            logging_enabled: true,
            log_level: LogLevelSetting::Info,
            autosave_debounce_ms: 800,
            worker_threads: 0,
            cache_quota_bytes: 0,
            ffmpeg_path: "ffmpeg".into(),
            ffprobe_path: "ffprobe".into(),
        }
    }
}

impl EngineConfig {
    /// Đọc cấu hình từ file JSON (trả mặc định nếu file không tồn tại).
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        fs::read_json(path)
    }

    /// Ghi cấu hình ra file JSON (nguyên tử).
    pub fn save(&self, path: &Path) -> Result<()> {
        fs::write_json(path, self)
    }

    /// Số luồng worker hiệu dụng (theo số core nếu = 0).
    pub fn effective_worker_threads(&self) -> usize {
        if self.worker_threads == 0 {
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1)
        } else {
            self.worker_threads
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_sane() {
        let c = EngineConfig::default();
        assert_eq!(c.autosave_debounce_ms, 800);
        assert_eq!(c.log_level, LogLevelSetting::Info);
        assert!(c.effective_worker_threads() >= 1);
    }

    #[test]
    fn json_roundtrip() {
        let c = EngineConfig::default();
        let s = serde_json::to_string(&c).unwrap();
        let back: EngineConfig = serde_json::from_str(&s).unwrap();
        assert_eq!(c, back);
    }
}
