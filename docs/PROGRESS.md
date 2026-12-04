# PROGRESS.md — Trạng thái tiến độ

Cập nhật lần cuối: 2026-12-04 (P1)

## Bảng trạng thái theo Phase

| Phase | Tên | Tổng task | Done verified | Đang làm | Todo |
|---|---|---|---|---|---|
| P0 | Khởi tạo & kiểm toán 2 repo | 7 | 7 | 0 | 0 |
| P1 | Tính năng OpenCut Classic | 16 | 16 | 0 | 0 |
| P2 | Tính năng OpenCut mới | 11 | 0 | 0 | 11 |
| P3 | Đối chiếu hai phiên bản | 7 | 0 | 0 | 7 |
| P4 | Thuật toán & luồng xử lý | 16 | 0 | 0 | 16 |
| P5 | Thiết kế engine độc lập | 11 | 0 | 0 | 11 |
| P6 | Đặc tả sản phẩm | 7 | 0 | 0 | 7 |
| P7 | UI/UX & roadmap | 6 | 0 | 0 | 6 |
| **Tổng** | | **81** | **23** | **0** | **58** |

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

### P1 — OpenCut Classic (16/16) — HOÀN TẤT
Tất cả 16 task hoàn thành với bằng chứng trong `CLASSIC_FEATURE_CATALOG.md`.
| ID | Task | Trạng thái | Bằng chứng |
|---|---|---|---|
| fcf10e47 | Bề mặt giao diện & điểm vào | done_verified | Catalog §1 (routes, layout) |
| fc6eccb3 | Project & phiên làm việc | done_verified | Catalog §2 |
| c3f21a4f | Media Library & nhập | done_verified | Catalog §3 |
| 1df9f845 | Timeline/Track/Clip | done_verified | Catalog §4 |
| 8bd48b24 | Video/Transform/Canvas | done_verified | Catalog §5 |
| 3d0e3160 | Audio | done_verified | Catalog §6 |
| b622cf05 | Text/Caption/Subtitle | done_verified | Catalog §7 |
| 7cf73526 | Effects/Filters/Transitions | done_verified | Catalog §8 |
| 0d51cb89 | Animation/Keyframes | done_verified | Catalog §9 |
| 00da964b | Preview/Playback | done_verified | Catalog §10 |
| 89fc3566 | Export/Render | done_verified | Catalog §11 |
| 6e778e86 | Undo/Redo/Shortcuts/Utils | done_verified | Catalog §12 |
| 3b686541 | Truy vết source code | done_verified | Catalog (mọi mục có path) |
| e242ed57 | Đánh giá mức xác minh | done_verified | Catalog §13 |
| b1c4b397 | Hoàn thiện danh mục | done_verified | `CLASSIC_FEATURE_CATALOG.md` |
| 8c073547 | Checkpoint P1 | done_verified | `CHECKPOINT_LOG.md` CP-P1 |

### P2 — OpenCut mới (0/11) — chưa bắt đầu
### P3 — Đối chiếu (0/7) — chưa bắt đầu
### P4 — Thuật toán (0/16) — chưa bắt đầu
### P5 — Engine spec (0/11) — chưa bắt đầu
### P6 — Product spec (0/7) — chưa bắt đầu
### P7 — UI/UX & roadmap (0/6) — chưa bắt đầu

## Ghi chú
- Bảng Task chi tiết cho P1–P7 sẽ được điền khi bắt đầu từng Phase.
- Mọi trạng thái `done_verified` phải kèm bằng chứng thực tế (file/symbol/lệnh/commit).
