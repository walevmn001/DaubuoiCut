//! Media pool & định danh content-addressed (`ENGINE_SPEC §3.1`).

use crate::probe::{media_info_from_probe, MediaInfo};
use dc_foundation::{DcError, MediaId, Result};
use dc_platform::FfmpegTools;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Loại media.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Video,
    Audio,
    Image,
    Text,
    Graphic,
}

impl MediaKind {
    /// Suy loại từ metadata đã probe.
    pub fn from_info(info: &MediaInfo) -> Self {
        if info.video.is_some() {
            MediaKind::Video
        } else if info.audio.is_some() {
            MediaKind::Audio
        } else {
            MediaKind::Graphic
        }
    }
}

/// Trạng thái asset trong pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaState {
    Ready,
    Probing,
    Offline,
    Error,
}

/// Nguồn vật lý của asset (định danh để relink & dedupe).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MediaSource {
    /// Đường dẫn (tuyệt đối cho working project).
    pub uri: String,
    /// BLAKE3 hex của nội dung — khóa dedupe/relink.
    pub content_hash: String,
    pub size: u64,
    pub mtime_ms: i64,
}

/// Tập derived asset đã sinh (đường dẫn tương đối trong `<proj>.dbcutwork/cache`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DerivedAssets {
    #[serde(default)]
    pub thumbnail: Option<String>,
    #[serde(default)]
    pub filmstrip: Option<String>,
    #[serde(default)]
    pub waveform: Option<String>,
    #[serde(default)]
    pub proxy: Option<String>,
    #[serde(default)]
    pub pcm: Option<String>,
}

/// Một tài nguyên trong media pool.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MediaAsset {
    pub id: MediaId,
    pub kind: MediaKind,
    pub source: MediaSource,
    #[serde(default)]
    pub probe: Option<MediaInfo>,
    #[serde(default)]
    pub derived: DerivedAssets,
    pub state: MediaState,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub notes: String,
}

impl MediaAsset {
    /// Tạo asset mới (state `Ready`) từ nguồn đã probe.
    pub fn new(kind: MediaKind, source: MediaSource, probe: Option<MediaInfo>) -> Self {
        let state = if probe.is_some() {
            MediaState::Ready
        } else {
            MediaState::Error
        };
        Self {
            id: MediaId::new(),
            kind,
            source,
            probe,
            derived: DerivedAssets::default(),
            state,
            tags: Vec::new(),
            notes: String::new(),
        }
    }
}

/// Media pool: danh sách asset, bất biến về mặt định danh hash (một hash ⇒ một asset).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MediaPool {
    assets: Vec<MediaAsset>,
}

impl MediaPool {
    pub fn new() -> Self {
        Self { assets: Vec::new() }
    }

    pub fn assets(&self) -> &[MediaAsset] {
        &self.assets
    }

    pub fn len(&self) -> usize {
        self.assets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.assets.is_empty()
    }

    pub fn find(&self, id: MediaId) -> Option<&MediaAsset> {
        self.assets.iter().find(|a| a.id == id)
    }

    pub fn find_mut(&mut self, id: MediaId) -> Option<&mut MediaAsset> {
        self.assets.iter_mut().find(|a| a.id == id)
    }

    /// Tìm asset theo content hash (dedupe).
    pub fn find_by_hash(&self, hash: &str) -> Option<&MediaAsset> {
        self.assets.iter().find(|a| a.source.content_hash == hash)
    }

    /// Thêm asset; trả `false` nếu đã tồn tại asset cùng hash (không thêm trùng).
    pub fn insert(&mut self, asset: MediaAsset) -> bool {
        if self.find_by_hash(&asset.source.content_hash).is_some() {
            return false;
        }
        self.assets.push(asset);
        true
    }

    /// Thêm hoặc tái dùng theo hash ⇒ trả `(id, is_new)`.
    pub fn add_or_dedupe(&mut self, asset: MediaAsset) -> (MediaId, bool) {
        if let Some(existing) = self.find_by_hash(&asset.source.content_hash) {
            return (existing.id, false);
        }
        let id = asset.id;
        self.assets.push(asset);
        (id, true)
    }

    /// Nhập media từ đường dẫn: hash → dedupe → probe → thêm.
    ///
    /// `is_new=false` khi file trùng hash với asset đã có.
    pub fn import_path(&mut self, tools: &FfmpegTools, path: &Path) -> Result<(MediaId, bool)> {
        let hash = dc_platform::hash::hash_file(path)?;
        if let Some(existing) = self.find_by_hash(&hash) {
            return Ok((existing.id, false));
        }
        let stat = dc_platform::fs::stat(path)?;
        let info = tools.probe(path).ok().map(|p| media_info_from_probe(&p));
        let kind = info
            .as_ref()
            .map(MediaKind::from_info)
            .unwrap_or(MediaKind::Graphic);
        let source = MediaSource {
            uri: path.display().to_string(),
            content_hash: hash,
            size: stat.size,
            mtime_ms: stat.mtime_ms,
        };
        let asset = MediaAsset::new(kind, source, info);
        let id = asset.id;
        self.assets.push(asset);
        Ok((id, true))
    }

    /// Relink asset sang đường dẫn mới (cập nhật uri/size/mtime; giữ hash làm bằng chứng).
    ///
    /// Trả lỗi nếu hash nội dung tại đường dẫn mới khác hash gốc (tránh relink sai file).
    pub fn relink(&mut self, id: MediaId, new_path: &Path) -> Result<()> {
        let expected = self
            .find(id)
            .ok_or_else(|| DcError::NotFound(format!("không thấy media {id}")))?
            .source
            .content_hash
            .clone();
        let actual = dc_platform::hash::hash_file(new_path)?;
        if actual != expected {
            return Err(DcError::Media(format!(
                "relink thất bại: hash không khớp cho {id}"
            )));
        }
        let stat = dc_platform::fs::stat(new_path)?;
        let asset = self.find_mut(id).unwrap();
        asset.source.uri = new_path.display().to_string();
        asset.source.size = stat.size;
        asset.source.mtime_ms = stat.mtime_ms;
        asset.state = MediaState::Ready;
        Ok(())
    }

    /// Đặt trạng thái asset (ví dụ đánh dấu `Offline` khi thiếu file).
    pub fn set_state(&mut self, id: MediaId, state: MediaState) -> Result<()> {
        let asset = self
            .find_mut(id)
            .ok_or_else(|| DcError::NotFound(format!("không thấy media {id}")))?;
        asset.state = state;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(hash: &str, uri: &str) -> MediaSource {
        MediaSource {
            uri: uri.into(),
            content_hash: hash.into(),
            size: 100,
            mtime_ms: 1,
        }
    }

    fn asset(hash: &str) -> MediaAsset {
        MediaAsset::new(MediaKind::Video, source(hash, "/a.mp4"), None)
    }

    #[test]
    fn insert_dedupes_by_hash() {
        let mut pool = MediaPool::new();
        assert!(pool.insert(asset("h1")));
        assert!(!pool.insert(asset("h1"))); // trùng hash
        assert_eq!(pool.len(), 1);
        assert!(pool.insert(asset("h2")));
        assert_eq!(pool.len(), 2);
    }

    #[test]
    fn add_or_dedupe_returns_existing_id() {
        let mut pool = MediaPool::new();
        let a = asset("h1");
        let original_id = a.id;
        let (id, is_new) = pool.add_or_dedupe(a);
        assert!(is_new);
        assert_eq!(id, original_id);
        let (id2, is_new2) = pool.add_or_dedupe(asset("h1"));
        assert!(!is_new2);
        assert_eq!(id2, original_id);
    }

    #[test]
    fn find_by_hash_and_state() {
        let mut pool = MediaPool::new();
        let a = asset("h1");
        let id = a.id;
        pool.insert(a);
        assert!(pool.find_by_hash("h1").is_some());
        assert!(pool.find_by_hash("nope").is_none());
        pool.set_state(id, MediaState::Offline).unwrap();
        assert_eq!(pool.find(id).unwrap().state, MediaState::Offline);
    }

    #[test]
    fn pool_serde_roundtrip() {
        let mut pool = MediaPool::new();
        pool.insert(asset("h1"));
        let js = serde_json::to_string(&pool).unwrap();
        let back: MediaPool = serde_json::from_str(&js).unwrap();
        assert_eq!(pool, back);
    }

    #[test]
    fn from_info_kind() {
        use crate::probe::{AudioInfo, MediaInfo, VideoInfo};
        use dc_foundation::MediaTime;
        let v = MediaInfo {
            format_name: "mp4".into(),
            duration: MediaTime::ZERO,
            size_bytes: 0,
            bit_rate: 0,
            video: Some(VideoInfo {
                codec: "h264".into(),
                width: 1,
                height: 1,
                frame_rate: None,
                decodable: true,
            }),
            audio: None,
            can_decode: true,
        };
        assert_eq!(MediaKind::from_info(&v), MediaKind::Video);
        assert_eq!(
            MediaKind::from_info(&MediaInfo {
                video: None,
                audio: Some(AudioInfo {
                    codec: "aac".into(),
                    sample_rate: 48000,
                    channels: 2,
                    decodable: true,
                }),
                ..v
            }),
            MediaKind::Audio
        );
    }
}
