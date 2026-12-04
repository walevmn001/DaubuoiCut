# UI_UX_REQUIREMENTS.md — Yêu cầu UI/UX bàn giao (P7)

> **Quan trọng:** Tài liệu này **KHÔNG áp đặt thiết kế** (không chốt màu sắc, font, layout pixel, branding). Đây là **yêu cầu UI/UX** để chủ dự án/designer **tự do thiết kế** giao diện. Mục tiêu: bảo đảm UI có thể điều khiển **đầy đủ** Engine (P5) và đáp ứng Product (P6), đồng thời không ràng buộc thẩm mỹ.
>
> Nguồn: `ENGINE_SPEC.md` (P5), `PRODUCT_SPEC.md` (P6).
> Phạm vi: yêu cầu (requirements), **không** phải bản thiết kế (design).

---

## 1. Nguyên tắc UX (không áp đặt thiết kế) (P7-T1 `0e19e3df`)

| ID | Nguyên tắc | Diễn giải |
|---|---|---|
| UX-P1 | **UI là "shell" trên Engine** | UI chỉ gọi Engine API; không chứa business logic (không tự tính timeline/render). Mọi thao tác gửi qua Command. |
| UX-P2 | **Không chặn (non-blocking)** | Thao tác nặng (import, render, thumbnail) chạy nền + hiển thị tiến trình; UI luôn phản hồi < 100 ms. |
| UX-P3 | **Undo/Redo nhất quán** | Mọi thay đổi nội dung đi qua history; Ctrl+Z/Ctrl+Y phản ánh đúng trạng thái engine. |
| UX-P4 | **Trạng thái rõ ràng** | 4 trạng thái chung: `idle`, `busy (có tiến trình)`, `error`, `empty`. Mọi màn hình phải định nghĩa 4 trạng thái này. |
| UX-P5 | **Phòng ngừa mất dữ liệu** | Cảnh báo khi đóng có thay đổi chưa lưu; hiển thị "đã autosave"; hỗ trợ recovery. |
| UX-P6 | **Khả năng truy cập (a11y)** | Điều khiển được hoàn toàn bằng bàn phím; hỗ trợ screen reader cho control cơ bản; contrast đạt WCAG AA. |
| UX-P7 | **Nhất quán hành vi** | Cùng một thao tác có cùng kết quả ở mọi nơi (menu, shortcut, context menu, kéo thả). |
| UX-P8 | **Phản hồi thời gian thực khi biên tập** | Kéo/snap/split phải preview ngay (không chờ engine commit) — tận dụng preview overlay của Command. |
| UX-P9 | **Đa ngôn ngữ & định dạng** | Chuỗi có thể i18n (VI/EN); số/ngày/thời gian theo locale; timecode theo cấu hình. |
| UX-P10 | **Không ràng buộc thẩm mỹ** | Bảng màu, typography, iconography, layout chi tiết do design quyết; tài liệu này chỉ nêu *yêu cầu chức năng & trạng thái*. |

---

## 2. Kiến trúc thông tin & vùng chức năng (Information Architecture) (P7-T1)

Yêu cầu: UI phải **truy cập được** các nhóm chức năng sau (cách bố trí do design quyết):

| Vùng (vai trò) | Nội dung bắt buộc tiếp cận | Ánh xạ tính năng |
|---|---|---|
| **Vùng duyệt tài nguyên** | Media pool: import, xem metadata, thumbnail, tìm/lọc, kéo vào timeline | F02 |
| **Vùng timeline** | Track (main/overlay/audio), clip, playhead, ruler, snap, zoom, marker | F03, F04 |
| **Vùng xem trước (viewport)** | Hiển thị frame, play/pause, seek, frame-step, chọn tỉ lệ/thước | F11 |
| **Vùng thuộc tính (inspector)** | Transform, opacity, audio (volume/pan), text, effect params, transition params | F05, F06, F07, F08, F09 |
| **Vùng animation** | Danh sách kênh keyframe + trình biên tập đồ thị (graph editor) | F10 |
| **Vùng xuất (export)** | Chọn preset/định dạng/đường dẫn, hàng đợi, tiến trình | F12 |
| **Vùng hệ thống** | Lưu/mở, undo/redo, cài đặt, log, plugin, thông báo | F01, F13, F14 |

> Design có thể gộp/tách vùng, chuyển thành panel/tab/dock tùy ý, miễn đảm bảo **truy cập đầy đủ** và **không che khuất** luồng làm việc chính (xem §3).

---

## 3. Luồng công việc cốt lõi (workflows) (P7-T1)

Yêu cầu: UI phải hỗ trợ trọn vẹn các luồng (chi tiết bố cục do design):

1. **WF-01 Import → dựng → xuất** (US-01): chọn/kéo file → clip xuất hiện trong pool → kéo lên timeline → cắt/ghép → xuất MP4. Không luồng nào yêu cầu rời khỏi app.
2. **WF-02 Biên tập chính xác theo frame**: seek tới frame, frame-step, split tại playhead, snap theo frame + điểm.
3. **WF-03 Chỉnh thuộc tính & animate**: chọn clip → đổi transform → bật keyframe → ghi keyframe ở các thời điểm → xem preview.
4. **WF-04 Thêm effect & transition**: áp effect lên clip (chỉnh tham số, animate); kéo transition vào điểm nối 2 clip, chỉnh thời lượng.
5. **WF-05 Quản lý audio**: volume/pan/fade, mute/solo, retime giữ cao độ.
6. **WF-06 Phụ đề**: thêm text/subtitle, import SRT, chỉnh nội dung/thời gian.
7. **WF-07 Xuất & batch**: chọn preset, xem tiến trình, hủy; render batch/queue (kể cả không cần UI — headless).
8. **WF-08 Khôi phục**: sau crash, mở lại → đề xuất khôi phục autosave.

---

## 4. Yêu cầu trạng thái & phản hồi (P7-T1)

- **Tiến trình (progress):** mọi job dài (import, thumbnail, render) hiển thị % + khả năng hủy (nếu engine hỗ trợ).
- **Lỗi:** hiển thị thông báo thân thiện + chi tiết kỹ thuật (có thể copy); không chặn toàn app khi 1 media lỗi.
- **Empty states:** pool rỗng, timeline rỗng, chưa có kết quả tìm kiếm.
- **Xác nhận (confirm):** thao tác phá huỷ (xoá project, ghi đè, thoát khi chưa lưu).
- **Thông báo (toast/notification):** autosave, hoàn tất render, plugin nạp/lỗi.
- **Trạng thái chờ (loading skeleton):** cho vùng chưa sẵn sàng.

---

## 5. Bàn giao để chủ dự án tự thiết kế (P7-T2 `17ba1cc1`)

### 5.1 Danh sách "hợp đồng UI ↔ Engine" (bắt buộc bám theo)
UI **phải** dùng các nhóm API sau (định nghĩa ở `ENGINE_SPEC.md §10.3`) — đây là *ràng buộc kỹ thuật*, không phải ràng buộc thẩm mỹ:

| Nhóm API | UI dùng để | Ghi chú |
|---|---|---|
| Session/Project API | mở/tạo/lưu/đóng project; query document | async; trả `ProjectHandle` |
| Command API | gửi mọi mutation (timeline, transform, effect...) | có undo/redo; hỗ trợ batch + preview overlay |
| Timeline Query API | đọc track/clip/element theo thời gian | read-only, snapshot |
| Media API | import, probe, thumbnail, waveform, relink | trả `JobId` cho tác vụ dài |
| Animation API | đọc/ghi keyframe, lấy mẫu giá trị | hỗ trợ 3 loại giá trị |
| Preview/Render API | lấy frame preview, đăng ký nhận frame khi play | event-based |
| Export API | cấu hình & chạy export/batch | progress + cancel |
| Plugin API | liệt kê/nạp plugin | sandbox |
| Event stream | nhận `EngineEvent` (changed/progress/error) | push tới UI |
| Headless/CLI | (không thuộc UI) | chỉ dùng cho automation |

### 5.2 Checklist bàn giao UI/UX (để design "đóng")
- [ ] Mỗi vùng §2 có wireframe/flow (design tự chọn) nhưng **phủ đủ** chức năng tương ứng.
- [ ] Mỗi luồng §3 vẽ được đường đi người dùng (happy path + lỗi + hủy).
- [ ] Mỗi màn hình định nghĩa 4 trạng thái (idle/busy/error/empty).
- [ ] Điều hướng bàn phím cho mọi control (a11y).
- [ ] Bảng shortcut tối thiểu (xem §6).
- [ ] Chuỗi i18n VI/EN tách khỏi code.

### 5.3 Ranh giới (điều design **được** & **không** tự quyết)
| Design **được** tự quyết | Design **không** được tự quyết (bị ràng buộc bởi engine) |
|---|---|
| Layout, màu, font, icon, theme, animation vi mô | Không tự tính toán timeline/render (phải qua API) |
| Tổ chức panel/tab/dock | Không bypass Command (nếu muốn undo) |
| Tương tác chuột/phím cụ thể | Thời gian/độ chính xác phải theo `MediaTime`/frame của engine |
| Cách hiển thị tiến trình/lỗi | Không lưu trạng thái nội dung trong UI-only (phải vào project) |

### 5.4 Phụ lục — Shortcut tham chiếu (đề xuất, không bắt buộc)
Space (play/pause), ←/→ (frame-step), Home/End, Ctrl+Z/Ctrl+Shift+Z, Ctrl+C/V/X, Ctrl+S, Ctrl+O, Ctrl+E (export), S (split), Delete/Backspace, Ctrl+K (cắt), M (marker), `+`/`-` (zoom), J/K/L (tua). *Design có thể điều chỉnh.*

> **Kết luận bàn giao (P7-T2):** Yêu cầu UI/UX đã đủ để chủ dự án tự thiết kế (wireframe/mockup/high-fidelity) mà không cần hỏi thêm về *hành vi*; phần *thẩm mỹ* để ngỏ hoàn toàn.

---

*Xem tiếp: `ROADMAP_AND_BACKLOG.md` (lộ trình MVP + backlog), `RESEARCH_ACCEPTANCE.md` (nghiệm thu & khóa baseline).*
