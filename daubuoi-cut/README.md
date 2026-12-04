# DaubuoiCut — Rust Engine Workspace

Mã nguồn engine của **DaubuoiCut** (phần mềm chỉnh sửa video Windows Desktop).
Đây là thư mục **chỉ chứa code** theo yêu cầu dự án; toàn bộ tài liệu nghiên cứu/đặc tả
nằm ở `../docs/` của repo.

## Cấu trúc

| Crate | Vai trò | Tầng |
|---|---|---|
| `dc-foundation` | Timebase (`MediaTime`, `FrameRate`), `Id`, error, math | Foundation |
| `dc-core-api` | DTO/API công khai giữa UI và Engine (request/response/event) | Foundation |
| `dc-platform` | Logging, config, atomic file IO, FFmpeg probe (CLI), OS services | Platform |
| `dc-probes` | Binary kiểm tra tích hợp: FFmpeg, GPU (wgpu), Audio/A-V sync | Dev tooling |

Quy tắc phụ thuộc: một chiều, không chu trình (xem `docs/ENGINE_SPEC.md §10.2`).

## Build & test

```bash
cargo build --workspace
cargo test --workspace
cargo run -p dc-probes --bin probe_ffmpeg
cargo run -p dc-probes --bin probe_avsync
cargo run -p dc-probes --bin probe_gpu   # cần feature `gpu` + backend đồ họa
```
