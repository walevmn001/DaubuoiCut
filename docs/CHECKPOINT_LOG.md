# CHECKPOINT_LOG.md — Lịch sử checkpoint

Mỗi Phase kết thúc phải tạo 1 checkpoint gồm: trạng thái tài liệu, bằng chứng, commit hash, kết quả push, vấn đề tồn đọng.
Checkpoint được lưu **hai nơi**: (1) file này (local), (2) API web của CodePlan (project token).

---

## CP-P0 — Khởi tạo nghiên cứu & kiểm toán hai repository
- **Ngày:** 2026-12-04
- **Phase:** P0 (`99d6ba79-4ca8-48df-a327-e2769d65a36d`)
- **Task hoàn thành (7/7):** `da407172`, `f39d843c`, `8b43c86d`, `c4a910b8`, `ea6a46fe`, `e6f6eec7`, `fa5f8127`
- **Kết quả / bằng chứng:**
  - Khởi tạo workspace nghiên cứu `docs/` + `sources/` (2 repo clone read-only, `.gitignore`).
  - Cố định phiên bản: Classic `cf5e79e919144200294fb9fed22a222592a0aeea`; OpenCut `e668010778568641babef2cc40be4703ae6916d6`.
  - Tài liệu: `P0_REPOSITORY_AUDIT.md`, `DEPENDENCIES_AND_LICENSES.md`, `MODULE_MAP.md`, `BUILD_AND_RUN.md`, `MASTER_ROADMAP.md`, `PROGRESS.md`, `DECISION_LOG.md`, `OPEN_QUESTIONS.md`.
  - Hệ thống checkpoint đã thiết lập (local + API).
- **Commit hash (P0 content):** `bb9af78c517651a9fd37f964f7c7aeef96667cd1`
- **Commit hash (HEAD, đã push):** `ac5366aea136ff6668fd15a911bd51f5b0832dd0`
- **Push:** ✅ THÀNH CÔNG — `origin/main` = `ac5366aea136ff6668fd15a911bd51f5b0832dd0` (đã `git fetch` xác minh HEAD trùng origin/main, working tree sạch). Chủ dự án xác nhận push thẳng vào `main`.
- **Web checkpoint API:** id `ca0fc564-871c-4ed5-847a-3c8b2bdc6fc9` (201 Created).
- **Vấn đề tồn đọng:** Q-P0-1 (không chạy thử full build), Q-P0-3, Q-P0-4, Q-P0-5.

---

## CP-P1 — Kiểm kê toàn bộ tính năng OpenCut Classic
- **Ngày:** 2026-12-04
- **Phase:** P1 (`083da311-4d16-4dcd-a421-98732e1b7050`)
- **Task hoàn thành (16/16):** `fcf10e47`, `fc6eccb3`, `c3f21a4f`, `1df9f845`, `8bd48b24`, `3d0e3160`, `b622cf05`, `7cf73526`, `0d51cb89`, `00da964b`, `89fc3566`, `6e778e86`, `3b686541`, `e242ed57`, `b1c4b397`, `8c073547`
- **Kết quả / bằng chứng:**
  - `docs/CLASSIC_FEATURE_CATALOG.md`: bề mặt UI/routes, project model, media, timeline/track/clip, transform, audio, text/subtitle/transcription, effects, keyframes, playback, export, undo/redo + đánh giá mức xác minh.
  - Bằng chứng: `project/types.ts`, `timeline/types.ts`, `animation/types.ts`, `masks/types.ts`, `actions/definitions.ts`, `commands/**`, `core/managers/**`, `services/renderer/**`, `export/**`.
  - Phát hiện: docs kiến trúc lỗi thời (`src/lib/*`, `src/stores/*` không còn ở HEAD).
- **Commit hash:** `31d82e471f3a82f408b30e5d9d2082dc5f9aea0b`
- **Push:** ✅ THÀNH CÔNG — `origin/main` = `31d82e471f3a82f408b30e5d9d2082dc5f9aea0b` (đã xác minh).
- **Vấn đề tồn đọng:** Q-P0-1 (không chạy runtime), Q-P0-4 (license).
- **Web checkpoint API:** id `31529699-4202-4067-b4f4-ba4b8007c050` (201 Created).

---

## CP-P2 — Kiểm kê toàn bộ tính năng OpenCut mới
- **Ngày:** 2026-12-04
- **Phase:** P2 (`c83e5327-03fd-4c95-8992-51ff7be2be57`)
- **Task hoàn thành (11/11):** `87bd5b8a`, `008bd116`, `72a07b76`, `4a38dd73`, `720fc3a2`, `5563accc`, `6cc5548c`, `41c94924`, `302166a8`, `b35f55af`, `cf8e2879`
- **Kết quả / bằng chứng:**
  - `docs/OPENCUT_NEW_FEATURE_CATALOG.md`: kiểm kê toàn bộ module/điểm vào OpenCut mới (nguồn `e6680107`): cấu trúc 130 file, toolchain moon/proto/bun/rust, web scaffold (TanStack Start + 56 shadcn UI), desktop GPUI (cửa sổ + 4 panel rỗng), api Elysia (`/`,`/health`,`/echo`), media chỉ có script setup FFmpeg.
  - **Kết luận:** OpenCut mới tại SHA này là **bộ khung skeleton**; không có Rust core dùng chung (`Cargo.toml` members chỉ `apps/desktop`, `crates/*` comment-out); mọi tính năng biên tập + Editor API/plugins/MCP/headless/scripting/mobile ở dạng `planned`/`absent`.
  - Quy kết: `changelog/0.1.0–0.3.0` mô tả **OpenCut Classic** (đã đối chiếu `rust/crates/{compositor,effects,gpu,masks,time}` chỉ có ở classic), không phải repo mới.
- **Commit hash:** `f69c71db07688b4c7cf4cfee844252420458726d`
- **Push:** ✅ THÀNH CÔNG — `origin/main` = `f69c71db07688b4c7cf4cfee844252420458726d` (đã `git fetch` xác minh HEAD trùng origin/main).
- **Web checkpoint API:** id `8c4d287d-680e-4706-a628-37bdb6b0ea9e` (201 Created). Ghi chú: trường `git_metadata` không được API lưu (trả `null`); commit hash đã ghi trong `summary`/`tests` và trong mục này. `next_task_id` = `2e4bb738` (P3-T1).
- **Vấn đề tồn đọng:** Q-P0-1 (không chạy build), Q-P0-4 (license), Q-P0-5 (shallow); repo mới còn biến động.

---

## CP-P3 — Đối chiếu Classic và OpenCut mới
- **Ngày:** 2026-12-04
- **Phase:** P3 (`dc09cc29-8a02-4f80-b7be-6cd176f0d872`)
- **Task hoàn thành (7/7):** `2e4bb738`, `7a81dd27`, `5039f4fb`, `398384b5`, `66021933`, `9e3e8787`, `688699a7`
- **Kết quả / bằng chứng** (`docs/COMPARISON_REPORT.md`):
  - Taxonomy chuẩn hóa **F01–F14**; ma trận: Classic **11/14 nhóm** dùng được (2 partial) vs OpenCut mới **0/14 nhóm nghiệp vụ**.
  - Thay đổi kiến trúc: Next/Turborepo → TanStack Start/moonrepo; Rust core thật (classic) vs chưa có (mới). Data model: `MediaTime` integer + `SceneTracks` (classic) vs chưa định nghĩa (mới).
  - Khoảng trống chiến lược: Transitions, effects phong phú, track lock, Editor API/plugin.
  - Đề xuất kỹ thuật cho DaubuoiCut: Windows desktop native + Rust core + FFmpeg + command pattern + plugin boundary.
- **Commit hash:** `1fa85d32396513286d22ae28daf6d04d3b905196`
- **Push:** ✅ THÀNH CÔNG — `origin/main` = `1fa85d32396513286d22ae28daf6d04d3b905196` (đã `git fetch` xác minh).
- **Web checkpoint API:** id `9e79d328-ddcb-49f1-87f5-b738eb37ce2b` (201 Created). `next_task_id` = `f5c20ec3` (P4-T1).
- **Vấn đề tồn đọng:** Q-P0-1 (không chạy runtime), Q-P0-4 (license).

---

## CP-P4 — Phân tích thuật toán và luồng xử lý chuyên sâu
- **Ngày:** 2026-12-04
- **Phase:** P4 (`90c2ce4d-65f3-499f-8b61-03c5381e3e08`)
- **Task hoàn thành (16/16):** `f5c20ec3`, `d8c6c88a`, `c018103d`, `8555cb47`, `dbc96969`, `9f69fdaf`, `8fbff479`, `55878074`, `24681548`, `7242159e`, `3a9d0ed7`, `c205f905`, `27ea11d3`, `2093b5d4`, `1e98b933`, `61873de7`
- **Kết quả / bằng chứng** (`docs/ALGORITHM_REPORT.md`):
  - §1 Timebase: `MediaTime(i64)` + `TICKS_PER_SECOND=120000`; `FrameRate` hữu tỉ, `ticks_per_frame=120000·den/num` (30fps→4000, 23.976→5005); làm tròn frame bằng integer math; 4 format timecode.
  - §2 Timeline: `SceneTracks{overlay,main,audio}`; split dựa `trimStart/trimEnd` + retime; overlap check; snap 10px→tick; group-move (existing/newTracks, chặn trộn audio+video).
  - §3 Storage: IndexedDB + OPFS; migration **v0→v31** additive-only; autosave debounce 800ms; bảo vệ entry hỏng.
  - §4 Ingest: mediabunny probe (duration/size/fps/hasAudio/codec/canDecode) + thumbnail frame đầu; waveform peak/RMS buckets.
  - §5 Render: render tree → resolve → `FrameDescriptor` (items+textures) → wasm GPU compositor với texture cache content-hash; fit containScale; wgpu shaders layer/blend/mask.
  - §6 Audio: lookahead 2s + interval 500ms; latency compensation (≤0.25s) + resync sau 5 drop; volume automation qua GainNode; retime giữ cao độ bằng soundtouchjs.
  - §7 Keyframe: scalar/discrete; segment step/linear/bezier; tangent + extrapolation; giải bezier binary-search 20 vòng; tách de Casteljau.
  - §8 Effects: pass-shader + registry; blur đa pass (iterations≤8, chuẩn hoá theo 1920×1080). **Transitions: KHÔNG có** (chỉ CSS).
  - §9 Playback: wall-clock + rAF + làm tròn frame; reconcile khi timeline đổi.
  - §10 Export: mediabunny `CanvasSource`(vp9/avc)+`AudioBufferSource`(opus/aac, fallback); `frameCount=floor(duration/ticksPerFrame)`; hỗ trợ cancel.
  - §11 Command: `execute/undo/redo`, batch, snapshot, preview overlay, ripple (interval subtraction).
  - §12 Plugin/Scripting/automation: **không tồn tại** → khoảng trống.
  - §13 pseudocode + 3 sơ đồ mermaid; §14 bộ test (11 nhóm); §15 kết luận & hàm ý DaubuoiCut.
- **Quyết định:** D-006 (baseline kỹ thuật kế thừa Classic cho DaubuoiCut).
- **Commit hash:** `5a6d36159bac8a61b4a2222847e295b2e2215b50`
- **Push:** ✅ THÀNH CÔNG — `origin/main` = `5a6d36159bac8a61b4a2222847e295b2e2215b50` (đã `git fetch` xác minh HEAD trùng origin/main).
- **Web checkpoint API:** id `2ee55557-67d4-460b-9a30-87b8577caf89` (201 Created). `next_task_id` = `d987ebc4` (P5-T1).
- **Vấn đề tồn đọng:** Q-P0-1 (không chạy runtime); Q-P0-4 (license, xử lý P6). Đã xác nhận các khoảng trống: Transitions, Plugin API/Scripting, effects phong phú, headless/CLI.

---

## CP-P5 — Thiết kế engine độc lập cho sản phẩm riêng
- **Ngày:** 2026-12-04
- **Phase:** P5 (`246a266c-f3bf-485b-bed4-9961c76a76cc`)
- **Task hoàn thành (11/11):** `d987ebc4`, `05fe33fa`, `a9b2de84`, `847f9eb5`, `26970cfb`, `5479d8c8`, `f71a76fc`, `0a8d385b`, `eab0e2bd`, `61f8f5b9`, `29efd89d`
- **Kết quả / bằng chứng** (`docs/ENGINE_SPEC.md`, §0–§10 + Phụ lục A–C):
  - §0 Kiến trúc: 6 tầng / **14 crate** (`dc-foundation`, `dc-core-api`, `dc-platform`, `dc-project`, `dc-timeline`, `dc-media`, `dc-audio`, `dc-video`, `dc-animation`, `dc-effects`, `dc-render`, `dc-command`, `dc-session`, `dc-bridge`/`dc-plugin-host`/`dc-app`); phụ thuộc một chiều không chu trình; boundary **C ABI + message + event**.
  - §1 Project Engine: 2 định dạng (`.dbcutwork` thư mục / `.dbcut` ZIP), UUIDv7, `format_version` + migration registry, autosave debounce + ghi nguyên tử + crash recovery; `extensions`/`view_state` không tham gia render.
  - §2 Timeline: `SceneTracks{main,overlay,audio}` + `Track.state{locked,muted,solo,hidden}`; insert/move/split/trim/**slip/slide/roll**/snap (theo tick)/ripple; trả `TimelineDiff`.
  - §3 Media: media pool content-hash (BLAKE3, dedupe+relink), probe **FFmpeg**, derived (thumbnail/filmstrip/waveform/proxy/PCM cache).
  - §4 Audio: mix graph DAG, lookahead 2s + interval 500ms + latency comp ≤0.25s + resync; retime/pitch qua **SoundTouch (LGPL)** sau trait `TimeStretcher`; offline mix.
  - §5 Video: decode FFmpeg; compositor **wgpu native** (thay WebGL/WASM) theo pipeline descriptor; shader layer/blend/mask; texture cache content-hash; frame cache.
  - §6 Effects/Animation/Transition: channel scalar/color/discrete + keyframe + bezier solve (20 vòng); effect pass-graph registry; **Transition Engine thiết kế MỚI** (cross-dissolve/dip/wipe/slide/zoom/blur/luma; audio crossfade; p từ `MediaTime`).
  - §7 Preview/Render/Export: scheduler wall-clock + frame rounding; render graph `floor(duration/tpf)`; export **FFmpeg** MP4/WebM + HW tùy chọn sau trait; **headless CLI** (`daubuoi-cut render`).
  - §8 Công nghệ: Rust / wgpu / FFmpeg (LGPL) / SoundTouch (LGPL) / serde (JSON+bincode) / BLAKE3 / UUIDv7 / ZIP.
  - §9 Bảo mật-ổn định-tài nguyên: plugin sandbox + capability; path validation; panic boundary; atomic write; budget RAM/GPU/disk; thread pool; texture pool LRU.
  - §10 Ma trận phụ thuộc 14 crate + Engine API + bảng truy vết task→mục.
- **Quyết định:** D-007 (kiến trúc engine độc lập 14 crate + wgpu + FFmpeg/SoundTouch LGPL).
- **Commit hash:** `efe673fc9a115ec19a8f9fe2d17b3b36c943ba35`
- **Push:** ✅ THÀNH CÔNG — `origin/main` = `efe673fc9a115ec19a8f9fe2d17b3b36c943ba35` (đã `git fetch` xác minh HEAD trùng origin/main).
- **Web checkpoint API:** id `b8ec22df-7e05-47aa-8eec-e5187cb39142` (201 Created). `next_task_id` = `c00611c0` (P6-T1).
- **Vấn đề tồn đọng:** Q-P0-1 (không chạy runtime); **Q-P0-4** (license FFmpeg/SoundTouch LGPL — chốt ở P6).

---

## CP-P6 — Đặc tả sản phẩm và tiêu chí nghiệm thu
- **Ngày:** 2026-12-04
- **Phase:** P6 (`ee2a7b83-97b9-4e29-9af1-729ccaf1e6fe`)
- **Task hoàn thành (7/7):** `c00611c0`, `48ef7927`, `683a0a9b`, `c6fc75d0`, `18ce5ccb`, `ad2eec8a`, `96147156`
- **Kết quả / bằng chứng** (`docs/PRODUCT_SPEC.md`, §1–§6):
  - §1 Phạm vi & personas U1–U4 (creator/prosumer/small-team/integrator); in/out-scope; 5 điểm khác biệt (native, Transitions, effects mở, plugin/API+headless, license an toàn).
  - §2 Product Requirements MoSCoW **F01–F14** + user stories US-01..06 + ràng buộc (Windows, offline-first, không sửa file nguồn).
  - §3 NFR/hiệu năng **P-01..P-08** (UI 60 fps; seek <250 ms cached; export ≥1× SW / ≥4× HW; cold start <3 s; RAM <2 GB) + ổn định + bảo mật + i18n VI/EN + determinism.
  - §4 Chiến lược test (unit/integration/golden/E2E/perf/fuzz/compliance) + bộ TB/CL/OV/SN/KF/AU/EF/EX/MG/CM/**TR/LP/RC** + máy tham chiếu + DoD.
  - §5 **Rà soát license (giải quyết Q-P0-4):** FFmpeg **LGPL-2.1+**, SoundTouch/soundtouchjs **LGPL-2.1**, mediabunny **MPL-2.0**, wgpu MIT/Apache, ffmpeg-next WTFPL, blake3 CC0/Apache, serde/uuid MIT/Apache; kế hoạch dynamic-link LGPL + tránh encoder GPL (OpenH264/HW) + `cargo-deny`/NOTICE.
  - §6 Truy vết task + ma trận tiêu chí nghiệm thu.
- **Quyết định:** D-008 (chiến lược license), D-009 (phạm vi sản phẩm v1).
- **Commit hash:** `381c657a2cd6b05a25c8231b006f3f84e7e21cf7`
- **Push:** ✅ THÀNH CÔNG — `origin/main` = `381c657a2cd6b05a25c8231b006f3f84e7e21cf7` (đã `git fetch` xác minh HEAD trùng origin/main).
- **Web checkpoint API:** id `3263ac68-4576-4e96-bf38-bd2cb1819e7e` (201 Created). `next_task_id` = `0e19e3df` (P7-T1).
- **Vấn đề tồn đọng:** Q-P0-1 (không chạy runtime); Q-P0-5 (shallow clone). **Q-P0-4 đã đóng.**

---

## CP-P7 — Bàn giao UI/UX, roadmap & nghiệm thu cuối (KHÓA BASELINE)
- **Ngày:** 2026-12-04
- **Phase:** P7 (`54ea88af-da31-4746-8844-f9fcd57bc73f`) — **Phase cuối**
- **Task hoàn thành (6/6):** `0e19e3df`, `17ba1cc1`, `be8d2f08`, `c5621830`, `26ea7907`, `fc9ac5b9`
- **Kết quả / bằng chứng:**
  - `docs/UI_UX_REQUIREMENTS.md`: **yêu cầu UX không áp đặt thiết kế** — 10 nguyên tắc UX, kiến trúc thông tin 7 vùng, 8 workflow, trạng thái/phản hồi, hợp đồng UI↔Engine, checklist bàn giao, ranh giới design được/không.
  - `docs/ROADMAP_AND_BACKLOG.md`: mốc **M0–M8** (MVP = M0–M6), giai đoạn v1.1–v2.x; backlog **BL-001..BL-035** có dependency + đồ thị mermaid + đường găng.
  - `docs/RESEARCH_ACCEPTANCE.md`: nghiệm thu P0–P7, đối chiếu **9 quy tắc bất biến** (tất cả ĐẠT), **khóa baseline**, trạng thái câu hỏi mở, bàn giao.
- **Quyết định:** D-010 (khóa baseline nghiên cứu).
- **Tổng kết chương trình:** **81/81 task `done_verified`** (P0–P7); toàn bộ push `main` đã xác minh.
- **Commit hash:** `00e0e55f334a402db4eedb049b43a9e499b1329b`
- **Push:** ✅ THÀNH CÔNG — `origin/main` = `00e0e55f334a402db4eedb049b43a9e499b1329b` (đã `git fetch` xác minh HEAD trùng origin/main).
- **Web checkpoint API:** id `45d5547d-8286-4d09-937d-ebcb656a55c7` (201 Created). `next_task_id` = `null` (hết task).
- **Vấn đề tồn đọng:** Q-P0-1 (phân tích tĩnh, chưa chạy runtime — chấp nhận với chương trình nghiên cứu); Q-P0-5 (shallow clone). **Trạng thái cuối: ✅ NGHIỆM THU ĐẠT — BASELINE KHÓA.**

---

## CP-KH — Kế hoạch: Khởi tạo Foundation (code)
- **Ngày:** 2026-12-04
- **Phase:** Kế hoạch (`8999b5b5-ff12-4d16-ba88-222107fcdf97`, pos 8)
- **Task hoàn thành (13/13):** `a2a1fec8`, `d80f70a1`, `278c52ba`, `68d08f7a`, `c0f9bc54`, `aa50a31a`, `b116cf38`, `10f9dc15`, `6ac3f581`, `2c9e59ec`, `151a6d05`, `f3d4106a`, `afcfe8bb`
- **Kết quả / bằng chứng:**
  - **Kiểm tra repo:** `git` HEAD `3485205`, branch `main == origin/main`, working tree sạch (trước khi thêm code).
  - **Môi trường:** Rust 1.92; FFmpeg/ffprobe **6.1.1** (dùng qua CLI); **không có GPU** (`/dev/dri` absent) và **không có audio** (`/dev/snd` absent) — sandbox headless.
  - **Thư mục code riêng:** `daubuoi-cut/` chỉ chứa mã nguồn (Cargo.toml, toolchain, crates/*); tài liệu nghiên cứu vẫn ở `docs/` (ngoài thư mục code).
  - **Workspace Rust:** 4 crate nền tảng theo `ENGINE_SPEC §0` — `dc-foundation` (timebase `MediaTime`/`FrameRate`, ID UUIDv7, error, math), `dc-core-api` (EngineRequest/Response/Event + trait `EngineBoundary`), `dc-platform` (config, atomic file I/O, logging env_logger, FFmpeg CLI probe), `dc-probes` (3 binary kiểm chứng).
  - **Bằng chứng chạy thật:**
    - `cargo test --workspace` → **27 unit test PASS, 0 fail** (4+15+7+1).
    - `cargo run -p dc-probes --bin probe_ffmpeg` → **RESULT: PASS** (phát hiện FFmpeg, decode 1 frame + PCM 96256 mẫu).
    - `cargo run -p dc-probes --bin probe_avsync` → **RESULT: PASS** (beep phát hiện `[0.5, 1.5]` s khớp kỳ vọng, **A/V offset 0.0 ms** < 50 ms; `nb_read_frames` 60 == `frame_count` 60).
    - `cargo run -p dc-probes --features gpu --bin probe_gpu` → **`NO_ADAPTER` (exit 3)** — ghi nhận **trung thực**: sandbox không có adapter wgpu; render thật cần máy Windows có GPU.
  - **Sửa lỗi trong quá trình:** (1) escape dấu phẩy trong biểu thức `aevalsrc` của FFmpeg filtergraph; (2) cải tiến `detect_energy_events` dùng bao hình theo khối (~10 ms) để phát hiện bíp sine 1 kHz; (3) cập nhật type alias wgpu 24 (`TexelCopy*`) hết cảnh báo deprecated.
- **Commit hash:** `3f13fed1e792ea519f2926407d6f1dbbecccea26`
- **Push:** ✅ THÀNH CÔNG — `origin/main` = `3f13fed1e792ea519f2926407d6f1dbbecccea26` (đã `git fetch` xác minh HEAD trùng origin/main).
- **Web checkpoint API:** id `ad08c6ed-af81-46b9-90c4-a20acbd327f4` (201 Created); report id `42df9dec-9934-4d25-83c3-2af99f065e12`. `next_task_id` = `2341ef59` (t922 — Project Engine, phase pos 9).
- **Vấn đề tồn đọng:** T919 GPU chỉ kiểm chứng ở mức "không có adapter" (sandbox) — cần xác minh render thật trên máy tham chiếu Windows; các crate engine còn lại (dc-project, dc-timeline, dc-media, dc-video, dc-render, ...) thuộc các phase sau.

---

## CP-PM — Project & Media Engine (code)
- **Ngày:** 2026-12-04
- **Phase:** Project & Media (`3e6afb5d-e77d-422a-a751-56099a6f9bf3`, pos 9)
- **Task hoàn thành (17/17):** `2341ef59`, `f967e0d3`, `9b311c4e`, `06882893`, `30f3abda`, `83357c68`, `66ee98cf`, `b1970862`, `cc12f5ad`, `27ef7aea`, `a203c9a4`, `54515ea4`, `f447ec80`, `370040a5`, `eabf3da9`, `03079416`, `b2e71999`
- **Kết quả / bằng chứng:**
  - **3 crate mới** trong `daubuoi-cut/`: `dc-project` (document + format + migration + persist), `dc-media` (asset/pool + probe + derived + waveform + cache), `dc-timeline` (model + ops).
  - **Project Engine:** `ProjectDocument` (UUIDv7, `format_version=1`, media_pool, scenes) + `validate()`; hai định dạng lưu: `.dbcutwork` (thư mục `project.json`+`cache/`+`autosave/`) và bundle `.dbcut` (ZIP `manifest.json`+`project.json`, checksum **SHA-256**); `MigrationRegistry` chạy tuần tự additive, chặn project mới hơn (read-only); autosave debounce 800ms (ghi nguyên tử) + `recovery_check` theo mtime.
  - **Media Engine:** media pool **content-addressed BLAKE3** (dedupe + relink có xác minh hash); probe FFmpeg chuẩn hoá `MediaInfo`; derived: `ThumbnailSpec` (`decode_frame_scaled`), `ProxySpec` (`transcode_proxy`), `WaveformData` (peak min/max + RMS theo bucket); `LruCache` quota + LRU evict.
  - **Timeline Engine:** `Scene/SceneTracks/Track/Element` + ops thuần (overlaps/validate/split tôn trọng retime/move), pure & deterministic.
  - **Bằng chứng chạy thật:**
    - `cargo test --workspace` → **83 unit test PASS, 0 fail** (dc-foundation 15, dc-core-api 4, dc-platform 9, dc-probes 1, dc-timeline 10, dc-media 22, dc-project 22); **0 warning**.
    - `cargo run --bin probe_project` → **RESULT: PASS** — **19/19** kiểm chứng: round-trip `.dbcutwork`/`.dbcut`, migration 0→1, autosave+recovery, media import + dedupe (BLAKE3 64 hex) + probe + relink + Offline, waveform từ PCM giải mã, thumbnail 256px, proxy H.264 320px, cache LRU evict.
    - Hồi quy: `probe_ffmpeg` → PASS; `probe_avsync` → PASS (offset 0.0 ms, frame 60/60).
  - **Sửa lỗi trong quá trình:** (1) `MediaTime` field private ⇒ dùng accessor `.ticks()` (bỏ truy cập `.0`); (2) bỏ gọi `saturating_add/sub` không tồn tại ⇒ dùng toán tử `+`/`-` (đã saturating trong impl); (3) bổ sung export `EffectId` ở `dc-foundation`; (4) `dc-media`/`dc-project` khai báo trong workspace nhưng chưa tồn tại ⇒ tạo crate.
- **Commit hash:** `PENDING`
- **Push:** `PENDING`
- **Web checkpoint API:** `PENDING`; `next_task_id` = `PENDING`.
- **Vấn đề tồn đọng:** Rendering thật (wgpu/GPU) vẫn chưa kiểm chứng trong sandbox (không adapter); crate engine còn lại (dc-audio, dc-video, dc-effects, dc-animation, dc-render, dc-command, dc-session, dc-bridge) thuộc các phase sau.
