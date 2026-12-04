//! Đặc tả derived assets: thumbnail, filmstrip, proxy (`ENGINE_SPEC §3.3`).
//!
//! Các kiểu ở đây chỉ **mô tả tham số** sinh asset (tất định); việc gọi FFmpeg thật
//! do tầng platform thực hiện (`FfmpegTools::decode_frame_scaled`, `transcode_proxy`).

use dc_foundation::MediaTime;
use serde::{Deserialize, Serialize};

/// Định dạng ảnh thumbnail.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThumbFormat {
    Jpeg,
    Webp,
    Png,
}

/// Đặc tả một thumbnail.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThumbnailSpec {
    pub time: MediaTime,
    pub width: u32,
    pub format: ThumbFormat,
}

impl Default for ThumbnailSpec {
    fn default() -> Self {
        Self {
            time: MediaTime::ZERO,
            width: 256,
            format: ThumbFormat::Jpeg,
        }
    }
}

impl ThumbnailSpec {
    /// Thumbnail poster (frame đầu) mặc định ~256px (`§3.3`).
    pub fn poster() -> Self {
        Self::default()
    }

    /// Thumbnail tại thời điểm `time`, chiều rộng `width`.
    pub fn at(time: MediaTime, width: u32) -> Self {
        Self {
            time,
            width,
            format: ThumbFormat::Jpeg,
        }
    }
}

/// Đặc tả filmstrip (dải thumbnail theo khoảng thời gian).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filmstrip {
    pub thumb_width: u32,
    pub interval_ms: u32,
    pub count: u32,
}

impl Default for Filmstrip {
    fn default() -> Self {
        Self {
            thumb_width: 160,
            interval_ms: 1000,
            count: 10,
        }
    }
}

impl Filmstrip {
    /// Độ dài thời gian mà filmstrip bao phủ.
    pub fn span(&self) -> MediaTime {
        MediaTime::from_millis(self.interval_ms as i64 * self.count as i64)
    }
}

/// Đặc tả proxy (media nhỏ dùng cho preview).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProxySpec {
    pub width: u32,
    pub crf: u8,
}

impl Default for ProxySpec {
    fn default() -> Self {
        Self { width: 960, crf: 28 }
    }
}

impl ProxySpec {
    /// Proxy được đề xuất khi media vượt ngưỡng chiều rộng.
    pub fn for_source(source_width: u32, threshold: u32) -> Option<Self> {
        if source_width > threshold {
            Some(Self {
                width: threshold,
                crf: 28,
            })
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumbnail_defaults() {
        let t = ThumbnailSpec::poster();
        assert_eq!(t.width, 256);
        assert_eq!(t.time, MediaTime::ZERO);
        assert_eq!(t.format, ThumbFormat::Jpeg);
    }

    #[test]
    fn filmstrip_span() {
        let f = Filmstrip {
            thumb_width: 100,
            interval_ms: 500,
            count: 4,
        };
        assert_eq!(f.span(), MediaTime::from_millis(2000));
    }

    #[test]
    fn proxy_recommended_over_threshold() {
        assert!(ProxySpec::for_source(3840, 1920).is_some());
        assert!(ProxySpec::for_source(1280, 1920).is_none());
        assert_eq!(ProxySpec::for_source(3840, 1920).unwrap().width, 1920);
    }
}
