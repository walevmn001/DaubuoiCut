# ENGINE_SPEC.md — Đặc tả Engine độc lập cho DaubuoiCut (P5)

> **Mục tiêu:** Thiết kế **engine độc lập** (độc lập với UI) cho phần mềm chỉnh sửa video Windows Desktop **DaubuoiCut**, kế thừa các thành phần đã kiểm chứng của OpenCut Classic (`cf5e79e9`) và định hướng kiến trúc của OpenCut mới (`e6680107`), đồng thời **lấp các khoảng trống** (Transitions, Plugin API, effects phong phú, headless/CLI).
>
> **Đầu vào:** `ALGORITHM_REPORT.md` (P4), `COMPARISON_REPORT.md` (P3), `CLASSIC_FEATURE_CATALOG.md` (P1), `DECISION_LOG.md` (D-003, D-006).
>
> **Nguyên tắc bất biến:** spec này **không** mô tả UI. UI/UX là yêu cầu đầu vào ở P7; engine phải **độc lập**, giao tiếp qua boundary ổn định. Mọi thiết kế phải tất định (deterministic), kiểm thử được, và không phụ thuộc framework web.

---

## 0. Tổng quan & phạm vi (P5-T1 `d987ebc4`)

### 0.1 Tính chất cốt lõi của engine
| Thuộc tính | Yêu cầu |
|---|---|
| **Độc lập UI** | Engine không import UI toolkit; giao tiếp qua **Engine API** (in-process C ABI + IPC message). UI thay được mà không đụng engine. |
| **Tất định** | Cùng project + cùng input + cùng seed ⇒ cùng output frame (bit-exact cho timeline/mixing; sai số cho phép ở bước encode). |
| **Nền tảng** | Windows Desktop (x64/arm64) là đích chính; core viết bằng **Rust** để tái dùng cho nền tảng khác (Linux/macOS/headless). |
| **Không phá hủy dữ liệu** | Mọi thao tác biên tập đi qua **Command** (undo/redo). Không sửa file nguồn. |
| **Mở rộng được** | **Plugin boundary** + Editor API ngay từ đầu (khác Classic). |

### 0.2 Mô hình phân tầng (layers)
```
┌──────────────────────────────────────────────────────────────┐
│ UI Shell (Windows native, do chủ dự án thiết kế - P7)         │   ← ngoài phạm vi P5
├──────────────────────────────────────────────────────────────┤
│ Engine API / Bridge  (C ABI + serialized messages + events)   │   ← boundary duy nhất
├──────────────────────────────────────────────────────────────┤
│ Application Layer (Session, Command, Workspace, Headless/CLI) │
├──────────────────────────────────────────────────────────────┤
│ Engine Core                                                   │
│  Project │ Timeline │ Media │ Audio │ Video/Compositor │      │
│  Animation │ Effects/Transition │ Preview │ Render/Export     │
├──────────────────────────────────────────────────────────────┤
│ Foundation (Timebase, Id, Math, Logging, Errors, Config)      │
├──────────────────────────────────────────────────────────────┤
│ Platform/HAL (File IO, Threads, GPU/wgpu, FFmpeg, OS services) │
└──────────────────────────────────────────────────────────────┘
```

### 0.3 Nguyên tắc ranh giới module
1. **Phụ thuộc một chiều, không chu trình.** Tầng trên chỉ gọi tầng dưới; giữa các engine cùng tầng chỉ giao tiếp qua **trait/interface công khai** khai báo ở `dc-core-api`.
2. **Không rò rỉ kiểu nội bộ.** Mỗi crate export một "public surface" tối thiểu; cấu trúc dữ liệu nội bộ không lộ ra ngoài.
3. **Foundation không phụ thuộc engine nào.** `MediaTime`/`FrameRate`/`Id` là kiểu dùng chung.
4. **Side-effect tập trung.** IO GPU/disk/FFmpeg chỉ nằm ở crate `dc-platform`; engine core nhận abstraction (trait) để test bằng mock.
5. **Đơn luồng logic, đa luồng I/O.** Trạng thái project/timeline chỉ bị thay đổi trên một "document thread" (single-writer). Worker pool chỉ đọc bất biến (decode, thumbnail, render frame).
6. **Không chia sẻ mutable state.** Chia sẻ bằng snapshot bất biến (arc-swap / message passing).

### 0.4 Danh mục crate/module
| Crate | Trách nhiệm | Tầng |
|---|---|---|
| `dc-foundation` | Timebase (`MediaTime`, `FrameRate`), `Id`, math, error, log, config | Foundation |
| `dc-core-api` | Trait/interface công khai giữa các engine + DTO | Foundation |
| `dc-platform` | File IO, thread pool, GPU device (wgpu), FFmpeg binding, OS services | Platform |
| `dc-project` | Project Engine: tài liệu, schema, persistence, migration, autosave | Engine |
| `dc-timeline` | Timeline Engine: track/clip/element, placement, operations | Engine |
| `dc-media` | Media Engine: import, probe, metadata, thumbnail, waveform, proxy | Engine |
| `dc-audio` | Audio Engine: graph, mixing, scheduling, retime/pitch, offline mix | Engine |
| `dc-video` | Video Engine: decode, transform, compositor GPU, frame cache | Engine |
| `dc-animation` | Animation Engine: channel, keyframe, curve solve | Engine |
| `dc-effects` | Effects & Transition Engine: registry, pass graph, built-ins | Engine |
| `dc-render` | Preview + Render + Export Engine | Engine |
| `dc-command` | Command Engine: history, batch, transaction, ripple | Application |
| `dc-session` | Session/Workspace: mở project, quản lý engine vòng đời | Application |
| `dc-bridge` | Engine API: C ABI + IPC message + event stream | Boundary |
| `dc-plugin-host` | Plugin boundary: nạp sandbox, capability, API | Boundary |
| `dc-app` | Điều phối headless/CLI/batch + đóng gói | Application |

---

## 1. Project Engine & định dạng project (P5-T2 `05fe33fa`)

### 1.1 Document model
Kế thừa & mở rộng từ Classic (`TProject`). Engine dùng một `Project` gốc bất biến + `ProjectState` mutable tối thiểu.

```
ProjectDocument {
  format_version: u32,          // schema version, khởi tạo = 1
  metadata: ProjectMetadata,    // id, name, created/modified, author, app_version
  settings: ProjectSettings,    // fps: FrameRate, canvas, background, color_space
  media_pool: MediaPool,        // tài nguyên tham chiếu (xem §3)
  scenes: Vec<Scene>,           // mỗi Scene có tracks + timeline settings
  current_scene_id: SceneId,
  timeline_view_state: Option<ViewState>, // zoom/scroll/playhead (không ảnh hưởng render)
  plugin_state: PluginState,    // dữ liệu plugin gắn vào project (namespaced)
  extensions: Map<String, Value>, // forward-compat, không được engine core diễn giải
}
```

Nguyên tắc:
- **`timeline_view_state` và `extensions` KHÔNG tham gia render** — chỉ để UI/plugin lưu trạng thái. Bảo đảm "cùng nội dung ⇒ cùng output" dù view khác nhau.
- **`extensions` namespaced** (`plugin.<id>.*`): engine core bỏ qua; đảm bảo forward-compatibility khi mở project bởi bản cũ/mới.
- Mọi ID là **UUIDv7** (đơn điệu theo thời gian → hỗ trợ sort/trace).

### 1.2 Định dạng lưu trữ: hai dạng
| Dạng | Mục đích | Cấu trúc |
|---|---|---|
| **Working project** (thư mục) | Đang làm việc, autosave nhanh, cache lớn | `<ten>.dbcutwork/` gồm `project.json` + `cache/` (thumbnail, waveform, proxy) + `autosave/` |
| **Bundle `.dbcut`** (single file) | Lưu trữ/chia sẻ/gửi đi | ZIP container: `manifest.json` (format_version, app_version, checksum) + `project.json` + `media/` (tùy chọn embed) + `cache/` |

- **`project.json`** = serialization của `ProjectDocument` (JSON, human-readable để debug & diff). Cache dùng định dạng nhị phân riêng (`dc-cache`).
- Media nguồn **không** mặc định nhúng; `MediaPool` lưu **đường dẫn tuyệt đối + content hash + tên gốc** để **relink** khi file di chuyển.
- Bundle có thể chọn "embed media" ⇒ copy vào `media/` và chuyển reference sang tương đối.

### 1.3 Versioning & migration
- `format_version` tăng đơn điệu. **Migration registry** `Map<from, Migration>` (giống Classic v0→v31 nhưng có kiểm soát), chạy tuần tự, **additive-first**.
- **Không phá vỡ tương thích ngược trong minor**: thêm field ⇒ có default. Đổi ngữ nghĩa ⇒ bump major + migration tường minh.
- Khi mở project có `format_version` mới hơn app: chế độ **read-only + cảnh báo** (không tự hạ cấp ghi).
- Ghi kèm `manifest.checksum` (SHA-256 của `project.json`) để phát hiện hỏng.

### 1.4 Persistence, autosave & recovery
- **Autosave**: debounce (mặc định 800 ms như Classic, cấu hình được) + ghi nguyên tử (write temp → fsync → rename) để không hỏng file.
- **Journal/undo persistence**: tùy chọn ghi command log; khi crash, phát lại (replay) các command đã commit để khôi phục.
- **Recovery**: khi mở lại sau crash, nếu phát hiện `autosave` mới hơn `project.json`, đề xuất khôi phục (không tự động ghi đè).
- **Quota/cleanup**: cache có giới hạn dung lượng, LRU evict; dọn theo project.

---

## 2. Timeline Engine (P5-T3 `a9b2de84`)

### 2.1 Data model (kế thừa `SceneTracks` + mở rộng)
```
Scene { id, name, tracks: SceneTracks, settings: SceneSettings }

SceneTracks {
  main:    Vec<Track>,     // track chính (video composite dưới→trên)
  overlay: Vec<Track>,     // lớp phủ (text/graphic/effect)
  audio:   Vec<Track>,     // track âm thanh
}

Track {
  id, kind: TrackKind, moments: Vec<Element>,
  state: TrackState { locked, muted, solo, hidden, height, name, color }
}

TrackKind = Video | Audio | Text | Graphic | Effect   // Video/Text/Graphic/Effect thuộc main|overlay

Element {                       // "clip" = một đoạn trên track
  id, name, kind: ElementKind,
  start_time: MediaTime,        // vị trí trên timeline
  duration: MediaTime,          // độ dài hiển thị
  source: ElementSource,        // media ref | text | graphic | effect
  trim: TrimRange { start, end },// điểm cắt trong nguồn (in/out)
  retime: RetimeConfig { rate, maintain_pitch, time_map? },
  transform: Transform,         // position/scale/rotate/opacity/anchor
  params: ParamBag,             // tham số hiệu ứng/thuộc tính (có thể animate)
  animations: Vec<AnimationChannel>, // xem §6
  effects: Vec<EffectInstance>, // hiệu ứng áp lên element
  transitions_in: Option<TransitionRef>,
  transitions_out: Option<TransitionRef>,
  z_index: i32,                 // thứ tự trong track (khi overlap cho phép)
  enabled: bool,
}
```

### 2.2 Quy tắc biên tập (deterministic)
| Thao tác | Định nghĩa |
|---|---|
| **insert** | Đặt element tại `start_time`; nếu có overlap ⇒ chính sách: `shift` (đẩy các element sau) hoặc `reject` (tùy chọn project). |
| **move** | Đổi `start_time`; kiểm tra overlap; tùy chọn snap. |
| **split** | Tại `t`: element trái giữ `trim.start..split_offset`, phần phải nhận `trim.split..trim.end`; tôn trọng retime (`source_offset = (t-start)*rate`). |
| **trim** | Đổi `trim.start/trim.end` + `start_time`/`duration` tương ứng, clamp theo `source_duration`. |
| **delete** | Xóa; tùy chọn ripple (đóng khoảng — xem §9 ripple). |
| **duplicate** | Nhân bản element (id mới) tại vị trí liền sau. |
| **slip** | Đổi `trim` mà giữ `start_time` (dịch nội dung nguồn). |
| **slide** | Dịch `start_time` đồng thời co/giãn hai hàng xóm (giữ tổng). |
| **roll** | Dịch điểm nối giữa 2 clip kề (đổi in/out cả hai). |
| **group move** | Di chuyển nhiều element/track; **chặn trộn audio+video** (như Classic). |

- **Snap**: snap theo lưới frame (bắt buộc) + snap điểm (playhead, biên clip, marker). Ngưỡng snap theo **tick** (đổi từ pixel như Classic để độc lập zoom) — pixel chỉ là lớp UI.
- **Track state**: `locked` chặn chỉnh sửa; `muted` tắt audio; `solo` chỉ phát track đó; `hidden` ẩn khỏi render.

### 2.3 Ràng buộc & bất biến
- Trong một track, các element **không chồng lấn** trừ khi track cho phép overlap (chỉ `overlay` với `z_index`).
- `duration >= 0`; `trim.start < trim.end`; `start_time >= 0`.
- Mọi hàm biến đổi là **pure** trên input ⇒ trả về `TimelineDiff` (danh sách thay đổi) để Command Engine bọc.

---

## 3. Media Engine (P5-T4 `847f9eb5`)

### 3.1 Media pool & định danh
```
MediaAsset {
  id: MediaId, kind: Video|Audio|Image|Text|Graphic,
  source: { uri, content_hash (BLAKE3), size, mtime }, // hash để relink & dedupe
  probe: MediaInfo,          // metadata decode được (xem 3.2)
  derived: DerivedAssets,    // thumbnail, waveform, proxy, filmstrip
  state: Ready|Probing|Offline|Error,
  tags, notes,
}
```
- **Content-addressed**: nhập file trùng hash ⇒ tái dùng asset (dedupe). Relink = tìm file theo hash + size + tên gợi ý.
- **Offline handling**: media thiếu ⇒ asset `Offline`, timeline vẫn mở, render đánh dấu placeholder.

### 3.2 Probe / metadata
- Dùng **FFmpeg** (libavformat/libavcodec) — khác Classic (WebCodecs/mediabunny). Trích:
  - Container/stream: duration, codec, profile, bitrate, timebase, số stream.
  - Video: width/height, `avg_frame_rate`/`r_frame_rate`, rotation, color_space/primaries/transfer, HDR metadata, pixel format.
  - Audio: sample_rate, channels, layout, codec, bit depth.
- Chuẩn hoá về `FrameRate` rationale + `MediaTime`.
- **`canDecode`**: kiểm tra codec có trong build FFmpeg ⇒ cảnh báo sớm.

### 3.3 Derived assets (nền, có cache)
| Asset | Sinh khi | Thông số mặc định |
|---|---|---|
| Thumbnail | import + khi seek lần đầu | frame đầu (hoặc poster frame), ~256px, JPEG/WebP |
| Filmstrip | khi zoom timeline | dải thumbnail theo khoảng thời gian |
| Waveform | import audio | peak + RMS theo bucket (min/max per bucket) — như Classic §4 |
| Proxy | tùy chọn (media > ngưỡng) | transcode H.264/ProRes nhỏ, dùng cho preview |
| Audio PCM cache | khi cần mixing offline | decode ra PCM float32 planar |

### 3.4 Nhập & xuất media
- Import: file dialog / drag-drop / paste / watch-folder (tùy chọn). Sinh `MediaAsset` + job sinh derived (async, có tiến trình).
- Export media: "gather & copy" cho bundle; relink wizard khi offline.

---

## 4. Audio Engine (P5-T5 `26970cfb`)

### 4.1 Mô hình
```
MixGraph = DAG<Node>
Node = Source(element) | Gain | Pan | Fx(audio effect) | Bus | Output
```
- Mỗi track audio = một bus; element = source node với `retime`/`trim`/`fade`.
- **Automation** (volume/pan) đọc từ `AnimationChannel` (§6) → sample theo block.

### 4.2 Playback realtime (kế thừa mô hình Classic §6)
- **Lookahead** (mặc định 2 s): nạp trước audio buffer; **interval scheduler** (500 ms) kiểm tra & nạp thêm.
- **Latency compensation**: đo drift giữa wall-clock và audio clock; hiệu chỉnh (≤ 0.25 s như Classic); **resync** khi vượt ngưỡng drop.
- **Device**: dùng backend OS (WASAPI trên Windows); fallback null device khi headless.
- Không chặn UI: mixing chạy trên audio thread riêng, đọc snapshot bất biến.

### 4.3 Retime & pitch
- `get_source_time = clip_time * rate` (giữ như Classic).
- **Preserve pitch** (time-stretch): cần thư viện/algorithm — **SoundTouch** (LGPL) hoặc **Rubber Band** (GPL — loại trừ thương mại). Chốt: **SoundTouch LGPL** làm mặc định, bọc sau trait `TimeStretcher` để thay thế. (Rủi ro license → P6.)
- **Variable speed curve** (`time_map`): hỗ trợ retime phi tuyến qua keyframe rate.

### 4.4 Fade, solo/mute, offline mix
- Fade in/out = gain envelope (không cần effect).
- **Offline mix**: render toàn bộ audio ra PCM buffer (một lần), dùng `OfflineAudioContext`-tương đương native; đảm bảo khớp với realtime (cùng graph).
- **Mastering**: limiter/normalize là bước tùy chọn sau mix.

---

## 5. Video Engine — decode, transform, compositing (P5-T5 `26970cfb`)

### 5.1 Decode
- **FFmpeg** decode → frame `RGBA8`/`YUV` → upload texture GPU.
- **Frame cache** (LRU theo `MediaTime` quanh playhead) + giải mã trước (prefetch) cho playback mượt.
- **HDR/color**: đọc color metadata; pipeline giữ linear/hdr tùy `color_space` project; tone-mapping khi đích SDR.

### 5.2 Transform
- `Transform { position, scale, rotation, anchor, opacity }`, áp theo thứ tự **anchor → scale → rotate → translate**.
- **Fit**: `contain`/`cover`/`stretch`/`none` khi đưa media vào canvas (kế thừa `containScale`).

### 5.3 Compositing pipeline (GPU, wgpu — thay WebGL/WASM)
Kế thừa mô hình Classic "descriptor → GPU" nhưng backend **native wgpu**:
```
render_frame(t):
  1. build_render_tree(t)   → danh sách layer có thứ tự (dưới→trên)
  2. resolve(t)             → giải transform/params/effects theo keyframe tại t
  3. build_descriptor(t)    → FrameDescriptor { size, clear, items[], textures[] }
  4. upload/sync textures   → texture cache theo content-hash (tránh upload lại)
  5. execute passes         → wgpu render pipeline: layer → blend → mask
  6. output → preview surface HOẶC encoder input
```
- Shader: `layer.wgsl` (biến đổi + sample), `blend.wgsl` (blend modes), `mask.wgsl` (mask + feather), tương ứng Classic.
- **blend modes**: normal/multiply/screen/overlay/... (bảng đầy đủ ở `dc-video/blend`).
- **Masking**: shape mask + feather (kế thừa `applyMaskFeather`).

### 5.4 FrameDescriptor
```
FrameDescriptor {
  width, height, clear_color,
  items: Vec<FrameItem>,               // {layer, transform, effect_chain, blend, mask, source_texture}
  textures: Vec<TextureRef>,           // nội dung hash → GPU texture id
}
```
Descriptor là **dữ liệu thuần** ⇒ có thể serialize để test/diff, và tách khỏi việc thực thi GPU (engine core không phụ thuộc wgpu trực tiếp; `dc-platform` cung cấp renderer).

---

## 6. Effects, Animation & Transition Engine (P5-T6 `5479d8c8`)

### 6.1 Animation / Keyframe (kế thừa §7 Classic, port sang Rust)
```
AnimationChannel {
  target: ParamPath,                 // ví dụ "transform.position.x" hoặc "effects[0].intensity"
  value_type: Scalar | Color | Discrete,
  keyframes: Vec<Keyframe>,
  extrapolation: Hold | Linear,
}
Keyframe { time: MediaTime, value, interpolation: Step|Linear|Bezier, tangent_in, tangent_out }
```
- Giải giá trị tại `t`: tìm segment, nội suy theo `interpolation`; **bezier solve bằng binary-search 20 vòng** (kế thừa) — đảm bảo ổn định.
- **Channels**: scalar (number), color (RGBA), discrete (enum/set) — như Classic.
- **Graph editor** là UI (P7); engine chỉ cung cấp API đọc/ghi keyframe + lấy mẫu.

### 6.2 Effects Engine
```
EffectDefinition { id, name, category, params: Vec<ParamDesc>, passes: Vec<EffectPass> }
EffectPass { shader, uniforms: ParamBinding[], target: Intermediate|Canvas }
EffectInstance { definition_id, enabled, params: ParamBag (animatable) }
```
- **Pass graph**: nhiều pass nối tiếp (như blur đa pass); `MAX_ITERATIONS`/chuẩn hoá theo độ phân giải (kế thừa blur: sigma 10/pass, chuẩn hoá 1920×1080).
- **Registry**: built-in + plugin đóng góp. Param có thể **animate** (§6.1).
- **Cache**: kết quả effect trung gian theo content-hash để tái dùng.

### 6.3 Transition Engine — **THIẾT KẾ MỚI** (Classic không có)
Đây là khoảng trống chiến lược. Thiết kế:
```
TransitionDefinition {
  id, name, category,
  duration_kind: Fixed(MediaTime) | Relative(factor),
  params: Vec<ParamDesc>,
  shader: pass thực thi blend 2 nguồn theo tiến độ p∈[0,1],
  audio_mode: Crossfade | Cut | Custom,
}
TransitionRef { definition_id, duration, params }   // gắn transition_in / transition_out của element
```
- **Ngữ nghĩa**: transition nằm **giữa** hai element kề (out của A, in của B). Trong khoảng chồng lấn `[t0, t1]`, cả hai nguồn được decode; `p = (t - t0)/(t1 - t0)`; shader trộn.
- **Loại built-in đề xuất**: Cross-dissolve, Dip-to-color, Wipe (linear/radial), Slide/Push, Zoom, Blur-dissolve, Luma-wipe (matte).
- **Audio**: crossfade mặc định (đường cong linear/equal-power).
- **Ràng buộc**: transition cần đủ "handle" (thời lượng nguồn dư) — nếu thiếu ⇒ cảnh báo/auto-clamp.
- **Tất định**: `p` tính từ `MediaTime`, không từ wall-clock.

### 6.4 Text / Caption / Subtitle (nhắc tới để đủ phạm vi)
- Text là element `kind=Text` với params (font, size, màu, alignment, background, animation theo ký tự nếu cần).
- Phụ đề: import/export SRT/ASS → sinh text element; auto-caption là feature tùy chọn (ASR) — ngoài core, đưa vào backlog/plugin.

---

## 7. Preview, Render & Export Engine (P5-T7 `f71a76fc`)

### 7.1 Preview / playback scheduling (kế thừa §9 Classic)
- **Wall-clock + frame rounding**: playhead = wall_time, snap về frame; reconcile khi timeline đổi.
- **Frame-accurate seek**: `round_to_frame` + clamp; trả về trạng thái "render pending" cho UI.
- **Preview quality**: có thể dùng **proxy** + độ phân giải thấp hơn khi đang play, full-res khi pause.

### 7.2 Render graph
```
RenderJob { range: MediaTimeRange, settings: RenderSettings, outputs }
  → phân rã theo frame → mỗi frame: §5 pipeline
  → đẩy vào encoder (video) & muxer (audio+video)
```
- **Frame count**: `floor(duration / ticks_per_frame)` (kế thừa) — tránh frame thừa/thiếu.
- **Đa luồng**: render frame song song (worker pool) với **hàng đợi có thứ tự** khi encode; GPU context chia sẻ an toàn.
- **Cancel**: hủy giữa chừng, giải phóng tài nguyên, giữ file một phần tùy tùy chọn.

### 7.3 Export
- **Container/codec mục tiêu (MVP):** MP4 (H.264/H.265) + WebM (VP9/AV1 tùy build); audio AAC/Opus. Dùng **FFmpeg libavcodec/libavformat**.
- **Preset**: resolution, fps, bitrate/CRF, pixel format, color, audio bitrate/loudness (EBU R128 tùy chọn).
- **VideoToolbox/NVENC/QSV (tùy chọn HW)**: đưa sau trait `VideoEncoder` để chọn backend (SW FFmpeg mặc định, HW khi khả dụng).
- **Audio-only / image sequence / GIF**: mở rộng qua cùng `OutputSink`.
- **Headless/batch (khoảng trống cần lấp):** `dc-app` cung cấp CLI: `daubuoi-cut render <project> --preset ...`; phục vụ tự động hoá/CI/render nông trại.

---

## 8. Đánh giá công nghệ & thư viện (P5-T8 `0a8d385b`)

| Mảng | Chọn | Phương án thay thế | Lý do |
|---|---|---|---|
| Ngôn ngữ core | **Rust** | C++ | An toàn bộ nhớ, hệ sinh thái đa nền tảng, phù hợp "one core nhiều UI" |
| GPU | **wgpu** | OpenGL/DirectX/Metal trực tiếp | Trừu tượng đa nền tảng; backend DX12/Vulkan/Metal trên Windows; tái dùng cho headless |
| Decode/Encode/Mux | **FFmpeg** (LGPL shared) | GStreamer, Media Foundation | Đa định dạng nhất; build LGPL để tránh GPL; MF hạn chế codec |
| Time-stretch | **SoundTouch** (LGPL) | Rubber Band (GPL ❌), Sonic | LGPL phù hợp thương mại; bọc sau trait |
| Serialization | **serde** + JSON (project), bincode (cache) | protobuf/flatbuffers | Human-readable cho project; nhị phân cho cache |
| Định dạng bundle | **ZIP** | tar.zst, thư mục | Tương thích, dễ tooling; zstd là nội bộ cache |
| Audio backend | **WASAPI** (Windows) qua crate | cpal (đa nền tảng) | Low-latency trên Windows; `cpal` là ứng viên cross-platform |
| ID | **UUIDv7** | ULID | Sort theo thời gian, chuẩn hoá |
| Hash | **BLAKE3** | SHA-256 | Nhanh, dedupe nội dung |
| FFI/IPC | **C ABI + message (serde)** | COM, gRPC | Đơn giản, ổn định, UI thay được |
| UI toolkit | *(để P7 chủ dự án quyết)* | — | Engine độc lập UI, không ràng buộc |
| Plugin | **Rust dylib + WIT/wasm (cân nhắc)** | Lua, JS | An toàn; wasm cho sandbox plugin đa nền tảng |

> **Lưu ý license (Q-P0-4):** FFmpeg build **LGPL** (không bật `--enable-gpl`, không libx264/x265 GPL nếu muốn tránh GPL — dùng bản LGPL tương ứng hoặc HW encoder); SoundTouch **LGPL**. Chi tiết chốt ở P6.

---

## 9. Bảo mật, ổn định & quản lý tài nguyên (P5-T9 `eab0e2bd`)

### 9.1 Bảo mật
- **Không thực thi mã tùy ý mặc định.** Plugin chạy **sandbox** (wasm hoặc process riêng) với **capability** tường minh (fs/media/gpu). Không cho plugin đọc filesystem tùy ý.
- **Path validation**: chặn path traversal; chỉ thao tác trong workspace/bundle.
- **Không auto-execute macro/script khi mở project** (macro phải được người dùng xác nhận).
- **Telemetry = off mặc định**; không gửi dữ liệu dự án ra ngoài.
- **Không ghi token/secret vào project/log** (kế thừa D-004).

### 9.2 Ổn định
- **Không crash khi gặp media hỏng**: decode lỗi ⇒ placeholder + log, không panic.
- **Panic boundary**: các lời gọi vào engine bọc `catch_unwind` ở boundary; trả `Result`.
- **Atomic write** mọi file dự án/cache quan trọng.
- **Crash recovery**: replay command journal (tùy chọn bật) — xem §1.4.
- **Tách process (tùy chọn)**: decode/render process riêng để cô lập lỗi (giam khả năng sập app).

### 9.3 Quản lý tài nguyên
| Tài nguyên | Chiến lược |
|---|---|
| Bộ nhớ | BUDGET theo tier (RAM khả dụng); LRU evict frame/texture cache; giới hạn số frame decode trước |
| GPU | Texture pool tái dùng (kế thừa `texture_pool`/`texture_store`); giới hạn kích thước texture theo canvas |
| Đĩa | Cache có quota; dọn LRU; proxy tùy chọn |
| CPU | Thread pool có giới hạn = f(số core, đang play hay render); ưu tiên UI thread |
| Pin/GPU nhiệt | Cho phép giới hạn fps preview / tạm nghỉ khi idle |

---

## 10. Hoàn thiện Independent Engine Specification (P5-T10 `61f8f5b9`)

### 10.1 Sơ đồ ranh giới & luồng (mermaid)
```mermaid
flowchart TB
  UI[UI Shell - P7] -->|Engine API| BR[d c-bridge]
  BR --> SESS[dc-session]
  SESS --> CMD[dc-command]
  SESS --> PROJ[dc-project]
  CMD --> TL[dc-timeline]
  TL --> MED[dc-media]
  TL --> ANIM[dc-animation]
  TL --> FX[dc-effects]
  TL --> AUD[dc-audio]
  TL --> VID[dc-video]
  ANIM --> FX
  AUD --> VID
  FX --> VID
  VID --> REN[dc-render]
  AUD --> REN
  REN -->|frame| BR
  PROJ --> PLAT[dc-platform]
  MED --> PLAT
  VID --> PLAT
  AUD --> PLAT
  REN --> PLAT
  PLAT --> FF[FFmpeg]
  PLAT --> GPU[wgpu]
  PLAT --> OS[(File / WASAPI / Threads)]
  SESS --> APP[dc-app headless/CLI]
```

### 10.2 Ma trận phụ thuộc (một chiều, không chu trình)
| From ↓ / To → | foundation | core-api | platform | project | timeline | media | audio | video | animation | effects | render | command | session |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| foundation | — | | | | | | | | | | | | |
| core-api | ● | — | | | | | | | | | | | |
| platform | ● | ● | — | | | | | | | | | | |
| project | ● | ● | ● | — | | | | | | | | | |
| timeline | ● | ● | | ● | — | | | | | | | | |
| media | ● | ● | ● | ● | | — | | | | | | | |
| animation | ● | ● | | | | | | | — | | | | |
| effects | ● | ● | ● | | | | | | ● | — | | | |
| audio | ● | ● | ● | ● | ● | ● | — | | ● | ● | | | |
| video | ● | ● | ● | ● | ● | ● | | — | ● | ● | | | |
| render | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | — | | |
| command | ● | ● | | ● | ● | | | | | | | — | |
| session | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | — |

(● = được phép phụ thuộc; ô trống = cấm để tránh chu trình.)

### 10.3 Engine API (boundary) — nguyên tắc
- **Handles + commands**: mở project → nhận `ProjectHandle`; mọi mutation gửi `CommandMessage`; engine phát `EngineEvent` (bất đồng bộ) cho UI (vd `TimelineChanged`, `RenderProgress`).
- **Không blocking UI**: API trả `Future`/callback; long-running trả `JobId`.
- **Versioned API**: `engine_api_version`; thay đổi phá vỡ ⇒ bump.
- **Đầy đủ, tối thiểu, ổn định**: chỉ export cái UI/plugin cần.

### 10.4 Truy vết task → mục spec
| Task P5 | Mục |
|---|---|
| `d987ebc4` Ranh giới module & kiến trúc | §0 |
| `05fe33fa` Project Engine & định dạng | §1 |
| `a9b2de84` Timeline Engine | §2 |
| `847f9eb5` Media Engine | §3 |
| `26970cfb` Audio & Video Engine | §4, §5 |
| `5479d8c8` Effects/Animation/Transition | §6 |
| `f71a76fc` Preview/Render/Export | §7 |
| `0a8d385b` Đánh giá công nghệ & thư viện | §8 |
| `eab0e2bd` Bảo mật/ổn định/tài nguyên | §9 |
| `61f8f5b9` Hoàn thiện spec | §10 |

---

## Phụ lục A — Kế thừa vs Tự thiết kế (ánh xạ với Classic)

| Hạng mục | Classic | DaubuoiCut | Ghi chú |
|---|---|---|---|
| Timebase | `MediaTime(i64)` + `FrameRate` | **Kế thừa** | §1 ALGORITHM_REPORT |
| Data model timeline | `SceneTracks` 3 tầng | **Kế thừa + mở rộng** (track state, transitions) | §2 |
| Command/Undo | CommandManager + ripple | **Kế thừa** | §2.2 |
| Render pipeline | descriptor → GPU (WASM) | **Kế thừa, backend wgpu native** | §5 |
| Keyframe | đa dạng + bezier 20 vòng | **Kế thừa (port Rust)** | §6.1 |
| Audio realtime | lookahead + latency comp | **Kế thừa (WASAPI)** | §4.2 |
| Effects | ít built-in (blur) | **Tự thiết kế registry phong phú** | §6.2 |
| Transitions | ❌ | **Tự thiết kế (mới)** | §6.3 |
| Plugin/Editor API | ❌ | **Tự thiết kế (mới)** | §9.1, §10.3 |
| Headless/CLI | ❌ | **Tự thiết kế (mới)** | §7.3 |
| Decode/Encode | mediabunny/WebCodecs | **FFmpeg (mới)** | §5.1, §7.3 |

## Phụ lục B — Biến thể triển khai (deployment variants)
1. **Windows Desktop (đích chính):** UI native + Rust core (dylib/static). GPU qua DX12/Vulkan.
2. **Headless/CLI:** `dc-app` không UI, render batch, phục vụ CI/automation.
3. **Engine-as-library:** expose `dc-bridge` cho tích hợp khác (tùy chọn, đích dài hạn).

## Phụ lục C — Quyết định mới
- **D-007** | 2026-12-04 | Kiến trúc engine phân tầng 14 crate + boundary C ABI/message; GPU native wgpu; decode/encode FFmpeg LGPL; time-stretch SoundTouch LGPL. Lý do: đáp ứng engine độc lập UI, đa nền tảng, license an toàn; kế thừa model đã kiểm chứng của Classic. Hệ quả: P6 chốt license & non-functional; P7 thiết kế UI trên boundary này.

---

*Hết `ENGINE_SPEC.md` (P5). Báo cáo kế tiếp: `PRODUCT_SPEC.md` (P6), rồi UI/UX requirements + roadmap (P7).*
