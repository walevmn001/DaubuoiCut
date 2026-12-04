# P0 — Kiểm toán hai repository OpenCut

Ngày kiểm tra: 2026-12-04 · Người thực hiện: 1 AI Agent (tuần tự)
Phương pháp: clone read-only (`--depth 1`), đọc README/AGENTS.md/manifest, liệt kê cây thư mục. Không sửa đổi repo nguồn.

## 1. Nhận diện hai repository

### 1.1 OpenCut Classic (`opencut-classic`)
- URL: https://github.com/OpenCut-app/opencut-classic
- Vai trò: **Codebase OpenCut gốc**; đây là bản đang chạy production tại `opencut.app` tại thời điểm kiểm tra.
- Trạng thái: **Archived (Public archive)** — theo README: *"This is the original OpenCut codebase. It's archived and no longer maintained."* Ngày archive ghi nhận: 2026-05-17.
- Branch: `main` · Commit: `cf5e79e919144200294fb9fed22a222592a0aeea` · Commit cuối: `2026-05-17 docs: readme`
- Số file tracked: 1128
- License: **MIT** (`LICENSE`, "Copyright 2025-2026 OpenCut")
- README khuyến nghị: rewrite đang diễn ra tại `opencut-app/opencut`.

### 1.2 OpenCut mới (`opencut`)
- URL: https://github.com/OpenCut-app/OpenCut
- Vai trò: **Bản viết lại từ đầu** ("rewritten from the ground up"), sinh thái đa nền tảng từ một codebase Rust core.
- Trạng thái: Active development ("We're not set up to take outside contributions yet while the architecture is being designed"). Giai đoạn rất sớm.
- Branch: `main` · Commit: `e668010778568641babef2cc40be4703ae6916d6` · Commit cuối: `2026-09-24 ci(media): add the workflow that builds FFmpeg for every platform`
- Số file tracked: 130 (rất gọn — kiến trúc đang định hình)
- License: **MIT** (`LICENSE`, "Copyright 2026 OpenCut")
- Mục tiêu công bố: Editor API, plugin-first, Rust core (desktop/mobile/web), MCP server, headless mode, scripting tab.

> Ghi chú bằng chứng: cả hai đều MIT → có thể tham chiếu/đọc tự do; nghĩa vụ phân phối sẽ được rà kỹ ở P6 (LICENSE_COMPLIANCE).

## 2. Công nghệ & cấu trúc

### 2.1 OpenCut Classic
Kiến trúc workspace tham vọng: **UI shell tách khỏi core logic**. Theo `AGENTS.md`:
> Migration đang chuyển toàn bộ business logic vào `rust/`. Mỗi app trong `apps/` chỉ là UI shell (rendering, interaction, platform-specific), **không sở hữu logic**. `rust/` là nguồn chân lý duy nhất cho mọi code non-UI (không components/hooks/framework imports).

Cấu trúc gốc:
- `apps/web/` — Next.js 16 + React 19 (TypeScript), deploy qua OpenNext/Cloudflare.
- `apps/desktop/` — Native desktop **GPUI** (Rust), *in progress*.
- `rust/crates/` — core platform-agnostic: `gpu` (wgpu 29), `effects`, `masks`, `compositor`, `time`, `bridge` (proc-macro).
- `rust/wasm/` — WASM bindings (`wasm-pack`, package `opencut-wasm`).
- `apps/web/src/` — rất nhiều domain feature (chi tiết ở `MODULE_MAP.md`).
- `docs/` — tài liệu kiến trúc: `actions.md`, `effects-renderer.md`, `keyframes.md`, `countries-search.md`.
- `notes/primitives-vs-domains.md` — ghi chú thiết kế.

Build/tooling Classic: Bun workspaces + Turborepo (`turbo.json`), `biome.json`, `eslint.config.mjs`, `docker-compose.yml` (Postgres + Redis), Drizzle ORM.

### 2.2 OpenCut mới
Kiến trúc monorepo hiện đại, build bằng **moonrepo + proto** (`.prototools`: moon 2.3.3, bun 1.3.11, rust 1.97.0).
- `apps/web/` — Vite 8 + React 19 + TanStack (Router/Start) + Tailwind 4; target Cloudflare (`wrangler.jsonc`). Dev: `moon run web:dev` → `localhost:5173`.
- `apps/api/` — API **Cloudflare Worker** viết bằng **Elysia**. Dev: `moon run api:dev` → `localhost:8787`.
- `apps/desktop/` — Rust **GPUI 0.2.2**.
- `crates/media/setup/` — crate media (đang ở giai đoạn `setup`).
- `brand/` — tài sản thương hiệu; `changelog/` — changelog.
- `Cargo.toml` (workspace): edition 2024, members mới chỉ `apps/desktop`; `crates/*` đang bị comment → chưa nối vào workspace.

### 2.3 So sánh nhanh công nghệ
| Khía cạnh | Classic | Mới |
|---|---|---|
| Repo | opencut-classic (archived) | OpenCut (active, sớm) |
| Web framework | Next.js 16 (SSR/OpenNext) | Vite 8 + TanStack Start (SPA/SSR) |
| API | Next routes + Drizzle/Postgres/Redis | Elysia trên Cloudflare Workers |
| Desktop | GPUI (WIP) | GPUI (WIP) |
| Rust core | 6 crates (compositor/gpu/effects/masks/time/bridge) + wasm | crates/media (setup) — rất sơ khai |
| Build tool | Bun workspaces + Turbo | moon + proto |
| Media libs | mediabunny, wavesurfer.js, soundtouchjs | chưa lộ diện |

## 3. Kết luận P0 (audit)
- Classic là **nguồn nghiên cứu tính năng chính** (đầy đủ, production-ready, feature-rich).
- OpenCut mới là **nguồn nghiên cứu kiến trúc tương lai** (plugin-first, Rust core, đa nền tảng) nhưng còn quá sớm để trích xuất thuật toán.
- Cả hai MIT.
- Bước kế tiếp (P1/P2): kiểm kê tính năng & truy vết source code có bằng chứng.
