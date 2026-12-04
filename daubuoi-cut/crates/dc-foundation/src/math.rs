//! Tiện ích toán tất định (không phụ thuộc nền tảng, không I/O).

/// Kẹp `v` trong `[lo, hi]`.
#[inline]
pub fn clamp<T: PartialOrd>(v: T, lo: T, hi: T) -> T {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

/// Nội suy tuyến tính giữa `a` và `b` theo `t` (không kẹp `t`).
#[inline]
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Ánh xạ `v` từ `[in_lo, in_hi]` sang `[out_lo, out_hi]`, kẹp theo input.
#[inline]
pub fn remap(v: f64, in_lo: f64, in_hi: f64, out_lo: f64, out_hi: f64) -> f64 {
    if (in_hi - in_lo).abs() < f64::EPSILON {
        return out_lo;
    }
    let t = clamp((v - in_lo) / (in_hi - in_lo), 0.0, 1.0);
    lerp(out_lo, out_hi, t)
}

/// So sánh gần đúng trong sai số `eps`.
#[inline]
pub fn approx_eq(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() <= eps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_works() {
        assert_eq!(clamp(5, 0, 3), 3);
        assert_eq!(clamp(-1, 0, 3), 0);
        assert_eq!(clamp(2, 0, 3), 2);
    }

    #[test]
    fn remap_works() {
        assert!((remap(0.5, 0.0, 1.0, 0.0, 100.0) - 50.0).abs() < 1e-9);
        assert_eq!(remap(2.0, 0.0, 1.0, 0.0, 100.0), 100.0); // kẹp
    }
}
