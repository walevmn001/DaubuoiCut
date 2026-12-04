# COMPARISON_REPORT.md — Đối chiếu OpenCut Classic vs OpenCut mới (P3)

Nguồn:
- **Classic:** `sources/opencut-classic` @ `cf5e79e919144200294fb9fed22a222592a0aeea` (archived) — kiểm kê tại `CLASSIC_FEATURE_CATALOG.md`.
- **Mới (rewrite):** `sources/opencut` @ `e668010778568641babef2cc40be4703ae6916d6` — kiểm kê tại `OPENCUT_NEW_FEATURE_CATALOG.md`.

Phương pháp: so khớp tĩnh trên mã nguồn; không chạy runtime (Q-P0-1). Mọi kết luận kèm bằng chứng file/đường dẫn tới catalog tương ứng.

---

## 1. Chuẩn hóa taxonomy (P3-T1 `2e4bb738`)

Dùng **một taxonomy dùng chung** để đặt hai phiên bản lên cùng hệ quy chiếu. 14 nhóm, mỗi nhóm có ID ổn định:

| ID | Nhóm tính năng | Mô tả ngắn |
|---|---|---|
| F01 | Project & persistence | Tạo/mở/sửa/lưu project; định dạng & nơi lưu |
| F02 | Media ingest | Import/paste, metadata, thumbnail, waveform |
| F03 | Timeline & Track | Track, clip, thêm/xoá/di chuyển/split/duplicate |
| F04 | Clip editing ops | Snap, ripple, group move/resize, retime, bookmark, scene |
| F05 | Transform & Canvas | position/scale/rotate/opacity; canvas size/background |
| F06 | Audio | Volume/mute, separation, retime/pitch, mastering |
| F07 | Text/Subtitle/Transcription | Text element, SRT/ASS, auto-caption |
| F08 | Effects | Registry effect, tham số, GPU pass |
| F09 | Transitions | Chuyển cảnh giữa clip |
| F10 | Animation/Keyframes | Kênh, interpolation, bezier, graph editor |
| F11 | Preview & Playback | Viewport, play/seek/frame-step |
| F12 | Render & Export | Encode video/audio, format, quality |
| F13 | Undo/Redo & Command | Command pattern, history, shortcuts, clipboard, selection |
| F14 | Extensibility/Platform | Plugin, Editor API, scripting, MCP, headless, desktop/mobile/đa nền tảng |

## 2. Ma trận tính năng (P3-T2 `7a81dd27`)

Chú thích: ✅ có (implemented) · 🟡 partial/skeleton · ⚪ stub · ❌ không có (absent/not_found) · 🔵 planned (chỉ tuyên bố).

| ID | Nhóm | Classic (`cf5e79e9`) | OpenCut mới (`e6680107`) |
|---|---|---|---|
| F01 | Project & persistence | ✅ TProject/scenes/settings; IndexedDB + OPFS + migrations + quota (`project/types.ts`, `services/storage/*`) | 🔵 chưa có model/logic; chỉ có route `/` và `/editor` stub |
| F02 | Media ingest | ✅ upload/paste, thumbnail, waveform, cache (`media/*`, `services/*-cache`) | 🟡 chỉ script setup FFmpeg (`crates/media/setup`) — chưa có ingest |
| F03 | Timeline & Track | ✅ insert/move/split/delete/duplicate + track CRUD (`commands/timeline/**`) | 🟡 panel placeholder (`panels/timeline.rs`) |
| F04 | Clip editing ops | ✅ snap, ripple, group, bookmarks, scenes, retime | ❌ |
| F05 | Transform & Canvas | ✅ move/scale/rotate/opacity + canvas size/background | ❌ |
| F06 | Audio | ✅ volume/mute, separation, retime (soundtouchjs), mastering | ❌ |
| F07 | Text/Subtitle | ✅ text element, SRT/ASS, transcription caption | ❌ |
| F08 | Effects | 🟡 khung registry + GPU pipeline, ít built-in (blur) | ❌ |
| F09 | Transitions | ❌ not_found | ❌ |
| F10 | Animation/Keyframes | ✅ đầy đủ + bezier + graph editor | ❌ |
| F11 | Preview & Playback | ✅ viewport + play/seek/frame-step | 🟡 panel placeholder (`panels/preview.rs`) |
| F12 | Render & Export | 🟡 mp4/webm + audio (mediabunny), đang refactor | ❌ |
| F13 | Undo/Redo & Command | ✅ CommandManager + keybindings + clipboard + selection | ❌ |
| F14 | Extensibility/Platform | ❌ (không có plugin/API công khai); desktop GPUI rất sớm | 🔵 Editor API/plugins/MCP/headless/scripting/mobile `planned`; web+api scaffold; desktop skeleton |

**Tổng hợp ma trận:** Classic có **11/14 nhóm** ở mức dùng được (2 partial), thiếu Transitions + Extensibility. OpenCut mới có **0/14 nhóm** nghiệp vụ biên tập; chỉ có hạ tầng/khung (Tier A/B trong `OPENCUT_NEW_FEATURE_CATALOG.md §12`).

## 3. Phân tích thay đổi kiến trúc & data model (P3-T3 `5039f4fb`)

### 3.1 Kiến trúc tổng thể
| Khía cạnh | Classic | OpenCut mới |
|---|---|---|
| Web framework | Next.js 16 App Router + React 19 + Turborepo (Bun) | TanStack Start/Router + Vite 8 + React 19 (Cloudflare Workers) |
| Backend | API routes Next + Drizzle/Postgres/Redis (self-host) | Elysia trên Cloudflare Workers (chỉ health/echo) |
| Lõi xử lý | Rust core thật: `rust/crates/{bridge,compositor,effects,gpu,masks,time}` + WASM (`opencut-wasm`) | Chưa có lõi Rust; workspace chỉ chứa `apps/desktop` |
| Desktop | GPUI (`apps/desktop`) — bắt đầu | GPUI (`apps/desktop`) — cửa sổ + panel rỗng |
| Đóng gói web | OpenNext/Cloudflare | Cloudflare Vite plugin |
| UI kit | component nội bộ trong `apps/web/src/core`, `components/**` | shadcn/ui (56) cho web + GPUI primitives cho desktop |
| Build system | Turborepo + Bun | moonrepo + proto (moon 2.3.3, bun 1.3.11, rust 1.97.0) |

### 3.2 Data model
| Khía cạnh | Classic | OpenCut mới |
|---|---|---|
| Project | `TProject { metadata, scenes[], currentSceneId, settings, version, timelineViewState }` | ❌ chưa có |
| Timeline | `SceneTracks { overlay[], main, audio[] }`; `TimelineElement` 7 loại; `TrackType` 5 loại | ❌ chưa có |
| Thời gian | `MediaTime` (tick nguyên, 120.000 tick/s), `FrameRate` rationale — qua Rust/WASM | ❌ chưa có |
| Command | `BaseCommand`/`BatchCommand` + `CommandManager` | ❌ chưa có |
| Keyframe | channel Number/Color/Discrete; interpolation linear/hold/bezier; tangent modes | ❌ chưa có |
| Persistence | IndexedDB + OPFS + migrations (v9–v25) + quota | ❌ chưa có |

**Nhận xét:** Cả hai phiên bản **không chia sẻ** data model. Classic có hệ kiểu hoàn chỉnh (đã migrate sang `MediaTime` integer + Rust/WASM compositor). OpenCut mới **chưa** định nghĩa bất kỳ kiểu dữ liệu nào.

### 3.3 Điểm chung duy nhất
- Cùng nhà phát triển/định hướng: Rust core + GPUI desktop + "một codebase đa nền tảng" (mục tiêu).
- Cùng triết lý tách UI shell khỏi logic và dùng **command pattern** (Classic đã làm; mới tuyên bố trong README nhưng chưa có code).
- `changelog/0.1.0–0.3.0.md` trong repo mới thực chất mô tả **Classic** (xem P2 §10).

## 4. Tính năng thiếu / mới / thay đổi (P3-T4 `398384b5`)

### 4.1 Classic có, OpenCut mới CHƯA có (khoảng trống lớn)
Toàn bộ nghiệp vụ: F01 Project/storage, F02 media ingest, F03 timeline/track, F04 clip ops, F05 transform/canvas, F06 audio, F07 text/subtitle/transcription, F08 effects (khung), F10 keyframes, F11 playback, F12 export, F13 history/shortcuts.

### 4.2 OpenCut mới "có" (nhưng chỉ là khung/hạ tầng)
- Web/API/desktop scaffold; moon+proto build; CI; script build FFmpeg LGPL; hai UI kit; theme OKLCH.
- **Chưa** có gì để gọi là "tính năng người dùng cuối".

### 4.3 "Mới" theo nghĩa *tuyên bố* (chưa có code) — định hướng
- Editor API (F14), plugin-first architecture, first-class third-party plugins.
- MCP server cho AI agents.
- Headless mode (automation/batch rendering).
- Scripting tab trong editor.
- "Desktop, mobile, browser từ một codebase (Rust core)".

### 4.4 Thay đổi (khác biệt cần lưu ý)
- Đóng gói/hạ tầng đổi: Turborepo→moonrepo/proto; Next→TanStack Start; API Next→Elysia/Workers.
- Chiến lược xử lý nền tảng: Classic đã có Rust/WASM compositor chạy trong web; mới dự kiến Rust core "native-first" nhưng chưa có.

### 4.5 Điểm yếu của Classic (cơ hội cho sản phẩm riêng)
- Effects built-in quá ít (chỉ blur); **không có Transitions**.
- Track lock, slip/slide: not_found.
- Export đang refactor (unstable); phụ thuộc thư viện web (mediabunny/soundtouchjs) với license cần kiểm (Q-P0-4).
- Không có API/plugin công khai (khó mở rộng).

## 5. Đề xuất lựa chọn kỹ thuật cho DaubuoiCut (P3-T5 `66021933`)

> Đây là **đề xuất định hướng**; chi tiết hóa ở P5 (engine spec) và P6 (product spec). Nguyên tắc: học từ Classic (đã chứng minh) nhưng tránh các điểm yếu của cả hai.

| Mảng | Đề xuất | Lý do / nguồn |
|---|---|---|
| Nền tảng đích | **Windows Desktop native** (theo yêu cầu sản phẩm) | Sản phẩm yêu cầu là app desktop Windows; không sao chép kiến trúc web-only của Classic |
| Lõi xử lý | **Rust core** tách UI (theo hướng OpenCut mới) | Tận dụng định hướng "one codebase"; tránh business logic trong web như Classic |
| UI | Tự thiết kế (P7 bàn giao yêu cầu UI/UX, không áp đặt) | Project yêu cầu chủ dự án tự thiết kế UI/UX |
| Timebase | **Integer timebase** kiểu `MediaTime` (tick, chia hết cho frame rate chuẩn) + `FrameRate` rational | Classic đã chuyển sang cách này để tránh sai số dấu phẩy động |
| Data model | Tham chiếu `SceneTracks {overlay, main, audio}` + `TimelineElement` phân loại | Mô hình rõ ràng, enforce cấu trúc ở mức type |
| Command/Undo | **Command pattern** + CommandManager (batch, ripple, selection snapshot) | Classic đã kiểm chứng; cần cho undo/redo tin cậy |
| Media decode/encode | **FFmpeg** (như hướng mới, LGPL shared) thay vì WebCodecs-only | Desktop native cần decode đa định dạng mạnh; lưu ý license LGPL |
| Compositing/GPU | GPU pipeline dạng pass (shader registry) như Classic (`rust/crates/gpu`) | Cho effects/masks hiệu năng cao |
| Effects/Transitions | **Bổ sung** transitions (Classic thiếu) + nhiều effect built-in | Lấp khoảng trống cạnh tranh |
| Extensibility | Thiết kế **Editor API + plugin boundary** ngay từ đầu | Học từ OpenCut mới (aspiration) để không phải refactor sau |
| License | Kiểm soát giấy phép (FFmpeg LGPL, tránh GPL; xử lý Q-P0-4) | Tránh rủi ro phân phối thương mại |

## 6. Kết luận (P3-T6 `9e3e8787`)

1. **Đối chiếu gần như một chiều:** OpenCut mới (SHA `e6680107`) hiện **không có** tính năng biên tập nào; mọi hàng "hành vi" của ma trận P3 thuộc về Classic.
2. **Classic là nguồn tri thức kỹ thuật chính** (data model, MediaTime, command, keyframes, timeline ops, export pipeline) — đã kiểm kê đầy đủ ở P1.
3. **OpenCut mới là nguồn định hướng kiến trúc** (Rust core đa nền tảng, plugin-first, Editor API, MCP/headless/scripting) — dùng cho P5/P7, không dùng làm tham chiếu hành vi.
4. **Khoảng trống chiến lược cho DaubuoiCut:** Transitions, effects phong phú, track lock/slip-slide, Editor API/plugin — có thể là điểm khác biệt.
5. **Rủi ro cần theo dõi:** license thư viện (Q-P0-4), biến động repo mới (Q-P0-3), giới hạn shallow clone (Q-P0-5).

**Đầu vào cho các phase sau:** P4 phân tích thuật toán (nguồn: Classic + FFmpeg), P5 thiết kế engine (kết hợp Classic model + định hướng mới), P6 product spec (điểm khác biệt + license), P7 UI/UX & roadmap.
