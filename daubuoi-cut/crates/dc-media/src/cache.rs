//! Cache derived asset với quota dung lượng + LRU evict (`ENGINE_SPEC §1.4, §3.3`).

use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
struct Entry {
    size: u64,
    last_used: u64,
}

/// Cache LRU đo dung lượng byte.
///
/// `capacity_bytes == 0` nghĩa là **không giới hạn**.
#[derive(Clone, Debug)]
pub struct LruCache {
    capacity_bytes: u64,
    used_bytes: u64,
    tick: u64,
    entries: HashMap<String, Entry>,
}

impl LruCache {
    /// Tạo cache với quota `capacity_bytes` (0 = không giới hạn).
    pub fn new(capacity_bytes: u64) -> Self {
        Self {
            capacity_bytes,
            used_bytes: 0,
            tick: 0,
            entries: HashMap::new(),
        }
    }

    pub fn capacity_bytes(&self) -> u64 {
        self.capacity_bytes
    }

    pub fn used_bytes(&self) -> u64 {
        self.used_bytes
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn contains(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    /// Chèn/cập nhật một entry; sau đó evict nếu vượt quota.
    ///
    /// Trả về danh sách key bị loại (theo LRU) để tầng gọi xoá file tương ứng.
    pub fn insert(&mut self, key: &str, size: u64) -> Vec<String> {
        self.tick += 1;
        if let Some(old) = self.entries.insert(
            key.to_string(),
            Entry {
                size,
                last_used: self.tick,
            },
        ) {
            self.used_bytes = self.used_bytes.saturating_sub(old.size);
        }
        self.used_bytes += size;
        self.evict_until_fit()
    }

    /// Đánh dấu key vừa được dùng; trả `true` nếu tồn tại.
    pub fn touch(&mut self, key: &str) -> bool {
        self.tick += 1;
        let t = self.tick;
        if let Some(e) = self.entries.get_mut(key) {
            e.last_used = t;
            true
        } else {
            false
        }
    }

    /// Xoá một key khỏi cache.
    pub fn remove(&mut self, key: &str) -> bool {
        if let Some(e) = self.entries.remove(key) {
            self.used_bytes = self.used_bytes.saturating_sub(e.size);
            true
        } else {
            false
        }
    }

    /// Đặt lại quota và evict nếu cần.
    pub fn set_capacity(&mut self, capacity_bytes: u64) -> Vec<String> {
        self.capacity_bytes = capacity_bytes;
        self.evict_until_fit()
    }

    /// Evict các entry ít được dùng gần đây cho tới khi nằm trong quota.
    fn evict_until_fit(&mut self) -> Vec<String> {
        let mut evicted = Vec::new();
        if self.capacity_bytes == 0 {
            return evicted;
        }
        while self.used_bytes > self.capacity_bytes && !self.entries.is_empty() {
            let victim = self
                .entries
                .iter()
                .min_by_key(|(_, e)| e.last_used)
                .map(|(k, _)| k.clone());
            match victim {
                Some(k) => {
                    if let Some(e) = self.entries.remove(&k) {
                        self.used_bytes = self.used_bytes.saturating_sub(e.size);
                    }
                    evicted.push(k);
                }
                None => break,
            }
        }
        evicted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_within_quota_no_evict() {
        let mut c = LruCache::new(1000);
        assert!(c.insert("a", 400).is_empty());
        assert!(c.insert("b", 500).is_empty());
        assert_eq!(c.used_bytes(), 900);
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn evicts_least_recently_used() {
        let mut c = LruCache::new(1000);
        c.insert("a", 400);
        c.insert("b", 400);
        c.touch("a"); // a mới dùng hơn b
        let evicted = c.insert("c", 400); // tổng 1200 > 1000 ⇒ evict b
        assert_eq!(evicted, vec!["b".to_string()]);
        assert!(c.contains("a"));
        assert!(c.contains("c"));
        assert!(!c.contains("b"));
        assert_eq!(c.used_bytes(), 800);
    }

    #[test]
    fn replace_updates_used() {
        let mut c = LruCache::new(1000);
        c.insert("a", 400);
        c.insert("a", 100);
        assert_eq!(c.used_bytes(), 100);
        assert_eq!(c.len(), 1);
    }

    #[test]
    fn unlimited_capacity_keeps_all() {
        let mut c = LruCache::new(0);
        c.insert("a", 10_000_000);
        assert_eq!(c.len(), 1);
        assert_eq!(c.used_bytes(), 10_000_000);
    }

    #[test]
    fn set_capacity_triggers_evict() {
        let mut c = LruCache::new(0);
        c.insert("a", 400);
        c.insert("b", 400);
        c.touch("a");
        let evicted = c.set_capacity(500);
        assert_eq!(evicted, vec!["b".to_string()]);
        assert_eq!(c.used_bytes(), 400);
    }

    #[test]
    fn remove_frees_bytes() {
        let mut c = LruCache::new(1000);
        c.insert("a", 400);
        assert!(c.remove("a"));
        assert_eq!(c.used_bytes(), 0);
        assert!(!c.remove("a"));
    }
}
