# DAUBUOICUT_RESEARCH_HANDOFF.md

> **Bộ tài liệu bàn giao nghiên cứu (Research Handoff) — dự án DaubuoiCut**
> Mục đích: để một bên đọc độc lập (ví dụ ChatGPT) có thể **đánh giá** toàn bộ nghiên cứu hiện có và xác định dự án **đã sẵn sàng chuyển từ nghiên cứu sang thiết kế kiến trúc & phát triển phần mềm hay chưa**.

| Trường | Giá trị |
|---|---|
| Repository | `https://github.com/walevmn001/DaubuoiCut` (bản clone công tác: `/workspace`) |
| Branch công tác | `trae/agent-PSmdWK` |
| HEAD khi lập bàn giao | `348520559cac3a1e7983af3eedbbbb4e73966d55` |
| Branch đích (đã push theo spec) | `main` — xem `docs/CHECKPOINT_LOG.md` |
| Ngày lập bàn giao | 2026-12-04 |
| Phạm vi tài liệu nguồn | `README.md`, `docs/` (18 file), `sources/` (2 repo nguồn, read-only, gitignored), lịch sử git |
| Trạng thái chương trình nghiên cứu | **P0–P7 hoàn tất, 81/81 task `done_verified`, baseline đã khóa** |
| Quy tắc tuân thủ khi lập bàn giao | 1 agent duy nhất · đọc tuần tự · không sửa/xóa/di chuyển tài liệu gốc · **không commit/push** · không tạo phase mới |

### Thang phân loại bằng chứng dùng trong tài liệu này

| Nhãn | Ý nghĩa |
|---|---|
| **[E] Evidenced** | Đã có tài liệu **và** bằng chứng (đường dẫn file/symbol, commit, checkpoint). |
| **[R] Researched / Unverified** | Đã nghiên cứu (phân tích tĩnh trên mã nguồn) nhưng **chưa xác minh runtime**. |
| **[P] Proposal / Design** | Mới là **đề xuất/thiết kế** trong tài liệu; **chưa hiện thực**. |
| **[N] Not implemented** | Chưa thực hiện / không tồn tại. |

> Quy ước luôn kèm **đường dẫn nguồn + heading/mục**. Không có nhận định nào trong tài liệu này được tạo ra ngoài nội dung đã có trong repository.

---

## 1. Executive Summary

**DaubuoiCut** là dự án xây dựng một phần mềm chỉnh sửa video riêng, **Windows Desktop**, dựa trên nghiên cứu hai repository OpenCut: **OpenCut Classic** (bản gốc, archived) và **OpenCut mới** (bản viết lại, rewrite) (`docs/MASTER_ROADMAP.md`, phần "Mục tiêu").

Chương trình nghiên cứu gồm 8 phase (P0–P7), **81 task**, đã hoàn tất và khóa baseline (`docs/PROGRESS.md` bảng "Bảng trạng thái theo Phase" — Tổng 81/81; `docs/RESEARCH_ACCEPTANCE.md §8` "✅ NGHIỆM THU ĐẠT — BASELINE KHÓA").

### 1.1 Các kết luận cốt lõi (kèm nguồn)

1. **OpenCut Classic là nguồn tri thức tính năng & kỹ thuật chính.** Classic có **11/14 nhóm tính năng** ở mức dùng được (2 nhóm partial), thiếu Transitions và Extensibility (`docs/COMPARISON_REPORT.md §2` "Ma trận tính năng"). [R]
2. **OpenCut mới tại thời điểm nghiên cứu chỉ là "skeleton rewrite"** — không có bất kỳ nghiệp vụ biên tập nào; **0/14 nhóm** nghiệp vụ (`docs/OPENCUT_NEW_FEATURE_CATALOG.md §1` TL;DR; `docs/COMPARISON_REPORT.md §2`). Giá trị của nó là **định hướng kiến trúc** (Rust core đa nền tảng, plugin-first, Editor API, MCP/headless/scripting), không phải hành vi tính năng. [E]
3. **Đã thiết kế một kiến trúc engine độc lập UI** cho DaubuoiCut: **6 tầng / 14 crate**, boundary **C ABI + message + event**, GPU **wgpu** native, decode/encode **FFmpeg (LGPL)**, time-stretch **SoundTouch (LGPL)** (`docs/ENGINE_SPEC.md §0`; `docs/DECISION_LOG.md` D-007). [P] (thiết kế, chưa hiện thực)
4. **Đã có đặc tả sản phẩm** (personas U1–U4, MoSCoW F01–F14, NFR P-01..P-08, chiến lược test, ma trận nghiệm thu) (`docs/PRODUCT_SPEC.md §1–§6`). [P]
5. **Rủi ro license đã được xác minh và đóng** (`Q-P0-4`): FFmpeg **LGPL-2.1+**, SoundTouch **LGPL-2.1**, mediabunny **MPL-2.0**, wgpu MIT/Apache, ffmpeg-next WTFPL, blake3 CC0/Apache; chiến lược dynamic-link LGPL + tránh encoder GPL (`docs/PRODUCT_SPEC.md §5`; `docs/DECISION_LOG.md` D-008). [E]
6. **Đã có roadmap thi công** (mốc M0–M8, MVP = M0–M6) và backlog **BL-001..BL-035** có dependency + đường găng (`docs/ROADMAP_AND_BACKLOG.md §1–§2`). [P]
7. **Yêu cầu UI/UX đã bàn giao ở mức "không áp đặt thiết kế"** (10 nguyên tắc, IA 7 vùng, 8 workflow, hợp đồng UI↔Engine) (`docs/UI_UX_REQUIREMENTS.md §1–§5`). [P]

### 1.2 Đánh giá mức độ sẵn sàng (verdict)

| Hạng mục | Sẵn sàng chuyển sang thiết kế/thi công? | Căn cứ |
|---|---|---|
| Nghiên cứu tính năng (Classic) | **Có** | `docs/CLASSIC_FEATURE_CATALOG.md` — mọi mục có bằng chứng path/symbol |
| Nghiên cứu tính năng (mới) | **Có** | `docs/OPENCUT_NEW_FEATURE_CATALOG.md` — 130 file kiểm kê, truy vết 20 khu vực |
| Đối chiếu 2 phiên bản | **Có** | `docs/COMPARISON_REPORT.md` — taxonomy F01–F14 + ma trận |
| Thuật toán & luồng xử lý | **Có (dạng phân tích tĩnh)** | `docs/ALGORITHM_REPORT.md §1–§15` — **chưa chạy runtime** (Q-P0-1) |
| Thiết kế engine độc lập | **Có (dạng đặc tả)** | `docs/ENGINE_SPEC.md §0–§10` — **chưa hiện thực** |
| Đặc tả sản phẩm & NFR | **Có (đặc tả + ngưỡng đo)** | `docs/PRODUCT_SPEC.md §1–§6` |
| License/compliance | **Có** | `docs/PRODUCT_SPEC.md §5`, D-008 |
| Roadmap/backlog thi công | **Có** | `docs/ROADMAP_AND_BACKLOG.md §1–§2` |
| UI/UX | **Bàn giao yêu cầu** (thiết kế để chủ dự án làm) | `docs/UI_UX_REQUIREMENTS.md §5.3` |
| Xác minh runtime / hiện thực | **Chưa** | Q-P0-1 (`docs/OPEN_QUESTIONS.md`); `docs/RESEARCH_ACCEPTANCE.md §5` |

**Verdict tổng:** giai đoạn **nghiên cứu đã đủ để chuyển sang thiết kế kiến trúc chi tiết và thi công**, **với điều kiện** đọc các ràng buộc ở §10 (nội dung chưa xác minh) và §11 (mâu thuẫn/cần chốt). Đây là kết luận **của bộ tài liệu repository** (`docs/RESEARCH_ACCEPTANCE.md §8`), không phải đánh giá độc lập bổ sung.

---

## 2. Repository Inventory

Nguồn: khảo sát trực tiếp `/workspace` + git; đối chiếu `docs/MASTER_ROADMAP.md` (mục "Cấu trúc tài liệu nghiên cứu").

### 2.1 Cấu trúc thư mục cấp cao

```
/workspace
├── README.md                     # 12 byte — chỉ chứa "# DaubuoiCut"
├── .gitignore                    # 177 byte
├── ai-context.json               # 47.325 byte — snapshot context API (gitignored)
├── docs/                         # 18 tài liệu nghiên cứu (xem §2.2)
└── sources/                      # clone read-only 2 repo nguồn (gitignored)
    ├── opencut-classic/          # OpenCut Classic @ cf5e79e9 (archived, MIT)
    └── opencut/                  # OpenCut mới @ e6680107 (MIT)
```

`.gitignore` (nguồn `/workspace/.gitignore`) loại trừ: `/sources/`, `/ai-context.json`, `/tmp/`, `*.log`.

### 2.2 Danh sách đầy đủ file trong `docs/` (18 file, tổng 2880 dòng)

| File (đường dẫn đầy đủ) | Byte | Dòng | Vai trò | Phase | Loại |
|---|---|---|---|---|---|
| [MASTER_ROADMAP.md](file:///workspace/docs/MASTER_ROADMAP.md) | 9228 | 155 | Roadmap tổng + 9 quy tắc bất biến + nguồn cố định | Điều phối | Chính thức |
| [PROGRESS.md](file:///workspace/docs/PROGRESS.md) | 11245 | 143 | Trạng thái từng task (81/81) | Điều phối | Chính thức |
| [CHECKPOINT_LOG.md](file:///workspace/docs/CHECKPOINT_LOG.md) | 15605 | 153 | Lịch sử CP-P0..CP-P7 (commit hash + id web) | Điều phối | Chính thức |
| [DECISION_LOG.md](file:///workspace/docs/DECISION_LOG.md) | 6065 | 40 | Nhật ký quyết định D-001..D-010 | Điều phối | Chính thức |
| [OPEN_QUESTIONS.md](file:///workspace/docs/OPEN_QUESTIONS.md) | 1794 | 9 | Câu hỏi mở Q-P0-1..Q-P0-5 | Điều phối | Chính thức |
| [P0_REPOSITORY_AUDIT.md](file:///workspace/docs/P0_REPOSITORY_AUDIT.md) | 4994 | 69 | Kiểm toán 2 repo | P0 | Chính thức |
| [DEPENDENCIES_AND_LICENSES.md](file:///workspace/docs/DEPENDENCIES_AND_LICENSES.md) | 5334 | 111 | Kiểm kê dependency & license (nền cho P6) | P0 | Chính thức (inventory) |
| [MODULE_MAP.md](file:///workspace/docs/MODULE_MAP.md) | 4413 | 68 | Bản đồ module cấp cao 2 repo | P0 | Chính thức |
| [BUILD_AND_RUN.md](file:///workspace/docs/BUILD_AND_RUN.md) | 3092 | 62 | Quy trình build & chạy thử | P0 | Chính thức (partial-run) |
| [CLASSIC_FEATURE_CATALOG.md](file:///workspace/docs/CLASSIC_FEATURE_CATALOG.md) | 12887 | 138 | Danh mục tính năng OpenCut Classic | P1 | Chính thức |
| [OPENCUT_NEW_FEATURE_CATALOG.md](file:///workspace/docs/OPENCUT_NEW_FEATURE_CATALOG.md) | 18764 | 191 | Danh mục tính năng OpenCut mới | P2 | Chính thức |
| [COMPARISON_REPORT.md](file:///workspace/docs/COMPARISON_REPORT.md) | 11277 | 137 | Đối chiếu Classic vs mới | P3 | Chính thức |
| [ALGORITHM_REPORT.md](file:///workspace/docs/ALGORITHM_REPORT.md) | 35267 | 517 | Phân tích thuật toán & luồng xử lý | P4 | Chính thức |
| [ENGINE_SPEC.md](file:///workspace/docs/ENGINE_SPEC.md) | 31776 | 508 | Đặc tả engine độc lập | P5 | Chính thức |
| [PRODUCT_SPEC.md](file:///workspace/docs/PRODUCT_SPEC.md) | 15677 | 207 | Đặc tả sản phẩm & nghiệm thu | P6 | Chính thức |
| [UI_UX_REQUIREMENTS.md](file:///workspace/docs/UI_UX_REQUIREMENTS.md) | 8651 | 112 | Yêu cầu UI/UX (không áp đặt thiết kế) | P7 | Chính thức |
| [ROADMAP_AND_BACKLOG.md](file:///workspace/docs/ROADMAP_AND_BACKLOG.md) | 9073 | 137 | Roadmap MVP + backlog dependency | P7 | Chính thức |
| [RESEARCH_ACCEPTANCE.md](file:///workspace/docs/RESEARCH_ACCEPTANCE.md) | 7218 | 123 | Nghiệm thu & khóa baseline | P7 | Chính thức |

- **Không có** tài liệu trùng lặp tên rõ ràng; **không có** file lạc trong `docs/` (đúng 18 file, khớp với `docs/MASTER_ROADMAP.md` "Cấu trúc tài liệu nghiên cứu").
- **Bản chính thức vs bản nháp/cũ:** mọi file trong `docs/` là bản **chính thức đã nghiệm thu**. Bản "cũ/lỗi thời" duy nhất được ghi nhận nằm **bên trong repo nguồn** (`sources/opencut-classic/docs/{actions,effects-renderer,keyframes}.md` trỏ tới `src/lib/*`/`src/stores/*` không còn tồn tại) — xem `docs/CLASSIC_FEATURE_CATALOG.md` (khối "Cảnh báo tài liệu lỗi thời").
- **Vai trò điều phối vs sản phẩm:** 5 tài liệu đầu (MASTER_ROADMAP, PROGRESS, CHECKPOINT_LOG, DECISION_LOG, OPEN_QUESTIONS) là **điều phối**; 13 tài liệu còn lại là **sản phẩm bàn giao theo phase**.

### 2.3 Liên kết tham chiếu giữa tài liệu (cross-references)

- `MASTER_ROADMAP.md` liệt kê toàn bộ cây `docs/` và ánh xạ Phase→Task.
- `RESEARCH_ACCEPTANCE.md §2` là **bảng danh mục bàn giao** nối Phase→file→trạng thái; `§4.3` lặp lại cấu trúc baseline.
- Chuỗi phụ thuộc phase: P3 dùng P1+P2; P4 dùng Classic; P5 dùng P3+P4; P6 dùng P5; P7 dùng P5+P6 (thể hiện ở mục "Đầu vào" đầu mỗi tài liệu P3–P7 và bảng "Truy vết task → mục" cuối mỗi tài liệu).
- `CHECKPOINT_LOG.md` nối mỗi phase với commit hash và id checkpoint web.

### 2.4 Lịch sử git & nhánh

Nguồn: `git log`/`git branch` tại HEAD `3485205`.

- **18 commit** trên `main` (mới nhất trước): `3485205` docs(P7) record CP-P7 → `00e0e55` docs(P7) UI/UX+roadmap+acceptance → `9cbad02` record CP-P6 → `381c657` product spec → `bf61c21` record CP-P5 → `efe673f` engine spec → `98403f3` record CP-P4 → `5a6d361` algorithm report → `0e2485d` CP-P3 → `1fa85d3` comparison report → `ef7bcf8` CP-P2 → `f69c71d` OpenCut-new catalog → `c9c0c78`/`31d82e4` P1 → `270d0e5`/`ac5366a`/`bb9af78` P0 → `2d63aeb` Initial commit.
- **Nhánh:** `main`, `trae/agent-PSmdWK` (nhánh công tác hiện tại), `remotes/origin/HEAD -> origin/main`, `remotes/origin/main`.
- **Working tree sạch** tại thời điểm lập bàn giao.
- Commit hash từng checkpoint: xem `docs/CHECKPOINT_LOG.md` (CP-P0..CP-P7).

> **Ghi chú quan trọng:** bàn giao này **không** commit/push. Hai file `DAUBUOICUT_RESEARCH_HANDOFF.md` và `.zip` là file **mới, chưa được theo dõi (untracked)**, tạo ngoài `docs/` để **không** đụng tài liệu gốc.

---

## 3. Classic Research Summary

Nguồn chính: `docs/CLASSIC_FEATURE_CATALOG.md` (P1) và `docs/ALGORITHM_REPORT.md` (P4). Nguồn gốc: `sources/opencut-classic` @ `cf5e79e919144200294fb9fed22a222592a0aeea` (archived 2026-05-17, MIT) — `docs/P0_REPOSITORY_AUDIT.md §1.1`.

### 3.1 Danh sách tính năng (theo danh mục P1)

Trích `docs/CLASSIC_FEATURE_CATALOG.md §14` (bảng phân cấp rút gọn) + mục §1–§12:

| Nhóm | Tính năng chính | Bằng chứng | Trạng thái trong Classic |
|---|---|---|---|
| Project | `TProject`, scenes, settings, storage IDB/OPFS, migrations | `project/types.ts`, `services/storage/*` | implemented |
| Media | upload/paste, thumbnail, waveform, cache | `media/*`, `services/*-cache` | implemented |
| Timeline | insert/move/split/delete/duplicate, snap, ripple, group move/resize, bookmarks, scenes | `commands/timeline/*`, `timeline/*` | implemented |
| Track | add/remove/mute/visibility | `commands/timeline/track/*` | implemented |
| Transform | position/scale/rotate/opacity | `animation/types.ts`, `preview/controllers/*` | implemented |
| Audio | retime, mute/volume, separation, mastering | `timeline/audio-*`, `media/audio-*` | implemented |
| Text/Subtitle | text element, SRT/ASS, transcription caption | `text/*`, `subtitles/*`, `transcription/*` | implemented |
| Effects | add/remove/reorder/toggle/update params + GPU shaders | `effects/*`, `services/renderer/gpu-renderer.ts` | **partial** |
| Keyframes | số/màu/discrete, linear/bezier, graph editor | `animation/*`, `commands/.../keyframes/*` | implemented |
| Playback | play/seek/frame-step/jump | `actions/definitions.ts`, `core/managers/playback-manager.ts` | implemented |
| Export | mp4/webm, 4 mức quality, audio | `export/*`, `services/renderer/scene-exporter.ts` | **partial (refactor)** |
| History | undo/redo, keybindings, clipboard, selection | `core/managers/commands.ts`, `actions/*` | implemented |

Bề mặt giao diện & routes: `docs/CLASSIC_FEATURE_CATALOG.md §1.1` (route `/editor/[project_id]` là editor chính; `§1.2` liệt kê các component panel/timeline/preview).

### 3.2 Chức năng biên tập video (cắt/ghép/di chuyển)

`docs/CLASSIC_FEATURE_CATALOG.md §4` + `docs/ALGORITHM_REPORT.md §2`:
- Thao tác qua `commands/timeline/**`: insert-element, move-elements, split-elements, delete-elements, duplicate-elements, update-elements, toggle-source-audio-separation; track add/remove/toggle-mute/toggle-visibility; clipboard paste & paste-keyframes.
- **Split** dựa trên `trimStart/trimEnd` + retime (`docs/ALGORITHM_REPORT.md §2.2`); **overlap guard** (`timeline/placement/overlap.ts`); **snap** ngưỡng 10 px → tick (`timeline/snapping/`); **group move** 2 chế độ existingTrack/newTracks, chặn trộn audio+video (`timeline/group-move/resolve-move.ts`, ~497 dòng).
- **not_found:** slip/slide, track lock (`docs/CLASSIC_FEATURE_CATALOG.md §13`).

### 3.3 Timeline, tracks, clips và media management

- Data model: `SceneTracks { overlay[], main, audio[] }`; `TrackType = video|text|audio|graphic|effect`; `BaseTimelineElement { id, name, duration, startTime, trimStart, trimEnd, ... }` (`docs/ALGORITHM_REPORT.md §2.1`; `docs/CLASSIC_FEATURE_CATALOG.md §4`).
- Media: model `MediaType = image|video|audio`; ingest `media/processing.ts`, `media/mediabunny.ts` (probe duration/size/fps/hasAudio/codec/canDecode + thumbnail frame đầu); waveform peak/RMS buckets (`media/waveform-summary.ts`) (`docs/ALGORITHM_REPORT.md §4`; `docs/CLASSIC_FEATURE_CATALOG.md §3`).

### 3.4 Preview, playback và rendering

- Playback wall-clock + rAF + làm tròn frame; play/seek/frame-step/jump; reconcile khi timeline đổi (`docs/ALGORITHM_REPORT.md §9`; `docs/CLASSIC_FEATURE_CATALOG.md §10`).
- Render: render tree → resolve → `FrameDescriptor` (items+textures) → **wasm GPU compositor** với texture cache content-hash; shaders `layer/blend/mask.wgsl` (`docs/ALGORITHM_REPORT.md §5`).
- Export: mediabunny `CanvasSource` (vp9/avc) + `AudioBufferSource` (opus/aac + fallback); `frameCount = floor(duration / ticksPerFrame)`; hỗ trợ cancel; đang refactor (**partial/unstable**) (`docs/ALGORITHM_REPORT.md §10`; `docs/CLASSIC_FEATURE_CATALOG.md §11`).

### 3.5 Audio, text, subtitle, transition, effect

- Audio: lookahead 2 s + interval 500 ms + latency compensation (≤ 0.25 s) + resync sau 5 drop; volume automation qua GainNode; retime giữ cao độ bằng `soundtouchjs` (`docs/ALGORITHM_REPORT.md §6`).
- Text/subtitle: text element + SRT/ASS + auto-caption qua transcription (`docs/CLASSIC_FEATURE_CATALOG.md §7`).
- Effects: registry + pass-shader, nhưng **chỉ có `blur` built-in**; chuẩn hoá sigma theo 1920×1080, iterations ≤ 8 (`docs/ALGORITHM_REPORT.md §8.1`).
- **Transitions: KHÔNG có** — chỉ là CSS transition của UI (`docs/ALGORITHM_REPORT.md §8.2` khẳng định qua grep).

### 3.6 Thuật toán & quy tắc xử lý (tóm tắt §1–§15 của ALGORITHM_REPORT)

Xem §6 của tài liệu này để biết chi tiết theo chủ đề. Các thuật toán trọng yếu:
- Timebase integer `MediaTime(i64)` + `TICKS_PER_SECOND = 120000`; `FrameRate` hữu tỉ; `ticksPerFrame = 120000·den/num` (30fps→4000, 23.976→5005) (`§1`).
- Keyframe: segment step/linear/bezier + tangent + extrapolation; **giải bezier binary-search 20 vòng**; tách segment bằng **de Casteljau** (`§7`).
- Command/undo: CommandManager + batch + snapshot + preview overlay + ripple "trừ khoảng" (`§11`).
- Migration lưu trữ **v0→v31**, additive-only; autosave debounce 800 ms (`§3`).

### 3.7 Giới hạn đã phát hiện (kế thừa được vs khoảng trống)

**Kế thừa được về hành vi/chức năng** (`docs/COMPARISON_REPORT.md §5`; `docs/ALGORITHM_REPORT.md §15`): timebase tick nguyên; data model SceneTracks; command pattern + ripple; render "descriptor → GPU + texture cache"; keyframe đa dạng.

**Giới hạn / khoảng trống** (`docs/COMPARISON_REPORT.md §4.5`; `docs/ALGORITHM_REPORT.md §15`):
- Effects built-in quá ít (chỉ blur); **không có Transitions**.
- Track lock, slip/slide: not_found.
- Export đang refactor (unstable), phụ thuộc thư viện web (mediabunny/soundtouchjs) với license cần kiểm.
- **Không có API/plugin công khai** — khó mở rộng.
- Plugin/scripting/automation: **không tồn tại** (`docs/ALGORITHM_REPORT.md §12`).

---

## 4. New OpenCut Research Summary

Nguồn chính: `docs/OPENCUT_NEW_FEATURE_CATALOG.md` (P2) và `docs/COMPARISON_REPORT.md §3` (P3). Nguồn gốc: `sources/opencut` @ `e668010778568641babef2cc40be4703ae6916d6` (2026-09-24, MIT).

### 4.1 Kiến trúc & công nghệ

`docs/OPENCUT_NEW_FEATURE_CATALOG.md §2`; `docs/P0_REPOSITORY_AUDIT.md §2.2`:
- 3 app: `apps/web` (TanStack Start + Vite 8 + React 19 + Tailwind 4 + shadcn, target Cloudflare), `apps/api` (Elysia trên Cloudflare Workers — `/`, `/health`, `/echo`), `apps/desktop` (Rust GPUI 0.2.2 — cửa sổ + 4 panel rỗng).
- Build: **moonrepo + proto** (`.prototools` pin moon 2.3.3, bun 1.3.11, rust 1.97.0); CI `moon ci` (3 OS) + workflow build FFmpeg cho 6 nền tảng.
- **Không có Rust core dùng chung:** `Cargo.toml` members chỉ `apps/desktop`; `crates/*` bị comment-out; `crates/media` chỉ có `setup/{ffmpeg.json,setup.ts}` (build FFmpeg 8.1.3 LGPL shared), chưa có mã Rust (`§4`).
- Tổng **130 file** (`§2.1`).

### 4.2 Thay đổi so với Classic

`docs/COMPARISON_REPORT.md §3.1`:
- Next.js 16/Turborepo → TanStack Start/moonrepo; API Next → Elysia/Workers; đóng gói OpenNext → Cloudflare Vite plugin.
- Rust core thật (Classic: `rust/crates/{bridge,compositor,effects,gpu,masks,time}` + WASM) vs **chưa có** (mới).
- UI kit: component nội bộ (Classic) → shadcn/ui (56 file) + GPUI primitives (mới).

### 4.3 Data model

`docs/COMPARISON_REPORT.md §3.2`: OpenCut mới **chưa định nghĩa** bất kỳ kiểu dữ liệu nào (project/timeline/thời gian/command/keyframe/persistence — tất cả đánh dấu ❌). Classic có hệ kiểu hoàn chỉnh.

### 4.4 Editor API, plugin, scripting, MCP, headless

`docs/OPENCUT_NEW_FEATURE_CATALOG.md §8`: tất cả **`planned`** (chỉ nằm trong `README.md` mục "What's coming"): Editor API, plugin-first, MCP server cho AI agents, headless mode, scripting tab. **Không có code/hợp đồng interface nào.**

### 4.5 Tính năng hiện có / đang phát triển / dự kiến

`docs/OPENCUT_NEW_FEATURE_CATALOG.md §12` (phân Tier):
- **Tier A — hạ tầng/khung thực có (dùng được ngay):** build moon+proto, CI, script build FFmpeg LGPL, web scaffold, API Elysia health/echo, desktop GPUI scaffold, 2 thư viện UI, theme OKLCH.
- **Tier B — chỗ dành sẵn (stub/skeleton):** route `/editor`, 4 panel desktop.
- **Tier C — tuyên bố nhưng chưa có code (`planned`/`absent`):** Editor API, plugin-first, Rust core đa nền tảng, MCP, headless, scripting tab, mobile, và **toàn bộ nghiệp vụ biên tập**.

### 4.6 Nội dung có nguồn xác minh vs chưa xác minh

- **Đã xác minh (đọc 130 file):** cấu trúc, toolchain, entry points, tình trạng skeleton (`§2–§11`). [E]
- **Quy kết quan trọng (đã xác minh):** `changelog/0.1.0–0.3.0.md` trong repo mới **mô tả OpenCut Classic**, không phải repo mới — vì các crate `rust/crates/{compositor,effects,gpu,masks,time}` chỉ tồn tại ở classic (`§10`). [E]
- **Chưa xác minh:** không có phần runtime nào để xác minh (repo chưa chạy được logic biên tập). [N]
- **Cảnh báo biến động:** repo đang tái cấu trúc dở dang, có thể thay đổi mạnh — `Q-P0-3` (`docs/OPENCUT_NEW_FEATURE_CATALOG.md §13.4`).

---

## 5. Feature Comparison

Nguồn: `docs/COMPARISON_REPORT.md` (P3). Phương pháp: so khớp tĩnh, **không chạy runtime** (`§` mở đầu tài liệu; Q-P0-1).

### 5.1 Taxonomy chuẩn hóa F01–F14

`docs/COMPARISON_REPORT.md §1`: F01 Project & persistence · F02 Media ingest · F03 Timeline & Track · F04 Clip editing ops · F05 Transform & Canvas · F06 Audio · F07 Text/Subtitle/Transcription · F08 Effects · F09 Transitions · F10 Animation/Keyframes · F11 Preview & Playback · F12 Render & Export · F13 Undo/Redo & Command · F14 Extensibility/Platform.

### 5.2 Ma trận rút gọn

`docs/COMPARISON_REPORT.md §2` (chú thích gốc: ✅ có · 🟡 partial · ⚪ stub · ❌ không có · 🔵 planned):

| ID | Nhóm | Classic `cf5e79e9` | OpenCut mới `e6680107` |
|---|---|---|---|
| F01 | Project & persistence | ✅ | 🔵 |
| F02 | Media ingest | ✅ | 🟡 (chỉ script setup FFmpeg) |
| F03 | Timeline & Track | ✅ | 🟡 (panel placeholder) |
| F04 | Clip editing ops | ✅ | ❌ |
| F05 | Transform & Canvas | ✅ | ❌ |
| F06 | Audio | ✅ | ❌ |
| F07 | Text/Subtitle | ✅ | ❌ |
| F08 | Effects | 🟡 | ❌ |
| F09 | Transitions | ❌ | ❌ |
| F10 | Animation/Keyframes | ✅ | ❌ |
| F11 | Preview & Playback | ✅ | 🟡 (panel placeholder) |
| F12 | Render & Export | 🟡 | ❌ |
| F13 | Undo/Redo & Command | ✅ | ❌ |
| F14 | Extensibility/Platform | ❌ | 🔵 planned |

**Tổng hợp ma trận:** Classic **11/14** nhóm dùng được (2 partial); OpenCut mới **0/14** nhóm nghiệp vụ (`§2`).

### 5.3 Phân loại theo yêu cầu

- **Chỉ có ở Classic:** F01, F02 (ingest), F03, F04, F05, F06, F07, F10, F11, F13 (cùng F08/F12 ở mức partial). [E]
- **Chỉ có ở phiên bản mới:** chỉ **hạ tầng/định hướng** — build moon+proto, CI, FFmpeg build script, scaffold web/api/desktop; và F14 ở dạng **planned** (Editor API/plugin/MCP/headless/scripting). Cả hai **đều không có** F09 Transitions. [E]
- **Cả hai cùng có (ở mức chức năng):** **không có nhóm nghiệp vụ nào** — "điểm chung duy nhất" chỉ là định hướng (Rust core + GPUI + triết lý tách UI/command pattern) (`docs/COMPARISON_REPORT.md §3.3`). [E]
- **Tính năng DaubuoiCut cần có:** toàn bộ F01–F14 ở mức cơ bản là **Must** (trừ một số mục Should/Could) — chi tiết MoSCoW tại `docs/PRODUCT_SPEC.md §2` (xem §8 tài liệu này). [P]
- **Tính năng để giai đoạn sau:** mobile, cloud collab, ASR auto-caption, motion graphics nâng cao (`docs/PRODUCT_SPEC.md §1.3` Out-of-scope; `docs/ROADMAP_AND_BACKLOG.md §1.3` v1.1–v2.x). [P]
- **Khoảng trống nghiên cứu (chiến lược):** Transitions, effects phong phú, track lock / slip-slide, Editor API/plugin — có thể là điểm khác biệt (`docs/COMPARISON_REPORT.md §4.5`, `§6.4`). [E]

### 5.4 Đề xuất kỹ thuật cho DaubuoiCut (từ P3)

`docs/COMPARISON_REPORT.md §5`: Windows Desktop native; Rust core tách UI; UI tự thiết kế; timebase integer kiểu MediaTime; data model SceneTracks; command pattern; FFmpeg (LGPL) decode/encode; GPU pass-shader; **bổ sung transitions**; thiết kế Editor API + plugin boundary **ngay từ đầu**; kiểm soát license.

---

## 6. Algorithm & Technical Research

Nguồn chính: `docs/ALGORITHM_REPORT.md §1–§15` (P4, phân tích Classic) và `docs/ENGINE_SPEC.md` (P5, thiết kế engine). Mức xác minh: **phân tích tĩnh trên mã nguồn, chưa chạy runtime** (Q-P0-1) trừ khi ghi khác.

| Chủ đề | Giải pháp/thuật toán được nghiên cứu (Classic) | Thư viện/công nghệ đề xuất cho DaubuoiCut | Ưu/nhược (theo tài liệu) | Mức xác minh |
|---|---|---|---|---|
| **Video decoding/encoding** | mediabunny `Input`/`VideoSampleSink` (WebCodecs), decode trong trình duyệt (`§4`, `§5.2`) | **FFmpeg** libavcodec/libavformat (`ENGINE_SPEC §5.1`, §7.3) | Đa định dạng hơn WebCodecs; LGPL cần tuân thủ | [R] Classic / [P] đề xuất |
| **Frame processing** | `FrameDescriptor` (items+textures) → GPU compositor; texture cache content-hash (`§5.3`) | wgpu native thay WebGL/WASM (`ENGINE_SPEC §5.3`) | Tách frame khỏi GPU → test/diff được; native nhanh hơn WASM | [R] / [P] |
| **Timeline timebase & thời gian** | `MediaTime(i64)` tick nguyên, 120000 tick/s; `FrameRate` hữu tỉ; làm tròn frame không dấu phẩy động (`§1`) | Kế thừa nguyên (`ENGINE_SPEC §0.1`, `§6.1`) | Tất định; **nhược:** frame-rate lạ có `ticks_per_frame` không chia hết bị từ chối (`§1.6`) | [R] / [P] |
| **Split/trim/move/ripple/snapping** | Split theo `trimStart/trimEnd` + retime; overlap guard; snap 10 px→tick; ripple "trừ khoảng" (`§2`, `§11`) | Kế thừa + mở rộng **slip/slide/roll**; snap theo tick (`ENGINE_SPEC §2.2`) | Snapping theo tick độc lập zoom (khác pixel như Classic) | [R] / [P] |
| **Audio synchronization** | Lookahead 2 s + interval 500 ms; latency compensation ≤ 0.25 s; resync sau 5 drop; backpressure > 1 s (`§6.2`) | Kế thừa mô hình; backend **WASAPI** (`ENGINE_SPEC §4.2`) | Mô hình tham chiếu tốt; nền tảng native cần thay device layer | [R] / [P] |
| **Preview playback** | Wall-clock + rAF + làm tròn frame; reconcile khi timeline đổi (`§9`) | Wall-clock + VSync cửa sổ; frame-accurate seek (`ENGINE_SPEC §7.1`) | Đơn giản, ổn; playhead là "nguồn sự thật duy nhất" | [R] / [P] |
| **Rendering pipeline** | buildScene → resolve → FrameDescriptor → syncTextures → renderFrame (wgpu) (`§5`) | wgpu native; descriptor thuần dữ liệu (`ENGINE_SPEC §5.3`) | Kế thừa; đổi backend | [R] / [P] |
| **Export MP4/H.264/AAC** | `scene-exporter`: vp9/avc + opus/aac (có kiểm tra hỗ trợ AAC + fallback opus) (`§10`) | FFmpeg libavformat/libavcodec; preset; HW encode sau trait (`ENGINE_SPEC §7.3`) | Đa codec hơn; **tránh encoder GPL** (dùng OpenH264/HW) (`PRODUCT_SPEC §5.2`) | [R] / [P] |
| **Thumbnail, cache, proxy** | thumbnail frame đầu; waveform peak/RMS; video/waveform cache (`§4`) | Media pool content-hash (BLAKE3), derived assets + proxy (`ENGINE_SPEC §3.3`) | Content-addressed → dedupe & relink | [R] / [P] |
| **Undo/Redo** | `Command { execute/undo/redo }` + BatchCommand + CommandManager + snapshot + preview overlay (`§11`) | Command Engine: history/batch/transaction/ripple (`ENGINE_SPEC §0.4`, `dc-command`) | Nền tảng bắt buộc; đã kiểm chứng | [R] / [P] |
| **Project serialization & versioning** | IndexedDB+OPFS; migration **v0→v31** additive-only; autosave debounce 800 ms; bảo vệ entry hỏng (`§3`) | `.dbcutwork`/`.dbcut` (ZIP); `format_version` + migration registry; UUIDv7; SHA-256 checksum (`ENGINE_SPEC §1`) | Clean hơn; giữ nguyên ý tưởng migration additive + autosave | [R] / [P] |
| **Hiệu năng video dài/độ phân giải cao/nhiều track** | Preview giới hạn ảnh nguồn ≤ 2048 px; texture cache; lookahead audio (`§4`, `§5.3`, `§6.2`) | Budget RAM/GPU/đĩa; LRU cache; texture pool; thread pool giới hạn (`ENGINE_SPEC §9.3`; NFR P-01..P-08 `PRODUCT_SPEC §3.1`) | Có ngưỡng đo được; **chưa benchmark** | [R] / [P] |
| **Transitions** | **KHÔNG có** trong Classic (`§8.2`) | **Thiết kế mới**: cross-dissolve/dip/wipe/slide/zoom/blur/luma + crossfade audio; p từ `MediaTime` (`ENGINE_SPEC §6.3`) | Khoảng trống chiến lược → khác biệt hóa | [R] (thiếu) / [P] (thiết kế) |
| **Plugin/scripting/automation** | **KHÔNG tồn tại** (`§12`) | Plugin boundary sandbox (dylib/wasm) + capability (`ENGINE_SPEC §9.1`, `§10.3`) | Vùng khác biệt hóa; cần tự thiết kế | [R] (thiếu) / [P] (thiết kế) |
| **Bộ test thuật toán** | Test đề xuất TB/CL/OV/SN/KF/AU/EF/MG/CM (`§14`); P6 bổ sung TR/LP/RC (`PRODUCT_SPEC §4.2`) | Port thành test tự động | Có giá trị kỳ vọng suy ra từ mã nguồn | [R] / [P] |

Bổ sung pseudocode & sơ đồ mermaid trọng yếu: `docs/ALGORITHM_REPORT.md §13` (pipeline preview, export, command/ripple).

---

## 7. Independent Architecture Summary

Nguồn: `docs/ENGINE_SPEC.md` (P5) toàn bộ; `docs/DECISION_LOG.md` D-007/D-008; `docs/PRODUCT_SPEC.md §1.4`.

### 7.1 Công nghệ frontend/backend & core

`docs/ENGINE_SPEC.md §0.1`:
- **Độc lập UI:** engine không import UI toolkit; giao tiếp qua **Engine API** (C ABI + IPC message).
- **Ngôn ngữ core:** Rust; **nền tảng đích:** Windows Desktop (x64/arm64).
- **GPU:** wgpu native (thay WebGL/WASM của Classic). **Decode/encode/mux:** FFmpeg LGPL. **Time-stretch:** SoundTouch LGPL. **Serialization:** serde (JSON cho project, bincode cho cache). **ID:** UUIDv7. **Hash:** BLAKE3. **Bundle:** ZIP (`§8`).
- UI toolkit **để chủ dự án quyết** (`§8`, dòng "UI toolkit *(để P7 chủ dự án quyết)*").

### 7.2 Phân tầng & danh mục crate

`docs/ENGINE_SPEC.md §0.2–§0.4`: **6 tầng**, **14 crate** — `dc-foundation`, `dc-core-api`, `dc-platform`, `dc-project`, `dc-timeline`, `dc-media`, `dc-audio`, `dc-video`, `dc-animation`, `dc-effects`, `dc-render`, `dc-command`, `dc-session`, cộng nhóm boundary/application `dc-bridge`/`dc-plugin-host`/`dc-app`.

### 7.3 Ranh giới trách nhiệm & phụ thuộc

`docs/ENGINE_SPEC.md §0.3` (6 nguyên tắc): phụ thuộc một chiều không chu trình; không rò rỉ kiểu nội bộ; Foundation không phụ thuộc engine; side-effect tập trung ở `dc-platform`; đơn luồng logic – đa luồng I/O; không chia sẻ mutable state. Ma trận phụ thuộc 14 crate ở `§10.2`.

### 7.4 Các engine con

- **Project Engine** (`§1`): `ProjectDocument`, 2 định dạng `.dbcutwork`/`.dbcut`, migration registry, autosave + ghi nguyên tử + crash recovery.
- **Timeline Engine** (`§2`): `SceneTracks{main,overlay,audio}` + `Track.state{locked,muted,solo,hidden}`; insert/move/split/trim/**slip/slide/roll**/snap/ripple; trả `TimelineDiff`.
- **Media Engine** (`§3`): media pool content-hash (BLAKE3), probe FFmpeg, derived (thumbnail/filmstrip/waveform/proxy/PCM cache).
- **Audio Engine** (`§4`): mix graph DAG, lookahead 2 s, latency comp, SoundTouch sau trait `TimeStretcher`.
- **Video Engine** (`§5`): decode FFmpeg, compositor wgpu, shader layer/blend/mask, texture cache.
- **Effects/Animation/Transition Engine** (`§6`): parameter channel + keyframe + bezier 20 vòng; effect pass graph registry; **Transition Engine thiết kế mới**.
- **Preview/Render/Export Engine** (`§7`): scheduler wall-clock; render graph `floor(duration/tpf)`; export FFmpeg MP4/WebM; **headless CLI** (`daubuoi-cut render`).

### 7.5 Project format & data flow

`docs/ENGINE_SPEC.md §1.2`: Working project = thư mục `<ten>.dbcutwork/` (`project.json` + `cache/` + `autosave/`); Bundle `.dbcut` = ZIP (`manifest.json` + `project.json` + `media/` + `cache/`). Media gốc **không** mặc định nhúng — lưu đường dẫn + content hash + tên gốc để relink. Data flow boundary: `UI → dc-bridge → dc-session → dc-command/dc-project → engine core → dc-platform (FFmpeg/wgpu/OS) → frame → dc-bridge` (`§10.1` sơ đồ mermaid).

### 7.6 Quyết định đã chốt vs chưa chốt

- **Đã chốt:** D-007 (kiến trúc 14 crate + boundary C ABI/message + wgpu + FFmpeg/SoundTouch LGPL) (`docs/DECISION_LOG.md`); D-008 (chiến lược license); D-006 (kế thừa baseline Classic).
- **Chưa chốt:** UI toolkit (để chủ dự án/design); chưa hiện thực bất kỳ crate nào (đặc tả, không phải code).

---

## 8. Product Requirements

Nguồn: `docs/PRODUCT_SPEC.md` (P6); bổ sung `docs/UI_UX_REQUIREMENTS.md` (P7).

### 8.1 Mục tiêu & định vị

`docs/PRODUCT_SPEC.md §1.1`: trình biên tập video **native trên Windows**, hiệu năng cao, ổn định, engine độc lập sẵn sàng cho plugin + tự động hóa/headless; **lấp khoảng trống** của Classic/mới (Transitions, effects phong phú, Editor API, headless).

### 8.2 Nền tảng mục tiêu

`docs/PRODUCT_SPEC.md §2.2`: Windows 10/11 x64 (arm64 = Should), GPU DX12/Vulkan, **offline-first**, không telemetry mặc định, không sửa file nguồn.

### 8.3 Đối tượng sử dụng

`docs/PRODUCT_SPEC.md §1.2`: U1 Creator cá nhân · U2 Prosumer/Freelancer · U3 Nhà sản xuất nhỏ/Team · U4 Lập trình viên/Integrator.

### 8.4 MVP scope & ngoài MVP

- **Trong phạm vi v1:** toàn bộ F01–F14 ở mức cơ bản (`docs/PRODUCT_SPEC.md §2` MoSCoW; `§1.3` In-scope).
- **Ngoài phạm vi v1:** mobile, cloud collab, ASR auto-caption, VR/360, motion graphics nâng cao (`§1.3` Out-of-scope).
- **MVP theo roadmap = M0–M6** (`docs/ROADMAP_AND_BACKLOG.md §1.2`).

### 8.5 Yêu cầu chức năng (MoSCoW F01–F14)

`docs/PRODUCT_SPEC.md §2` — F01 Project, F02 Media, F03 Timeline/Track, F04 Clip ops, F05 Transform/Canvas, F06 Audio, F07 Text/Subtitle, F08 Effects, F09 Transitions, F10 Animation/Keyframes, F11 Preview/Playback, F12 Render/Export, F13 Undo/Redo, F14 Extensibility. Phần lớn = **Must**; slip/slide/roll, SRT/ASS, HW encode, Editor API công khai = **Should**; scripting = **Could** (`§2`, cột "Ưu tiên").

### 8.6 Yêu cầu phi chức năng

`docs/PRODUCT_SPEC.md §3`: NFR **P-01..P-08** (UI 60 fps; seek < 250 ms cached / < 1 s uncached; preview ≥ 30 fps, A/V sync ≤ 40 ms; export ≥ 1× SW / ≥ 4× HW; cold start < 3 s; mở 1000 element < 2 s; RAM < 2 GB (4K < 4 GB); autosave async < 200 ms); ổn định (không mất dữ liệu, heap tăng < 5%/8 h); bảo mật (plugin sandbox, không ghi secret); i18n VI/EN; determinism.

### 8.7 UI/UX (bàn giao, không áp đặt thiết kế)

`docs/UI_UX_REQUIREMENTS.md §1–§5`: 10 nguyên tắc UX (UX-P1..P10); IA 7 vùng; 8 workflow WF-01..WF-08; 4 trạng thái chung; hợp đồng UI↔Engine (§5.1); ranh giới "design được/không được tự quyết" (§5.3); checklist bàn giao (§5.2).

---

## 9. Current Roadmap & Progress

Nguồn: `docs/PROGRESS.md`, `docs/MASTER_ROADMAP.md`, `docs/CHECKPOINT_LOG.md`, `docs/ROADMAP_AND_BACKLOG.md`.

### 9.1 Tiến độ theo phase (đã hoàn tất)

| Phase | Tên | Task | Done verified | Sản phẩm chính | Commit (xem `CHECKPOINT_LOG.md`) |
|---|---|---|---|---|---|
| P0 | Khởi tạo & kiểm toán 2 repo | 7 | 7 | P0_AUDIT, DEPS, MODULE_MAP, BUILD_AND_RUN + khung | `bb9af78`/`ac5366a` |
| P1 | Tính năng OpenCut Classic | 16 | 16 | `CLASSIC_FEATURE_CATALOG.md` | `31d82e4` |
| P2 | Tính năng OpenCut mới | 11 | 11 | `OPENCUT_NEW_FEATURE_CATALOG.md` | `f69c71d` |
| P3 | Đối chiếu hai phiên bản | 7 | 7 | `COMPARISON_REPORT.md` | `1fa85d3` |
| P4 | Thuật toán & luồng xử lý | 16 | 16 | `ALGORITHM_REPORT.md` | `5a6d361` |
| P5 | Thiết kế engine độc lập | 11 | 11 | `ENGINE_SPEC.md` | `efe673f` |
| P6 | Đặc tả sản phẩm | 7 | 7 | `PRODUCT_SPEC.md` | `381c657` |
| P7 | UI/UX & roadmap & nghiệm thu | 6 | 6 | `UI_UX_REQUIREMENTS.md`, `ROADMAP_AND_BACKLOG.md`, `RESEARCH_ACCEPTANCE.md` | `00e0e55` |
| **Tổng** | | **81** | **81** | | |

Chi tiết task-level: `docs/PROGRESS.md` (mục "Chi tiết Task" P0–P7) và `docs/MASTER_ROADMAP.md` (sơ đồ Phase→Task).

### 9.2 Tiến độ thực tế theo tài liệu & commit

- **81/81 task `done_verified`** (`docs/PROGRESS.md` bảng tổng).
- **9 checkpoint** CP-P0..CP-P7 (`docs/CHECKPOINT_LOG.md`), mỗi checkpoint có commit hash + id web + xác nhận push `main`.
- `HEAD == origin/main == 3485205` theo `docs/CHECKPOINT_LOG.md` CP-P7 (commit content `00e0e55`, commit ghi nhận CP-P7 `3485205`).

### 9.3 Roadmap thi công đề xuất (M0–M8)

`docs/ROADMAP_AND_BACKLOG.md §1.2`: M0 Foundation · M1 Media+Timeline · M2 Editing ops · M3 Transform+Audio · M4 Effects+Transitions · M5 Animation/Keyframes · M6 Export+Batch (headless) · M7 Text/Subtitle · M8 Plugin/API+Hardening. **MVP = M0–M6**; v1.1–v2.x là giai đoạn mở rộng (`§1.3`).

### 9.4 Dependency & đường găng

`docs/ROADMAP_AND_BACKLOG.md §2.3` (đồ thị mermaid) và `§2.4`: đường găng MVP = **BL-001 → BL-004 → BL-005 → BL-009 → BL-010 → BL-016 → BL-022 → BL-024 → BL-026**. Rủi ro cao cần spike sớm: FFmpeg LGPL + tránh GPL, A/V sync, GPU compositor đa nền tảng, decode hiệu năng cao. Backlog đầy đủ: **BL-001..BL-035** (`§2.2`).

### 9.5 Quyết định còn chờ xác nhận

`docs/DECISION_LOG.md` D-001..D-010 đã chốt; `docs/OPEN_QUESTIONS.md`: **Q-P0-1** (chưa chạy runtime) **mở/BLOCKED một phần**; **Q-P0-5** (shallow clone) **theo dõi**; Q-P0-2/3/4 **đóng**. Điểm chưa chốt kiến trúc duy nhất được ghi nhận: **UI toolkit** (`docs/ENGINE_SPEC.md §8`).

---

## 10. Missing Research & Unverified Claims

### 10.1 Nội dung CHƯA xác minh (đã nghiên cứu nhưng chưa chạy runtime)

- **Toàn bộ chương trình dựa trên phân tích tĩnh** — **không chạy** build/runtime cả hai repo; `Q-P0-1` "Mở — BLOCKED một phần" (`docs/OPEN_QUESTIONS.md`; `docs/BUILD_AND_RUN.md §4`). Các suy luận hành vi runtime ở mức **unverified** (`docs/CLASSIC_FEATURE_CATALOG.md §13`).
- **Autosave/recovery & chất lượng export thực tế** của Classic: `unverified` (`docs/CLASSIC_FEATURE_CATALOG.md §13`).
- **Chi tiết Rust GPU của Classic:** một số chi tiết chỉ suy ra từ tên shader/API export, chưa đọc line-by-line (`docs/ALGORITHM_REPORT.md §15.8`).
- **Lịch sử thay đổi nguồn:** shallow clone (`--depth 1`) → không truy được "ai thêm gì, khi nào" (`Q-P0-5`; `docs/DECISION_LOG.md` D-002).

### 10.2 Nội dung MỚI là ĐỀ XUẤT (chưa hiện thực)

- Toàn bộ **thiết kế engine** (`docs/ENGINE_SPEC.md`) — **đặc tả, chưa có code** (`docs/RESEARCH_ACCEPTANCE.md §5`).
- **Transition Engine** thiết kế mới (`ENGINE_SPEC §6.3`) — Classic không có.
- **Plugin/Editor API/headless CLI/scripting** — thiết kế mới (`ENGINE_SPEC §9.1`, `§10.3`).
- **NFR P-01..P-08** — ngưỡng mục tiêu, **cần benchmark khi thi công** (`docs/RESEARCH_ACCEPTANCE.md §5`).
- **Roadmap M0–M8 + backlog BL-001..BL-035** — kế hoạch, chưa thi công.

### 10.3 Nội dung CHƯA thực hiện / không tồn tại

- **Không có mã nguồn DaubuoiCut** — repo chỉ chứa tài liệu nghiên cứu + 2 repo nguồn (gitignored).
- Trong Classic: **Transitions**, slip/slide, track lock, Plugin API/Scripting/automation, headless/CLI → `not_found`/không tồn tại (`docs/CLASSIC_FEATURE_CATALOG.md §13`; `docs/ALGORITHM_REPORT.md §8.2`, `§12`).
- Trong OpenCut mới: toàn bộ nghiệp vụ biên tập → `absent`/`planned` (`docs/OPENCUT_NEW_FEATURE_CATALOG.md §12` Tier C).

### 10.4 Nội dung CHƯA được trình bày (khoảng trống của bộ tài liệu)

- **Chưa có thiết kế UI chi tiết** (có chủ đích) — `UI_UX_REQUIREMENTS.md` chỉ là yêu cầu (`docs/UI_UX_REQUIREMENTS.md §5.3`, UX-P10).
- **Chưa có benchmark/đo lường thực tế** cho NFR.
- **Chưa chốt UI toolkit** (`docs/ENGINE_SPEC.md §8`).

---

## 11. Conflicts and Inconsistencies

Các điểm cần lưu ý khi đọc (đã được ghi nhận trong chính tài liệu gốc, **không** phải phát hiện mới ngoài bằng chứng):

1. **README gốc của repo DaubuoiCut tối giản** (`README.md` chỉ `# DaubuoiCut`, 12 byte) — không phản ánh khối lượng nghiên cứu trong `docs/`. Không phải mâu thuẫn nội dung, nhưng người đọc mới có thể đánh giá thấp phạm vi dự án.
2. **`README.md` của OpenCut mới "hứa" nhiều tính năng (Editor API, plugin-first, MCP, headless, scripting, mobile)** trong khi repo chỉ là skeleton — các mục này là **`planned`**, không phải hiện có (`docs/OPENCUT_NEW_FEATURE_CATALOG.md §8`, `§13.1`). Đây là **khoảng cách giữa tuyên bố và hiện thực**, đã được quy kết rõ.
3. **`changelog/0.1.0–0.3.0.md` trong repo OpenCut mới thực chất mô tả Classic** (đã xác minh các crate chỉ tồn tại ở classic) — dễ gây nhầm "OpenCut mới đã có các tính năng này" (`docs/OPENCUT_NEW_FEATURE_CATALOG.md §10`; `docs/COMPARISON_REPORT.md §3.3`).
4. **Tài liệu kiến trúc bên trong Classic lỗi thời** (`docs/actions.md`, `docs/effects-renderer.md`, `docs/keyframes.md` trỏ tới `src/lib/*`/`src/stores/*` không còn tồn tại) (`docs/CLASSIC_FEATURE_CATALOG.md`, khối "Cảnh báo tài liệu lỗi thời").
5. **Định danh sản phẩm:** mã nội bộ là **DaubuoiCut**, nhưng chương trình nghiên cứu được tài liệu gọi là "DaubuoiCut Research Program" và nhánh công tác là `trae/agent-PSmdWK`/branch đích `main` — không có xung đột nội dung, chỉ cần lưu ý khi truy vết commit.
6. **Hai phiên bản OpenCut "cùng nhà" nhưng không chia sẻ data model** — điểm chung chỉ ở định hướng; dễ hiểu nhầm là "bản mới kế thừa code bản cũ" trong khi thực tế bản mới viết lại từ đầu (`docs/COMPARISON_REPORT.md §3.2–§3.3`).

> Không phát hiện **mâu thuẫn số liệu nội bộ** giữa các tài liệu `docs/` (đều nhất quán: 81/81 task, SHA nguồn `cf5e79e9`/`e6680107`, F01–F14, D-001..D-010).

---

## 12. Recommendations for Next Steps

> Đây là **khuyến nghị diễn giải từ nội dung repository** (chủ yếu `docs/RESEARCH_ACCEPTANCE.md §7`, `docs/ROADMAP_AND_BACKLOG.md §2.4`). Không tạo bằng chứng mới.

1. **Kết luận sẵn sàng:** nghiên cứu đã đủ để **chuyển sang thiết kế kiến trúc chi tiết (thi công)**. Trình tự đọc khuyến nghị: `ENGINE_SPEC.md` → `PRODUCT_SPEC.md` → `ROADMAP_AND_BACKLOG.md` (`docs/RESEARCH_ACCEPTANCE.md §7.1`).
2. **Chốt điểm còn để ngỏ trước khi code:** (a) **UI toolkit** (`ENGINE_SPEC §8`); (b) xác nhận chủ đích **push thẳng `main`** vẫn tiếp tục (D-005) hay đổi sang nhánh tính năng cho thi công.
3. **Spike kỹ thuật sớm (rủi ro cao):** FFmpeg build **LGPL** + encode **tránh GPL** (OpenH264/HW); A/V sync; GPU compositor wgpu đa nền tảng; decode hiệu năng cao (`docs/ROADMAP_AND_BACKLOG.md §2.4`).
4. **Thiết kế UI:** dùng `UI_UX_REQUIREMENTS.md` làm đầu vào; chủ dự án tự do thiết kế phần thẩm mỹ (`§7.2`).
5. **Bám mốc & dependency:** M0→M8, đường găng BL-001→…→BL-026 (`docs/ROADMAP_AND_BACKLOG.md §1.2`, `§2.4`).
6. **Giữ baseline nguyên trạng:** muốn đổi (đổi SHA nguồn/đổi quyết định kiến trúc) phải tạo **decision + checkpoint mới**, không sửa lịch sử (`docs/RESEARCH_ACCEPTANCE.md §7.5`; `docs/RESEARCH_ACCEPTANCE.md §4.4`).
7. **Bổ sung xác minh runtime khi sang thi công:** chuyển các mục `unverified` (Q-P0-1) thành có bằng chứng bằng cách chạy build/thử nghiệm trong môi trường đủ điều kiện (`docs/BUILD_AND_RUN.md §5`).
8. **Lưu ý tuân thủ license ngay từ M0:** đưa BL-034 (dynamic-link LGPL + `cargo-deny` + NOTICE) và BL-035 (CI/CD) vào **M0→M6** (`docs/ROADMAP_AND_BACKLOG.md §2.2`).

---

## 13. Complete Source Document Index

### 13.1 Tài liệu gốc trong repo (nguồn trích dẫn chính)

| # | Đường dẫn | Phase | Vai trò | Trạng thái xác minh |
|---|---|---|---|---|
| 1 | [README.md](file:///workspace/README.md) | — | Tên dự án (tối giản) | — |
| 2 | [MASTER_ROADMAP.md](file:///workspace/docs/MASTER_ROADMAP.md) | Điều phối | Roadmap tổng + 9 quy tắc + nguồn cố định | [E] |
| 3 | [PROGRESS.md](file:///workspace/docs/PROGRESS.md) | Điều phối | Trạng thái 81/81 task | [E] |
| 4 | [CHECKPOINT_LOG.md](file:///workspace/docs/CHECKPOINT_LOG.md) | Điều phối | CP-P0..CP-P7 (hash + id web) | [E] |
| 5 | [DECISION_LOG.md](file:///workspace/docs/DECISION_LOG.md) | Điều phối | D-001..D-010 | [E] |
| 6 | [OPEN_QUESTIONS.md](file:///workspace/docs/OPEN_QUESTIONS.md) | Điều phối | Q-P0-1..Q-P0-5 | [E] |
| 7 | [P0_REPOSITORY_AUDIT.md](file:///workspace/docs/P0_REPOSITORY_AUDIT.md) | P0 | Kiểm toán 2 repo | [R] |
| 8 | [DEPENDENCIES_AND_LICENSES.md](file:///workspace/docs/DEPENDENCIES_AND_LICENSES.md) | P0 | Inventory dependency/license | [E] (nền; chốt ở P6) |
| 9 | [MODULE_MAP.md](file:///workspace/docs/MODULE_MAP.md) | P0 | Bản đồ module | [R] |
| 10 | [BUILD_AND_RUN.md](file:///workspace/docs/BUILD_AND_RUN.md) | P0 | Quy trình build/run | [E] (partial-run; Q-P0-1) |
| 11 | [CLASSIC_FEATURE_CATALOG.md](file:///workspace/docs/CLASSIC_FEATURE_CATALOG.md) | P1 | Danh mục tính năng Classic | [R] |
| 12 | [OPENCUT_NEW_FEATURE_CATALOG.md](file:///workspace/docs/OPENCUT_NEW_FEATURE_CATALOG.md) | P2 | Danh mục tính năng OpenCut mới | [E] |
| 13 | [COMPARISON_REPORT.md](file:///workspace/docs/COMPARISON_REPORT.md) | P3 | Đối chiếu Classic vs mới | [R] |
| 14 | [ALGORITHM_REPORT.md](file:///workspace/docs/ALGORITHM_REPORT.md) | P4 | Thuật toán & luồng xử lý | [R] |
| 15 | [ENGINE_SPEC.md](file:///workspace/docs/ENGINE_SPEC.md) | P5 | Đặc tả engine độc lập | [P] |
| 16 | [PRODUCT_SPEC.md](file:///workspace/docs/PRODUCT_SPEC.md) | P6 | Đặc tả sản phẩm & license | [P] (license: [E]) |
| 17 | [UI_UX_REQUIREMENTS.md](file:///workspace/docs/UI_UX_REQUIREMENTS.md) | P7 | Yêu cầu UI/UX | [P] |
| 18 | [ROADMAP_AND_BACKLOG.md](file:///workspace/docs/ROADMAP_AND_BACKLOG.md) | P7 | Roadmap MVP + backlog | [P] |
| 19 | [RESEARCH_ACCEPTANCE.md](file:///workspace/docs/RESEARCH_ACCEPTANCE.md) | P7 | Nghiệm thu & khóa baseline | [E] |

### 13.2 Nguồn nghiên cứu bên ngoài (clone read-only, gitignored)

| Nguồn | Đường dẫn cục bộ | Commit SHA | Trạng thái | License |
|---|---|---|---|---|
| OpenCut Classic | `sources/opencut-classic/` | `cf5e79e919144200294fb9fed22a222592a0aeea` | Archived (2026-05-17), 1128 file | MIT |
| OpenCut (rewrite) | `sources/opencut/` | `e668010778568641babef2cc40be4703ae6916d6` | Active/sớm, 130 file | MIT |

Nguồn: `docs/MASTER_ROADMAP.md` (mục "Nguồn nghiên cứu"); `docs/P0_REPOSITORY_AUDIT.md §1`.

### 13.3 Ghi chú về phạm vi bàn giao này

- Tài liệu này **không** thay thế, sửa đổi hay di chuyển bất kỳ tài liệu gốc nào trong `docs/`.
- Mọi nhận định đều trỏ về tài liệu/heading nguồn; nhãn `[E]/[R]/[P]/[N]` phản ánh mức bằng chứng.
- Bàn giao kèm file nén `DAUBUOICUT_RESEARCH_HANDOFF.zip` chứa **bản sao** các tài liệu nguồn để đọc độc lập (xem mục "Nội dung ZIP" bên dưới).

---

## Phụ lục — Nội dung `DAUBUOICUT_RESEARCH_HANDOFF.zip`

> **Lưu ý về yêu cầu gốc:** phần mô tả nội dung ZIP trong prompt bị **cắt cụt ở câu "ZIP phải"**. ZIP dưới đây được đóng gói theo cách hợp lý nhất để phục vụ mục tiêu "ChatGPT đọc/đánh giá": gồm **báo cáo bàn giao + bản sao toàn bộ tài liệu nguồn cần thiết**. Nếu chủ dự án muốn nội dung ZIP khác (ví dụ chỉ gồm báo cáo), có thể yêu cầu đóng gói lại.

ZIP chứa:
1. `DAUBUOICUT_RESEARCH_HANDOFF.md` — báo cáo bàn giao này (13 phần).
2. `docs/` — **bản sao nguyên trạng** 18 tài liệu nghiên cứu gốc.
3. `README.md` — bản sao.
4. `MANIFEST.txt` — danh sách file + kích thước/dòng + SHA-256 để kiểm tính toàn vẹn.

*Hết `DAUBUOICUT_RESEARCH_HANDOFF.md`.*
