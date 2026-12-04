# PROGRESS.md — Trạng thái tiến độ

Cập nhật lần cuối: 2026-12-04 (P0)

## Bảng trạng thái theo Phase

| Phase | Tên | Tổng task | Done verified | Đang làm | Todo |
|---|---|---|---|---|---|
| P0 | Khởi tạo & kiểm toán 2 repo | 7 | 7 | 0 | 0 |
| P1 | Tính năng OpenCut Classic | 16 | 0 | 0 | 16 |
| P2 | Tính năng OpenCut mới | 11 | 0 | 0 | 11 |
| P3 | Đối chiếu hai phiên bản | 7 | 0 | 0 | 7 |
| P4 | Thuật toán & luồng xử lý | 16 | 0 | 0 | 16 |
| P5 | Thiết kế engine độc lập | 11 | 0 | 0 | 11 |
| P6 | Đặc tả sản phẩm | 7 | 0 | 0 | 7 |
| P7 | UI/UX & roadmap | 6 | 0 | 0 | 6 |
| **Tổng** | | **81** | **7** | **0** | **74** |

## Chi tiết Task

### P0 — Khởi tạo & kiểm toán (7/7)
| ID | Task | Trạng thái | Bằng chứng |
|---|---|---|---|
| da407172 | Thiết lập workspace nghiên cứu | done_verified | Tạo `docs/`, `sources/`, `.gitignore`; clone 2 repo read-only |
| f39d843c | Clone & cố định phiên bản 2 repo | done_verified | Classic `cf5e79e9...`, OpenCut `e6680107...` (xem roadmap) |
| 8b43c86d | Kiểm kê cấu trúc & công nghệ | done_verified | `docs/P0_REPOSITORY_AUDIT.md` |
| c4a910b8 | Kiểm kê dependencies & giấy phép | done_verified | `docs/DEPENDENCIES_AND_LICENSES.md` |
| ea6a46fe | Quy trình build & chạy thử | done_verified (partial-run) | `docs/BUILD_AND_RUN.md` |
| e6f6eec7 | Bản đồ module cấp cao | done_verified | `docs/MODULE_MAP.md` |
| fa5f8127 | Hệ thống Roadmap/Checkpoint/Git | done_verified | 5 tài liệu + `CHECKPOINT_LOG.md` |

### P1 — OpenCut Classic (0/16) — chưa bắt đầu
### P2 — OpenCut mới (0/11) — chưa bắt đầu
### P3 — Đối chiếu (0/7) — chưa bắt đầu
### P4 — Thuật toán (0/16) — chưa bắt đầu
### P5 — Engine spec (0/11) — chưa bắt đầu
### P6 — Product spec (0/7) — chưa bắt đầu
### P7 — UI/UX & roadmap (0/6) — chưa bắt đầu

## Ghi chú
- Bảng Task chi tiết cho P1–P7 sẽ được điền khi bắt đầu từng Phase.
- Mọi trạng thái `done_verified` phải kèm bằng chứng thực tế (file/symbol/lệnh/commit).
