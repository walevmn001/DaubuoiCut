# RESEARCH_ACCEPTANCE.md — Nghiệm thu bộ nghiên cứu & khóa baseline (P7)

> Task: `26ea7907` (Nghiệm thu bộ nghiên cứu và khóa baseline). Đây là **nghiệm thu cuối** toàn chương trình nghiên cứu DaubuoiCut (P0–P7) và **khóa baseline** đầu vào cho giai đoạn thi công.

---

## 1. Phạm vi & phương pháp nghiệm thu

- **Phạm vi:** toàn bộ 8 phase, 81 task, các tài liệu nghiên cứu trong `/workspace/docs/`.
- **Phương pháp:** đối chiếu từng phase với sản phẩm bàn giao (nghiệm thu theo bằng chứng tài liệu + commit + checkpoint web + trạng thái task `done_verified`).
- **Giới hạn đã biết:** toàn bộ là **phân tích tĩnh trên mã nguồn** (không chạy runtime) — xem Q-P0-1. Baseline engine là **thiết kế**, chưa phải hiện thực.

---

## 2. Danh mục sản phẩm bàn giao & trạng thái

| Phase | Sản phẩm bàn giao | File | Trạng thái |
|---|---|---|---|
| P0 | Kiểm toán 2 repo, deps/license, module map, build/run, khung tài liệu | `P0_REPOSITORY_AUDIT.md`, `DEPENDENCIES_AND_LICENSES.md`, `MODULE_MAP.md`, `BUILD_AND_RUN.md`, 5 tài liệu khung | ✅ |
| P1 | Danh mục tính năng OpenCut Classic | `CLASSIC_FEATURE_CATALOG.md` | ✅ |
| P2 | Danh mục tính năng OpenCut mới | `OPENCUT_NEW_FEATURE_CATALOG.md` | ✅ |
| P3 | Đối chiếu Classic vs mới + đề xuất kỹ thuật | `COMPARISON_REPORT.md` | ✅ |
| P4 | Phân tích thuật toán & luồng xử lý chuyên sâu | `ALGORITHM_REPORT.md` | ✅ |
| P5 | Đặc tả engine độc lập | `ENGINE_SPEC.md` | ✅ |
| P6 | Đặc tả sản phẩm & tiêu chí nghiệm thu (+ license) | `PRODUCT_SPEC.md` | ✅ |
| P7 | Yêu cầu UI/UX, roadmap/backlog, nghiệm thu | `UI_UX_REQUIREMENTS.md`, `ROADMAP_AND_BACKLOG.md`, `RESEARCH_ACCEPTANCE.md` | ✅ |

Tài liệu điều phối: `MASTER_ROADMAP.md`, `PROGRESS.md`, `CHECKPOINT_LOG.md`, `DECISION_LOG.md`, `OPEN_QUESTIONS.md`.

---

## 3. Đối chiếu quy tắc bất biến (MASTER_ROADMAP §Quy tắc)

| # | Quy tắc | Kết quả |
|---|---|---|
| 1 | Duy nhất 1 AI Agent, tuần tự | ✅ Không dùng sub-agent/multi-agent. |
| 2 | Không sửa 2 repo OpenCut | ✅ Chỉ đọc (`sources/` gitignored). |
| 3 | Duy trì 5 tài liệu | ✅ Đủ & cập nhật mỗi phase. |
| 4 | Sau mỗi task cập nhật trạng thái/bằng chứng | ✅ `PROGRESS.md` + task web `done_verified`. |
| 5 | Sau mỗi phase: docs + checkpoint + commit + push main + verify | ✅ CP-P0..CP-P7; xem `CHECKPOINT_LOG.md`. |
| 6 | Push thất bại ⇒ ghi BLOCKED | ✅ Không có phase BLOCKED; mọi push đều vered. |
| 7 | `done_verified` chỉ khi có bằng chứng | ✅ Mỗi task kèm file/section/commit. |
| 8 | Không bỏ qua task/phase | ✅ 81/81 task. |
| 9 | Không ghi token vào file/commit | ✅ Token không xuất hiện trong repo. |

---

## 4. Khóa baseline (Baseline lock)

### 4.1 Nguồn nghiên cứu (cố định)
| Nguồn | Commit SHA |
|---|---|
| OpenCut Classic | `cf5e79e919144200294fb9fed22a222592a0aeea` (archived, MIT) |
| OpenCut (rewrite) | `e668010778568641babef2cc40be4703ae6916d6` (MIT) |

### 4.2 Quyết định đã khóa
| ID | Nội dung |
|---|---|
| D-001..D-005 | Workspace, clone read-only, không build P0, không ghi token, push thẳng `main` |
| D-006 | Kế thừa baseline kỹ thuật Classic (timebase tick, SceneTracks, command, descriptor→GPU, keyframe) |
| D-007 | Kiến trúc engine 14 crate phân tầng + boundary C ABI/message + wgpu + FFmpeg/SoundTouch LGPL |
| D-008 | Chiến lược license: dynamic-link LGPL + tránh GPL encoder + `cargo-deny`/NOTICE |
| D-009 | Phạm vi sản phẩm v1 (Windows Desktop, F01–F14) |

### 4.3 Cấu trúc tài liệu baseline
```
docs/
├── (điều phối) MASTER_ROADMAP / PROGRESS / CHECKPOINT_LOG / DECISION_LOG / OPEN_QUESTIONS
├── (P0) P0_REPOSITORY_AUDIT / DEPENDENCIES_AND_LICENSES / MODULE_MAP / BUILD_AND_RUN
├── (P1) CLASSIC_FEATURE_CATALOG
├── (P2) OPENCUT_NEW_FEATURE_CATALOG
├── (P3) COMPARISON_REPORT
├── (P4) ALGORITHM_REPORT
├── (P5) ENGINE_SPEC
├── (P6) PRODUCT_SPEC
└── (P7) UI_UX_REQUIREMENTS / ROADMAP_AND_BACKLOG / RESEARCH_ACCEPTANCE
```

### 4.4 Commit khóa baseline
Baseline nghiên cứu được **khóa** tại commit của P7 (ghi ở **CP-P7** trong `CHECKPOINT_LOG.md`), sau khi tài liệu này được commit và push lên `main`. Mọi thay đổi sau đó = giai đoạn **thi công** (theo `ROADMAP_AND_BACKLOG.md`), không còn là nghiên cứu.

---

## 5. Tổng kết độ xác minh

| Hạng mục | Mức xác minh | Ghi chú |
|---|---|---|
| Bề mặt & kiến trúc 2 repo (P1–P3) | Đã xác minh (đọc mã nguồn) | Có đường dẫn file |
| Thuật toán/luồng xử lý Classic (P4) | Đã xác minh (đọc mã nguồn) | Phân tích tĩnh, chưa chạy |
| Thiết kế engine (P5) | Thiết kế (đặc tả) | Chưa hiện thực — theo roadmap |
| Sản phẩm & NFR (P6) | Đặc tả + ngưỡng đo được | Cần benchmark khi thi công |
| License (P6) | Đã xác minh qua registry | Q-P0-4 đóng |
| UI/UX (P7) | Yêu cầu (không áp đặt thiết kế) | Chủ dự án tự thiết kế |

---

## 6. Trạng thái câu hỏi mở (tại thời điểm nghiệm thu)

| ID | Trạng thái |
|---|---|
| Q-P0-1 (không chạy runtime) | **Còn** — mọi phân tích tĩnh. Chấp nhận: đây là chương trình nghiên cứu. |
| Q-P0-2 (push main?) | **Đóng** — D-005. |
| Q-P0-3 (phạm vi OpenCut mới) | **Đóng** — chốt SHA `e6680107`. |
| Q-P0-4 (license) | **Đóng (P6)** — D-008, `PRODUCT_SPEC.md §5`. |
| Q-P0-5 (shallow clone) | **Còn** — giới hạn lịch sử; không ảnh hưởng kết luận. |

---

## 7. Bàn giao & bước kế tiếp

1. **Đọc trước khi thi công:** `ENGINE_SPEC.md` (thiết kế engine) → `PRODUCT_SPEC.md` (yêu cầu) → `ROADMAP_AND_BACKLOG.md` (kế hoạch).
2. **Thiết kế UI:** dùng `UI_UX_REQUIREMENTS.md` làm đầu vào; chủ dự án tự do sáng tạo phần thẩm mỹ.
3. **Thi công:** bám mốc M0→M8 và dependency trong backlog; đường găng ở §2.4 của `ROADMAP_AND_BACKLOG.md`.
4. **Spike sớm:** FFmpeg LGPL + encode tránh GPL; A/V sync; GPU compositor.
5. **Giữ baseline nguyên trạng:** nếu cần đổi baseline (đổi SHA nguồn, đổi quyết định kiến trúc), tạo **decision log mới** + checkpoint mới (không sửa lịch sử).

---

## 8. Kết luận nghiệm thu

Chương trình nghiên cứu DaubuoiCut (P0–P7) **hoàn thành 81/81 task**, bàn giao **đầy đủ** bộ tài liệu: kiểm toán nguồn → danh mục tính năng → đối chiếu → thuật toán → **thiết kế engine độc lập** → **đặc tả sản phẩm + license** → **yêu cầu UI/UX + roadmap/backlog**. Baseline được **khóa** để chuyển sang giai đoạn thi công. Các giới hạn (không chạy runtime; thiết kế chưa hiện thực) đã được ghi nhận minh bạch.

**Trạng thái: ✅ NGHIỆM THU ĐẠT — BASELINE KHÓA.**
