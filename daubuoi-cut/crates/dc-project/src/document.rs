//! Document model của Project (`ENGINE_SPEC §1.1`).
//!
//! `ProjectDocument` là gốc dữ liệu được serialize thành `project.json`. Các trường
//! `timeline_view_state`/`extensions`/`plugin_state` **không** tham gia render.

use dc_foundation::{FrameRate, MediaTime, ProjectId, Result, SceneId, DcError};
use dc_media::MediaPool;
use dc_timeline::{ops, CanvasSize, Scene, SceneTracks, SceneSettings};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Phiên bản schema hiện tại (khởi tạo = 1).
pub const FORMAT_VERSION: u32 = 1;

/// Thông tin ứng dụng ghi kèm (để chẩn đoán tương thích).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectMetadata {
    pub id: ProjectId,
    pub name: String,
    pub created_ms: i64,
    pub modified_ms: i64,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub app_version: String,
}

/// Cấu hình chung project (fps, canvas, màu nền, không gian màu).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectSettings {
    #[serde(default = "default_fps")]
    pub fps: FrameRate,
    #[serde(default = "default_canvas")]
    pub canvas: CanvasSize,
    #[serde(default = "default_background")]
    pub background: String,
    #[serde(default = "default_color_space")]
    pub color_space: String,
}

fn default_fps() -> FrameRate {
    FrameRate::FPS_30
}
fn default_canvas() -> CanvasSize {
    CanvasSize {
        width: 1920,
        height: 1080,
    }
}
fn default_background() -> String {
    "#000000".to_string()
}
fn default_color_space() -> String {
    "srgb".to_string()
}

impl Default for ProjectSettings {
    fn default() -> Self {
        Self {
            fps: default_fps(),
            canvas: default_canvas(),
            background: default_background(),
            color_space: default_color_space(),
        }
    }
}

/// Trạng thái hiển thị timeline (chỉ UI; không ảnh hưởng render).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewState {
    #[serde(default = "one")]
    pub zoom: f64,
    #[serde(default)]
    pub scroll_x: f64,
    #[serde(default)]
    pub scroll_y: f64,
    #[serde(default)]
    pub playhead: MediaTime,
}

fn one() -> f64 {
    1.0
}

impl Default for ViewState {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            scroll_x: 0.0,
            scroll_y: 0.0,
            playhead: MediaTime::ZERO,
        }
    }
}

/// Dữ liệu plugin gắn vào project (namespaced, engine core bỏ qua).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PluginState {
    #[serde(default)]
    pub data: BTreeMap<String, serde_json::Value>,
}

/// Tài liệu project (gốc serialize).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectDocument {
    pub format_version: u32,
    pub metadata: ProjectMetadata,
    #[serde(default)]
    pub settings: ProjectSettings,
    #[serde(default)]
    pub media_pool: MediaPool,
    #[serde(default)]
    pub scenes: Vec<Scene>,
    pub current_scene_id: SceneId,
    #[serde(default)]
    pub timeline_view_state: Option<ViewState>,
    #[serde(default)]
    pub plugin_state: PluginState,
    #[serde(default)]
    pub extensions: BTreeMap<String, serde_json::Value>,
}

/// Mili-giây từ epoch (0 nếu không lấy được).
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

impl ProjectDocument {
    /// Tạo project mới rỗng với một scene mặc định.
    pub fn new(name: &str) -> Self {
        let scene = Scene {
            id: SceneId::new(),
            name: "Scene 1".to_string(),
            tracks: SceneTracks::default(),
            settings: SceneSettings::default(),
        };
        let id = scene.id;
        let now = now_ms();
        Self {
            format_version: FORMAT_VERSION,
            metadata: ProjectMetadata {
                id: ProjectId::new(),
                name: name.to_string(),
                created_ms: now,
                modified_ms: now,
                author: String::new(),
                app_version: env!("CARGO_PKG_VERSION").to_string(),
            },
            settings: ProjectSettings::default(),
            media_pool: MediaPool::new(),
            scenes: vec![scene],
            current_scene_id: id,
            timeline_view_state: None,
            plugin_state: PluginState::default(),
            extensions: BTreeMap::new(),
        }
    }

    /// Scene hiện hành.
    pub fn current_scene(&self) -> Option<&Scene> {
        self.scenes.iter().find(|s| s.id == self.current_scene_id)
    }

    /// Cập nhật `modified_ms` (gọi khi có thay đổi nội dung).
    pub fn touch(&mut self) {
        self.metadata.modified_ms = now_ms();
    }

    /// Kiểm tra bất biến cơ bản của tài liệu (`§1.1`, `§2.3`).
    pub fn validate(&self) -> Result<()> {
        if self.scenes.is_empty() {
            return Err(DcError::InvalidArgument(
                "project phải có ít nhất một scene".into(),
            ));
        }
        if !self.scenes.iter().any(|s| s.id == self.current_scene_id) {
            return Err(DcError::InvalidArgument(
                "current_scene_id không trỏ tới scene nào".into(),
            ));
        }
        for scene in &self.scenes {
            for t in scene.tracks.main.iter().chain(scene.tracks.audio.iter()) {
                ops::validate_track(t, false)?;
            }
            for t in scene.tracks.overlay.iter() {
                ops::validate_track(t, true)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_project_is_valid() {
        let doc = ProjectDocument::new("Demo");
        assert_eq!(doc.format_version, FORMAT_VERSION);
        assert_eq!(doc.scenes.len(), 1);
        assert_eq!(doc.current_scene_id, doc.scenes[0].id);
        assert!(doc.current_scene().is_some());
        assert!(doc.validate().is_ok());
        assert!(doc.settings.fps == FrameRate::FPS_30);
        assert_eq!(doc.settings.canvas.width, 1920);
    }

    #[test]
    fn validate_rejects_missing_current_scene() {
        let mut doc = ProjectDocument::new("Demo");
        doc.current_scene_id = SceneId::new();
        assert!(doc.validate().is_err());
    }

    #[test]
    fn validate_rejects_empty_scenes() {
        let mut doc = ProjectDocument::new("Demo");
        doc.scenes.clear();
        assert!(doc.validate().is_err());
    }

    #[test]
    fn touch_updates_modified() {
        let mut doc = ProjectDocument::new("Demo");
        let before = doc.metadata.modified_ms;
        std::thread::sleep(std::time::Duration::from_millis(2));
        doc.touch();
        assert!(doc.metadata.modified_ms >= before);
    }

    #[test]
    fn serde_roundtrip_document() {
        let doc = ProjectDocument::new("Demo");
        let js = serde_json::to_string(&doc).unwrap();
        let back: ProjectDocument = serde_json::from_str(&js).unwrap();
        assert_eq!(doc, back);
    }

    #[test]
    fn defaults_fill_missing_fields() {
        // Chỉ cung cấp trường tối thiểu ⇒ các default phải được điền.
        let js = r#"{
            "format_version": 1,
            "metadata": {"id":"01924f8a-0000-7000-8000-000000000001","name":"X","created_ms":0,"modified_ms":0},
            "current_scene_id": "01924f8a-0000-7000-8000-000000000002"
        }"#;
        let doc: ProjectDocument = serde_json::from_str(js).unwrap();
        assert!(doc.scenes.is_empty());
        assert!(doc.media_pool.is_empty());
        assert_eq!(doc.settings.fps, FrameRate::FPS_30);
        assert!(doc.extensions.is_empty());
    }
}
