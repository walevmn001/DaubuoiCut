//! Định danh UUIDv7 (đơn điệu theo thời gian) có kiểu (type-safe).
//!
//! UUIDv7 hỗ trợ sort/định vị theo thời gian (kế thừa `ENGINE_SPEC §1.1`).
//! Mỗi loại thực thể có newtype riêng để tránh nhầm lẫn khi biên dịch.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use uuid::Uuid;

macro_rules! define_id {
    ($($name:ident),* $(,)?) => {
        $(
            #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
            #[serde(transparent)]
            pub struct $name(Uuid);

            impl $name {
                /// Sinh id mới (UUIDv7).
                #[inline]
                pub fn new() -> Self {
                    Self(Uuid::now_v7())
                }
                /// Bọc một UUID có sẵn.
                #[inline]
                pub const fn from_uuid(uuid: Uuid) -> Self {
                    Self(uuid)
                }
                #[inline]
                pub const fn as_uuid(self) -> Uuid {
                    self.0
                }
            }

            impl Default for $name {
                fn default() -> Self {
                    Self::new()
                }
            }

            impl fmt::Display for $name {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    fmt::Display::fmt(&self.0, f)
                }
            }

            impl fmt::Debug for $name {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    write!(f, "{}({})", stringify!($name), self.0)
                }
            }

            impl FromStr for $name {
                type Err = uuid::Error;
                fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
                    Ok(Self(Uuid::from_str(s)?))
                }
            }
        )*
    };
}

define_id!(Id, ProjectId, SceneId, TrackId, ElementId, MediaId, JobId, EffectId);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v7_is_time_ordered_and_unique() {
        let a = Id::new();
        std::thread::sleep(std::time::Duration::from_millis(2));
        let b = Id::new();
        assert_ne!(a, b);
        // UUIDv7 đơn điệu theo thời gian khi sinh tuần tự.
        assert!(a.as_uuid() < b.as_uuid());
    }

    #[test]
    fn roundtrip_string() {
        let id = MediaId::new();
        let s = id.to_string();
        assert_eq!(MediaId::from_str(&s).unwrap(), id);
    }

    #[test]
    fn distinct_types() {
        // Kiểm tra biên dịch: ProjectId và MediaId là hai kiểu khác nhau.
        let p = ProjectId::new();
        let m = MediaId::from_uuid(p.as_uuid());
        assert_eq!(p.as_uuid(), m.as_uuid());
    }
}
