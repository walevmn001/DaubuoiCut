//! `dc-core-api` — ranh giới API công khai giữa **UI** và **Engine**.
//!
//! Chỉ chứa DTO thuần (serde): request/response/event. UI gọi qua các kiểu này;
//! engine không rò rỉ kiểu nội bộ ra ngoài (`ENGINE_SPEC §0.3, §10.3`).
//!
//! Nguyên tắc: versioned (`ENGINE_API_VERSION`), không blocking, mutation qua
//! command, thay đổi trạng thái được phát qua [`EngineEvent`].

use dc_foundation::{FrameRate, JobId, MediaId, MediaTime, ProjectId};
use serde::{Deserialize, Serialize};

/// Phiên bản API của engine. Thay đổi phá vỡ tương thích ⇒ tăng số này.
pub const ENGINE_API_VERSION: u32 = 1;

/// Định danh yêu cầu (do UI sinh) để ghép request ↔ response bất đồng bộ.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct RequestId(pub u64);

/// Các yêu cầu UI gửi tới engine.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EngineRequest {
    /// Kiểm tra kết nối.
    Ping,
    /// Mở project từ đường dẫn (thư mục `.dbcutwork` hoặc bundle `.dbcut`).
    OpenProject { path: String },
    /// Đóng project hiện tại.
    CloseProject,
    /// Lưu project hiện tại.
    SaveProject,
    /// Lưu thành đường dẫn mới.
    SaveProjectAs { path: String },
    /// Nhập media (danh sách đường dẫn).
    ImportMedia { paths: Vec<String> },
    /// Truy vấn snapshot timeline hiện tại.
    QueryTimeline,
    /// Lấy frame preview tại thời điểm `time`.
    GetPreviewFrame { time: MediaTime },
    /// Bắt đầu job export.
    StartExport { settings: ExportSettings },
    /// Huỷ một job đang chạy.
    CancelJob { job: JobId },
    /// Yêu cầu engine dừng.
    Shutdown,
}

/// Phong bì request kèm id.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EngineRequestEnvelope {
    pub request_id: RequestId,
    pub request: EngineRequest,
}

/// Kết quả engine trả cho một request (đồng bộ, ngắn).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum EngineResponse {
    Ok,
    Pong {
        api_version: u32,
    },
    ProjectOpened {
        project_id: ProjectId,
        name: String,
        fps: FrameRate,
    },
    MediaImported {
        media_id: MediaId,
    },
    /// Job dài đã được nhận; tiến trình phát qua `EngineEvent`.
    JobAccepted {
        job: JobId,
    },
    Error {
        code: String,
        message: String,
    },
}

/// Phong bì response.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EngineResponseEnvelope {
    pub request_id: RequestId,
    pub response: EngineResponse,
}

/// Command mutation (đi qua history để hỗ trợ undo/redo).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommandMessage {
    pub id: String,
    pub name: String,
    pub payload: serde_json::Value,
}

/// Sự kiện engine đẩy bất đồng bộ về UI.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum EngineEvent {
    ProjectOpened { project_id: ProjectId, name: String },
    ProjectClosed,
    TimelineChanged { project_id: ProjectId },
    MediaImported { media_id: MediaId },
    JobProgress { job: JobId, percent: f32, message: Option<String> },
    JobFinished { job: JobId, success: bool, output: Option<String> },
    PreviewFrameReady { time: MediaTime, texture_handle: u64 },
    Log { level: LogLevel, message: String },
    Error { message: String },
}

/// Mức log phát qua event stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

/// Định dạng container xuất.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Container {
    Mp4,
    Webm,
}

/// Codec video đích.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VideoCodec {
    H264,
    H265,
    Vp9,
    Av1,
}

/// Codec audio đích.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioCodec {
    Aac,
    Opus,
}

/// Cấu hình export (preset). Kế thừa `ENGINE_SPEC §7.3`, `PRODUCT_SPEC §2 (F12)`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExportSettings {
    pub container: Container,
    pub video_codec: VideoCodec,
    pub audio_codec: AudioCodec,
    pub width: u32,
    pub height: u32,
    pub fps: FrameRate,
    /// Bitrate video (bit/s) — 0 = dùng CRF.
    pub video_bitrate: u64,
    /// CRF cho encoder hỗ trợ (0 = tắt).
    pub crf: u8,
    /// Bitrate audio (bit/s).
    pub audio_bitrate: u64,
    pub output_path: String,
}

/// Trait ranh giới: engine xử lý request (triển khai ở `dc-session`/`dc-bridge`).
pub trait EngineBoundary {
    fn handle(&mut self, request: EngineRequestEnvelope) -> EngineResponseEnvelope;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_roundtrip_json() {
        let env = EngineRequestEnvelope {
            request_id: RequestId(7),
            request: EngineRequest::GetPreviewFrame {
                time: MediaTime::from_ticks(120_000),
            },
        };
        let s = serde_json::to_string(&env).unwrap();
        let back: EngineRequestEnvelope = serde_json::from_str(&s).unwrap();
        assert_eq!(env, back);
        assert!(s.contains("\"type\":\"get_preview_frame\""));
    }

    #[test]
    fn event_roundtrip_json() {
        let ev = EngineEvent::JobProgress {
            job: JobId::new(),
            percent: 42.5,
            message: Some("encoding".into()),
        };
        let s = serde_json::to_string(&ev).unwrap();
        let back: EngineEvent = serde_json::from_str(&s).unwrap();
        assert_eq!(ev, back);
    }

    #[test]
    fn export_settings_roundtrip() {
        let s = ExportSettings {
            container: Container::Mp4,
            video_codec: VideoCodec::H264,
            audio_codec: AudioCodec::Aac,
            width: 1920,
            height: 1080,
            fps: FrameRate::FPS_30,
            video_bitrate: 8_000_000,
            crf: 23,
            audio_bitrate: 192_000,
            output_path: "out.mp4".into(),
        };
        let json = serde_json::to_string(&s).unwrap();
        let back: ExportSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(s, back);
    }

    #[test]
    fn api_version_is_positive() {
        assert!(ENGINE_API_VERSION >= 1);
    }
}
