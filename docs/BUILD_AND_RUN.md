# BUILD_AND_RUN.md — Quy trình build & chạy thử (P0)

Ngày: 2026-12-04. Môi trường sandbox: Linux, không TTY, remote.

## 1. Toolchain khả dụng trong sandbox (đã kiểm tra)
| Tool | Có? | Version |
|---|---|---|
| node | ✅ | v24.1.0 |
| bun | ✅ | 1.2.14 |
| npm | ✅ | 11.4.2 |
| pnpm | ✅ | 10.5.2 |
| cargo / rustc | ✅ | 1.92.0 |
| ffmpeg | ✅ | 6.1.1 |
| docker | ❌ | — |
| wasm-pack | ❌ | — |
| moon | ❌ | — |
| proto | ❌ | — |
| Dung lượng trống `/workspace` | ⚠️ | ~2.7 GB (94% đã dùng) |

## 2. OpenCut Classic — quy trình chính thức (từ README/AGENTS)
Điều kiện: Bun; Docker/Compose (Postgres + Redis) — tùy chọn cho frontend.
```bash
# 1. env
cp apps/web/.env.example apps/web/.env.local
# 2. DB + Redis (cần Docker)
docker compose up -d db redis serverless-redis-http
# 3. cài & chạy
bun install
bun dev:web            # http://localhost:3000
```
Các script khác (root `package.json`): `build:web` (turbo), `build:wasm` (`wasm-pack build rust/wasm --target bundler --out-dir pkg`), `dev:wasm`, `lint:web`, `test` (`bun test`).
Self-host toàn bộ: `docker compose up -d` → http://localhost:3100.

### Desktop (Rust)
- Xem `apps/desktop/README.md`; cần Rust toolchain + native deps (GPUI/wgpu).
- Build: `cargo build -p opencut-desktop` (GPUI).

## 3. OpenCut mới — quy trình chính thức (từ README)
Điều kiện: cài `proto` (moonrepo).
```bash
proto use                 # cài tool versions trong .prototools (moon 2.3.3, bun 1.3.11, rust 1.97.0)
moon run web:dev          # localhost:5173
moon run api:dev          # localhost:8787
moon run desktop:dev      # xem apps/desktop/README.md
```

## 4. Kết quả thử nghiệm trong sandbox
**Trạng thái: KHÔNG chạy full build** — có lý do và không được tuyên bố là đã chạy thành công.

| Bước | Kết quả | Lý do |
|---|---|---|
| Classic `bun install` | Không chạy | Cần Docker (db/redis) cho chế độ đầy đủ; dung lượng trống thấp (~2.7GB) rủi ro; assert version `bun@1.2.18` ≠ 1.2.14 |
| Classic `cargo check` | Không chạy | Sẽ tải wgpu/nhiều crate → rủi ro dung lượng; version pins khác |
| Classic `build:wasm` | Không chạy | Thiếu `wasm-pack` (+ `cargo-watch`) |
| Mới `proto use` | Không chạy | Thiếu `proto`/`moon`; pin rust 1.97.0 ≠ 1.92.0 local |
| Mới `moon run web:dev` | Không chạy | Thiếu moon |

## 5. Đánh giá giới hạn & khuyến nghị
- Môi trường sandbox **không đủ điều kiện** chạy đầy đủ (thiếu Docker, moon/proto, wasm-pack; dung lượng thấp; version pin lệch).
- Việc "chạy thử" được **ghi nhận là BLOCKED một phần**; đã hoàn thành phần *xác định quy trình build* (deliverable chính của task).
- Khi cần chạy thực tế: ưu tiên (a) tăng dung lượng/không gian, (b) cài `proto`+`moon` cho bản mới, (c) cài Docker cho Classic, hoặc (d) chỉ cài frontend web và bỏ DB/Redis.
- Ghi nhận tại `OPEN_QUESTIONS.md` (Q-P0-1).
