# ROADMAP_AND_BACKLOG.md — Lộ trình MVP & Backlog phát triển (P7)

> Nguồn: `ENGINE_SPEC.md` (P5), `PRODUCT_SPEC.md` (P6), `UI_UX_REQUIREMENTS.md` (P7).
> Mục tiêu: chuyển bộ nghiên cứu thành **kế hoạch thi công** — roadmap MVP theo mốc và backlog có **dependency** rõ ràng.
> Lưu ý: đây là kế hoạch kỹ thuật, **không** kèm ước lượng thời gian.

---

## 1. Lộ trình MVP & các giai đoạn mở rộng (P7-T3 `be8d2f08`)

### 1.1 Nguyên tắc xếp lịch
- Xây **theo chiều dọc** (vertical slice): mỗi mốc tạo ra một luồng chạy được từ UI → engine → output.
- **Nền tảng trước**: timebase/command/project phải xong trước mọi thứ (không thể làm ngược).
- Bám ma trận phụ thuộc crate (`ENGINE_SPEC.md §10.2`) — không làm tầng trên trước tầng dưới.

### 1.2 Các mốc MVP (M0–M8)
| Mốc | Tên | Nội dung chính | Kết quả kiểm chứng được | Phụ thuộc |
|---|---|---|---|---|
| **M0** | Foundation | `dc-foundation` (Timebase/Id/math/error), `dc-core-api`, `dc-platform` skeleton, `dc-project` (format + migration + autosave), `dc-command` (history), `dc-session` | Lưu/mở project roundtrip; undo/redo chạy; test timebase pass | — |
| **M1** | Media + Timeline core | `dc-media` (import/probe/thumbnail), `dc-timeline` (track/clip CRUD), preview khung tối thiểu (`dc-video` render 1 layer), `dc-bridge` + UI shell thô | Import clip → đặt lên timeline → thấy frame | M0 |
| **M2** | Editing ops | split/move/trim/snap/ripple + group move; playhead/seek/frame-step; clipboard/selection | Cắt/ghép chính xác frame; undo từng bước | M1 |
| **M3** | Transform + Audio | `dc-video` transform/canvas/fit; `dc-audio` (mix graph, playback, volume/pan/fade, WASAPI) | Đổi transform thấy ngay; audio phát đồng bộ | M1 |
| **M4** | Effects + Transitions | `dc-effects` registry + built-in; **Transition Engine** (cross-dissolve/wipe/... ) + crossfade audio | Áp effect + transition, xem preview | M3 |
| **M5** | Animation/Keyframes | `dc-animation` (channel/keyframe/bezier) + graph editor (UI) | Animate transform/param bằng keyframe | M3 |
| **M6** | Export + Batch | `dc-render` export FFmpeg (MP4/WebM), preset, queue, **headless CLI** | Xuất file hợp lệ (ffprobe parse); CLI render | M2, M3 (cần audio+video ổn định) |
| **M7** | Text/Subtitle | Text element + SRT/ASS import/export | Thêm phụ đề & xuất kèm | M3, M6 |
| **M8** | Plugin/API + Hardening | `dc-plugin-host` (sandbox), Editor API công khai, tối ưu hiệu năng, a11y/i18n | Nạp plugin mẫu; đạt chỉ tiêu NFR §3 (P6) | M4, M5, M6 |

> **MVP = M0–M6** (đủ luồng import→dựng→effect/transition→xuất). M7–M8 có thể phát hành sau (v1.0/v1.1) nhưng kiến trúc đã sẵn.

### 1.3 Giai đoạn mở rộng (sau v1)
| GĐ | Nội dung | Ghi chú |
|---|---|---|
| **v1.1** | Color management/HDR, LUT, scopes; proxy workflow; template project | Tận dụng compositor |
| **v1.2** | ASR auto-caption, dịch phụ đề; audio mastering nâng cao | Có thể là plugin |
| **v1.3** | Motion graphics (shape/text animation), node-based effects | Mở rộng `dc-effects` |
| **v2.0** | Đa nền tảng (Linux/macOS) từ Rust core; mobile companion | Kiến trúc đã hỗ trợ |
| **v2.x** | Cloud/collab (tùy chọn), render farm qua headless | Ngoài scope v1 |

---

## 2. Backlog phát triển có dependency (P7-T4 `c5621830`)

### 2.1 Cách đọc
- **ID:** BL-xxx. **Maps:** F (taxonomy P3). **Mốc:** mốc MVP chứa nó. **Dep:** ID phải xong trước. **P:** M/S/C (Must/Should/Could).
- Backlog là **các hạng mục thi công** (không phải task nghiên cứu P0–P7).

### 2.2 Backlog (nhóm theo mốc)
| ID | Hạng mục | F | Mốc | P | Dep |
|---|---|---|---|---|---|
| BL-001 | `dc-foundation`: MediaTime/FrameRate/Id/error/log | F03 | M0 | M | — |
| BL-002 | `dc-core-api`: trait giữa các engine + DTO | — | M0 | M | BL-001 |
| BL-003 | `dc-platform`: file IO atomic, thread pool, wgpu device, FFmpeg binding | F12 | M0 | M | BL-001 |
| BL-004 | `dc-project`: ProjectDocument + `.dbcutwork`/`.dbcut` + migration + autosave/recovery | F01 | M0 | M | BL-001,BL-003 |
| BL-005 | `dc-command`: CommandManager (history/batch/preview overlay) | F13 | M0 | M | BL-001,BL-004 |
| BL-006 | `dc-session` + `dc-bridge` API khung + event stream | F01,F14 | M0 | M | BL-002,BL-004,BL-005 |
| BL-007 | `dc-media`: import + probe (FFmpeg) + content-hash + relink | F02 | M1 | M | BL-003 |
| BL-008 | `dc-media`: derived (thumbnail/filmstrip/waveform/proxy) + cache | F02 | M1 | M | BL-007 |
| BL-009 | `dc-timeline`: SceneTracks + track/clip CRUD + overlap policy | F03 | M1 | M | BL-005 |
| BL-010 | `dc-video`: render 1 layer + preview surface (wgpu) | F11 | M1 | M | BL-003,BL-009 |
| BL-011 | UI shell thô + viewport + timeline view (theo `UI_UX_REQUIREMENTS.md`) | F11 | M1 | M | BL-006,BL-010 |
| BL-012 | Editing ops: split/move/trim + snap + ripple | F03,F04 | M2 | M | BL-009 |
| BL-013 | Slip/slide/roll + group move + markers/bookmarks | F04 | M2 | S | BL-012 |
| BL-014 | Playback scheduler + frame-accurate seek/frame-step | F11 | M2 | M | BL-010 |
| BL-015 | Clipboard + selection + shortcut system | F13 | M2 | M | BL-005 |
| BL-016 | `dc-video` transform + canvas + fit modes | F05 | M3 | M | BL-010 |
| BL-017 | `dc-audio` mix graph + playback (WASAPI) + latency compensation | F06 | M3 | M | BL-003 |
| BL-018 | Audio volume/pan/mute/solo/fade + automation đọc từ keyframe | F06 | M3 | M | BL-017,BL-021* |
| BL-019 | Retime giữ pitch (SoundTouch) sau trait `TimeStretcher` | F06 | M3 | S | BL-017 |
| BL-020 | `dc-effects`: registry + pass-graph + built-in (blur/color/sharpen/LUT…) | F08 | M4 | M | BL-016 |
| BL-021 | `dc-animation`: channel/keyframe/bezier + sampling | F10 | M4/M5 | M | BL-001 |
| BL-022 | **Transition Engine** + built-in (cross-dissolve/dip/wipe/slide/zoom/blur/luma) + crossfade audio | F09 | M4 | M | BL-016,BL-017,BL-021 |
| BL-023 | Graph editor (UI) + keyframe thao tác | F10 | M5 | M | BL-021,BL-011 |
| BL-024 | `dc-render`: render graph + FFmpeg export (MP4/WebM) + preset | F12 | M6 | M | BL-016,BL-017,BL-022 |
| BL-025 | Export queue + cancel + progress | F12 | M6 | M | BL-024 |
| BL-026 | **Headless CLI** (`daubuoi-cut render`) | F14 | M6 | M | BL-024 |
| BL-027 | HW encode (NVENC/QSV/AMF) sau trait `VideoEncoder` | F12 | M6 | S | BL-024 |
| BL-028 | Text element + rendering | F07 | M7 | M | BL-016 |
| BL-029 | SRT/ASS import/export | F07 | M7 | S | BL-028 |
| BL-030 | `dc-plugin-host` sandbox + capability | F14 | M8 | M | BL-006 |
| BL-031 | Editor API công khai + SDK mẫu (plugin effect/transition) | F14 | M8 | S | BL-030 |
| BL-032 | Performance hardening (đạt NFR P-01..P-08) | — | M8 | M | BL-024 |
| BL-033 | a11y + i18n VI/EN | — | M8 | M | BL-011 |
| BL-034 | License compliance: dynamic-link FFmpeg/SoundTouch + `cargo-deny` + NOTICE | — | M0→M6 | M | BL-003 |
| BL-035 | CI/CD: build, test, golden frames, perf regression gate | — | M0→M8 | M | BL-001 |

> `*` BL-018 phụ thuộc BL-021 (automation dùng keyframe). Vì vậy BL-021 (core animation) cần có **phần sampling** sớm (trong M3) dù graph editor UI ở M5.

### 2.3 Đồ thị phụ thuộc rút gọn (mermaid)
```mermaid
flowchart LR
  B1[BL-001 foundation] --> B2[BL-002 core-api]
  B1 --> B3[BL-003 platform]
  B1 --> B4[BL-004 project]
  B3 --> B4
  B4 --> B5[BL-005 command]
  B2 --> B6[BL-006 session+bridge]
  B4 --> B6
  B5 --> B6
  B6 --> B11[BL-011 UI shell]
  B3 --> B7[BL-007 media import]
  B7 --> B8[BL-008 derived]
  B5 --> B9[BL-009 timeline]
  B3 --> B10[BL-010 video 1-layer]
  B9 --> B10
  B10 --> B11
  B9 --> B12[BL-012 editing ops]
  B10 --> B16[BL-016 transform/canvas]
  B3 --> B17[BL-017 audio]
  B16 --> B20[BL-020 effects]
  B1 --> B21[BL-021 animation]
  B16 --> B22[BL-022 transitions]
  B17 --> B22
  B21 --> B22
  B16 --> B24[BL-024 render/export]
  B17 --> B24
  B22 --> B24
  B24 --> B26[BL-026 headless CLI]
  B24 --> B32[BL-032 perf]
  B6 --> B30[BL-030 plugin host]
```

### 2.4 Ưu tiên & đường găng (critical path)
- **Đường găng MVP:** BL-001 → BL-004 → BL-005 → BL-009 → BL-010 → BL-016 → BL-022 → BL-024 → BL-026.
- **Rủi ro cao (cần spike sớm):** FFmpeg build LGPL + encode tránh GPL (BL-034, BL-024); A/V sync (BL-017/BL-014); GPU compositor đa nền tảng (BL-010/BL-016); decode hiệu năng cao (BL-007).

---

## 3. Truy vết task P7 → mục
| Task P7 | Mục |
|---|---|
| `0e19e3df` Yêu cầu UX không áp đặt thiết kế | `UI_UX_REQUIREMENTS.md §1–§4` |
| `17ba1cc1` Bàn giao UI/UX Requirements | `UI_UX_REQUIREMENTS.md §5` |
| `be8d2f08` Roadmap MVP & giai đoạn mở rộng | `ROADMAP_AND_BACKLOG.md §1` |
| `c5621830` Backlog phát triển có dependency | `ROADMAP_AND_BACKLOG.md §2` |

*Nghiệm thu & khóa baseline: xem `RESEARCH_ACCEPTANCE.md`.*
