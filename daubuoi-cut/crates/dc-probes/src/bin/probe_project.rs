//! Probe tích hợp Project + Media Engine (T922–T936).
//!
//! Kiểm chứng thực tế (không mock):
//! - Round-trip `.dbcutwork` (thư mục) và bundle `.dbcut` (ZIP + checksum).
//! - Migration registry (additive + có bước tường minh).
//! - Autosave + crash recovery (mtime).
//! - Media import content-addressed (dedupe theo BLAKE3) + probe metadata.
//! - Waveform từ PCM giải mã; thumbnail + proxy qua FFmpeg; LRU cache theo quota.

use std::path::PathBuf;

use dc_foundation::MediaTime;
use dc_media::{LruCache, MediaKind, MediaPool, MediaState, ThumbnailSpec, WaveformData};
use dc_probes::{generate_av_clip, read_f32le, tools};
use dc_project::{
    document::ProjectDocument, format, migration::MigrationRegistry, persist,
};
use dc_timeline::{
    Element, ElementKind, ElementSource, ParamBag, RetimeConfig, SceneTracks, Track, TrackKind,
    TrackState, Transform, TrimRange,
};

fn main() {
    let cfg = dc_platform::EngineConfig::default();
    dc_platform::logging::init(&cfg);

    let t = tools();
    let mut ok = true;
    let mut check = |name: &str, pass: bool| {
        println!("  [{}] {}", if pass { "PASS" } else { "FAIL" }, name);
        ok &= pass;
    };

    let out_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../probe-out");
    std::fs::create_dir_all(&out_dir).expect("tạo probe-out");
    let work = out_dir.join("proj_probe.dbcutwork");
    let bundle = out_dir.join("proj_probe.dbcut");
    let _ = std::fs::remove_dir_all(&work);

    // ---- Project Engine: document + track/element ----
    println!("== Probe Project & Media Engine ==");
    let mut doc = ProjectDocument::new("Probe Project");
    doc.scenes[0].tracks = SceneTracks {
        main: vec![Track {
            id: dc_foundation::TrackId::new(),
            kind: TrackKind::Video,
            elements: vec![Element {
                id: dc_foundation::ElementId::new(),
                name: "clip-1".into(),
                kind: ElementKind::Media,
                start_time: MediaTime::ZERO,
                duration: MediaTime::from_seconds_f64(2.0),
                source: ElementSource::Media {
                    media_id: dc_foundation::MediaId::new(),
                },
                trim: TrimRange::new(MediaTime::ZERO, MediaTime::from_seconds_f64(2.0)),
                retime: RetimeConfig::default(),
                transform: Transform::default(),
                params: ParamBag::new(),
                animations: vec![],
                effects: vec![],
                transitions_in: None,
                transitions_out: None,
                z_index: 0,
                enabled: true,
            }],
            state: TrackState::default(),
        }],
        ..Default::default()
    };
    check("document hợp lệ", doc.validate().is_ok());

    // ---- Định dạng .dbcutwork ----
    check("save_workdir", format::save_workdir(&doc, &work).is_ok());
    let reg = MigrationRegistry::with_defaults();
    match format::load_workdir(&work, &reg) {
        Ok(back) => check("round-trip .dbcutwork", back == doc),
        Err(e) => {
            println!("  load_workdir lỗi: {e}");
            check("round-trip .dbcutwork", false);
        }
    }
    check(
        "cache/ + autosave/ được tạo",
        work.join("cache").is_dir() && work.join("autosave").is_dir(),
    );

    // ---- Định dạng bundle .dbcut ----
    check("save_bundle", format::save_bundle(&doc, &bundle).is_ok());
    match format::load_bundle(&bundle, &reg) {
        Ok(back) => check("round-trip .dbcut (checksum hợp lệ)", back == doc),
        Err(e) => {
            println!("  load_bundle lỗi: {e}");
            check("round-trip .dbcut (checksum hợp lệ)", false);
        }
    }
    match format::load_any(&bundle, &reg) {
        Ok(_) => check("load_any nhận dạng bundle", true),
        Err(e) => {
            println!("  load_any lỗi: {e}");
            check("load_any nhận dạng bundle", false);
        }
    }

    // ---- Migration ----
    let mut old = serde_json::json!({"format_version": 0, "metadata": {"name": "old"}});
    match reg.migrate_document(&mut old) {
        Ok(v) => check(
            "migration 0 -> FORMAT_VERSION (additive)",
            v == dc_project::FORMAT_VERSION,
        ),
        Err(e) => {
            println!("  migrate lỗi: {e}");
            check("migration 0 -> FORMAT_VERSION (additive)", false);
        }
    }

    // ---- Autosave + recovery ----
    let project_json = work.join("project.json");
    let autosave_json = persist::autosave_path(&work);
    std::thread::sleep(std::time::Duration::from_millis(10));
    let wrote = persist::write_autosave(&work, &doc).is_ok();
    let recovered = persist::recovery_check(&project_json, &autosave_json)
        .unwrap_or(None)
        .is_some();
    check("write_autosave + recovery_check phát hiện bản mới hơn", wrote && recovered);

    // ---- Media Engine (cần FFmpeg) ----
    if !t.available() {
        println!("FATAL: không có FFmpeg ⇒ bỏ qua phần media");
        std::process::exit(3);
    }
    let clip = out_dir.join("proj_probe_av.mp4");
    if let Err(e) = generate_av_clip(&t, &clip) {
        println!("FATAL: sinh clip lỗi: {e}");
        std::process::exit(2);
    }

    let mut pool = MediaPool::new();
    match pool.import_path(&t, &clip) {
        Ok((id, is_new)) => {
            check("media import (asset mới)", is_new);
            // dedupe: import lần hai ⇒ cùng id, không thêm mới.
            match pool.import_path(&t, &clip) {
                Ok((id2, is_new2)) => check(
                    "dedupe theo content-hash (BLAKE3)",
                    id2 == id && !is_new2 && pool.len() == 1,
                ),
                Err(e) => {
                    println!("  import lần 2 lỗi: {e}");
                    check("dedupe theo content-hash (BLAKE3)", false);
                }
            }
            let asset = pool.find(id).unwrap();
            check(
                "probe metadata (video+audio, can_decode)",
                asset.kind == MediaKind::Video
                    && asset.state == MediaState::Ready
                    && asset
                        .probe
                        .as_ref()
                        .map(|p| p.video.is_some() && p.audio.is_some() && p.can_decode)
                        .unwrap_or(false),
            );
            check(
                "hash dài 64 ký tự",
                asset.source.content_hash.len() == 64,
            );

            // Media Identity / relink: giữ hash làm bằng chứng.
            let relink = pool.relink(id, &clip);
            check("relink tới đường dẫn hợp lệ", relink.is_ok());

            // Offline handling.
            check(
                "đánh dấu Offline",
                pool.set_state(id, MediaState::Offline).is_ok()
                    && pool.find(id).unwrap().state == MediaState::Offline,
            );
            let _ = pool.set_state(id, MediaState::Ready);
        }
        Err(e) => {
            println!("FATAL: media import lỗi: {e}");
            std::process::exit(2);
        }
    }

    // ---- Waveform (peak + RMS) ----
    let pcm = out_dir.join("proj_probe_audio.f32le");
    match t.decode_audio_pcm(&clip, 48_000, &pcm) {
        Ok(n) => match read_f32le(&pcm) {
            Ok(samples) => {
                let wf = WaveformData::compute(&samples, 48_000, 20);
                check(
                    "waveform peak+RMS từ PCM giải mã",
                    n > 0 && wf.bucket_count() > 0 && wf.peaks.len() == wf.rms.len(),
                );
            }
            Err(e) => {
                println!("  đọc PCM lỗi: {e}");
                check("waveform peak+RMS từ PCM giải mã", false);
            }
        },
        Err(e) => {
            println!("  decode audio lỗi: {e}");
            check("waveform peak+RMS từ PCM giải mã", false);
        }
    }

    // ---- Thumbnail ----
    let spec = ThumbnailSpec::at(MediaTime::from_seconds_f64(0.5), 256);
    let thumb = out_dir.join("proj_probe_thumb.jpg");
    let thumb_ok = t
        .decode_frame_scaled(&clip, spec.time, spec.width, &thumb)
        .is_ok()
        && std::fs::metadata(&thumb).map(|m| m.len() > 0).unwrap_or(false);
    check(
        &format!("thumbnail {}px (decode_frame_scaled)", spec.width),
        thumb_ok,
    );

    // ---- Proxy ----
    let proxy = out_dir.join("proj_probe_proxy.mp4");
    let proxy_ok = t.transcode_proxy(&clip, 320, &proxy).is_ok()
        && std::fs::metadata(&proxy).map(|m| m.len() > 0).unwrap_or(false);
    check("proxy transcode H.264 320px", proxy_ok);

    // ---- Cache LRU quota ----
    let mut cache = LruCache::new(1000);
    cache.insert("a", 600);
    cache.insert("b", 600); // vượt quota ⇒ evict LRU (a)
    let cache_ok = cache.used_bytes() == 600 && cache.contains("b") && !cache.contains("a");
    check("cache LRU evict theo quota", cache_ok);

    drop(check);
    println!("RESULT: {}", if ok { "PASS" } else { "FAIL" });
    if !ok {
        std::process::exit(1);
    }
}
