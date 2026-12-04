//! Probe FFmpeg (T918): kiểm tra metadata, codec và khả năng giải mã video/audio.
//!
//! Sinh clip A/V kiểm thử bằng ffmpeg, probe bằng ffprobe, giải mã 1 frame và audio PCM.

use std::path::PathBuf;

use dc_probes::{generate_av_clip, tools};
use dc_platform::EngineConfig;

fn main() {
    let cfg = EngineConfig::default();
    dc_platform::logging::init(&cfg);

    let t = tools();
    println!("== Probe FFmpeg ==");
    println!(
        "available: {}",
        if t.available() { "true" } else { "false" }
    );
    match t.version() {
        Ok(v) => println!("version  : {v}"),
        Err(e) => {
            eprintln!("FATAL: {e}");
            std::process::exit(2);
        }
    }

    let out_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../probe-out");
    std::fs::create_dir_all(&out_dir).expect("tạo probe-out");
    let clip = out_dir.join("probe_av.mp4");
    let frame = out_dir.join("probe_frame.png");
    let pcm = out_dir.join("probe_audio.f32le");

    println!("generating test clip -> {}", clip.display());
    if let Err(e) = generate_av_clip(&t, &clip) {
        eprintln!("FATAL: sinh clip thất bại: {e}");
        std::process::exit(2);
    }

    let probe = match t.probe(&clip) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("FATAL: probe thất bại: {e}");
            std::process::exit(2);
        }
    };
    println!("format   : {}", probe.format_name);
    println!(
        "duration : {:?}",
        probe.duration.map(|d| d.as_seconds_f64())
    );
    println!("size     : {:?} bytes", probe.size_bytes);
    for s in &probe.streams {
        println!(
            "  stream #{} {:?} codec={} {}x{} fps={:?} sr={:?} ch={:?} decodable={}",
            s.index,
            s.kind,
            s.codec,
            s.width.unwrap_or(0),
            s.height.unwrap_or(0),
            s.frame_rate,
            s.sample_rate,
            s.channels,
            s.decodable
        );
    }

    // Giải mã 1 frame.
    if let Err(e) = t.decode_frame(&clip, dc_foundation::MediaTime::from_seconds_f64(0.5), &frame)
    {
        eprintln!("FATAL: decode frame thất bại: {e}");
        std::process::exit(2);
    }
    let frame_size = std::fs::metadata(&frame).map(|m| m.len()).unwrap_or(0);
    println!("decoded frame -> {} ({} bytes)", frame.display(), frame_size);

    // Giải mã audio PCM.
    match t.decode_audio_pcm(&clip, 48_000, &pcm) {
        Ok(samples) => println!("decoded audio samples: {samples} (@48kHz mono)"),
        Err(e) => {
            eprintln!("FATAL: decode audio thất bại: {e}");
            std::process::exit(2);
        }
    }

    let has_video = probe.primary_video().is_some();
    let has_audio = probe.primary_audio().is_some();
    let ok = has_video && has_audio && frame_size > 0;
    println!("RESULT: {}", if ok { "PASS" } else { "FAIL" });
    if !ok {
        std::process::exit(1);
    }
}
