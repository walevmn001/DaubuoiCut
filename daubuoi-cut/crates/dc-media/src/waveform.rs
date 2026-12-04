//! Tính waveform (peak + RMS theo bucket) từ PCM — `ENGINE_SPEC §3.3`, kế thừa Classic §4.
//!
//! Thuật toán **tất định**: chia mẫu theo bucket cố định, lấy `min`/`max` và RMS mỗi bucket.

use serde::{Deserialize, Serialize};

/// Dữ liệu waveform: peak (min,max) và RMS theo từng bucket thời gian.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WaveformData {
    pub sample_rate: u32,
    pub bucket_ms: u32,
    /// (min, max) biên độ mỗi bucket, giá trị trong [-1, 1].
    pub peaks: Vec<(f32, f32)>,
    /// RMS mỗi bucket.
    pub rms: Vec<f32>,
}

impl WaveformData {
    /// Số bucket.
    pub fn bucket_count(&self) -> usize {
        self.peaks.len()
    }

    /// Tính waveform từ mẫu PCM mono float.
    pub fn compute(samples: &[f32], sample_rate: u32, bucket_ms: u32) -> Self {
        let bucket = bucket_size(sample_rate, bucket_ms);
        let mut peaks = Vec::new();
        let mut rms = Vec::new();
        if samples.is_empty() || bucket == 0 {
            return Self {
                sample_rate,
                bucket_ms,
                peaks,
                rms,
            };
        }
        for chunk in samples.chunks(bucket) {
            let mut lo = f32::INFINITY;
            let mut hi = f32::NEG_INFINITY;
            let mut sum_sq = 0.0f64;
            for &s in chunk {
                if s < lo {
                    lo = s;
                }
                if s > hi {
                    hi = s;
                }
                sum_sq += (s as f64) * (s as f64);
            }
            peaks.push((lo, hi));
            rms.push((sum_sq / chunk.len() as f64).sqrt() as f32);
        }
        Self {
            sample_rate,
            bucket_ms,
            peaks,
            rms,
        }
    }
}

/// Số mẫu mỗi bucket (tối thiểu 1).
fn bucket_size(sample_rate: u32, bucket_ms: u32) -> usize {
    let n = (sample_rate as u64 * bucket_ms as u64) / 1000;
    n.max(1) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bucket_size_min_one() {
        assert_eq!(bucket_size(48000, 10), 480);
        assert_eq!(bucket_size(1, 1), 1);
        assert_eq!(bucket_size(0, 0), 1);
    }

    #[test]
    fn peaks_and_rms_for_constant_signal() {
        // 48000 Hz, bucket 10ms = 480 mẫu. 960 mẫu ⇒ 2 bucket, biên độ 0.5.
        let samples = vec![0.5f32; 960];
        let wf = WaveformData::compute(&samples, 48000, 10);
        assert_eq!(wf.bucket_count(), 2);
        for (lo, hi) in &wf.peaks {
            assert!((*lo - 0.5).abs() < 1e-6);
            assert!((*hi - 0.5).abs() < 1e-6);
        }
        for r in &wf.rms {
            assert!((*r - 0.5).abs() < 1e-6);
        }
    }

    #[test]
    fn peak_captures_min_max_bipolar() {
        // Một bucket chứa -1 và +1.
        let mut samples = vec![0.0f32; 480];
        samples[0] = -1.0;
        samples[1] = 1.0;
        let wf = WaveformData::compute(&samples, 48000, 10);
        assert_eq!(wf.peaks[0], (-1.0, 1.0));
    }

    #[test]
    fn empty_input_yields_empty() {
        let wf = WaveformData::compute(&[], 44100, 20);
        assert_eq!(wf.bucket_count(), 0);
    }

    #[test]
    fn serde_roundtrip() {
        let wf = WaveformData::compute(&[0.1, -0.2, 0.3], 8000, 1);
        let js = serde_json::to_string(&wf).unwrap();
        assert_eq!(wf, serde_json::from_str::<WaveformData>(&js).unwrap());
    }
}
