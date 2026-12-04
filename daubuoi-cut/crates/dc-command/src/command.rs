//! Command trait và các kiểu định danh/bản ghi (`ENGINE_SPEC §0.1`, §2.2).
//!
//! Mọi thao tác biên tập đi qua [`Command`] để hỗ trợ undo/redo. Command phải
//! tất định: `apply` rồi `revert` phải đưa tài liệu về đúng trạng thái trước.

use dc_foundation::Result;
use dc_project::ProjectDocument;

/// Định danh tên thao tác (dùng cho log/journal và hiển thị UI).
pub type CommandName = String;

/// Một thao tác biên tập có thể áp dụng và hoàn tác.
///
/// `apply` được gọi đúng một lần cho mỗi lần thực thi; `revert` đảo ngược lần
/// `apply` gần nhất. Cài đặt nên lưu đủ dữ liệu hoàn tác bên trong command.
pub trait Command: Send {
    /// Tên thao tác (human-readable), ví dụ `"di chuyển element"`.
    fn name(&self) -> &str;

    /// Áp dụng thay đổi lên tài liệu. Lỗi ⇒ tài liệu coi như không đổi.
    fn apply(&mut self, doc: &mut ProjectDocument) -> Result<()>;

    /// Hoàn tác thay đổi đã áp dụng.
    fn revert(&mut self, doc: &mut ProjectDocument) -> Result<()>;
}
