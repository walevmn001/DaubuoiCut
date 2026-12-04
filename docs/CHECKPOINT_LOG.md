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
