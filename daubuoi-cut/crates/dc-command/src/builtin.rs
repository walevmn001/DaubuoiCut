//! Các command dựng sẵn cho thao tác timeline (`ENGINE_SPEC §2.2`).
//!
//! Mỗi command lưu đủ dữ liệu để `revert` đưa tài liệu về đúng trạng thái trước.
//! Command **không** tự kiểm bất biến toàn tài liệu — việc đó do `CommandManager`
//! đảm nhiệm (áp dụng → `doc.validate()` → hủy nếu không hợp lệ).

use crate::command::Command;
use dc_foundation::{DcError, ElementId, MediaTime, Result, TrackId};
use dc_project::ProjectDocument;
use dc_timeline::{ops, Element, Scene, Track, TrackState};

/// Scene hiện hành (mutable).
pub(crate) fn current_scene_mut(doc: &mut ProjectDocument) -> Result<&mut Scene> {
    let id = doc.current_scene_id;
    doc.scenes
        .iter_mut()
        .find(|s| s.id == id)
        .ok_or_else(|| DcError::NotFound(format!("không thấy scene hiện hành {id}")))
}

/// Track theo id trong scene hiện hành (mutable).
pub(crate) fn track_mut<'a>(doc: &'a mut ProjectDocument, track_id: TrackId) -> Result<&'a mut Track> {
    current_scene_mut(doc)?
        .tracks
        .find_track_mut(track_id)
        .ok_or_else(|| DcError::NotFound(format!("không thấy track {track_id}")))
}

fn index_of(track: &Track, id: ElementId) -> Result<usize> {
    track
        .elements
        .iter()
        .position(|e| e.id == id)
        .ok_or_else(|| DcError::NotFound(format!("không thấy element {id} trong track {}", track.id)))
}

/// Thêm một element vào track.
pub struct AddElementCommand {
    track_id: TrackId,
    element: Element,
}

impl AddElementCommand {
    pub fn new(track_id: TrackId, element: Element) -> Self {
        Self { track_id, element }
    }
    pub fn element_id(&self) -> ElementId {
        self.element.id
    }
}

impl Command for AddElementCommand {
    fn name(&self) -> &str {
        "thêm element"
    }

    fn apply(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        ops::validate_element(&self.element)?;
        let track = track_mut(doc, self.track_id)?;
        if track.elements.iter().any(|e| e.id == self.element.id) {
            return Err(DcError::InvalidArgument(format!(
                "element {} đã tồn tại trong track",
                self.element.id
            )));
        }
        track.elements.push(self.element.clone());
        Ok(())
    }

    fn revert(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        let track = track_mut(doc, self.track_id)?;
        let idx = index_of(track, self.element.id)?;
        track.elements.remove(idx);
        Ok(())
    }
}

/// Xoá một element khỏi track (lưu lại vị trí để hoàn tác).
pub struct RemoveElementCommand {
    track_id: TrackId,
    element_id: ElementId,
    removed: Option<(usize, Element)>,
}

impl RemoveElementCommand {
    pub fn new(track_id: TrackId, element_id: ElementId) -> Self {
        Self {
            track_id,
            element_id,
            removed: None,
        }
    }
}

impl Command for RemoveElementCommand {
    fn name(&self) -> &str {
        "xoá element"
    }

    fn apply(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        let track = track_mut(doc, self.track_id)?;
        let idx = index_of(track, self.element_id)?;
        let elem = track.elements.remove(idx);
        self.removed = Some((idx, elem));
        Ok(())
    }

    fn revert(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        let (idx, elem) = self
            .removed
            .take()
            .ok_or_else(|| DcError::Other("RemoveElementCommand.revert gọi trước apply".into()))?;
        let track = track_mut(doc, self.track_id)?;
        let idx = idx.min(track.elements.len());
        track.elements.insert(idx, elem);
        Ok(())
    }
}

/// Di chuyển element (đổi `start_time`).
pub struct MoveElementCommand {
    track_id: TrackId,
    element_id: ElementId,
    new_start: MediaTime,
    old_start: Option<MediaTime>,
}

impl MoveElementCommand {
    pub fn new(track_id: TrackId, element_id: ElementId, new_start: MediaTime) -> Self {
        Self {
            track_id,
            element_id,
            new_start,
            old_start: None,
        }
    }
}

impl Command for MoveElementCommand {
    fn name(&self) -> &str {
        "di chuyển element"
    }

    fn apply(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        let track = track_mut(doc, self.track_id)?;
        let idx = index_of(track, self.element_id)?;
        self.old_start = Some(track.elements[idx].start_time);
        track.elements[idx].start_time = self.new_start;
        ops::validate_element(&track.elements[idx])?;
        Ok(())
    }

    fn revert(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        let old = self
            .old_start
            .ok_or_else(|| DcError::Other("MoveElementCommand.revert gọi trước apply".into()))?;
        let track = track_mut(doc, self.track_id)?;
        let idx = index_of(track, self.element_id)?;
        track.elements[idx].start_time = old;
        Ok(())
    }
}

/// Chia element tại thời điểm `at` (tôn trọng retime — xem [`ops::split_element`]).
pub struct SplitElementCommand {
    track_id: TrackId,
    element_id: ElementId,
    at: MediaTime,
    original: Option<Element>,
    right_id: Option<ElementId>,
}

impl SplitElementCommand {
    pub fn new(track_id: TrackId, element_id: ElementId, at: MediaTime) -> Self {
        Self {
            track_id,
            element_id,
            at,
            original: None,
            right_id: None,
        }
    }
}

impl Command for SplitElementCommand {
    fn name(&self) -> &str {
        "chia element"
    }

    fn apply(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        let track = track_mut(doc, self.track_id)?;
        let idx = index_of(track, self.element_id)?;
        let original = track.elements[idx].clone();
        let (left, right) = ops::split_element(&original, self.at)?;
        self.right_id = Some(right.id);
        self.original = Some(original);
        track.elements[idx] = left;
        track.elements.insert(idx + 1, right);
        Ok(())
    }

    fn revert(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        let original = self
            .original
            .take()
            .ok_or_else(|| DcError::Other("SplitElementCommand.revert gọi trước apply".into()))?;
        let right_id = self
            .right_id
            .ok_or_else(|| DcError::Other("SplitElementCommand thiếu right id".into()))?;
        let track = track_mut(doc, self.track_id)?;
        let right_idx = index_of(track, right_id)?;
        track.elements.remove(right_idx);
        let left_idx = index_of(track, self.element_id)?;
        track.elements[left_idx] = original;
        Ok(())
    }
}

/// Đặt trạng thái track (locked/muted/solo/hidden/...).
pub struct SetTrackStateCommand {
    track_id: TrackId,
    new_state: TrackState,
    old_state: Option<TrackState>,
}

impl SetTrackStateCommand {
    pub fn new(track_id: TrackId, new_state: TrackState) -> Self {
        Self {
            track_id,
            new_state,
            old_state: None,
        }
    }
}

impl Command for SetTrackStateCommand {
    fn name(&self) -> &str {
        "đổi trạng thái track"
    }

    fn apply(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        let track = track_mut(doc, self.track_id)?;
        self.old_state = Some(track.state.clone());
        track.state = self.new_state.clone();
        Ok(())
    }

    fn revert(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        let old = self
            .old_state
            .take()
            .ok_or_else(|| DcError::Other("SetTrackStateCommand.revert gọi trước apply".into()))?;
        let track = track_mut(doc, self.track_id)?;
        track.state = old;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dc_timeline::{ElementKind, ElementSource, ParamBag, TrimRange};

    fn element(start_s: f64, dur_s: f64) -> Element {
        Element {
            id: ElementId::new(),
            name: "clip".into(),
            kind: ElementKind::Media,
            start_time: MediaTime::from_seconds_f64(start_s),
            duration: MediaTime::from_seconds_f64(dur_s),
            source: ElementSource::Text { text: "t".into() },
            trim: TrimRange::new(MediaTime::ZERO, MediaTime::from_seconds_f64(dur_s)),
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
        let mut doc = ProjectDocument::new("C");
        let t = Track {
            id: TrackId::new(),
            kind: dc_timeline::TrackKind::Video,
            elements: vec![],
            state: TrackState::default(),
        };
        let id = t.id;
        doc.scenes[0].tracks.main.push(t);
        (doc, id)
    }

    #[test]
    fn add_then_revert() {
        let (mut doc, t) = doc_with_track();
        let e = element(0.0, 2.0);
        let id = e.id;
        let mut c = AddElementCommand::new(t, e);
        c.apply(&mut doc).unwrap();
        assert_eq!(doc.scenes[0].tracks.main[0].elements.len(), 1);
        c.revert(&mut doc).unwrap();
        assert_eq!(doc.scenes[0].tracks.main[0].elements.len(), 0);
        assert!(doc.scenes[0].tracks.main[0].elements.iter().all(|x| x.id != id));
    }

    #[test]
    fn remove_restores_position() {
        let (mut doc, t) = doc_with_track();
        let a = element(0.0, 1.0);
        let b = element(1.0, 1.0);
        let c = element(2.0, 1.0);
        let bid = b.id;
        doc.scenes[0].tracks.main[0].elements = vec![a, b, c];
        let mut cmd = RemoveElementCommand::new(t, bid);
        cmd.apply(&mut doc).unwrap();
        assert_eq!(doc.scenes[0].tracks.main[0].elements.len(), 2);
        cmd.revert(&mut doc).unwrap();
        assert_eq!(doc.scenes[0].tracks.main[0].elements[1].id, bid);
    }

    #[test]
    fn move_then_revert() {
        let (mut doc, t) = doc_with_track();
        let e = element(0.0, 1.0);
        let id = e.id;
        doc.scenes[0].tracks.main[0].elements = vec![e];
        let mut c = MoveElementCommand::new(t, id, MediaTime::from_seconds_i64(5));
        c.apply(&mut doc).unwrap();
        assert_eq!(
            doc.scenes[0].tracks.main[0].elements[0].start_time,
            MediaTime::from_seconds_i64(5)
        );
        c.revert(&mut doc).unwrap();
        assert_eq!(
            doc.scenes[0].tracks.main[0].elements[0].start_time,
            MediaTime::ZERO
        );
    }

    #[test]
    fn split_then_revert_restores_single() {
        let (mut doc, t) = doc_with_track();
        let e = element(0.0, 4.0);
        let id = e.id;
        doc.scenes[0].tracks.main[0].elements = vec![e];
        let mut c = SplitElementCommand::new(t, id, MediaTime::from_seconds_i64(1));
        c.apply(&mut doc).unwrap();
        assert_eq!(doc.scenes[0].tracks.main[0].elements.len(), 2);
        c.revert(&mut doc).unwrap();
        assert_eq!(doc.scenes[0].tracks.main[0].elements.len(), 1);
        assert_eq!(doc.scenes[0].tracks.main[0].elements[0].duration, MediaTime::from_seconds_i64(4));
    }

    #[test]
    fn set_state_then_revert() {
        let (mut doc, t) = doc_with_track();
        let mut st = TrackState::default();
        st.locked = true;
        let mut c = SetTrackStateCommand::new(t, st);
        c.apply(&mut doc).unwrap();
        assert!(doc.scenes[0].tracks.main[0].state.locked);
        c.revert(&mut doc).unwrap();
        assert!(!doc.scenes[0].tracks.main[0].state.locked);
    }
}
