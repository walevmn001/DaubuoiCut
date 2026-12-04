//! Thư viện tiện ích dùng chung cho các binary probe (`dc-probes`).
//!
//! Các hàm ở đây sinh media kiểm thử bằng FFmpeg CLI và đọc dữ liệu thô để
//! đo/kiểm chứng. Không phải mã sản phẩm — chỉ phục vụ kiểm tra tích hợp.

use dc_foundation::{DcError, MediaTime, Result};
use dc_platform::{EngineConfig, FfmpegTools};
use std::path::Path;
use std::process::Command;

/// Bộ công cụ FFmpeg theo cấu hình mặc định.
pub fn tools() -> FfmpegTools {
    FfmpegTools::detect(&EngineConfig::default())
}

/// Chạy ffmpeg với các tham số, trả lỗi nếu thất bại.
pub fn run_ffmpeg(t: &FfmpegTools, args: &[&str]) -> Result<()> {
    let status = Command::new(&t.ffmpeg)
        .args(args)
        .status()
        .map_err(|e| DcError::Platform(format!("không chạy được ffmpeg: {e}")))?;
    if !status.success() {
        return Err(DcError::Platform(format!(
            "ffmpeg thất bại với args: {args:?}"
        )));
    }
    Ok(())
}

/// Sinh clip A/V kiểm thử: video `testsrc2` 30fps + audio tone 1 kHz có 2 tiếng bíp
/// ở t=0.5s và t=1.5s (để đo A/V sync). Thời lượng 2s.
pub fn generate_av_clip(t: &FfmpegTools, out: &Path) -> Result<()> {
    let out_s = out.to_string_lossy().to_string();
    run_ffmpeg(
        t,
        &[
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=320x240:rate=30:duration=2",
            "-f",
            "lavfi",
            "-i",
            // Dấu phẩy bên trong biểu thức phải escape (\,) nếu không ffmpeg
            // sẽ tách chúng thành ranh giới tham số filter.
            "aevalsrc=0.6*sin(2*PI*1000*t)*(between(t\\,0.5\\,0.6)+between(t\\,1.5\\,1.6)):s=48000:d=2",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-shortest",
            &out_s,
        ],
    )
}

/// Sinh WAV audio thuần (tone 440 Hz) để kiểm tra decode không có video.
pub fn generate_tone_wav(t: &FfmpegTools, out: &Path, seconds: f64) -> Result<()> {
    let out_s = out.to_string_lossy().to_string();
    let dur = format!("{seconds}");
    run_ffmpeg(
        t,
        &[
            "-y",
            "-f",
            "lavfi",
            "-i",
            &format!("sine=frequency=440:duration={dur}:sample_rate=48000"),
            "-c:a",
            "pcm_s16le",
            &out_s,
        ],
    )
}

/// Đọc file PCM f32 little-endian thành vector mẫu.
pub fn read_f32le(path: &Path) -> Result<Vec<f32>> {
    let bytes = std::fs::read(path)?;
    let mut out = Vec::with_capacity(bytes.len() / 4);
    for chunk in bytes.chunks_exact(4) {
        out.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
    }
    Ok(out)
}

/// Đếm số frame video thực tế (ffprobe `-count_frames`).
pub fn count_video_frames(t: &FfmpegTools, media: &Path) -> Result<u64> {
    let out = Command::new(&t.ffprobe)
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-count_frames",
            "-show_entries",
            "stream=nb_read_frames",
            "-of",
            "default=nw=1:nk=1",
        ])
        .arg(media)
        .output()
        .map_err(|e| DcError::Platform(format!("ffprobe count_frames lỗi: {e}")))?;
    let s = String::from_utf8_lossy(&out.stdout);
    s.trim()
        .parse::<u64>()
        .map_err(|_| DcError::Media(format!("không đọc được nb_read_frames từ: {s:?}")))
}

/// Phát hiện các "sự kiện" năng lượng (bíp) trong tín hiệu PCM:
/// trả về thời điểm bắt đầu (giây) của mỗi cụm vượt ngưỡng.
///
/// Dùng **bao hình theo khối** (đỉnh `|x|` trên cửa sổ ~10 ms) thay vì ngưỡng
/// biên độ tức thời — vì tín hiệu dao động (sine) sẽ "rơi" dưới ngưỡng mỗi nửa
/// chu kỳ nếu lấy mẫu thô.
pub fn detect_energy_events(samples: &[f32], sample_rate: u32, threshold: f32) -> Vec<f64> {
    if samples.is_empty() {
        return Vec::new();
    }
    let win = (sample_rate as usize / 100).max(1); // ~10 ms/khối
    let min_gap_blocks = ((sample_rate as usize / 20) / win).max(1); // 50 ms
    let min_len_blocks = ((sample_rate as usize / 200) / win).max(1); // 5 ms
    let nblocks = samples.len().div_ceil(win);

    let mut events = Vec::new();
    let mut in_event = false;
    let mut start_block = 0usize;
    let mut last_end_block = 0usize;
    for b in 0..nblocks {
        let lo = b * win;
        let hi = (lo + win).min(samples.len());
        let peak = samples[lo..hi].iter().fold(0f32, |m, &s| m.max(s.abs()));
        let loud = peak >= threshold;
        if loud && !in_event {
            in_event = true;
            start_block = b;
        } else if !loud && in_event {
            in_event = false;
            if b - start_block >= min_len_blocks {
                if events.is_empty() || (start_block - last_end_block) > min_gap_blocks {
                    events.push((start_block * win) as f64 / sample_rate as f64);
                }
                last_end_block = b;
            }
        }
    }
    if in_event && (events.is_empty() || (start_block - last_end_block) > min_gap_blocks) {
        events.push((start_block * win) as f64 / sample_rate as f64);
    }
    events
}

/// Thời điểm (giây) → `MediaTime`.
pub fn secs(t: f64) -> MediaTime {
    MediaTime::from_seconds_f64(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_events_finds_two_beeps() {
        // 1 giây @ 1000 Hz; bíp tại mẫu 500..560 và 800..860.
        let sr = 1000u32;
        let mut v = vec![0.0f32; 1000];
        for i in 500..560 {
            v[i] = 1.0;
        }
        for i in 800..860 {
            v[i] = 1.0;
        }
        let ev = detect_energy_events(&v, sr, 0.5);
        assert_eq!(ev.len(), 2);
        assert!((ev[0] - 0.5).abs() < 0.01);
        assert!((ev[1] - 0.8).abs() < 0.01);
    }
}
