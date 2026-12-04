//! `dc-foundation` — lớp nền tảng dùng chung cho toàn bộ engine DaubuoiCut.
//!
//! Chứa các kiểu dữ liệu bất biến, không phụ thuộc engine nào:
//! - [`time`]: timebase `MediaTime` (tick nguyên) + `FrameRate` hữu tỉ.
//! - [`id`]: các định danh UUIDv7 có kiểu (type-safe ids).
//! - [`error`]: `DcError`/`Result`.
//! - [`math`]: tiện ích toán tất định.
//!
//! Nguyên tắc: tất định (deterministic), không I/O, không phụ thuộc UI.

pub mod error;
pub mod id;
pub mod math;
pub mod time;

pub use error::{DcError, Result};
pub use id::{Id, MediaId, ProjectId, SceneId, TrackId, ElementId, JobId, EffectId};
pub use time::{FrameRate, MediaTime, TICKS_PER_SECOND};
