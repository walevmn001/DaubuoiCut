//! Probe / metadata media qua FFmpeg (chuẩn hoá về `MediaInfo`) — `ENGINE_SPEC §3.2`.
//!
//! Dùng [`dc_platform::FfmpegTools`] (CLI) để trích metadata, sau đó chuẩn hoá
//! về kiểu nội bộ (`FrameRate` hữu tỉ + `MediaTime`).

use crate::asset::MediaKind;
use dc_foundation::{FrameRate, MediaTime, Result};
use dc_platform::{FfmpegTools, MediaProbe, StreamKind};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Thông tin stream video đã chuẩn hoá.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VideoInfo {
    pub codec: String,
    pub width: u32,
    pub height: u32,
    pub frame_rate: Option<FrameRate>,
    pub decodable: bool,
}

/// Thông tin stream audio đã chuẩn hoá.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AudioInfo {
    pub codec: String,
    pub sample_rate: u32,
    pub channels: u32,
    pub decodable: bool,
}

/// Metadata media đã chuẩn hoá (kết quả probe).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MediaInfo {
    pub format_name: String,
    pub duration: MediaTime,
    pub size_bytes: u64,
    pub bit_rate: u64,
    pub video: Option<VideoInfo>,
    pub audio: Option<AudioInfo>,
    /// `true` nếu mọi stream chính đều giải mã được (cảnh báo sớm, §3.2).
    pub can_decode: bool,
}

/// Suy ra [`MediaKind`] từ probe (ưu tiên: video+audio > video > audio).
pub fn classify_kind(probe: &MediaProbe) -> MediaKind {
    let has_video = probe.primary_video().is_some();
    let has_audio = probe.primary_audio().is_some();
    match (has_video, has_audio) {
        (true, _) => MediaKind::Video,
        (false, true) => MediaKind::Audio,
        (false, false) => MediaKind::Graphic,
    }
}

/// Chuẩn hoá `MediaProbe` (thô từ ffprobe) → [`MediaInfo`].
pub fn media_info_from_probe(p: &MediaProbe) -> MediaInfo {
    let video = p.primary_video().map(|s| VideoInfo {
        codec: s.codec.clone(),
        width: s.width.unwrap_or(0),
        height: s.height.unwrap_or(0),
        frame_rate: s.frame_rate,
        decodable: s.decodable,
    });
    let audio = p.primary_audio().map(|s| AudioInfo {
        codec: s.codec.clone(),
        sample_rate: s.sample_rate.unwrap_or(0),
        channels: s.channels.unwrap_or(0),
        decodable: s.decodable,
    });
    let can_decode = p
        .streams
        .iter()
        .filter(|s| matches!(s.kind, StreamKind::Video | StreamKind::Audio))
        .all(|s| s.decodable);
    MediaInfo {
        format_name: p.format_name.clone(),
        duration: p.duration.unwrap_or(MediaTime::ZERO),
        size_bytes: p.size_bytes.unwrap_or(0),
        bit_rate: p.bit_rate.unwrap_or(0),
        video,
        audio,
        can_decode,
    }
}

/// Probe một file media qua FFmpeg → [`MediaInfo`].
pub fn probe_file(tools: &FfmpegTools, path: &Path) -> Result<MediaInfo> {
    let raw = tools.probe(path)?;
    Ok(media_info_from_probe(&raw))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe_with(video: bool, audio: bool) -> MediaProbe {
        use dc_platform::StreamInfo;
        let mut streams = Vec::new();
        if video {
            streams.push(StreamInfo {
                index: 0,
                kind: StreamKind::Video,
                codec: "h264".into(),
                width: Some(1920),
                height: Some(1080),
                frame_rate: Some(FrameRate::FPS_30),
                sample_rate: None,
                channels: None,
                duration: Some(MediaTime::from_seconds_i64(5)),
                time_base: Some("1/90000".into()),
                decodable: true,
            });
        }
        if audio {
            streams.push(StreamInfo {
                index: 1,
                kind: StreamKind::Audio,
                codec: "aac".into(),
                width: None,
                height: None,
                frame_rate: None,
                sample_rate: Some(48000),
                channels: Some(2),
                duration: Some(MediaTime::from_seconds_i64(5)),
                time_base: Some("1/48000".into()),
                decodable: true,
            });
        }
        MediaProbe {
            path: "x.mp4".into(),
            format_name: "mov,mp4".into(),
            duration: Some(MediaTime::from_seconds_i64(5)),
            size_bytes: Some(1234),
            bit_rate: Some(4096),
            streams,
        }
    }

    #[test]
    fn classify_kind_priorities() {
        assert_eq!(classify_kind(&probe_with(true, true)), MediaKind::Video);
        assert_eq!(classify_kind(&probe_with(true, false)), MediaKind::Video);
        assert_eq!(classify_kind(&probe_with(false, true)), MediaKind::Audio);
        assert_eq!(classify_kind(&probe_with(false, false)), MediaKind::Graphic);
    }

    #[test]
    fn normalize_info_fields() {
        let info = media_info_from_probe(&probe_with(true, true));
        assert_eq!(info.video.as_ref().unwrap().width, 1920);
        assert_eq!(info.video.as_ref().unwrap().frame_rate, Some(FrameRate::FPS_30));
        assert_eq!(info.audio.as_ref().unwrap().sample_rate, 48000);
        assert!(info.can_decode);
        assert_eq!(info.duration, MediaTime::from_seconds_i64(5));
    }

    #[test]
    fn can_decode_false_when_stream_undecodable() {
        let mut p = probe_with(true, false);
        p.streams[0].decodable = false;
        assert!(!media_info_from_probe(&p).can_decode);
    }
}
