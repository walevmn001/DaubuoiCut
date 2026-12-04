//! `CommandManager` — điều phối thực thi command, transaction (macro) và journal.
//!
//! Trách nhiệm:
//! - Áp dụng command rồi **kiểm bất biến** tài liệu ([`ProjectDocument::validate`]);
//!   nếu không hợp lệ ⇒ tự động hoàn tác và trả lỗi (bảo toàn dữ liệu).
//! - Ghi command đã áp dụng vào [`History`] (undo/redo).
//! - Gom nhiều command thành **transaction** (một bước undo duy nhất).
//! - Ghi **journal** (`CommandSpec`) để phát lại khi khôi phục sau crash.

use crate::command::Command;
use crate::history::History;
use crate::spec::CommandSpec;
use dc_foundation::{DcError, Result};
use dc_project::ProjectDocument;

/// Nhóm nhiều command thành một đơn vị undo/redo duy nhất.
pub struct MacroCommand {
    name: String,
    children: Vec<Box<dyn Command>>,
}

impl MacroCommand {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            children: Vec::new(),
        }
    }

    pub fn push(&mut self, cmd: Box<dyn Command>) {
        self.children.push(cmd);
    }

    pub fn len(&self) -> usize {
        self.children.len()
    }

    pub fn is_empty(&self) -> bool {
        self.children.is_empty()
    }
}

impl Command for MacroCommand {
    fn name(&self) -> &str {
        &self.name
    }

    fn apply(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        let mut applied = 0usize;
        for child in &mut self.children {
            if let Err(e) = child.apply(doc) {
                // Hoàn tác các command đã áp dụng trước đó để giữ tính nguyên tử.
                for done in self.children[..applied].iter_mut().rev() {
                    let _ = done.revert(doc);
                }
                return Err(e);
            }
            applied += 1;
        }
        Ok(())
    }

    fn revert(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        for child in self.children.iter_mut().rev() {
            child.revert(doc)?;
        }
        Ok(())
    }
}

/// Bộ quản lý command cho một tài liệu.
pub struct CommandManager {
    history: History,
    journal: Option<Vec<CommandSpec>>,
    pending_specs: Vec<CommandSpec>,
    active: Option<MacroCommand>,
}

impl CommandManager {
    /// Tạo manager; `capacity` = số entry undo tối đa (0 = không giới hạn).
    pub fn new(capacity: usize) -> Self {
        Self {
            history: History::new(capacity),
            journal: None,
            pending_specs: Vec::new(),
            active: None,
        }
    }

    /// Manager mặc định (giữ tối đa 500 bước undo).
    pub fn with_default_capacity() -> Self {
        Self::new(500)
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub fn undo_len(&self) -> usize {
        self.history.undo_len()
    }

    pub fn redo_len(&self) -> usize {
        self.history.redo_len()
    }

    /// Đang trong một transaction?
    pub fn in_transaction(&self) -> bool {
        self.active.is_some()
    }

    /// Bật/tắt ghi journal (mặc định tắt).
    pub fn enable_journal(&mut self, on: bool) {
        if on && self.journal.is_none() {
            self.journal = Some(Vec::new());
        } else if !on {
            self.journal = None;
        }
    }

    /// Các spec đã ghi vào journal (theo thứ tự áp dụng).
    pub fn journal(&self) -> &[CommandSpec] {
        self.journal.as_deref().unwrap_or(&[])
    }

    /// Áp dụng một command rồi ghi vào lịch sử.
    pub fn execute(&mut self, doc: &mut ProjectDocument, mut cmd: Box<dyn Command>) -> Result<()> {
        cmd.apply(doc)?;
        if let Err(e) = doc.validate() {
            // Bảo toàn dữ liệu: hoàn tác nếu vi phạm bất biến.
            let _ = cmd.revert(doc);
            return Err(e);
        }
        match &mut self.active {
            Some(macro_cmd) => macro_cmd.push(cmd),
            None => self.history.record(cmd),
        }
        Ok(())
    }

    /// Áp dụng command từ [`CommandSpec`] và (nếu bật) ghi journal.
    pub fn execute_spec(&mut self, doc: &mut ProjectDocument, spec: CommandSpec) -> Result<()> {
        self.execute(doc, spec.clone().into_command())?;
        if self.journal.is_some() {
            if self.active.is_some() {
                self.pending_specs.push(spec);
            } else if let Some(j) = &mut self.journal {
                j.push(spec);
            }
        }
        Ok(())
    }

    /// Hoàn tác một bước.
    pub fn undo(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        if self.active.is_some() {
            return Err(DcError::InvalidArgument(
                "không thể undo trong khi transaction đang mở".into(),
            ));
        }
        self.history.undo(doc)
    }

    /// Làm lại một bước.
    pub fn redo(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        if self.active.is_some() {
            return Err(DcError::InvalidArgument(
                "không thể redo trong khi transaction đang mở".into(),
            ));
        }
        self.history.redo(doc)
    }

    /// Bắt đầu transaction.
    pub fn begin_transaction(&mut self, name: impl Into<String>) -> Result<()> {
        if self.active.is_some() {
            return Err(DcError::InvalidArgument(
                "transaction đang mở, không thể mở chồng".into(),
            ));
        }
        self.active = Some(MacroCommand::new(name));
        Ok(())
    }

    /// Kết thúc transaction: gom các command đã thực thi thành một bước undo.
    pub fn commit_transaction(&mut self) -> Result<()> {
        let macro_cmd = self
            .active
            .take()
            .ok_or_else(|| DcError::InvalidArgument("không có transaction để commit".into()))?;
        if macro_cmd.is_empty() {
            self.pending_specs.clear();
            return Ok(());
        }
        self.history.record(Box::new(macro_cmd));
        if let Some(j) = &mut self.journal {
            j.append(&mut self.pending_specs);
        } else {
            self.pending_specs.clear();
        }
        Ok(())
    }

    /// Hủy transaction: hoàn tác mọi command đã thực thi bên trong.
    pub fn abort_transaction(&mut self, doc: &mut ProjectDocument) -> Result<()> {
        let mut macro_cmd = self
            .active
            .take()
            .ok_or_else(|| DcError::InvalidArgument("không có transaction để hủy".into()))?;
        self.pending_specs.clear();
        macro_cmd.revert(doc)
    }

    /// Phát lại một chuỗi spec (khôi phục sau crash). Không ghi lại journal.
    pub fn replay(&mut self, doc: &mut ProjectDocument, specs: &[CommandSpec]) -> Result<()> {
        for spec in specs {
            self.execute(doc, spec.clone().into_command())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtin::AddElementCommand;
    use dc_foundation::{ElementId, MediaTime, TrackId};
    use dc_timeline::{
        Element, ElementKind, ElementSource, ParamBag, Track, TrackKind, TrackState, TrimRange,
    };

    fn element(start_s: i64) -> Element {
        Element {
            id: ElementId::new(),
            name: "e".into(),
            kind: ElementKind::Media,
            start_time: MediaTime::from_seconds_i64(start_s),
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

    fn setup() -> (ProjectDocument, TrackId) {
        let mut doc = ProjectDocument::new("M");
        let t = Track {
            id: TrackId::new(),
            kind: TrackKind::Video,
            elements: vec![],
            state: TrackState::default(),
        };
        let id = t.id;
        doc.scenes[0].tracks.main.push(t);
        (doc, id)
    }

    fn add(track: TrackId, e: Element) -> Box<dyn Command> {
        Box::new(AddElementCommand::new(track, e))
    }

    #[test]
    fn execute_records_and_undo_works() {
        let (mut doc, t) = setup();
        let mut m = CommandManager::with_default_capacity();
        m.execute(&mut doc, add(t, element(0))).unwrap();
        assert_eq!(m.undo_len(), 1);
        assert!(m.can_undo());
        m.undo(&mut doc).unwrap();
        assert_eq!(doc.scenes[0].tracks.main[0].elements.len(), 0);
        assert!(m.can_redo());
    }

    #[test]
    fn invalid_command_is_reverted() {
        let (mut doc, t) = setup();
        let mut m = CommandManager::default_capacity_for_test();
        m.execute(&mut doc, add(t, element(0))).unwrap();
        // Thêm element chồng lấn ⇒ validate() thất bại ⇒ command bị hoàn tác.
        let err = m.execute(&mut doc, add(t, element(0)));
        assert!(err.is_err());
        assert_eq!(doc.scenes[0].tracks.main[0].elements.len(), 1);
        assert_eq!(m.undo_len(), 1);
    }

    #[test]
    fn transaction_is_single_undo_step() {
        let (mut doc, t) = setup();
        let mut m = CommandManager::with_default_capacity();
        m.begin_transaction("nhập hai clip").unwrap();
        m.execute(&mut doc, add(t, element(0))).unwrap();
        m.execute(&mut doc, add(t, element(1))).unwrap();
        m.commit_transaction().unwrap();
        assert_eq!(doc.scenes[0].tracks.main[0].elements.len(), 2);
        assert_eq!(m.undo_len(), 1);
        m.undo(&mut doc).unwrap();
        assert_eq!(doc.scenes[0].tracks.main[0].elements.len(), 0);
    }

    #[test]
    fn abort_transaction_reverts_all() {
        let (mut doc, t) = setup();
        let mut m = CommandManager::with_default_capacity();
        m.begin_transaction("tạm").unwrap();
        m.execute(&mut doc, add(t, element(0))).unwrap();
        m.abort_transaction(&mut doc).unwrap();
        assert_eq!(doc.scenes[0].tracks.main[0].elements.len(), 0);
        assert_eq!(m.undo_len(), 0);
    }

    #[test]
    fn journal_records_specs_and_replays() {
        let (mut doc, t) = setup();
        let mut m = CommandManager::with_default_capacity();
        m.enable_journal(true);
        let spec = CommandSpec::AddElement {
            track_id: t,
            element: element(0),
        };
        m.execute_spec(&mut doc, spec.clone()).unwrap();
        assert_eq!(m.journal().len(), 1);

        // Phát lại trên tài liệu mới rỗng ⇒ cùng kết quả.
        let (mut doc2, _t2) = setup();
        // doc2 có track khác id; tạo track trùng id t để replay đúng đích.
        doc2.scenes[0].tracks.main[0].id = t;
        let mut m2 = CommandManager::with_default_capacity();
        m2.replay(&mut doc2, m.journal()).unwrap();
        assert_eq!(doc2.scenes[0].tracks.main[0].elements.len(), 1);
    }
}

impl CommandManager {
    #[cfg(test)]
    fn default_capacity_for_test() -> Self {
        Self::new(0)
    }
}
