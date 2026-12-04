//! Autosave (debounce) và crash recovery (`ENGINE_SPEC §1.4`).

use crate::document::ProjectDocument;
use dc_platform::fs;
use dc_foundation::Result;
use std::path::{Path, PathBuf};

/// Quản lý nhịp autosave theo **debounce** (mặc định 800 ms như Classic).
#[derive(Clone, Debug)]
pub struct AutosaveManager {
    debounce_ms: i64,
    last_change_ms: i64,
    dirty: bool,
}

impl AutosaveManager {
    /// Tạo manager với debounce (ms).
    pub fn new(debounce_ms: u64) -> Self {
        Self {
            debounce_ms: debounce_ms as i64,
            last_change_ms: 0,
            dirty: false,
        }
    }

    pub fn debounce_ms(&self) -> u64 {
        self.debounce_ms as u64
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Đánh dấu có thay đổi tại mốc `now_ms` (đặt lại đồng hồ debounce).
    pub fn mark_dirty(&mut self, now_ms: i64) {
        self.dirty = true;
        self.last_change_ms = now_ms;
    }

    /// Có nên ghi autosave tại `now_ms` (dirty + đã qua debounce)?
    pub fn should_save(&self, now_ms: i64) -> bool {
        self.dirty && now_ms.saturating_sub(self.last_change_ms) >= self.debounce_ms
    }

    /// Đánh dấu đã lưu xong (xoá dirty).
    pub fn mark_saved(&mut self) {
        self.dirty = false;
    }
}

/// Đường dẫn file autosave trong working project.
pub fn autosave_path(workdir: &Path) -> PathBuf {
    workdir.join("autosave").join("project.json")
}

/// Ghi autosave nguyên tử (tạo thư mục nếu cần). Trả đường dẫn đã ghi.
pub fn write_autosave(workdir: &Path, doc: &ProjectDocument) -> Result<PathBuf> {
    let path = autosave_path(workdir);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    fs::write_json(&path, doc)?;
    Ok(path)
}

/// Thông tin đề xuất khôi phục sau crash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryInfo {
    pub project_path: PathBuf,
    pub autosave_path: PathBuf,
    /// Chỉ `Some` khi autosave mới hơn project đã lưu.
    pub autosave_mtime_ms: i64,
    pub project_mtime_ms: i64,
}

/// Kiểm tra khôi phục: nếu `autosave` tồn tại và **mới hơn** `project.json`
/// (hoặc project chưa tồn tại) ⇒ đề xuất khôi phục (không tự động ghi đè).
pub fn recovery_check(project_json: &Path, autosave_json: &Path) -> Result<Option<RecoveryInfo>> {
    if !autosave_json.exists() {
        return Ok(None);
    }
    let autosave_mtime_ms = fs::stat(autosave_json)?.mtime_ms;
    if !project_json.exists() {
        return Ok(Some(RecoveryInfo {
            project_path: project_json.to_path_buf(),
            autosave_path: autosave_json.to_path_buf(),
            autosave_mtime_ms,
            project_mtime_ms: -1,
        }));
    }
    let project_mtime_ms = fs::stat(project_json)?.mtime_ms;
    if autosave_mtime_ms > project_mtime_ms {
        Ok(Some(RecoveryInfo {
            project_path: project_json.to_path_buf(),
            autosave_path: autosave_json.to_path_buf(),
            autosave_mtime_ms,
            project_mtime_ms,
        }))
    } else {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dc_persist_{}_{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn debounce_gates_saving() {
        let mut m = AutosaveManager::new(800);
        assert!(!m.should_save(0));
        m.mark_dirty(1000);
        assert!(m.is_dirty());
        assert!(!m.should_save(1500)); // chưa đủ 800ms
        assert!(m.should_save(1800)); // đúng 800ms
        m.mark_saved();
        assert!(!m.is_dirty());
        assert!(!m.should_save(9999));
    }

    #[test]
    fn mark_dirty_resets_debounce_clock() {
        let mut m = AutosaveManager::new(800);
        m.mark_dirty(1000);
        m.mark_dirty(1600); // reset đồng hồ
        assert!(!m.should_save(2000));
        assert!(m.should_save(2400));
    }

    #[test]
    fn write_autosave_creates_file() {
        let d = tmpdir("write");
        let doc = ProjectDocument::new("P");
        let p = write_autosave(&d, &doc).unwrap();
        assert!(p.exists());
        let back: ProjectDocument = fs::read_json(&p).unwrap();
        assert_eq!(doc, back);
    }

    #[test]
    fn recovery_none_without_autosave() {
        let d = tmpdir("rec_none");
        let project = d.join("project.json");
        let autosave = d.join("autosave").join("project.json");
        assert_eq!(recovery_check(&project, &autosave).unwrap(), None);
    }

    #[test]
    fn recovery_some_when_autosave_newer() {
        let d = tmpdir("rec_newer");
        let doc = ProjectDocument::new("P");
        // project.json ghi trước, autosave ghi sau ⇒ autosave mới hơn.
        let project = d.join("project.json");
        fs::write_json(&project, &doc).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(10));
        let autosave = write_autosave(&d, &doc).unwrap();
        let info = recovery_check(&project, &autosave).unwrap();
        assert!(info.is_some());
        assert!(info.unwrap().autosave_mtime_ms > info_mtime(&project));
    }

    fn info_mtime(p: &Path) -> i64 {
        fs::stat(p).unwrap().mtime_ms
    }

    #[test]
    fn recovery_some_when_project_missing() {
        let d = tmpdir("rec_missing");
        let doc = ProjectDocument::new("P");
        let autosave = write_autosave(&d, &doc).unwrap();
        let project = d.join("project.json"); // không tồn tại
        let info = recovery_check(&project, &autosave).unwrap();
        assert!(info.is_some());
        assert_eq!(info.unwrap().project_mtime_ms, -1);
    }
}
