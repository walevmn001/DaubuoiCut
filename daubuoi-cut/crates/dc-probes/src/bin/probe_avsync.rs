//! Probe Audio & A/V sync (T920).
//!
//! Không có thiết bị âm thanh trong sandbox ⇒ kiểm tra **offline**: giải mã audio PCM,
//! phát hiện vị trí tiếng bíp đã biết (t=0.5s, 1.5s) và đo độ lệch; đồng thời đối chiếu
//! số frame video thực tế với `FrameRate::frame_count` (kế thừa `ENGINE_SPEC §7.2`).

use std::path::PathBuf;

use dc_foundation::FrameRate;
use dc_probes::{count_video_frames, detect_energy_events, generate_av_clip, read_f32le, tools};

fn main() {
    let t = tools();
    println!("== Probe Audio & A/V sync (offline) ==");
    if !t.available() {
        eprintln!("FATAL: FFmpeg không khả dụng");
        std::process::exit(2);
    }

    let out_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../probe-out");
    std::fs::create_dir_all(&out_dir).expect("tạo probe-out");
    let clip = out_dir.join("probe_avsync.mp4");
    let pcm = out_dir.join("probe_avsync.f32le");

    generate_av_clip(&t, &clip).expect("sinh clip");

    let probe = t.probe(&clip).expect("probe");
    let fps = probe
        .primary_video()
        .and_then(|s| s.frame_rate)
        .unwrap_or(FrameRate::FPS_30);
    let duration = probe.duration.expect("duration");

    // --- A/V sync: đo vị trí bíp so với kỳ vọng ---
    let sr = 48_000u32;
    let samples = t.decode_audio_pcm(&clip, sr, &pcm).expect("decode audio");
    let pcm_data = read_f32le(&pcm).expect("đọc pcm");
    println!("audio samples decoded: {samples} (pcm read: {})", pcm_data.len());

    let events = detect_energy_events(&pcm_data, sr, 0.3);
    let expected = [0.5f64, 1.5f64];
    println!("detected beep times (s): {events:?}");
    println!("expected beep times (s): {expected:?}");

    let mut max_offset = 0.0f64;
    if events.len() >= expected.len() {
        for (e, x) in events.iter().zip(expected.iter()) {
            max_offset = max_offset.max((e - x).abs());
        }
    }
    let sync_ok = events.len() >= 2 && max_offset < 0.05; // < 50 ms
    println!("max A/V offset: {:.1} ms (ngưỡng 50 ms)", max_offset * 1000.0);

    // --- Frame count: đối chiếu lý thuyết vs thực tế ---
    let expected_frames = fps.frame_count(duration);
    let actual_frames = count_video_frames(&t, &clip).expect("count frames") as i64;
    println!(
        "fps={:?} duration={:.3}s  frame_count(lý thuyết)={}  nb_read_frames(thực tế)={}",
        fps,
        duration.as_seconds_f64(),
        expected_frames,
        actual_frames
    );
    // Cho phép lệch 1 frame (container/offset).
    let frames_ok = (expected_frames - actual_frames).abs() <= 1;
    println!("frame count match: {frames_ok}");

    let ok = sync_ok && frames_ok;
    println!("RESULT: {}", if ok { "PASS" } else { "FAIL" });
    if !ok {
        std::process::exit(1);
    }
}
