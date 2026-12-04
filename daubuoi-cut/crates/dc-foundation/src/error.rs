//! Kiểu lỗi và `Result` chung cho toàn engine.

use thiserror::Error;

/// Lỗi chuẩn của engine DaubuoiCut.
#[derive(Debug, Error)]
pub enum DcError {
    #[error("lỗi I/O: {0}")]
    Io(#[from] std::io::Error),

    #[error("lỗi tuần tự hoá: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("frame rate không hợp lệ: {num}/{den}")]
    InvalidFrameRate { num: u32, den: u32 },

    #[error("tham số không hợp lệ: {0}")]
    InvalidArgument(String),

    #[error("không tìm thấy: {0}")]
    NotFound(String),

    #[error("lỗi media: {0}")]
    Media(String),

    #[error("lỗi nền tảng: {0}")]
    Platform(String),

    #[error("không được hỗ trợ: {0}")]
    Unsupported(String),

    #[error("lỗi khác: {0}")]
    Other(String),
}

/// Kiểu `Result` mặc định của engine.
pub type Result<T> = std::result::Result<T, DcError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn io_error_converts() {
        let e: DcError = std::io::Error::new(std::io::ErrorKind::NotFound, "x").into();
        assert!(matches!(e, DcError::Io(_)));
        assert!(e.to_string().contains("I/O"));
    }

    #[test]
    fn invalid_frame_rate_message() {
        let e = DcError::InvalidFrameRate { num: 0, den: 1 };
        assert_eq!(e.to_string(), "frame rate không hợp lệ: 0/1");
    }
}
