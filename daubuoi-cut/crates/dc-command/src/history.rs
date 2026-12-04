//! Ngăn xếp undo/redo (`History`) cho Command Engine.
//!
//! `History` giữ các command đã áp dụng (undo stack) và các command đã hoàn tác
//! (redo stack). Áp dụng command mới sẽ xoá redo stack (hành vi chuẩn của editor).
//! Giới hạn `capacity` (0 = không giới hạn) loại bỏ entry cũ nhất.

use crate::command::Command;
use dc_foundation::Result;
use dc_project::ProjectDocument;

/// Lịch sử command với undo/redo.
#[derive(Default)]
pub struct History {
    undo: Vec<Box<dyn Command>>,
    redo: Vec<Box<dyn Command>>,
    capacity: usize,
}

impl History {
    /// Tạo history với `capacity` entry undo tối đa (0 = không giới hạn).
    pub fn new(capacity: usize) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            capacity,
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Đặt lại capacity; cắt bớt entry cũ nhất nếu vượt.
    pub fn set_capacity(&mut self, capacity: usize) {
        self.capacity = capacity;
        self.enforce_capacity();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    /// Tên command sẽ bị hoàn tác tiếp theo (nếu có).
    pub fn undo_name(&self) -> Option<&str> {
        self.undo.last().map(|c| c.name())
    }

    /// Tên command sẽ được làm lại tiếp theo (nếu có).
    pub fn redo_name(&self) -> Option<&str> {
        self.redo.last().map(|c| c.name())
    }

    /// Ghi một command **đã áp dụng thành công**; xoá redo stack.
    pub fn record(&mut self, cmd: Box<dyn Command>) {
        self.redo.clear();
        self.undo.push(cmd);
        self.enforce_capacity();
    }

    /// Hoàn tác command gần nhất.
    pub fn undo(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        let mut cmd = self
            .undo
            .pop()
            .ok_or_else(|| dc_foundation::DcError::NotFound("không có command để hoàn tác".into()))?;
        if let Err(e) = cmd.revert(doc) {
            // Trả lại undo stack để trạng thái history nhất quán với tài liệu.
            self.undo.push(cmd);
            return Err(e);
        }
        self.redo.push(cmd);
        Ok(())
    }

    /// Làm lại command vừa hoàn tác.
    pub fn redo(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        let mut cmd = self
            .redo
            .pop()
            .ok_or_else(|| dc_foundation::DcError::NotFound("không có command để làm lại".into()))?;
        if let Err(e) = cmd.apply(doc) {
            self.redo.push(cmd);
            return Err(e);
        }
        self.undo.push(cmd);
        Ok(())
    }

    /// Xoá toàn bộ lịch sử.
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    fn enforce_capacity(&mut self) {
        if self.capacity > 0 && self.undo.len() > self.capacity {
            let excess = self.undo.len() - self.capacity;
            self.undo.drain(0..excess);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtin::AddElementCommand;
    use dc_foundation::{ElementId, MediaId, MediaTime, TrackId};
    use dc_project::ProjectDocument;
    use dc_timeline::{Element, ElementKind, ElementSource, ParamBag, Track, TrackKind, TrackState, TrimRange};

    fn sample_element() -> Element {
        Element {
            id: ElementId::new(),
            name: "clip".into(),
            kind: ElementKind::Media,
            start_time: MediaTime::ZERO,
            duration: MediaTime::from_seconds_i64(1),
            source: ElementSource::Media {
                media_id: MediaId::new(),
            },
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

    fn doc_with_track() -> (ProjectDocument, TrackId) {
        let mut doc = ProjectDocument::new("H");
        let track = Track {
            id: TrackId::new(),
            kind: TrackKind::Video,
            elements: vec![],
            state: TrackState::default(),
        };
        let id = track.id;
        doc.scenes[0].tracks.main.push(track);
        (doc, id)
    }

    fn add(track: TrackId, e: Element) -> Box<dyn Command> {
        Box::new(AddElementCommand::new(track, e))
    }

    #[test]
    fn record_clears_redo() {
        let (mut doc, t) = doc_with_track();
        let mut h = History::new(0);
        let e1 = sample_element();
        let mut c1 = AddElementCommand::new(t, e1.clone());
        c1.apply(&mut doc).unwrap();
        h.record(Box::new(c1));
        h.undo(&mut doc).unwrap();
        assert!(h.can_redo());
        // ghi command mới ⇒ redo bị xoá
        let mut c2 = AddElementCommand::new(t, sample_element());
        c2.apply(&mut doc).unwrap();
        h.record(Box::new(c2));
        assert!(!h.can_redo());
        assert_eq!(h.undo_len(), 1);
    }

    #[test]
    fn undo_redo_roundtrip() {
        let (mut doc, t) = doc_with_track();
        let mut h = History::new(0);
        let mut c = add(t, sample_element());
        c.apply(&mut doc).unwrap();
        h.record(c);
        assert_eq!(doc.scenes[0].tracks.main[0].elements.len(), 1);
        h.undo(&mut doc).unwrap();
        assert_eq!(doc.scenes[0].tracks.main[0].elements.len(), 0);
        h.redo(&mut doc).unwrap();
        assert_eq!(doc.scenes[0].tracks.main[0].elements.len(), 1);
    }

    #[test]
    fn capacity_evicts_oldest() {
        let (mut doc, t) = doc_with_track();
        let mut h = History::new(2);
        for i in 0..3 {
            let mut e = sample_element();
            e.start_time = MediaTime::from_seconds_i64(i);
            let mut c = AddElementCommand::new(t, e);
            c.apply(&mut doc).unwrap();
            h.record(Box::new(c));
        }
        assert_eq!(h.undo_len(), 2);
        assert_eq!(h.capacity(), 2);
    }

    #[test]
    fn undo_on_empty_is_error() {
        let (mut doc, _t) = doc_with_track();
        let mut h = History::new(0);
        assert!(h.undo(&mut doc).is_err());
        assert!(h.redo(&mut doc).is_err());
    }
}
