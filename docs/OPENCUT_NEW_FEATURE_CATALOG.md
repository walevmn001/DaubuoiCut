# OPENCUT_NEW_FEATURE_CATALOG.md — Danh mục tính năng OpenCut mới (bản viết lại)

> Phạm vi: repository **OpenCut-app/OpenCut** (bản viết lại / rewrite), branch `main`, commit `e668010778568641babef2cc40be4703ae6916d6` (2026-09-24, "ci(media): add the workflow that builds FFmpeg for every platform").
> Mục đích: Kiểm kê **toàn bộ** tính năng/module/điểm vào của OpenCut mới phục vụ Phase P2, có truy vết file/symbol và trạng thái thực tế.
> Phương pháp: đọc read-only toàn bộ 130 file tracked (shallow clone). Mọi khẳng định đều kèm đường dẫn file.

## 0. Định nghĩa trạng thái dùng trong tài liệu

| Nhãn | Ý nghĩa |
|---|---|
| `implemented` | Có code chạy được cho mục đích cụ thể của nó (dù nhỏ). |
| `partial` | Có một phần (ví dụ chỉ script cấu hình/hạ tầng, chưa có lõi). |
| `skeleton` | Chỉ là khung UI/структура tối thiểu, không có nghiệp vụ. |
| `stub` | Trang/hàm có chỗ dành sẵn nhưng nội dung là placeholder. |
| `planned` | Được tuyên bố trong README/tài liệu nhưng chưa có code. |
| `absent` | Không tồn tại dấu vết nào trong repo. |

## 1. Kết luận nhanh (TL;DR)

Tại SHA này, **OpenCut mới là một bộ khung tái cấu trúc (rewrite skeleton), KHÔNG phải một trình biên tập video hoạt động được.**

- Repo chỉ có **130 file**. Toàn bộ nghiệp vụ chỉnh sửa video (media ingest, timeline, preview, playback, effects, keyframes, audio, export) **chưa tồn tại**.
- Có 3 ứng dụng: `apps/web` (scaffold TanStack Start), `apps/api` (Elysia "health/echo"), `apps/desktop` (cửa sổ GPUI với 4 panel rỗng).
- **Không có Rust core** dùng chung: workspace Cargo chỉ chứa `apps/desktop`; `crates/*` bị comment-out; crate duy nhất còn lại (`crates/media`) chỉ có **script setup FFmpeg** (TypeScript), chưa có mã Rust.
- Toàn bộ tính năng "đỉnh" (Editor API, plugin-first, Rust core đa nền tảng, MCP server, headless, scripting tab) chỉ được **tuyên bố trong `README.md`** dưới dạng "What's coming".
- Thư mục `changelog/0.1.0–0.3.0.md` mô tả tính năng của **OpenCut Classic** (đã xác minh), không phản ánh repo mới.

Hệ quả: giá trị của OpenCut mới với dự án DaubuoiCut nằm ở **định hướng kiến trúc**, không phải ở hành vi tính năng (xem §13).

## 2. Cấu trúc repository & toolchain (P2-T1 `87bd5b8a`)

### 2.1 Cây thư mục cấp cao
```
opencut/
├── apps/
│   ├── api/         # Elysia trên Cloudflare Workers
│   ├── desktop/     # GPUI + Rust (chỉ là cửa sổ)
│   └── web/         # TanStack Start + React 19 + Tailwind + shadcn
├── crates/
│   └── media/       # CHỈ có setup/{ffmpeg.json, setup.ts} — chưa có mã Rust
├── brand/marks/     # 5 SVG logo/symbol
├── changelog/       # 0.1.0 / 0.2.0 / 0.3.0 (mô tả Classic)
├── .moon/           # workspace.yml, toolchains.yml
├── .github/         # workflows (bun-ci, media-deps) + issue templates
├── moon.yml, Cargo.toml, Cargo.lock, bunfig.toml, LICENSE, README.md
└── .prototools, .env.example
```
Bằng chứng: `git ls-files` (130 file). Phân bố: 56 component UI web, 7 component desktop, 5 panel desktop, 5 brand, 5 .github, 3 changelog, 3 route web…

### 2.2 Toolchain & build system
- [`.prototools`](file:///workspace/sources/opencut/.prototools): pin `moon = "2.3.3"`, `bun = "1.3.11"`, `rust = "1.97.0"`.
- [`.moon/workspace.yml`](file:///workspace/sources/opencut/.moon/workspace.yml): projects = globs `apps/*`, `crates/*`.
- [`.moon/toolchains.yml`](file:///workspace/sources/opencut/.moon/toolchains.yml): package manager `bun`; `rust: {}`.
- [`moon.yml`](file:///workspace/sources/opencut/moon.yml) (root): task `upload-logos` (đẩy SVG lên R2 qua wrangler).
- Task theo app: [`apps/web/moon.yml`](file:///workspace/sources/opencut/apps/web/moon.yml) (`dev/build/test/deploy`), [`apps/api/moon.yml`](file:///workspace/sources/opencut/apps/api/moon.yml) (`dev/build/deploy`), [`apps/desktop/moon.yml`](file:///workspace/sources/opencut/apps/desktop/moon.yml) (`dev/check/build`, `cargo`).
- CI: [`.github/workflows/bun-ci.yml`](file:///workspace/sources/opencut/.github/workflows/bun-ci.yml) chạy `moon ci` trên ubuntu/windows/macos; [`.github/workflows/media-deps.yml`](file:///workspace/sources/opencut/.github/workflows/media-deps.yml) build FFmpeg cho 6 nền tảng (workflow_dispatch).

Điểm vào build (README §Development):
```
proto use
moon run web:dev       # localhost:5173
moon run api:dev       # localhost:8787
moon run desktop:dev   # cargo run
```

### 2.3 Điểm vào (entry points) từng app
| App | File | Điểm vào |
|---|---|---|
| web | [`apps/web/src/router.tsx`](file:///workspace/sources/opencut/apps/web/src/router.tsx) | `getRouter()` tạo TanStack Router (`routeTree.gen`) |
| web | [`apps/web/src/routes/__root.tsx`](file:///workspace/sources/opencut/apps/web/src/routes/__root.tsx) | `createRootRoute` → `RootDocument` (html/head/TooltipProvider) |
| desktop | [`apps/desktop/src/main.rs`](file:///workspace/sources/opencut/apps/desktop/src/main.rs) | `main()` → `Application::new().run` → `Shell` |
| api | [`apps/api/src/index.ts`](file:///workspace/sources/opencut/apps/api/src/index.ts) | `new Elysia({adapter: CloudflareAdapter})` |

Cấu hình build web: [`vite.config.ts`](file:///workspace/sources/opencut/apps/web/vite.config.ts) (plugins: devtools, cloudflare SSR, tailwindcss, tanstackStart, viteReact); [`apps/web/package.json`](file:///workspace/sources/opencut/apps/web/package.json); manifest scaffold [`.cta.json`](file:///workspace/sources/opencut/apps/web/.cta.json) (framework react, add-ons `cloudflare`, `shadcn`).

### 2.4 Phạm vi "OpenCut mới" (từ README)
[`README.md`](file:///workspace/sources/opencut/README.md) khẳng định *"OpenCut is being rewritten from the ground up"* và liệt kê **đang phát triển (What's coming)**: Editor API, plugin-first architecture, desktop–mobile–browser từ một codebase (Rust core), MCP server cho AI agents, headless mode, scripting tab trong editor. Phiên bản cũ (classic) là bản dùng được hiện nay.

## 3. Application shell & khả năng editor (P2-T2 `008bd116`)

### 3.1 Web shell — `skeleton`
- File-based routing TanStack: chỉ có 3 route — [`routes/index.tsx`](file:///workspace/sources/opencut/apps/web/src/routes/index.tsx) (`<p>hello world!</p>`), [`routes/editor.tsx`](file:///workspace/sources/opencut/apps/web/src/routes/editor.tsx) (`<h1>Editor</h1><p>Coming soon.</p>`), [`routes/__root.tsx`](file:///workspace/sources/opencut/apps/web/src/routes/__root.tsx) (document shell + `TooltipProvider` + TanStack Devtools).
- [`routeTree.gen.ts`](file:///workspace/sources/opencut/apps/web/src/routeTree.gen.ts) xác nhận chỉ 2 route lá: `/` và `/editor`.
- UI kit: **56 component** trong [`apps/web/src/components/ui/`](file:///workspace/sources/opencut/apps/web/src/components/ui) (accordion, dialog, table, sidebar, command, chart, …) — đây là thư viện shadcn/ui thô, **không chứa nghiệp vụ editor**.
- Utils duy nhất: [`lib/utils.ts`](file:///workspace/sources/opencut/apps/web/src/lib/utils.ts) (`cn()` gộp class). Hook duy nhất: [`hooks/use-mobile.ts`](file:///workspace/sources/opencut/apps/web/src/hooks/use-mobile.ts).
- **Không có**: project model, timeline, preview, playback, toolbar/menu thực, store/state.

### 3.2 Desktop shell — `skeleton`
- [`shell.rs`](file:///workspace/sources/opencut/apps/desktop/src/shell.rs): `Shell` tạo 4 entity `Browser/Preview/Inspector/Timeline`, bố cục: hàng trên `Browser(w_1_4) | Preview(w_1_2) | Inspector(w_1_4)` + hàng dưới `Timeline(h_1_3)`.
- 4 panel chỉ render **nhãn text** giữa khung: [`browser.rs`](file:///workspace/sources/opencut/apps/desktop/src/panels/browser.rs), [`preview.rs`](file:///workspace/sources/opencut/apps/desktop/src/panels/preview.rs), [`inspector.rs`](file:///workspace/sources/opencut/apps/desktop/src/panels/inspector.rs), [`timeline.rs`](file:///workspace/sources/opencut/apps/desktop/src/panels/timeline.rs).
- UI primitives GPUI (shadcn-style): `Button`/`ButtonVariant`/`ButtonSize`, `Badge`, `Label`, `Separator`, `ContextMenu` (+ trigger), `ResizablePanelGroup` (có `clamp_fraction` + test). Xem [`components/mod.rs`](file:///workspace/sources/opencut/apps/desktop/src/components/mod.rs).
- Theme: [`theme.rs`](file:///workspace/sources/opencut/apps/desktop/src/theme.rs) — bảng màu semantic OKLCH (light/dark) + `ActiveTheme` cho `Window` + test.
- README desktop tự nhận: *"Very early. Right now this is just a window that opens."* ([`apps/desktop/README.md`](file:///workspace/sources/opencut/apps/desktop/README.md)).

**Kết luận T2:** Có shell/khung + thư viện UI; **khả năng editor = KHÔNG** (không có bất kỳ nghiệp vụ biên tập nào).

## 4. Rust core & data model (P2-T3 `72a07b76`)

- Workspace Cargo: [`Cargo.toml`](file:///workspace/sources/opencut/Cargo.toml) — `members = ['apps/desktop']`, dòng `# 'crates/*'` **bị comment**; `edition = 2024`, `resolver = "3"`; dependency chung duy nhất `gpui = "0.2.2"`.
- [`apps/desktop/Cargo.toml`](file:///workspace/sources/opencut/apps/desktop/Cargo.toml): package `opencut-desktop`, dependency duy nhất `gpui`.
- [`crates/media/`](file:///workspace/sources/opencut/crates/media) **chỉ có** `setup/ffmpeg.json` + `setup/setup.ts`. Không có `Cargo.toml`, không có `src/`, không có `build.rs` (dù comment trong setup.ts nhắc `build.rs`).
- **Không tồn tại bất kỳ data model Rust nào** (không có struct project/timeline/clip/MediaTime…).

> Đối chiếu quan trọng: changelog `0.3.0` mô tả `rust/crates/{compositor,effects,gpu,masks,time}`, `MediaTime` (120.000 ticks/s), Rust/wgpu compositor WASM, `SceneTracks`. Đã xác minh các crate đó tồn tại trong **opencut-classic** (`rust/crates/{bridge,compositor,effects,gpu,masks,time}`) nhưng **KHÔNG có** trong repo mới. Vậy changelog thuộc Classic (§10).

## 5. Media, Timeline, Preview & Playback (P2-T4 `4a38dd73`)

| Khu vực | Trạng thái | Bằng chứng / ghi chú |
|---|---|---|
| Media ingest/metadata/thumbnail | `absent` | Không có code. Chỉ có script chuẩn bị FFmpeg. |
| Giải mã media | `partial` | [`crates/media/setup/setup.ts`](file:///workspace/sources/opencut/crates/media/setup/setup.ts) tải/build **FFmpeg LGPL shared** (`--enable-shared`, disable avfilter/network/avdevice…) và [ffmpeg.json](file:///workspace/sources/opencut/crates/media/setup/ffmpeg.json) pin FFmpeg 8.1.3; nhưng **chưa có crate Rust** dùng nó. |
| Timeline (track/clip) | `skeleton` | Chỉ panel placeholder [`panels/timeline.rs`](file:///workspace/sources/opencut/apps/desktop/src/panels/timeline.rs). Web không có. |
| Preview | `skeleton` | Chỉ panel placeholder [`panels/preview.rs`](file:///workspace/sources/opencut/apps/desktop/src/panels/preview.rs). |
| Playback | `absent` | Không có. |

## 6. Audio, Effects, Animation & Rendering (P2-T5 `720fc3a2`)

- Tất cả: `absent`. Không có file/module audio, effects, keyframes/animation, renderer trong repo mới.
- Changelog (0.1.0–0.3.0) mô tả các tính năng này nhưng thuộc **Classic** (§10).

## 7. Export, CLI & headless processing (P2-T6 `5563accc`)

- Export: `absent` (không có pipeline render/export).
- CLI: `absent`.
- Headless: `planned` — README liệt kê *"Headless mode (automation, batch rendering)"* trong "What's coming".
- API hiện tại ([`apps/api/src/index.ts`](file:///workspace/sources/opencut/apps/api/src/index.ts)) chỉ có `GET /` (`{status:"ok"}`), `GET /health`, `POST /echo` (validate `{message:string}`) — `implemented` nhưng không liên quan render.

## 8. Plugin System, Editor API & Scripting (P2-T7 `6cc5548c`)

- Plugin system: `planned` (README: *"First-class third party plugins (made possible by a plugin-first architecture)"*).
- Editor API: `planned` (README mục đầu tiên trong "What's coming").
- MCP server (AI agents): `planned`.
- Scripting tab: `planned`.
- Không có bất kỳ code/hợp đồng (interface/schema) nào cho các mục trên.

## 9. Desktop, mobile & khả năng đa nền tảng (P2-T8 `41c94924`)

- Desktop: `skeleton` — GPUI. Yêu cầu nền tảng từ [`apps/desktop/README.md`](file:///workspace/sources/opencut/apps/desktop/README.md): macOS (Metal + Xcode CLT), Windows (Win32 + DirectWrite), Linux (Vulkan/Blade + Wayland/X11: `libvulkan1`, `libwayland-dev`, `libx11-xcb-dev`, `libxkbcommon-x11-dev`, `libfontconfig-dev`, cmake), WSL2/WSLg (XWayland; workaround bỏ `WAYLAND_DISPLAY` trong [`main.rs`](file:///workspace/sources/opencut/apps/desktop/src/main.rs)).
- Mobile: `absent` (không có app/cấu hình iOS/Android; không có target trong toolchain).
- Web/API: Cloudflare Workers ([`apps/api/wrangler.jsonc`](file:///workspace/sources/opencut/apps/api/wrangler.jsonc), `compatibility_date 2025-06-01`; [`apps/web/wrangler.jsonc`](file:///workspace/sources/opencut/apps/web/wrangler.jsonc)).
- Tầm nhìn: README *"Desktop, mobile, and browser from one codebase (Rust core)"* → `planned`.

## 10. Changelog & quy kết phiên bản (quan trọng)

`changelog/` chứa 3 release note:
- [0.1.0](file:///workspace/sources/opencut/changelog/0.1.0.md) (2026-02-23) — properties panel, 1000+ fonts, blend modes, color picker…
- [0.2.0](file:///workspace/sources/opencut/changelog/0.2.0.md) (2026-03-01) — keyframe animation, effects system (Blur), ripple editing.
- [0.3.0](file:///workspace/sources/opencut/changelog/0.3.0.md) (2026-04-15) — masks, graph editor, volume/speed, preview zoom, canvas backgrounds, stickers + ghi chú kỹ thuật: `MediaTime` (120.000 ticks/s), `SceneTracks`, Rust/wgpu compositor WASM (`rust/crates/{compositor,effects,gpu,masks,time}`), `apps/desktop` GPUI, migration lưu trữ v9–v25, OpenNext/Cloudflare.

**Quy kết:** các tính năng/ghi chú này mô tả **OpenCut Classic** (bản đang chạy tại opencut.app). Đã xác minh `rust/crates/{compositor,effects,gpu,masks,time}` **chỉ tồn tại ở opencut-classic**, không có ở repo mới. Do đó `changelog/` là **lịch sử kế thừa (inherited)**, KHÔNG dùng để suy ra tính năng của OpenCut mới.

## 11. Truy vết source code → trạng thái (P2-T9 `302166a8`)

| # | Khu vực tính năng | Điểm vào / khai báo | Trạng thái | Bằng chứng |
|---|---|---|---|---|
| 1 | Build system (moon+proto) | `.prototools`, `.moon/*`, `moon.yml` | `implemented` | 3 tool pin; task web/api/desktop |
| 2 | Web app scaffold | `apps/web/src/router.tsx`, `routes/__root.tsx` | `implemented` | TanStack Router + SSR document |
| 3 | Web UI kit | `apps/web/src/components/ui/*` (56 file) | `implemented` | shadcn/ui, không nghiệp vụ |
| 4 | Web editor | `apps/web/src/routes/editor.tsx` | `stub` | "Coming soon." |
| 5 | Web home | `apps/web/src/routes/index.tsx` | `stub` | "hello world!" |
| 6 | Desktop shell | `apps/desktop/src/shell.rs`, `main.rs` | `skeleton` | cửa sổ + 4 panel |
| 7 | Desktop panels | `apps/desktop/src/panels/*.rs` | `skeleton` | chỉ nhãn text |
| 8 | Desktop UI kit | `apps/desktop/src/components/*.rs` | `implemented` | Button/Badge/Label/Separator/ContextMenu/Resizable |
| 9 | Theme (OKLCH) | `apps/desktop/src/theme.rs` | `implemented` | light/dark + test |
| 10 | API service | `apps/api/src/index.ts` | `implemented` | `/`, `/health`, `/echo` |
| 11 | Media (FFmpeg setup) | `crates/media/setup/{setup.ts,ffmpeg.json}` | `partial` | tải/build FFmpeg 8.1.3 LGPL |
| 12 | Media decode crate | — | `absent` | không có Cargo/src |
| 13 | Rust core dùng chung | `Cargo.toml` (members chỉ desktop) | `absent` | `crates/*` comment-out |
| 14 | Data model (project/timeline/clip) | — | `absent` | không có định nghĩa |
| 15 | Timeline / Preview / Playback | `panels/{timeline,preview}.rs` | `skeleton`/`absent` | placeholder |
| 16 | Audio / Effects / Animation / Render | — | `absent` | không có file |
| 17 | Export / CLI | — | `absent` | không có file |
| 18 | Headless / MCP / Plugins / Editor API / Scripting | `README.md` | `planned` | "What's coming" |
| 19 | Mobile | — | `absent` | không có |
| 20 | CI | `.github/workflows/{bun-ci,media-deps}.yml` | `implemented` | moon ci + ffmpeg matrix |

## 12. Phân cấp tổng hợp (P2-T10 `b35f55af`)

- **Tier A — Hạ tầng/khung thực có (dùng được ngay):** build system moon+proto, CI, script build FFmpeg LGPL, web scaffold (TanStack Start/Cloudflare), API Elysia health/echo, desktop GPUI scaffold, hai thư viện UI (shadcn web + GPUI primitives), theme OKLCH.
- **Tier B — Chỗ dành sẵn (stub/skeleton):** route `/editor`, 4 panel desktop (Browser/Preview/Inspector/Timeline).
- **Tier C — Tuyên bố nhưng chưa có code (`planned`/`absent`):** Editor API, plugin-first, Rust core đa nền tảng, MCP server, headless, scripting tab, mobile, và toàn bộ nghiệp vụ biên tập (media ingest, timeline, preview, playback, audio, effects, keyframes, export).

Tỷ lệ: trong 20 khu vực truy vết, **~9 `implemented` (nhưng đều là hạ tầng/UI)**, 1 `partial`, ~4 `skeleton`/`stub`, và ~6 `planned`/`absent` cho mọi tính năng biên tập cốt lõi.

## 13. Kết luận & hàm ý cho P3 và các phase sau

1. **OpenCut mới ≠ nguồn tham chiếu hành vi.** Hầu như mọi tính năng biên tập còn thiếu; không thể dùng để mô tả "cách OpenCut mới làm media/timeline/effects".
2. **Giá trị nằm ở định hướng kiến trúc** (Rust core đa nền tảng, plugin-first, Editor API, MCP/headless/scripting, Cloudflare Workers) → là đầu vào cho **P5 (thiết kế engine độc lập)** và **P7 (roadmap)**, không phải cho **P3 (đối chiếu tính năng)** theo nghĩa "so hành vi".
3. **P3 sẽ gần như một chiều:** ma trận Classic-vs-mới sẽ chủ yếu rơi vào ô "Classic có / OpenCut mới chưa có". Điều này khẳng định Classic (`cf5e79e9`) là nguồn tri thức kỹ thuật chính; OpenCut mới là nguồn *định hướng*.
4. **Cần theo dõi biến động repo mới** (Q-P0-3): tại thời điểm kiểm kê, repo đang tái cấu trúc dở dang và có thể thay đổi mạnh.
5. **Phụ thuộc bên thứ ba đáng chú ý:** FFmpeg LGPL-2.1-or-later (shared) — gắn ràng buộc phân phối, cần đưa vào P6 (Q-P0-4).
