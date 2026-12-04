//! Timebase: `MediaTime` (tick nguyên) và `FrameRate` (hữu tỉ).
//!
//! Kế thừa mô hình của OpenCut Classic (D-006): `TICKS_PER_SECOND = 120_000`,
//! mọi thời lượng là số nguyên tick → tất định, không sai số dấu phẩy động.
//! `FrameRate` lưu dạng phân số `num/den` (ví dụ 23.976 = 24000/1001).

use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

use crate::error::{DcError, Result};

/// Số tick trong một giây (timebase cố định).
pub const TICKS_PER_SECOND: i64 = 120_000;

/// Một mốc/khoảng thời gian biểu diễn bằng tick nguyên.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MediaTime(i64);

impl MediaTime {
    pub const ZERO: MediaTime = MediaTime(0);
    pub const MAX: MediaTime = MediaTime(i64::MAX);
    pub const MIN: MediaTime = MediaTime(i64::MIN);

    #[inline]
    pub const fn from_ticks(ticks: i64) -> Self {
        MediaTime(ticks)
    }

    #[inline]
    pub const fn ticks(self) -> i64 {
        self.0
    }

    /// Từ giây (float) — dùng khi đọc metadata ngoài; làm tròn về tick gần nhất.
    pub fn from_seconds_f64(seconds: f64) -> Self {
        MediaTime((seconds * TICKS_PER_SECOND as f64).round() as i64)
    }

    /// Từ giây nguyên.
    pub const fn from_seconds_i64(seconds: i64) -> Self {
        MediaTime(seconds.saturating_mul(TICKS_PER_SECOND))
    }

    /// Từ mili-giây (nguyên).
    pub const fn from_millis(ms: i64) -> Self {
        MediaTime(ms.saturating_mul(TICKS_PER_SECOND / 1000))
    }

    #[inline]
    pub fn as_seconds_f64(self) -> f64 {
        self.0 as f64 / TICKS_PER_SECOND as f64
    }

    #[inline]
    pub const fn as_millis(self) -> i64 {
        self.0 / (TICKS_PER_SECOND / 1000)
    }

    #[inline]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    #[inline]
    pub const fn abs(self) -> Self {
        MediaTime(self.0.abs())
    }

    #[inline]
    pub fn clamp(self, lo: MediaTime, hi: MediaTime) -> Self {
        MediaTime(self.0.clamp(lo.0, hi.0))
    }

    #[inline]
    pub fn max(self, other: MediaTime) -> Self {
        MediaTime(self.0.max(other.0))
    }

    #[inline]
    pub fn min(self, other: MediaTime) -> Self {
        MediaTime(self.0.min(other.0))
    }

    /// Tick cho `index` frame theo `rate` (không làm tròn; dùng phân số chính xác).
    pub fn frame_start(index: i64, rate: FrameRate) -> Self {
        let t = index as i128 * TICKS_PER_SECOND as i128 * rate.den as i128;
        MediaTime((t / rate.num as i128) as i64)
    }
}

impl Add for MediaTime {
    type Output = MediaTime;
    #[inline]
    fn add(self, rhs: MediaTime) -> MediaTime {
        MediaTime(self.0.saturating_add(rhs.0))
    }
}

impl AddAssign for MediaTime {
    #[inline]
    fn add_assign(&mut self, rhs: MediaTime) {
        self.0 = self.0.saturating_add(rhs.0);
    }
}

impl Sub for MediaTime {
    type Output = MediaTime;
    #[inline]
    fn sub(self, rhs: MediaTime) -> MediaTime {
        MediaTime(self.0.saturating_sub(rhs.0))
    }
}

impl SubAssign for MediaTime {
    #[inline]
    fn sub_assign(&mut self, rhs: MediaTime) {
        self.0 = self.0.saturating_sub(rhs.0);
    }
}

impl Neg for MediaTime {
    type Output = MediaTime;
    #[inline]
    fn neg(self) -> MediaTime {
        MediaTime(self.0.saturating_neg())
    }
}

impl Mul<i64> for MediaTime {
    type Output = MediaTime;
    #[inline]
    fn mul(self, rhs: i64) -> MediaTime {
        MediaTime(self.0.saturating_mul(rhs))
    }
}

impl Mul<f64> for MediaTime {
    type Output = MediaTime;
    #[inline]
    fn mul(self, rhs: f64) -> MediaTime {
        MediaTime((self.0 as f64 * rhs).round() as i64)
    }
}

impl Div<i64> for MediaTime {
    type Output = MediaTime;
    #[inline]
    fn div(self, rhs: i64) -> MediaTime {
        MediaTime(self.0 / rhs)
    }
}

impl fmt::Debug for MediaTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MediaTime({} ticks = {:.6}s)", self.0, self.as_seconds_f64())
    }
}

impl fmt::Display for MediaTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.6}s", self.as_seconds_f64())
    }
}

/// Frame rate hữu tỉ (`num/den`), ví dụ 24000/1001 = 23.976 fps.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct FrameRate {
    num: u32,
    den: u32,
}

impl FrameRate {
    pub const FPS_23_976: FrameRate = FrameRate::new_unchecked(24000, 1001);
    pub const FPS_24: FrameRate = FrameRate::new_unchecked(24, 1);
    pub const FPS_25: FrameRate = FrameRate::new_unchecked(25, 1);
    pub const FPS_29_97: FrameRate = FrameRate::new_unchecked(30000, 1001);
    pub const FPS_30: FrameRate = FrameRate::new_unchecked(30, 1);
    pub const FPS_50: FrameRate = FrameRate::new_unchecked(50, 1);
    pub const FPS_59_94: FrameRate = FrameRate::new_unchecked(60000, 1001);
    pub const FPS_60: FrameRate = FrameRate::new_unchecked(60, 1);

    /// Tạo không kiểm tra (chỉ dùng cho const nội bộ; `den`/`num` phải > 0).
    pub const fn new_unchecked(num: u32, den: u32) -> Self {
        FrameRate { num, den }
    }

    /// Tạo có kiểm tra hợp lệ.
    pub fn new(num: u32, den: u32) -> Result<Self> {
        if num == 0 || den == 0 {
            return Err(DcError::InvalidFrameRate { num, den });
        }
        Ok(FrameRate { num, den })
    }

    #[inline]
    pub const fn numerator(self) -> u32 {
        self.num
    }

    #[inline]
    pub const fn denominator(self) -> u32 {
        self.den
    }

    #[inline]
    pub fn fps(self) -> f64 {
        self.num as f64 / self.den as f64
    }

    /// Số tick cho một frame. Ví dụ 30fps → 4000; 23.976 → 5005.
    #[inline]
    pub fn ticks_per_frame(self) -> i64 {
        TICKS_PER_SECOND * self.den as i64 / self.num as i64
    }

    /// Chỉ số frame chứa mốc thời gian `t` (làm tròn về frame gần nhất).
    pub fn frame_index_at(self, t: MediaTime) -> i64 {
        let numer = t.ticks() as i128 * self.num as i128;
        let denom = TICKS_PER_SECOND as i128 * self.den as i128;
        // round-half-away-from-zero, ổn định với giá trị âm.
        let q = numer / denom;
        let r = numer % denom;
        let q = if 2 * r.abs() >= denom.abs() {
            q + if (numer < 0) ^ (denom < 0) { -1 } else { 1 }
        } else {
            q
        };
        q as i64
    }

    /// Làm tròn `t` về mốc bắt đầu frame gần nhất.
    pub fn round_to_frame(self, t: MediaTime) -> MediaTime {
        MediaTime::frame_start(self.frame_index_at(t), self)
    }

    /// Số frame cho khoảng `duration` = floor(duration / ticks_per_frame).
    /// Kế thừa `ENGINE_SPEC §7.2` (tránh thừa/thiếu frame).
    pub fn frame_count(self, duration: MediaTime) -> i64 {
        duration.ticks() / self.ticks_per_frame()
    }
}

impl PartialEq for FrameRate {
    fn eq(&self, other: &Self) -> bool {
        // So sánh theo giá trị: 24000/1001 == 24000/1001 (không rút gọn ở đây).
        self.num as u64 * other.den as u64 == other.num as u64 * self.den as u64
    }
}
impl Eq for FrameRate {}

impl std::hash::Hash for FrameRate {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        let g = gcd(self.num as u64, self.den as u64);
        (self.num as u64 / g).hash(state);
        (self.den as u64 / g).hash(state);
    }
}

impl fmt::Debug for FrameRate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FrameRate({}/{}, {:.3}fps)", self.num, self.den, self.fps())
    }
}

impl fmt::Display for FrameRate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}fps", self.num)
        } else {
            write!(f, "{:.3}fps", self.fps())
        }
    }
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_per_frame_matches_classic() {
        assert_eq!(FrameRate::FPS_30.ticks_per_frame(), 4000);
        assert_eq!(FrameRate::FPS_23_976.ticks_per_frame(), 5005);
        assert_eq!(FrameRate::FPS_60.ticks_per_frame(), 2000);
        assert_eq!(FrameRate::FPS_25.ticks_per_frame(), 4800);
        assert_eq!(FrameRate::FPS_29_97.ticks_per_frame(), 4004);
    }

    #[test]
    fn seconds_roundtrip() {
        let t = MediaTime::from_seconds_f64(1.5);
        assert_eq!(t.ticks(), 180_000);
        assert!((t.as_seconds_f64() - 1.5).abs() < 1e-9);
    }

    #[test]
    fn frame_index_rounding() {
        let r = FrameRate::FPS_30;
        // frame 0: [0, 4000) ; frame 1: [4000, 8000)
        assert_eq!(r.frame_index_at(MediaTime::from_ticks(0)), 0);
        assert_eq!(r.frame_index_at(MediaTime::from_ticks(1999)), 0);
        assert_eq!(r.frame_index_at(MediaTime::from_ticks(2000)), 1); // half rounds up
        assert_eq!(r.frame_index_at(MediaTime::from_ticks(3999)), 1);
        assert_eq!(r.frame_index_at(MediaTime::from_ticks(4000)), 1);
        assert_eq!(r.frame_index_at(MediaTime::from_ticks(6000)), 2);
    }

    #[test]
    fn round_to_frame_is_stable() {
        let r = FrameRate::FPS_30;
        assert_eq!(r.round_to_frame(MediaTime::from_ticks(3999)).ticks(), 4000);
        assert_eq!(r.round_to_frame(MediaTime::from_ticks(4001)).ticks(), 4000);
    }

    #[test]
    fn frame_count_floor() {
        let r = FrameRate::FPS_30;
        // 1 giây = 120000 tick = 30 frame
        assert_eq!(r.frame_count(MediaTime::from_seconds_i64(1)), 30);
        // 3.5 frame = 14000 tick -> 3
        assert_eq!(r.frame_count(MediaTime::from_ticks(14000)), 3);
        // 4 frame chính xác
        assert_eq!(r.frame_count(MediaTime::from_ticks(16000)), 4);
    }

    #[test]
    fn arithmetic_saturates() {
        let a = MediaTime::MAX;
        assert_eq!((a + MediaTime::from_ticks(1)).ticks(), i64::MAX);
        let z = MediaTime::ZERO;
        assert_eq!((z - MediaTime::from_ticks(10)).ticks(), -10);
    }

    #[test]
    fn invalid_frame_rate_rejected() {
        assert!(FrameRate::new(0, 1).is_err());
        assert!(FrameRate::new(30, 0).is_err());
        assert!(FrameRate::new(30, 1).is_ok());
    }

    #[test]
    fn frame_rate_equality_value_based() {
        assert_eq!(FrameRate::new(24000, 1001).unwrap(), FrameRate::FPS_23_976);
        assert_ne!(FrameRate::FPS_30, FrameRate::FPS_29_97);
    }
}
