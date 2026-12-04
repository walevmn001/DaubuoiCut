//! Versioning & migration registry (`ENGINE_SPEC §1.3`).
//!
//! Migration chạy **tuần tự** theo `format_version`, **additive-first**: thêm field
//! ⇒ có default (không cần bước migration tường minh). Đổi ngữ nghĩa ⇒ bước tường minh.
//!
//! Bước migration thao tác trên `serde_json::Value` (schema linh hoạt, không phụ thuộc
//! kiểu Rust đã đổi) rồi tài liệu được deserialize lại.

use dc_foundation::{DcError, Result};
use serde_json::Value;
use std::collections::BTreeMap;

/// Hàm migration biến đổi JSON tại chỗ (in-place).
pub type MigrationStep = fn(&mut Value) -> Result<()>;

/// Sổ đăng ký migration: từ một version ⇒ version đích.
#[derive(Clone, Default)]
pub struct MigrationRegistry {
    steps: BTreeMap<u32, MigrationStep>,
    target: u32,
}

impl MigrationRegistry {
    /// Tạo registry với version đích `target`.
    pub fn new(target: u32) -> Self {
        Self {
            steps: BTreeMap::new(),
            target,
        }
    }

    /// Registry mặc định (đích = [`crate::FORMAT_VERSION`]).
    pub fn with_defaults() -> Self {
        Self::new(crate::FORMAT_VERSION)
    }

    /// Version đích của registry.
    pub fn target_version(&self) -> u32 {
        self.target
    }

    /// Đăng ký bước migration từ `from_version` → `from_version + 1`.
    pub fn register(&mut self, from_version: u32, step: MigrationStep) {
        self.steps.insert(from_version, step);
    }

    /// Có cần migration không (khi `from < target`).
    pub fn needs_migration(&self, from: u32) -> bool {
        from < self.target
    }

    /// Migrate JSON từ `from` lên version đích; trả version kết quả.
    ///
    /// Lỗi nếu `from > target` (project mới hơn app ⇒ chế độ read-only).
    pub fn migrate_value(&self, from: u32, value: &mut Value) -> Result<u32> {
        if from > self.target {
            return Err(DcError::Unsupported(format!(
                "project version {from} mới hơn app version {} (mở read-only)",
                self.target
            )));
        }
        let mut v = from;
        while v < self.target {
            if let Some(step) = self.steps.get(&v) {
                step(value)?;
            }
            v += 1;
        }
        if let Some(obj) = value.as_object_mut() {
            obj.insert("format_version".to_string(), Value::from(v));
        }
        Ok(v)
    }

    /// Đọc `format_version` từ JSON rồi migrate (mặc định 1 nếu thiếu).
    pub fn migrate_document(&self, value: &mut Value) -> Result<u32> {
        let from = value
            .get("format_version")
            .and_then(|v| v.as_u64())
            .unwrap_or(1) as u32;
        self.migrate_value(from, value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rename_v1_to_v2(v: &mut Value) -> Result<()> {
        if let Some(obj) = v.as_object_mut() {
            if let Some(old) = obj.remove("title") {
                obj.insert("name".to_string(), old);
            }
        }
        Ok(())
    }

    fn bump_flag_v2_to_v3(v: &mut Value) -> Result<()> {
        if let Some(obj) = v.as_object_mut() {
            obj.insert("flag".to_string(), Value::Bool(true));
        }
        Ok(())
    }

    #[test]
    fn sequential_migrations_apply_in_order() {
        let mut reg = MigrationRegistry::new(3);
        reg.register(1, rename_v1_to_v2);
        reg.register(2, bump_flag_v2_to_v3);
        let mut doc = serde_json::json!({"format_version": 1, "title": "hello"});
        let out = reg.migrate_document(&mut doc).unwrap();
        assert_eq!(out, 3);
        assert_eq!(doc["name"], "hello");
        assert_eq!(doc["flag"], true);
        assert_eq!(doc["format_version"], 3);
        assert!(doc.get("title").is_none());
    }

    #[test]
    fn additive_versions_need_no_step() {
        // Không đăng ký bước nào ⇒ vẫn migrate lên target (additive).
        let reg = MigrationRegistry::new(5);
        let mut doc = serde_json::json!({"format_version": 1});
        assert_eq!(reg.migrate_document(&mut doc).unwrap(), 5);
        assert_eq!(doc["format_version"], 5);
    }

    #[test]
    fn needs_migration_flag() {
        let reg = MigrationRegistry::new(3);
        assert!(reg.needs_migration(2));
        assert!(!reg.needs_migration(3));
        assert!(!reg.needs_migration(4));
    }

    #[test]
    fn future_version_rejected() {
        let reg = MigrationRegistry::new(2);
        let mut doc = serde_json::json!({"format_version": 9});
        assert!(reg.migrate_document(&mut doc).is_err());
    }

    #[test]
    fn missing_version_defaults_to_one() {
        let mut reg = MigrationRegistry::new(2);
        reg.register(1, |v| {
            v.as_object_mut()
                .unwrap()
                .insert("m1".into(), Value::Bool(true));
            Ok(())
        });
        let mut doc = serde_json::json!({});
        assert_eq!(reg.migrate_document(&mut doc).unwrap(), 2);
        assert_eq!(doc["m1"], true);
    }
}
