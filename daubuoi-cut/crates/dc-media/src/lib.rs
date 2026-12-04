//! **dc-media** — Media Engine: pool tài nguyên, định danh content-addressed,
//! probe metadata (FFmpeg), derived assets (thumbnail/filmstrip/waveform/proxy),
//! và cache có quota (`ENGINE_SPEC §3`).
//!
//! Nguyên tắc:
//! - Media pool **content-addressed** theo BLAKE3 (dedupe + relink).
//! - Không sửa file nguồn; media thiếu ⇒ asset `Offline`, timeline vẫn mở.
//! - Mọi derived asset sinh **tất định** từ (nguồn + tham số).

pub mod asset;
pub mod cache;
pub mod derived;
pub mod probe;
pub mod waveform;

pub use asset::{
    DerivedAssets, MediaAsset, MediaKind, MediaPool, MediaSource, MediaState,
};
pub use cache::LruCache;
pub use derived::{Filmstrip, ProxySpec, ThumbFormat, ThumbnailSpec};
pub use probe::{classify_kind, media_info_from_probe, probe_file, MediaInfo};
pub use waveform::WaveformData;
