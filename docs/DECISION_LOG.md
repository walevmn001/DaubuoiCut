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

## D-005 | 2026-12-04 | Push checkpoint thẳng vào branch `main`
Project yêu cầu "commit và PUSH lên branch `main`" sau mỗi Phase. Repo: remote `origin` = `walevmn001/DaubuoiCut`. Chủ dự án đã **xác nhận chọn push thẳng vào `main`**. Hệ quả: mỗi checkpoint push `HEAD:main`; xác minh `HEAD == origin/main` sau push. (Lưu ý: đây là quyết định có chủ đích của chủ dự án, trái với khuyến nghị an toàn chung về push trực tiếp `main`.)

## D-006 | 2026-12-04 | Kế thừa baseline kỹ thuật của Classic cho DaubuoiCut (từ phân tích P4)
Sau khi phân tích thuật toán (`ALGORITHM_REPORT.md`), chốt baseline engine sẽ thiết kế ở P5 dựa trên:
(a) timebase **tick nguyên** (`MediaTime(i64)`, 120 000 tick/s) + `FrameRate` hữu tỉ;
(b) data model **SceneTracks 3 tầng** + element `trimStart/trimEnd/startTime/duration`;
(c) **Command pattern** + batch + snapshot + preview overlay + ripple tuỳ chọn;
(d) pipeline render **descriptor frame → GPU compositor + texture cache**;
(e) **keyframe đa dạng** (segment/tangent/extrapolation, giải bezier binary-search 20 vòng).
Lý do: đây là các thành phần đã được kiểm chứng trong Classic và tất định, phù hợp làm nền. Hệ quả: các khoảng trống (Transitions, Plugin API/Scripting, effects phong phú, headless/CLI) sẽ do DaubuoiCut tự thiết kế — đưa vào `ENGINE_SPEC.md` (P5).

## D-007 | 2026-12-04 | Kiến trúc engine độc lập: 14 crate phân tầng + boundary C ABI/message
Chốt kiến trúc engine cho DaubuoiCut (`ENGINE_SPEC.md §0`): (a) tách UI hoàn toàn, giao tiếp qua **Engine API** (C ABI + message serde + event stream); (b) phân tầng 6 lớp với **14 crate** (`dc-foundation`, `dc-core-api`, `dc-platform`, `dc-project`, `dc-timeline`, `dc-media`, `dc-audio`, `dc-video`, `dc-animation`, `dc-effects`, `dc-render`, `dc-command`, `dc-session`, `dc-bridge`/`dc-plugin-host`/`dc-app`); (c) phụ thuộc **một chiều, không chu trình** (ma trận §10.2); (d) GPU **wgpu** native (thay WebGL/WASM của Classic), decode/encode **FFmpeg LGPL**, time-stretch **SoundTouch LGPL**, serialization **serde** (JSON cho project, bincode cho cache).
Lý do: đáp ứng yêu cầu engine độc lập UI và đa nền tảng; license LGPL an toàn cho thương mại; kế thừa model đã kiểm chứng của Classic (D-006). Hệ quả: P6 chốt license & phi chức năng; P7 thiết kế UI trên boundary này. Rủi ro license FFmpeg/SoundTouch được theo dõi ở Q-P0-4.

## D-008 | 2026-12-04 | Chiến lược license: LGPL dynamic-link + tránh GPL (giải quyết Q-P0-4)
Xác minh license thực tế (registry, 2026-12-04): **FFmpeg LGPL-2.1+** (mặc định, không `--enable-gpl`); **SoundTouch/soundtouchjs LGPL-2.1**; **mediabunny MPL-2.0**; wgpu MIT/Apache-2.0; ffmpeg-next WTFPL; blake3 CC0/Apache; serde/uuid MIT/Apache. Kế hoạch: (a) **dynamic-link** tới FFmpeg & SoundTouch, công bố source + cho phép thay DLL (nghĩa vụ LGPL); (b) **tránh encoder GPL** (không dùng libx264/libx265; dùng OpenH264 (BSD) hoặc HW NVENC/QSV/AMF); (c) chặn license bằng `cargo-deny`, sinh `THIRD-PARTY-NOTICES` bằng `cargo-about`; (d) tham chiếu OpenCut (MIT) chỉ về ý tưởng, **không copy code**. Lý do: phân phối thương mại đóng an toàn. Hệ quả: Q-P0-4 đóng; `PRODUCT_SPEC.md §5` là nguồn chuẩn.

## D-009 | 2026-12-04 | Phạm vi sản phẩm DaubuoiCut v1 (MVP target)
Chốt phạm vi v1 (`PRODUCT_SPEC.md §1–§2`): Windows Desktop; personas U1–U4; MoSCoW F01–F14 (toàn bộ F01–F14 = **Must** ở mức cơ bản; scripting = Could; slip/slide/roll, SRT/ASS, HW encode = Should). Ngoài phạm vi v1: mobile, cloud collab, ASR auto-caption, motion graphics nâng cao. Lý do: tập trung lấp khoảng trống Classic (Transitions, effects, plugin, headless) trên nền engine P5. Hệ quả: P7 lập roadmap MVP + backlog có dependency.

## D-010 | 2026-12-04 | Khóa baseline nghiên cứu (P0–P7)
Chốt **khóa baseline** toàn chương trình nghiên cứu tại commit P7 (xem CP-P7): nguồn cố định Classic `cf5e79e9` / OpenCut `e6680107`; quyết định D-001..D-009; bộ tài liệu `docs/` (P0–P7). Lý do: chuyển từ nghiên cứu sang thi công; cần điểm mốc ổn định để bám. Hệ quả: mọi thay đổi sau là **thi công** theo `ROADMAP_AND_BACKLOG.md`; muốn đổi baseline phải tạo decision + checkpoint mới (không sửa lịch sử). Nghiệm thu: `RESEARCH_ACCEPTANCE.md`.
