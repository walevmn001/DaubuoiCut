//! Khởi tạo logging cho engine (một lần cho toàn tiến trình).

use crate::config::{EngineConfig, LogLevelSetting};
use log::LevelFilter;
use std::sync::Once;

static INIT: Once = Once::new();

fn level_filter(level: LogLevelSetting) -> LevelFilter {
    match level {
        LogLevelSetting::Off => LevelFilter::Off,
        LogLevelSetting::Error => LevelFilter::Error,
        LogLevelSetting::Warn => LevelFilter::Warn,
        LogLevelSetting::Info => LevelFilter::Info,
        LogLevelSetting::Debug => LevelFilter::Debug,
        LogLevelSetting::Trace => LevelFilter::Trace,
    }
}

/// Khởi tạo logging theo cấu hình. Gọi nhiều lần an toàn (chỉ thiết lập một lần).
pub fn init(config: &EngineConfig) {
    if !config.logging_enabled {
        return;
    }
    let level = level_filter(config.log_level);
    INIT.call_once(|| {
        let mut builder = env_logger::Builder::new();
        builder.filter_level(level);
        builder.format_timestamp_millis();
        // Nếu người dùng đặt RUST_LOG thì tôn trọng biến môi trường.
        let _ = builder.try_init();
    });
}

/// Ghi log một thông điệp khởi động (không chứa secret).
pub fn log_startup(app: &str, version: &str) {
    log::info!("{app} engine v{version} khởi động");
}
