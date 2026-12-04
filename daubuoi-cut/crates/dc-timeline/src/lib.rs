//! **dc-timeline** — mô hình dữ liệu Timeline và các thao tác thuần (ENGINE_SPEC §2).
//!
//! Crate này chỉ phụ thuộc `dc-foundation`; không chứa UI/IO. Cung cấp `Scene`,
//! `SceneTracks`, `Track`, `Element` (clip) và các hàm biên tập deterministic.

pub mod model;
pub mod ops;

pub use model::*;
