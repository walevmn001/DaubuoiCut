//! Các hàm tính toán thuần (deterministic) trên Timeline (ENGINE_SPEC §2.2–§2.3).
//!
//! Mọi hàm ở đây **không** mutate input; chúng trả về giá trị mới hoặc `Result`.
//! Đây là nền để Command Engine (phase sau) bọc thành thao tác undo/redo.

use crate::model::{Element, Track};
use dc_foundation::{DcError, MediaTime, Result};

/// Kiểm tra hai element có chồng lấn trên timeline không (khoảng nửa mở `[start, end)`).
pub fn overlaps(a: &Element, b: &Element) -> bool {
    a.start_time.ticks() < b.end_time().ticks() && b.start_time.ticks() < a.end_time().ticks()
}

/// Kiểm một element hợp lệ theo bất biến §2.3.
pub fn validate_element(e: &Element) -> Result<()> {
    if e.start_time.ticks() < 0 {
        return Err(DcError::InvalidArgument(format!(
            "element {} có start_time < 0",
            e.id
        )));
    }
    if e.duration.ticks() < 0 {
        return Err(DcError::InvalidArgument(format!(
            "element {} có duration < 0",
            e.id
        )));
    }
    if !e.trim.is_valid() {
        return Err(DcError::InvalidArgument(format!(
            "element {} có trim không hợp lệ (start >= end)",
            e.id
        )));
    }
    Ok(())
}

/// Kiểm một track hợp lệ; `allow_overlap` = true cho track overlay dùng `z_index`.
pub fn validate_track(track: &Track, allow_overlap: bool) -> Result<()> {
    for e in &track.elements {
        validate_element(e)?;
    }
    if !allow_overlap {
        let mut sorted: Vec<&Element> = track.elements.iter().collect();
        sorted.sort_by_key(|e| e.start_time.ticks());
        for w in sorted.windows(2) {
            if overlaps(w[0], w[1]) {
                return Err(DcError::InvalidArgument(format!(
                    "track {} có element chồng lấn (không được phép)",
                    track.id
                )));
            }
        }
    }
    Ok(())
}

/// Tìm element chứa thời điểm `t` (khoảng nửa mở) trên track.
pub fn element_at(track: &Track, t: MediaTime) -> Option<&Element> {
    track
        .elements
        .iter()
        .find(|e| e.start_time.ticks() <= t.ticks() && t.ticks() < e.end_time().ticks())
}

/// Chia element tại thời điểm timeline `at` (tôn trọng retime: `source_offset = (at-start)*rate`).
///
/// Trả về `(left, right)`; `left` giữ id gốc, `right` có id mới.
pub fn split_element(e: &Element, at: MediaTime) -> Result<(Element, Element)> {
    validate_element(e)?;
    if at.ticks() <= e.start_time.ticks() || at.ticks() >= e.end_time().ticks() {
        return Err(DcError::InvalidArgument(format!(
            "điểm chia {} nằm ngoài element [{}, {})",
            at.ticks(),
            e.start_time.ticks(),
            e.end_time().ticks()
        )));
    }
    let rate = if e.retime.rate > 0.0 { e.retime.rate } else { 1.0 };
    let left_timeline = (at.ticks() - e.start_time.ticks()) as f64;
    let source_offset = (left_timeline * rate).round() as i64;

    let mut left = e.clone();
    let mut right = e.clone();
    right.id = dc_foundation::ElementId::new();

    left.start_time = e.start_time;
    left.duration = MediaTime::from_ticks(at.ticks() - e.start_time.ticks());
    left.trim = crate::model::TrimRange {
        start: e.trim.start,
        end: MediaTime::from_ticks(e.trim.start.ticks() + source_offset),
    };

    right.start_time = at;
    right.duration = MediaTime::from_ticks(e.end_time().ticks() - at.ticks());
    right.trim = crate::model::TrimRange {
        start: MediaTime::from_ticks(e.trim.start.ticks() + source_offset),
        end: e.trim.end,
    };

    validate_element(&left)?;
    validate_element(&right)?;
    Ok((left, right))
}

/// Đặt lại `start_time` cho element (kiểm tra trùng với các element khác trên track nếu `allow_overlap=false`).
pub fn move_element(track: &Track, id: dc_foundation::ElementId, new_start: MediaTime, allow_overlap: bool) -> Result<Element> {
    let mut moved = track
        .elements
        .iter()
        .find(|e| e.id == id)
        .cloned()
        .ok_or_else(|| DcError::NotFound(format!("không thấy element {id} trong track")))?;
    moved.start_time = new_start;
    validate_element(&moved)?;
    if !allow_overlap {
        for other in &track.elements {
            if other.id != id && overlaps(&moved, other) {
                return Err(DcError::InvalidArgument(
                    "di chuyển gây chồng lấn với element khác".into(),
                ));
            }
        }
    }
    Ok(moved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;
    use dc_foundation::MediaId;

    fn elem(start_s: f64, dur_s: f64, trim_end_s: f64) -> Element {
        Element {
            id: dc_foundation::ElementId::new(),
            name: String::new(),
            kind: ElementKind::Media,
            start_time: MediaTime::from_seconds_f64(start_s),
            duration: MediaTime::from_seconds_f64(dur_s),
            source: ElementSource::Media {
                media_id: MediaId::new(),
            },
            trim: TrimRange::new(MediaTime::ZERO, MediaTime::from_seconds_f64(trim_end_s)),
            retime: RetimeConfig::default(),
            transform: Transform::default(),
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
    fn overlap_half_open() {
        let a = elem(0.0, 2.0, 2.0);
        let b = elem(2.0, 2.0, 2.0); // bắt đầu đúng lúc a kết thúc ⇒ không chồng
        assert!(!overlaps(&a, &b));
        let c = elem(1.999, 2.0, 2.0);
        assert!(overlaps(&a, &c));
    }

    #[test]
    fn split_respects_trim_and_retime() {
        let mut e = elem(0.0, 4.0, 4.0);
        e.retime.rate = 1.0;
        let (l, r) = split_element(&e, MediaTime::from_seconds_f64(1.5)).unwrap();
        assert_eq!(l.duration, MediaTime::from_seconds_f64(1.5));
        assert_eq!(r.duration, MediaTime::from_seconds_f64(2.5));
        assert_eq!(r.start_time, MediaTime::from_seconds_f64(1.5));
        // rate=1 ⇒ source offset = 1.5s
        assert_eq!(l.trim.end, MediaTime::from_seconds_f64(1.5));
        assert_eq!(r.trim.start, MediaTime::from_seconds_f64(1.5));
        assert_eq!(r.trim.end, MediaTime::from_seconds_f64(4.0));
        assert_ne!(l.id, r.id);
        // tổng trim không đổi
        assert_eq!(
            l.trim.duration().ticks() + r.trim.duration().ticks(),
            e.trim.duration().ticks()
        );
    }

    #[test]
    fn split_with_retime_rate_2x() {
        let mut e = elem(1.0, 2.0, 10.0);
        e.retime.rate = 2.0;
        let (l, r) = split_element(&e, MediaTime::from_seconds_f64(2.0)).unwrap();
        // offset nguồn = (2.0-1.0)*2 = 2.0s
        assert_eq!(l.trim.end, MediaTime::from_seconds_f64(2.0));
        assert_eq!(r.trim.start, MediaTime::from_seconds_f64(2.0));
    }

    #[test]
    fn split_out_of_range_fails() {
        let e = elem(0.0, 2.0, 2.0);
        assert!(split_element(&e, MediaTime::ZERO).is_err());
        assert!(split_element(&e, MediaTime::from_seconds_f64(2.0)).is_err());
    }

    #[test]
    fn validate_track_rejects_overlap() {
        let t = Track {
            id: dc_foundation::TrackId::new(),
            kind: TrackKind::Video,
            elements: vec![elem(0.0, 2.0, 2.0), elem(1.0, 2.0, 2.0)],
            state: TrackState::default(),
        };
        assert!(validate_track(&t, false).is_err());
        assert!(validate_track(&t, true).is_ok());
    }

    #[test]
    fn move_rejects_overlap() {
        let a = elem(0.0, 2.0, 2.0);
        let b = elem(3.0, 2.0, 2.0);
        let id = b.id;
        let t = Track {
            id: dc_foundation::TrackId::new(),
            kind: TrackKind::Video,
            elements: vec![a, b],
            state: TrackState::default(),
        };
        assert!(move_element(&t, id, MediaTime::from_seconds_f64(1.0), false).is_err());
        assert!(move_element(&t, id, MediaTime::from_seconds_f64(2.0), false).is_ok());
    }
}
