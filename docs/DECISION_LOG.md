# DECISION_LOG.md — Nhật ký quyết định

Định dạng: `ID | Ngày | Quyết định | Lý do | Hệ quả`.

## D-001 | 2026-12-04 | Dùng chính repo `DaubuoiCut` (`/workspace`) làm nơi lưu tài liệu nghiên cứu
Lý do: đây là repo đích của dự án; phân tách rõ tài liệu nghiên cứu và repo nguồn. Hệ quả: cấu trúc `docs/` + `sources/`.

## D-002 | 2026-12-04 | Clone 2 repo nguồn read-only vào `sources/` với `--depth 1` và `.gitignore`
Lý do: (a) tuân thủ "không sửa đổi repo nguồn"; (b) tiết kiệm dung lượng (sandbox chỉ ~2.7GB trống); (c) cần đủ cây file hiện tại để nghiên cứu. Hệ quả: **lịch sử git bị giới hạn (shallow)** — các phân tích sâu về lịch sử/thay đổi theo thời gian sẽ cần clone đầy đủ nếu cần. SHA HEAD đã được ghi để "cố định phiên bản".

## D-003 | 2026-12-04 | **Không** chạy full build trong P0
Lý do: thiếu Docker/moon/proto/wasm-pack; dung lượng thấp; version pin lệch. Hệ quả: task build được đánh `done_verified` cho phần *xác định quy trình*, phần *chạy thử* ghi nhận **BLOCKED** (xem `BUILD_AND_RUN.md`, `OPEN_QUESTIONS.md`).

## D-004 | 2026-12-04 | Không ghi token API vào bất kỳ file/commit nào
Lý do: bảo mật (security policy của project). Hệ quả: `ai-context.json` bị `.gitignore`.

## D-005 | 2026-12-04 | Cách push checkpoint (đang cân nhắc)
Project yêu cầu "commit và PUSH lên branch `main`" sau mỗi Phase. Repo hiện ở branch `trae/agent-PSmdWK`, remote `origin` = `walevmn001/DaubuoiCut`. → Cần chốt: push trực tiếp vào `main` hay vào branch agent. **Chờ xác nhận** (xem `OPEN_QUESTIONS.md` Q-P0-2).
