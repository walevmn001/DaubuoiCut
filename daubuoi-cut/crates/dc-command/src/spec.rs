//! `CommandSpec` — biểu diễn **serializable** của thao tác biên tập.
//!
//! Dùng ở ranh giới `dc-bridge` (payload `CommandMessage`) và cho **command journal**
//! (ghi log để phát lại khi crash — `ENGINE_SPEC §1.4`). Mỗi spec dựng ra một
//! [`Command`] cụ thể trong [`crate::builtin`].

use crate::builtin::{
    AddElementCommand, MoveElementCommand, RemoveElementCommand, SetTrackStateCommand,
    SplitElementCommand,
};
use crate::command::Command;
use dc_foundation::{ElementId, MediaTime, TrackId};
use dc_timeline::{Element, TrackState};
use serde::{Deserialize, Serialize};

/// Thao tác biên tập ở dạng dữ liệu thuần (serde).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum CommandSpec {
    /// Thêm element vào track.
    AddElement { track_id: TrackId, element: Element },
    /// Xoá element khỏi track.
    RemoveElement {
        track_id: TrackId,
        element_id: ElementId,
    },
    /// Di chuyển element tới `start_time` mới.
    MoveElement {
        track_id: TrackId,
        element_id: ElementId,
        start_time: MediaTime,
    },
    /// Chia element tại `at`.
    SplitElement {
        track_id: TrackId,
        element_id: ElementId,
        at: MediaTime,
    },
    /// Đặt trạng thái track.
    SetTrackState { track_id: TrackId, state: TrackState },
}

impl CommandSpec {
    /// Tên thao tác (dùng cho log/hiển thị).
    pub fn command_name(&self) -> &'static str {
        match self {
            CommandSpec::AddElement { .. } => "thêm element",
            CommandSpec::RemoveElement { .. } => "xoá element",
            CommandSpec::MoveElement { .. } => "di chuyển element",
            CommandSpec::SplitElement { .. } => "chia element",
            CommandSpec::SetTrackState { .. } => "đổi trạng thái track",
        }
    }

    /// Dựng command cụ thể để thực thi.
    pub fn into_command(self) -> Box<dyn Command> {
        match self {
            CommandSpec::AddElement { track_id, element } => {
                Box::new(AddElementCommand::new(track_id, element))
            }
            CommandSpec::RemoveElement {
                track_id,
                element_id,
            } => Box::new(RemoveElementCommand::new(track_id, element_id)),
            CommandSpec::MoveElement {
                track_id,
                element_id,
                start_time,
            } => Box::new(MoveElementCommand::new(track_id, element_id, start_time)),
            CommandSpec::SplitElement {
                track_id,
                element_id,
                at,
            } => Box::new(SplitElementCommand::new(track_id, element_id, at)),
            CommandSpec::SetTrackState { track_id, state } => {
                Box::new(SetTrackStateCommand::new(track_id, state))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dc_timeline::{ElementKind, ElementSource, ParamBag, TrimRange};

    fn element() -> Element {
        Element {
            id: ElementId::new(),
            name: "e".into(),
            kind: ElementKind::Media,
            start_time: MediaTime::ZERO,
            duration: MediaTime::from_seconds_i64(1),
            source: ElementSource::Text { text: "x".into() },
            trim: TrimRange::new(MediaTime::ZERO, MediaTime::from_seconds_i64(1)),
            retime: Default::default(),
            transform: Default::default(),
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
    fn spec_roundtrip_json() {
        let spec = CommandSpec::AddElement {
            track_id: TrackId::new(),
            element: element(),
        };
        let js = serde_json::to_string(&spec).unwrap();
        assert!(js.contains("\"op\":\"add_element\""));
        let back: CommandSpec = serde_json::from_str(&js).unwrap();
        assert_eq!(spec, back);
    }

    #[test]
    fn names_are_set() {
        let spec = CommandSpec::RemoveElement {
            track_id: TrackId::new(),
            element_id: ElementId::new(),
        };
        assert_eq!(spec.command_name(), "xoá element");
    }
}
