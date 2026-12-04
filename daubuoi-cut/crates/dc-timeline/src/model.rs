//! Mô hình dữ liệu Timeline (ENGINE_SPEC §2.1).
//!
//! Bất biến (xem `ops`):
//! - `duration >= 0`, `trim.start < trim.end`, `start_time >= 0`.
//! - Element trong một track không chồng lấn (trừ overlay cho phép overlap theo `z_index`).

use dc_foundation::{EffectId, ElementId, MediaId, MediaTime, SceneId, TrackId};
use serde::{Deserialize, Serialize};

/// Bag tham số (thuộc tính/effect) animate được — giá trị JSON tự do.
pub type ParamBag = serde_json::Map<String, serde_json::Value>;

/// Loại track.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrackKind {
    Video,
    Audio,
    Text,
    Graphic,
    Effect,
}

/// Trạng thái/điều khiển của track (state không tham gia render cấu trúc, chỉ ảnh hưởng output).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrackState {
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub solo: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default = "default_height")]
    pub height: f32,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
}

fn default_height() -> f32 {
    64.0
}

impl Default for TrackState {
    fn default() -> Self {
        Self {
            locked: false,
            muted: false,
            solo: false,
            hidden: false,
            height: default_height(),
            name: String::new(),
            color: None,
        }
    }
}

/// Track: chứa danh sách element. `elements` kế thừa khái niệm "moments" của Classic.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub id: TrackId,
    pub kind: TrackKind,
    #[serde(default)]
    pub elements: Vec<Element>,
    #[serde(default)]
    pub state: TrackState,
}

/// Nguồn nội dung của element.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ElementSource {
    /// Tham chiếu asset trong media pool.
    Media { media_id: MediaId },
    /// Văn bản/tiêu đề.
    Text {
        #[serde(default)]
        text: String,
    },
    /// Đồ hoạ (shape, sticker...) — tham số chi tiết để engine effect xử lý sau.
    Graphic {
        #[serde(default)]
        kind: String,
    },
    /// Sinh nội dung bằng effect (generator).
    Effect {
        #[serde(default)]
        name: String,
    },
}

/// Khoảng cắt trong nguồn (in/out).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrimRange {
    pub start: MediaTime,
    pub end: MediaTime,
}

impl TrimRange {
    pub fn new(start: MediaTime, end: MediaTime) -> Self {
        Self { start, end }
    }
    pub fn duration(&self) -> MediaTime {
        self.end - self.start
    }
    pub fn is_valid(&self) -> bool {
        self.start.ticks() < self.end.ticks()
    }
}

/// Cấu hình retime (đổi tốc độ; giữ cao độ cho audio).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RetimeConfig {
    #[serde(default = "default_rate")]
    pub rate: f64,
    #[serde(default)]
    pub maintain_pitch: bool,
}

fn default_rate() -> f64 {
    1.0
}

impl Default for RetimeConfig {
    fn default() -> Self {
        Self {
            rate: 1.0,
            maintain_pitch: false,
        }
    }
}

/// Transform của element (áp lên canvas).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Transform {
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default = "one")]
    pub scale_x: f64,
    #[serde(default = "one")]
    pub scale_y: f64,
    #[serde(default)]
    pub rotation: f64,
    #[serde(default = "one")]
    pub opacity: f64,
    #[serde(default)]
    pub anchor_x: f64,
    #[serde(default)]
    pub anchor_y: f64,
}

fn one() -> f64 {
    1.0
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation: 0.0,
            opacity: 1.0,
            anchor_x: 0.0,
            anchor_y: 0.0,
        }
    }
}

/// Kiểu nội suy keyframe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Interpolation {
    Step,
    Linear,
    Bezier,
}

/// Một keyframe scalar.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Keyframe {
    pub time: MediaTime,
    pub value: f64,
    #[serde(default = "default_interp")]
    pub interpolation: Interpolation,
}

fn default_interp() -> Interpolation {
    Interpolation::Linear
}

/// Kênh animation (scalar) — chi tiết solve ở §6 (phase Animation).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnimationChannel {
    pub id: ElementId,
    pub target: String,
    #[serde(default)]
    pub keyframes: Vec<Keyframe>,
}

/// Một effect áp lên element.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EffectInstance {
    pub id: EffectId,
    pub effect: String,
    #[serde(default)]
    pub params: ParamBag,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

/// Tham chiếu transition ở đầu/cuối element.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransitionRef {
    pub transition: String,
    pub duration: MediaTime,
    #[serde(default)]
    pub params: ParamBag,
}

/// Loại element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ElementKind {
    Media,
    Text,
    Graphic,
    Effect,
}

/// Element = một đoạn trên track ("clip").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Element {
    pub id: ElementId,
    #[serde(default)]
    pub name: String,
    pub kind: ElementKind,
    pub start_time: MediaTime,
    pub duration: MediaTime,
    pub source: ElementSource,
    pub trim: TrimRange,
    #[serde(default)]
    pub retime: RetimeConfig,
    #[serde(default)]
    pub transform: Transform,
    #[serde(default)]
    pub params: ParamBag,
    #[serde(default)]
    pub animations: Vec<AnimationChannel>,
    #[serde(default)]
    pub effects: Vec<EffectInstance>,
    #[serde(default)]
    pub transitions_in: Option<TransitionRef>,
    #[serde(default)]
    pub transitions_out: Option<TransitionRef>,
    #[serde(default)]
    pub z_index: i32,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Element {
    /// Thời điểm kết thúc trên timeline.
    pub fn end_time(&self) -> MediaTime {
        self.start_time + self.duration
    }
}

/// Canvas (kích thước khung hình).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanvasSize {
    pub width: u32,
    pub height: u32,
}

/// Cấu hình riêng của scene (override project nếu có).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct SceneSettings {
    #[serde(default)]
    pub fps: Option<dc_foundation::FrameRate>,
    #[serde(default)]
    pub canvas: Option<CanvasSize>,
    #[serde(default)]
    pub background: Option<String>,
}

/// Ba nhóm track của một scene.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct SceneTracks {
    #[serde(default)]
    pub main: Vec<Track>,
    #[serde(default)]
    pub overlay: Vec<Track>,
    #[serde(default)]
    pub audio: Vec<Track>,
}

impl SceneTracks {
    pub fn is_empty(&self) -> bool {
        self.main.is_empty() && self.overlay.is_empty() && self.audio.is_empty()
    }
    /// Duyệt mọi track (main, overlay, audio) theo thứ tự.
    pub fn all_tracks(&self) -> impl Iterator<Item = &Track> {
        self.main.iter().chain(self.overlay.iter()).chain(self.audio.iter())
    }
    /// Duyệt mọi track có thể sửa (main, overlay, audio).
    pub fn all_tracks_mut(&mut self) -> impl Iterator<Item = &mut Track> {
        self.main
            .iter_mut()
            .chain(self.overlay.iter_mut())
            .chain(self.audio.iter_mut())
    }
    /// Tìm track theo id (bất kỳ nhóm nào).
    pub fn find_track(&self, id: TrackId) -> Option<&Track> {
        self.all_tracks().find(|t| t.id == id)
    }
    /// Tìm track có thể sửa theo id.
    pub fn find_track_mut(&mut self, id: TrackId) -> Option<&mut Track> {
        self.all_tracks_mut().find(|t| t.id == id)
    }
    /// Thêm một track vào đúng nhóm theo `kind`.
    pub fn push_track(&mut self, track: Track) {
        match track.kind {
            TrackKind::Audio => self.audio.push(track),
            TrackKind::Video | TrackKind::Text | TrackKind::Graphic | TrackKind::Effect => {
                self.main.push(track)
            }
        }
    }
}

/// Scene = một không gian dựng (tương đương 1 sequence).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub id: SceneId,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub tracks: SceneTracks,
    #[serde(default)]
    pub settings: SceneSettings,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn elem(start_s: f64, dur_s: f64) -> Element {
        Element {
            id: ElementId::new(),
            name: "clip".into(),
            kind: ElementKind::Media,
            start_time: MediaTime::from_seconds_f64(start_s),
            duration: MediaTime::from_seconds_f64(dur_s),
            source: ElementSource::Media {
                media_id: MediaId::new(),
            },
            trim: TrimRange::new(MediaTime::ZERO, MediaTime::from_seconds_f64(dur_s)),
            retime: RetimeConfig::default(),
            transform: Transform::default(),
            params: ParamBag::new(),
            animations: vec![],
            effects: vec![],
            transitions_in: None,
            transitions_out: None,
            z_index: 0,
            enabled: true,
        }
    }

    #[test]
    fn element_end_time() {
        let e = elem(1.0, 2.0);
        assert_eq!(e.end_time(), MediaTime::from_seconds_f64(3.0));
    }

    #[test]
    fn trim_duration_and_validity() {
        let t = TrimRange::new(MediaTime::from_seconds_f64(0.5), MediaTime::from_seconds_f64(2.5));
        assert_eq!(t.duration(), MediaTime::from_seconds_f64(2.0));
        assert!(t.is_valid());
        assert!(!TrimRange::new(MediaTime::from_seconds_f64(2.0), MediaTime::from_seconds_f64(2.0)).is_valid());
    }

    #[test]
    fn serde_roundtrip_scene() {
        let scene = Scene {
            id: SceneId::new(),
            name: "Scene 1".into(),
            tracks: SceneTracks {
                main: vec![Track {
                    id: TrackId::new(),
                    kind: TrackKind::Video,
                    elements: vec![elem(0.0, 3.0), elem(3.0, 2.0)],
                    state: TrackState::default(),
                }],
                overlay: vec![],
                audio: vec![],
            },
            settings: SceneSettings::default(),
        };
        let js = serde_json::to_string(&scene).unwrap();
        let back: Scene = serde_json::from_str(&js).unwrap();
        assert_eq!(scene, back);
    }

    #[test]
    fn defaults_applied_for_missing_fields() {
        // Chỉ cung cấp trường bắt buộc ⇒ các field default phải được điền.
        let js = r#"{
            "id": "01924f8a-0000-7000-8000-000000000001",
            "kind": "media",
            "start_time": 0,
            "duration": 120000,
            "source": {"type":"text","text":"hi"},
            "trim": {"start":0,"end":120000}
        }"#;
        let e: Element = serde_json::from_str(js).unwrap();
        assert_eq!(e.retime.rate, 1.0);
        assert_eq!(e.transform.scale_x, 1.0);
        assert_eq!(e.transform.opacity, 1.0);
        assert!(e.enabled);
        assert_eq!(e.z_index, 0);
        assert!(e.effects.is_empty());
        assert!(e.transitions_in.is_none());
    }
}
