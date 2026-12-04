# MODULE_MAP.md — Bản đồ module cấp cao (P0)

Chỉ ghi những gì có bằng chứng từ cây thư mục và manifest. Chi tiết symbol/API sẽ được truy vết ở P1/P2.

## 1. OpenCut Classic (`sources/opencut-classic`)

### 1.1 Tầng (theo `AGENTS.md`)
- **UI shells** (`apps/web`, `apps/desktop`): rendering/interaction/platform. Không chứa business logic (đang migration dần sang Rust).
- **Core** (`rust/`): platform-agnostic, nguồn chân lý logic.

### 1.2 `rust/` (core — đã hiện thực)
| Crate | Vai trò |
|---|---|
| `time` | Kiểu thời gian/timebase (`src/time.rs`) |
| `bridge` | proc-macro (cầu nối type giữa Rust ↔ TS/WASM) |
| `gpu` | lớp GPU trên `wgpu` |
| `effects` | hiệu ứng GPU |
| `masks` | mặt nạ |
| `compositor` | compositor (dùng gpu+effects+masks) |
| `rust/wasm` | bindings WASM → package `opencut-wasm` |

### 1.3 `apps/web/src/` — nhóm theo miền
| Nhóm | Thư mục | Chức năng suy ra |
|---|---|---|
| Shell / routing | `app`, `site`, `blog`, `changelog` | Trang Next.js, marketing, changelog |
| Auth | `auth` | Đăng nhập (better-auth) |
| State / store | `core` (managers), `timeline/timeline-store.ts`, `preview/preview-store.ts` | Quản lý trạng thái |
| Command system | `commands` (`base-command`, `batch-command`, `media/`, `project/`, `scene/`, `timeline/`) | Undo/redo + command pattern |
| Project | `project` (types, components) | Model & UI project |
| Persistence | `db` (drizzle), `services/storage`, `migrations` | Lưu trữ, DB |
| Media | `media` (audio, thumbnail, processing, waveform-summary, use-file-upload, mediabunny.ts) | Import/probe/thumbnail/waveform |
| Media services | `services/video-cache`, `services/waveform-cache`, `services/transcription` | Cache video/waveform, transcription |
| Timeline | `timeline` (controllers, components, snapping, placement, group-move/resize, bookmarks, audio-separation, scenes, drag…) | Toàn bộ engine timeline trên UI |
| Preview | `preview` (controllers, components, hit-test, overlays, zoom, preview-coords) | Khung xem trước & tương tác |
| Rendering | `services/renderer`, `rendering`, `canvas`, `background` | Render pipeline (TS + wasm) |
| Effects | `effects` (definitions, registry), `graphics`, `gradients`, `stickers`, `masks` | Hiệu ứng/đồ họa |
| Animation | `animation` (keyframes, interpolation, bezier, curve-bridge, channels, transform) | Keyframe engine |
| Audio | `sounds`, `media/audio*.ts`, `services/waveform-cache` | Âm thanh |
| Text/Subtitle | `text`, `subtitles`, `transcription`, `fonts` | Text, phụ đề, font |
| Retime/Speed | `retime`, `speed`, `ripple` | Đổi tốc độ, ripple |
| Export | `export` (defaults, mime-types) | Xuất video |
| Selection/Utils | `selection`, `clipboard`, `utils`, `hooks`, `guides`, `params`, `types`, `fps`, `diagnostics`, `feedback`, `wasm` | Tiện ích hỗ trợ |

### 1.4 Tài liệu kiến trúc sẵn có (nguồn nghiên cứu quan trọng)
- `docs/actions.md` (85 dòng)
- `docs/effects-renderer.md` (96 dòng)
- `docs/keyframes.md` (204 dòng)
- `docs/countries-search.md`
- `notes/primitives-vs-domains.md`

## 2. OpenCut mới (`sources/opencut`)

| Vùng | Đường dẫn | Vai trò |
|---|---|---|
| Web app | `apps/web` | Vite 8 + React 19 + TanStack Router/Start; target Cloudflare |
| API | `apps/api` | Elysia trên Cloudflare Worker |
| Desktop | `apps/desktop` | GPUI (Rust) |
| Media crate | `crates/media/setup` | crate media (sơ khai) |
| Brand | `brand` | tài sản thương hiệu (marks/*.svg) |
| Changelog | `changelog` | ghi chú phát hành |
| Build config | `moon.yml`, `.moon/`, `.prototools` | moonrepo + proto (bun, rust, moon pins) |
| Rust workspace | `Cargo.toml` (edition 2024) | members: `apps/desktop`; `crates/*` comment |

Kiến trúc công bố (README): Editor API, plugin-first, Rust core cho web/desktop/mobile, MCP server, headless mode, scripting tab → sẽ là **tham chiếu kiến trúc** cho P5 (chưa có đủ code để trích thuật toán).

## 3. Khác biệt cấp cao giữa hai bản
- Classic: monolith tính năng trên Next.js; core Rust mới tách một phần (compositor/gpu/effects/masks/time).
- Mới: tách ngay từ đầu thành `web` / `api` / `desktop` + crates, build bằng moon, hướng plugin-first & headless. Hiện chưa có logic editor đáng kể.
