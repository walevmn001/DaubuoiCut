//! `dc-platform` — lớp nền tảng: I/O, cấu hình, logging, binding công cụ ngoài.
//!
//! Đây là nơi **duy nhất** chứa side-effect hệ điều hành (file/process/GPU/FFmpeg),
//! theo `ENGINE_SPEC §0.3` (side-effect tập trung). Ở giai đoạn Foundation, lớp này
//! cung cấp: config, logging, ghi file nguyên tử và probe FFmpeg qua CLI.
//!
//! Ghi chú license: hệ thống dùng FFmpeg **qua tiến trình CLI** (không liên kết tĩnh),
//! phù hợp với chiến lược LGPL dynamic-link ở `PRODUCT_SPEC §5` (D-008).

pub mod config;
pub mod ffmpeg;
pub mod fs;
pub mod hash;
pub mod logging;

pub use config::EngineConfig;
pub use ffmpeg::{FfmpegTools, MediaProbe, StreamInfo, StreamKind};
