# OPEN_QUESTIONS.md — Câu hỏi mở & vấn đề tồn đọng

| ID | Ngày | Câu hỏi / Vấn đề | Ảnh hưởng | Trạng thái |
|---|---|---|---|---|
| Q-P0-1 | 2026-12-04 | Không thể **chạy thử build** cả hai repo trong sandbox (thiếu Docker, moon/proto, wasm-pack; dung lượng ~2.7GB; version pin lệch). | Task `ea6a46fe` chỉ đạt phần "xác định quy trình", phần "chạy thử" bị hạn chế. | Mở — BLOCKED một phần |
| Q-P0-2 | 2026-12-04 | Push checkpoint nên vào `main` trực tiếp hay branch agent (`trae/agent-PSmdWK`)? | Ảnh hưởng quy trình checkpoint mỗi Phase. | **ĐÃ GIẢI QUYẾT** → push thẳng `main` (D-005) |
| Q-P0-3 | 2026-12-04 | Phạm vi "OpenCut mới" đang rất sơ khai (130 file). Có cần chờ/track thêm commit mới, hay chốt tại SHA `e6680107`? | Ảnh hưởng P2 (kiểm kê tính năng mới). | **ĐÃ GIẢI QUYẾT (P2)** → chốt tại SHA `e668010778568641babef2cc40be4703ae6916d6`; kết quả P2 khẳng định repo mới chỉ là skeleton (xem `OPENCUT_NEW_FEATURE_CATALOG.md`). Theo dõi biến động nếu cần ở các phase sau. |
| Q-P0-4 | 2026-12-04 | License thực tế của `mediabunny`, `soundtouchjs` chưa xác minh (nghi vấn LGPL với SoundTouch). | Rủi ro phân phối thương mại. | **ĐÃ GIẢI QUYẾT (P6)** → xác minh registry: `mediabunny`=**MPL-2.0**, `soundtouchjs`/SoundTouch=**LGPL-2.1**, FFmpeg=**LGPL-2.1+**, wgpu=MIT/Apache. Kế hoạch: dynamic-link LGPL + tránh encoder GPL + `cargo-deny`/NOTICE (xem `PRODUCT_SPEC.md §5`, D-008). |
| Q-P0-5 | 2026-12-04 | Vì dùng `--depth 1`, lịch sử thay đổi (ai thêm gì, khi nào) không truy được. | Ảnh hưởng các phân tích cần lịch sử. | Theo dõi |
