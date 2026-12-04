//! Tích hợp FFmpeg qua **tiến trình CLI** (ffmpeg/ffprobe).
//!
//! Giai đoạn Foundation dùng CLI để **kiểm chứng khả năng** (metadata, codec, decode)
//! mà không cần header dev (`libav*-dev`) — đồng thời đúng chiến lược license
//! "không liên kết tĩnh vào GPL" (`PRODUCT_SPEC §5`). Việc bọc libav* native thật sẽ
//! đặt sau trait ở giai đoạn Media Engine.

use crate::config::EngineConfig;
use dc_foundation::{DcError, FrameRate, MediaTime, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Loại stream trong container.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StreamKind {
    Video,
    Audio,
    Subtitle,
    Data,
    Other,
}

/// Thông tin một stream (từ ffprobe).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StreamInfo {
    pub index: u32,
    pub kind: StreamKind,
    pub codec: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub frame_rate: Option<FrameRate>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u32>,
    pub duration: Option<MediaTime>,
    pub time_base: Option<String>,
    /// Có thể giải mã không (dựa trên codec_name hiện diện trong ffprobe build).
    pub decodable: bool,
}

/// Kết quả probe media.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MediaProbe {
    pub path: String,
    pub format_name: String,
    pub duration: Option<MediaTime>,
    pub size_bytes: Option<u64>,
    pub bit_rate: Option<u64>,
    pub streams: Vec<StreamInfo>,
}

impl MediaProbe {
    pub fn primary_video(&self) -> Option<&StreamInfo> {
        self.streams.iter().find(|s| s.kind == StreamKind::Video)
    }
    pub fn primary_audio(&self) -> Option<&StreamInfo> {
        self.streams.iter().find(|s| s.kind == StreamKind::Audio)
    }
}

/// Bọc công cụ ffmpeg/ffprobe.
#[derive(Clone, Debug)]
pub struct FfmpegTools {
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
}

impl FfmpegTools {
    /// Dò công cụ theo cấu hình.
    pub fn detect(config: &EngineConfig) -> Self {
        FfmpegTools {
            ffmpeg: PathBuf::from(&config.ffmpeg_path),
            ffprobe: PathBuf::from(&config.ffprobe_path),
        }
    }

    /// Kiểm tra ffprobe có chạy được không.
    pub fn available(&self) -> bool {
        Command::new(&self.ffprobe)
            .arg("-version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    /// Chuỗi phiên bản (dòng đầu của `-version`).
    pub fn version(&self) -> Result<String> {
        let out = Command::new(&self.ffprobe)
            .arg("-version")
            .output()
            .map_err(|e| DcError::Platform(format!("không chạy được ffprobe: {e}")))?;
        let s = String::from_utf8_lossy(&out.stdout);
        Ok(s.lines().next().unwrap_or("").to_string())
    }

    /// Probe media bằng ffprobe (JSON).
    pub fn probe(&self, path: &Path) -> Result<MediaProbe> {
        let out = Command::new(&self.ffprobe)
            .args([
                "-v",
                "quiet",
                "-print_format",
                "json",
                "-show_format",
                "-show_streams",
            ])
            .arg(path)
            .output()
            .map_err(|e| DcError::Platform(format!("ffprobe lỗi: {e}")))?;
        if !out.status.success() {
            return Err(DcError::Media(format!(
                "ffprobe thất bại cho {}: {}",
                path.display(),
                String::from_utf8_lossy(&out.stderr)
            )));
        }
        let json: serde_json::Value = serde_json::from_slice(&out.stdout)?;
        Ok(parse_probe_json(path, &json))
    }

    /// Giải mã 1 frame tại thời điểm `at` ra ảnh `out` (kiểm chứng decode).
    pub fn decode_frame(&self, media: &Path, at: MediaTime, out: &Path) -> Result<()> {
        let status = Command::new(&self.ffmpeg)
            .arg("-y")
            .arg("-ss")
            .arg(format!("{:.6}", at.as_seconds_f64()))
            .arg("-i")
            .arg(media)
            .args(["-frames:v", "1"])
            .arg(out)
            .status()
            .map_err(|e| DcError::Platform(format!("ffmpeg decode lỗi: {e}")))?;
        if !status.success() {
            return Err(DcError::Media("ffmpeg decode frame thất bại".into()));
        }
        Ok(())
    }

    /// Giải mã 1 frame tại `at` rồi scale về `width` px (giữ tỉ lệ), ghi ra ảnh `out`.
    pub fn decode_frame_scaled(&self, media: &Path, at: MediaTime, width: u32, out: &Path) -> Result<()> {
        let status = Command::new(&self.ffmpeg)
            .arg("-y")
            .arg("-ss")
            .arg(format!("{:.6}", at.as_seconds_f64()))
            .arg("-i")
            .arg(media)
            .args(["-frames:v", "1"])
            .arg("-vf")
            .arg(format!("scale={width}:-2"))
            .arg(out)
            .status()
            .map_err(|e| DcError::Platform(format!("ffmpeg decode_scaled lỗi: {e}")))?;
        if !status.success() {
            return Err(DcError::Media("ffmpeg decode frame (scaled) thất bại".into()));
        }
        Ok(())
    }

    /// Transcode tạo proxy (H.264 nhỏ, không audio) ghi ra `out` (mp4).
    pub fn transcode_proxy(&self, media: &Path, width: u32, out: &Path) -> Result<()> {
        let status = Command::new(&self.ffmpeg)
            .arg("-y")
            .arg("-i")
            .arg(media)
            .args(["-vf"])
            .arg(format!("scale={width}:-2"))
            .args([
                "-c:v", "libx264", "-preset", "veryfast", "-crf", "28", "-an", "-movflags",
                "+faststart",
            ])
            .arg(out)
            .status()
            .map_err(|e| DcError::Platform(format!("ffmpeg transcode_proxy lỗi: {e}")))?;
        if !status.success() {
            return Err(DcError::Media("ffmpeg tạo proxy thất bại".into()));
        }
        Ok(())
    }

    /// Giải mã audio ra PCM f32 little-endian, mono, ở `sample_rate`.
    /// Trả về số mẫu đã ghi (ước lượng qua kích thước file).
    pub fn decode_audio_pcm(&self, media: &Path, sample_rate: u32, out: &Path) -> Result<u64> {
        let status = Command::new(&self.ffmpeg)
            .arg("-y")
            .arg("-i")
            .arg(media)
            .args(["-vn", "-ac", "1", "-ar"])
            .arg(sample_rate.to_string())
            .args(["-f", "f32le"])
            .arg(out)
            .status()
            .map_err(|e| DcError::Platform(format!("ffmpeg audio decode lỗi: {e}")))?;
        if !status.success() {
            return Err(DcError::Media("ffmpeg decode audio thất bại".into()));
        }
        let len = std::fs::metadata(out)?.len();
        Ok(len / 4)
    }
}

fn parse_frame_rate(s: &str) -> Option<FrameRate> {
    let (n, d) = s.split_once('/')?;
    let num: u32 = n.parse().ok()?;
    let den: u32 = d.parse().ok()?;
    FrameRate::new(num, den).ok()
}

fn parse_kind(t: &str) -> StreamKind {
    match t {
        "video" => StreamKind::Video,
        "audio" => StreamKind::Audio,
        "subtitle" => StreamKind::Subtitle,
        "data" => StreamKind::Data,
        _ => StreamKind::Other,
    }
}

/// Codec có sẵn trong ffprobe/ffmpeg build (dựa trên danh sách codec phổ biến).
/// Ghi chú: kiểm tra đầy đủ "decodable" cần `ffmpeg -decoders`; ở đây xấp xỉ.
fn codec_likely_decodable(codec: &str) -> bool {
    const KNOWN: &[&str] = &[
        "h264", "hevc", "vp8", "vp9", "av1", "mpeg4", "prores", "dnxhd", "mpeg2video",
        "aac", "mp3", "opus", "vorbis", "flac", "pcm_s16le", "pcm_s24le", "ac3", "eac3",
        "png", "mjpeg", "webp",
    ];
    KNOWN.contains(&codec)
}

fn parse_probe_json(path: &Path, json: &serde_json::Value) -> MediaProbe {
    let format = json.get("format");
    let format_name = format
        .and_then(|f| f.get("format_name"))
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();
    let duration = format
        .and_then(|f| f.get("duration"))
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<f64>().ok())
        .map(MediaTime::from_seconds_f64);
    let size_bytes = format
        .and_then(|f| f.get("size"))
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<u64>().ok());
    let bit_rate = format
        .and_then(|f| f.get("bit_rate"))
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<u64>().ok());

    let mut streams = Vec::new();
    if let Some(arr) = json.get("streams").and_then(|v| v.as_array()) {
        for s in arr {
            let codec = s
                .get("codec_name")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();
            let kind = parse_kind(
                s.get("codec_type").and_then(|v| v.as_str()).unwrap_or("other"),
            );
            let frame_rate = s
                .get("avg_frame_rate")
                .and_then(|v| v.as_str())
                .and_then(parse_frame_rate)
                .or_else(|| {
                    s.get("r_frame_rate")
                        .and_then(|v| v.as_str())
                        .and_then(parse_frame_rate)
                });
            streams.push(StreamInfo {
                index: s.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                kind,
                decodable: codec_likely_decodable(&codec),
                codec,
                width: s.get("width").and_then(|v| v.as_u64()).map(|v| v as u32),
                height: s.get("height").and_then(|v| v.as_u64()).map(|v| v as u32),
                frame_rate,
                sample_rate: s
                    .get("sample_rate")
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.parse::<u32>().ok()),
                channels: s.get("channels").and_then(|v| v.as_u64()).map(|v| v as u32),
                duration: s
                    .get("duration")
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.parse::<f64>().ok())
                    .map(MediaTime::from_seconds_f64),
                time_base: s
                    .get("time_base")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
            });
        }
    }

    MediaProbe {
        path: path.display().to_string(),
        format_name,
        duration,
        size_bytes,
        bit_rate,
        streams,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_rate() {
        assert_eq!(parse_frame_rate("30000/1001"), Some(FrameRate::FPS_29_97));
        assert_eq!(parse_frame_rate("30/1"), Some(FrameRate::FPS_30));
        assert_eq!(parse_frame_rate("bogus"), None);
    }

    #[test]
    fn parse_kind_maps() {
        assert_eq!(parse_kind("video"), StreamKind::Video);
        assert_eq!(parse_kind("audio"), StreamKind::Audio);
        assert_eq!(parse_kind("xyz"), StreamKind::Other);
    }

    #[test]
    fn parse_minimal_probe_json() {
        let json: serde_json::Value = serde_json::json!({
            "format": {"format_name": "mov,mp4", "duration": "2.000000", "size": "1024", "bit_rate": "4096"},
            "streams": [
                {"index": 0, "codec_type": "video", "codec_name": "h264", "width": 640, "height": 360, "avg_frame_rate": "30/1"},
                {"index": 1, "codec_type": "audio", "codec_name": "aac", "sample_rate": "48000", "channels": 2}
            ]
        });
        let p = parse_probe_json(Path::new("x.mp4"), &json);
        assert_eq!(p.duration, Some(MediaTime::from_seconds_i64(2)));
        assert_eq!(p.primary_video().unwrap().width, Some(640));
        assert_eq!(p.primary_video().unwrap().frame_rate, Some(FrameRate::FPS_30));
        assert_eq!(p.primary_audio().unwrap().sample_rate, Some(48000));
        assert!(p.primary_video().unwrap().decodable);
    }
}
