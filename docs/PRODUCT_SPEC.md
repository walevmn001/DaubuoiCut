# PRODUCT_SPEC.md — Đặc tả sản phẩm & tiêu chí nghiệm thu (P6)

> **Sản phẩm:** **DaubuoiCut** — phần mềm chỉnh sửa video **Windows Desktop**.
> **Đầu vào:** `ENGINE_SPEC.md` (P5), `COMPARISON_REPORT.md` (P3), `CLASSIC_FEATURE_CATALOG.md` (P1), `DEPENDENCIES_AND_LICENSES.md` (P0).
> **Nguyên tắc:** spec này mô tả **sản phẩm & tiêu chí nghiệm thu**, **không** áp đặt thiết kế UI (UI/UX để P7 và chủ dự án tự quyết). Mọi yêu cầu phải **kiểm chứng được** (measurable / testable).

---

## 1. Phạm vi sản phẩm & nhóm người dùng (P6-T1 `c00611c0`)

### 1.1 Tầm nhìn & định vị
DaubuoiCut là trình biên tập video **native trên Windows**, hiệu năng cao, ổn định, kiến trúc engine độc lập (P5) sẵn sàng cho **plugin** và **tự động hoá/headless**. Định vị: thay thế các editor web-only (như Classic) bằng bản desktop mạnh mẽ, **lấp khoảng trống** mà Classic/OpenCut mới để lại (Transitions, effects phong phú, Editor API, headless).

### 1.2 Nhóm người dùng (personas)
| Mã | Nhóm | Nhu cầu chính | Ưu tiên |
|---|---|---|---|
| U1 | **Creator cá nhân** (YouTube/TikTok/Reels) | Dựng nhanh, cắt/ghép, phụ đề, transition, xuất MP4 | Cao |
| U2 | **Prosumer / Freelancer** | Keyframe, effects, color cơ bản, nhiều định dạng, kiểm soát chất lượng xuất | Cao |
| U3 | **Nhà sản xuất nhỏ / Team** | Template, batch render (headless), tái sử dụng project | Trung bình |
| U4 | **Lập trình viên / Integrator** | Plugin SDK, Editor API, automation/CLI | Trung bình (khác biệt hoá) |

### 1.3 Trong phạm vi (In-scope) / Ngoài phạm vi (Out-of-scope)
**In-scope (v1):** nhập media, dựng timeline, transform/canvas, audio, text/subtitle, effects, transitions, keyframe, preview/playback, export, undo/redo, project persistence, plugin boundary (khung), headless CLI.
**Out-of-scope (v1, ghi nhận cho backlog):** app mobile, cloud collaborative editing, ML/ASR auto-caption (để plugin/roadmap), VR/360, motion graphics nâng cao (After Effects-class).

### 1.4 Điểm khác biệt (so với Classic & OpenCut mới)
1. **Windows native + Rust core** (hiệu năng, ổn định, dùng GPU tốt hơn web).
2. **Transitions** đầy đủ (Classic không có).
3. **Hệ thống effects mở**, nhiều built-in.
4. **Plugin/Editor API + headless CLI** ngay từ thiết kế.
5. **License an toàn thương mại** (LGPL/MPL/MIT — kiểm soát, tránh GPL).

---

## 2. Product Requirements & Feature Specification (P6-T2 `48ef7927`)

Ánh xạ taxonomy P3 (F01–F14). Mức ưu tiên MoSCoW: **M**=Must (v1), **S**=Should, **C**=Could, **W**=Won't (v1).

| ID | Nhóm | Yêu cầu sản phẩm (tóm tắt) | Ưu tiên | Nguồn/kế thừa |
|---|---|---|---|---|
| F01 | Project & persistence | Tạo/mở/lưu project; autosave; recovery; bundle `.dbcut`; settings (fps/canvas/background) | M | Classic + Engine §1 |
| F02 | Media ingest | Import file/drag-drop/paste; probe metadata; thumbnail; waveform; relink; dedupe | M | Classic §4 + Engine §3 |
| F03 | Timeline & Track | Track CRUD (main/overlay/audio); thêm/xoá/di chuyển/split/duplicate; snap | M | Classic §2 + Engine §2 |
| F04 | Clip editing ops | Trim, slip/slide/roll, ripple, group move, markers/bookmarks | M (slip/slide/roll = S) | Classic §2 + Engine §2 |
| F05 | Transform & Canvas | position/scale/rotate/opacity/anchor; canvas size/background; fit modes | M | Classic + Engine §5 |
| F06 | Audio | Volume/pan/mute/solo, fade, retime (giữ pitch), mastering cơ bản | M | Classic §6 + Engine §4 |
| F07 | Text/Subtitle | Text element (font/màu/style); import/export SRT/ASS; caption thủ công | M (SRT/ASS = S) | Classic §7 |
| F08 | Effects | Registry effect + tham số animate được; built-in (blur, color, sharpen, LUT…), GPU pass | M | Engine §6.2 (mở rộng) |
| F09 | Transitions | Cross-dissolve, dip-to-color, wipe, slide/push, zoom, blur-dissolve, luma-wipe | M | **Mới** (Engine §6.3) |
| F10 | Animation/Keyframes | Channel scalar/color/discrete; step/linear/bezier; graph editor (UI P7) | M | Classic §7 + Engine §6.1 |
| F11 | Preview & Playback | Viewport, play/pause/seek/frame-step, proxy preview, A/V sync | M | Classic §9 + Engine §7.1 |
| F12 | Render & Export | MP4 (H.264/H.265), WebM (VP9/AV1), audio AAC/Opus; preset; batch/queue; HW encode (S) | M | Classic §10 + Engine §7.3 |
| F13 | Undo/Redo & Command | Command pattern, history, shortcuts, clipboard, selection snapshot | M | Classic §11 + Engine §2 |
| F14 | Extensibility/Platform | Plugin boundary (sandbox); Editor API; **headless CLI**; scripting (C/W) | M (plugin host+CLI), S (API công khai), C (scripting) | **Mới** (Engine §9–§10) |

### 2.1 User stories (mẫu, đại diện)
- **US-01 (U1, F02/F03/F12):** Là creator, tôi import nhiều clip, sắp lên timeline, cắt gọn và xuất MP4 1080p để đăng — trong vài phút.
- **US-02 (U1, F07):** Là creator, tôi thêm phụ đề và xuất kèm video.
- **US-03 (U2, F10):** Là prosumer, tôi tạo hiệu ứng zoom mượt bằng keyframe bezier.
- **US-04 (U2, F09):** Là prosumer, tôi đặt transition chuyển cảnh giữa 2 clip, có crossfade audio.
- **US-05 (U3, F14):** Là producer, tôi render batch nhiều project qua CLI/không cần UI.
- **US-06 (U4, F14):** Là dev, tôi viết plugin effect/transition và nạp vào app an toàn.

### 2.2 Ràng buộc sản phẩm
- Chạy **Windows 10/11 x64** (arm64: Should). GPU rời hoặc tích hợp (DX12/Vulkan).
- **Không phụ thuộc mạng** để biên tập/xuất (offline-first). Không telemetry mặc định.
- **Không sửa file nguồn**; mọi thao tác qua command (undo được).
- Định dạng project **mở & có version** (tương thích tiến/lùi có kiểm soát).

---

## 3. Yêu cầu phi chức năng & hiệu năng (P6-T3 `683a0a9b`)

### 3.1 Chỉ tiêu hiệu năng (mục tiêu; đo trên máy tham chiếu — xem §4.3)
| Mã | Chỉ tiêu | Mục tiêu | Đo bằng |
|---|---|---|---|
| P-01 | Độ trễ tương tác timeline (kéo clip, snap) | < 16 ms/frame (60 fps UI) | frame timing |
| P-02 | Seek tới frame bất kỳ (project 100 clip, 20 phút) | < 250 ms (cached) / < 1 s (uncached) | time-to-first-frame |
| P-03 | Playback preview 1080p (có proxy) | ≥ 30 fps ổn định, A/V sync \|Δ\| ≤ 40 ms | drop counter |
| P-04 | Tốc độ xuất 1080p H.264 (máy tham chiếu) | ≥ 1.0× realtime (SW) / ≥ 4× (HW) | wall-clock |
| P-05 | Khởi động app | < 3 s tới UI sẵn sàng | cold start |
| P-06 | Mở project 1000 element | < 2 s | load time |
| P-07 | RAM khi biên tập 1080p | < 2 GB (không proxy 4K: < 4 GB) | RSS đỉnh |
| P-08 | Autosave | không chặn UI (async), < 200 ms/ lần | UI block time |

### 3.2 Độ ổn định & độ tin cậy
- Không mất dữ liệu: ghi nguyên tử + autosave + recovery (Engine §1.4).
- Media hỏng/thiếu ⇒ placeholder, không sập (Engine §9.2).
- Uptime phiên biên tập dài (≥ 8 h) không rò rỉ bộ nhớ đáng kể (heap tăng < 5%/8 h).

### 3.3 Hiệu năng tài nguyên
- Tuân thủ budget RAM/GPU/đĩa (Engine §9.3); texture/frame cache LRU; worker pool giới hạn.

### 3.4 Bảo mật
- Plugin sandbox + capability (Engine §9.1); không auto-execute macro; path validation.
- Không ghi secret/token vào project/log (D-004).

### 3.5 Khả dụng & khác
- **Đa ngôn ngữ:** khung i18n; tối thiểu tiếng Việt + tiếng Anh.
- **Accessibility:** hỗ trợ bàn phím đầy đủ, contrast; (UI chi tiết ở P7).
- **Tương thích file:** MP4/MOV/MKV/WebM/AVI + audio AAC/MP3/WAV/Opus/FLAC; ảnh PNG/JPEG/WebP.
- **Determinism:** cùng project + preset ⇒ cùng output (bit-exact cho timeline/mix; sai số cho encode).

---

## 4. Chiến lược kiểm thử & benchmark (P6-T4 `c6fc75d0`)

### 4.1 Tầng kiểm thử
| Tầng | Phạm vi | Ví dụ |
|---|---|---|
| Unit | Foundation + thuật toán thuần | Timebase/`ticks_per_frame`, split/overlap, ripple subtraction, keyframe bezier, migration, snap |
| Integration | Engine × platform (mock IO) | project roundtrip (serialize→migrate→load), render descriptor build, export mux |
| Golden/Frame | Render tất định | so frame output với ảnh vàng (SSIM ≥ 0.99) |
| E2E | Luồng người dùng | import→dựng→export ra file hợp lệ (probe lại bằng ffprobe) |
| Perf/Bench | Chỉ tiêu §3.1 | seek latency, export fps, RAM đỉnh, cold start |
| Fuzz/Property | Bền vững | project JSON hỏng, media cắt cụt, migration ngẫu nhiên |
| Compliance | License | `cargo-deny`/`cargo-about` chặn GPL, sinh NOTICE |

### 4.2 Bộ test case kế thừa (từ P4 §14)
TB (timebase), CL (clip/split), OV (overlap), SN (snap), KF (keyframe/bezier), AU (audio), EF (effects/export), MG (migration/storage), CM (command/ripple) — port thành test tự động ở giai đoạn hiện thực.
**Bổ sung P6:** TR (transition: p tính đúng, handle thiếu), LP (license/license-header check), RC (recovery sau crash giả lập).

### 4.3 Máy tham chiếu & phương pháp benchmark
- **Reference HW (đề xuất):** CPU 8-core (x86-64), 16 GB RAM, GPU tầm trung hỗ trợ DX12, SSD NVMe; Windows 11.
- **Dataset:** bộ clip 1080p/4K/HEVC/VP9, audio 48 kHz; project mẫu ~20 phút 100 clip.
- **Đo lường:** 3 lần, lấy median; ghi cấu hình + version khi công bố kết quả.
- **Regression gate:** PR không được làm giảm > 5% chỉ tiêu §3.1.

### 4.4 Tiêu chí hoàn thành (Definition of Done)
Một feature đạt DoD khi: có spec trong tài liệu này, có unit + integration test, pass CI, có bằng chứng (log/screenshot/file output), và không phá tiêu chí hiệu năng.

---

## 5. Rà soát license & kế hoạch sử dụng mã nguồn (P6-T5 `18ce5ccb`) — giải quyết Q-P0-4

### 5.1 Kết quả xác minh license (đã kiểm chứng qua registry, 2026-12-04)
| Thành phần | License (xác minh) | Nguồn | Dùng ở đâu |
|---|---|---|---|
| **FFmpeg** | **LGPL-2.1+** (mặc định, không `--enable-gpl`) | `FFmpeg/LICENSE.md` | decode/encode/mux (DaubuoiCut chọn) |
| **SoundTouch** (native + `soundtouchjs` 0.3.0) | **LGPL-2.1** ⚠️ | crates.io / npm | time-stretch audio |
| **mediabunny** 1.66.5 | **MPL-2.0** | npm registry | chỉ Classic dùng (tham chiếu) — DaubuoiCut **không** dùng |
| **wavesurfer.js** | BSD-3-Clause | npm registry | chỉ Classic (tham chiếu) |
| wgpu 30.0.2 | MIT OR Apache-2.0 | crates.io | compositor GPU |
| ffmpeg-next 9.1.0 (wrapper) | WTFPL | crates.io | binding FFmpeg |
| blake3 1.8.9 | CC0-1.0 OR Apache-2.0 | crates.io | content hash |
| serde / uuid | MIT OR Apache-2.0 | crates.io | serialize / id |
| opencut-classic / OpenCut (mới) | MIT | repo LICENSE | tham chiếu thiết kế (không copy code) |

**Kết luận Q-P0-4:** rủi ro license **đã xác minh**:
- `soundtouchjs`/SoundTouch = **LGPL-2.1** (đúng nghi vấn) → cần tuân thủ LGPL nếu phân phối.
- `mediabunny` = **MPL-2.0** (không phải GPL) → thân thiện thương mại hơn dự đoán; nhưng DaubuoiCut dùng FFmpeg nên chỉ là tham chiếu.

### 5.2 Nghĩa vụ & kế hoạch tuân thủ
| Hạng mục | Nghĩa vụ | Kế hoạch DaubuoiCut |
|---|---|---|
| FFmpeg (LGPL-2.1+) | **Dynamic link** tới libav*, cung cấp source + cho phép thay thế (relink); giữ notice; KHÔNG bật GPL parts | Đóng gói DLL `avcodec/avformat/avutil/swresample/swscale`; công bố bản FFmpeg đã dùng + cách build; cấp phép người dùng thay DLL |
| SoundTouch (LGPL-2.1) | Dynamic link + source + relink | Đóng gói DLL `SoundTouch`; bọc sau trait `TimeStretcher`; cho phép thay DLL |
| Encode H.264/H.265 | **Tránh GPL libx264/libx265** | Dùng **OpenH264 (BSD)** hoặc **HW encoder (NVENC/QSV/AMF)**; hướng dẫn user tự chọn nếu muốn x264 |
| MPL-2.0 (nếu dùng) | Giữ file MPL nguyên trạng; công bố sửa đổi file MPL | Hiện không dùng; nếu dùng → tách module, ghi NOTICE |
| MIT/Apache/BSD/ISC/CC0/WTFPL | Giữ copyright + license notice | Sinh **THIRD-PARTY-NOTICES** tự động (`cargo-about` + `license-checker`) |
| Bản thân DaubuoiCut | License thương mại đóng (dự kiến) | Được phép vì không tĩnh-liên kết GPL |
| Tham chiếu OpenCut | MIT: giữ notice; **không copy code** | Chỉ tham chiếu *ý tưởng/thiết kế*; code viết lại từ đầu (clean-room theo spec) |

### 5.3 Biện pháp kỹ thuật
- **CI gate:** `cargo-deny` chặn license GPL/AGPL và advisory bảo mật; `cargo-about` xuất NOTICE.
- **Quy ước:** cấm `--enable-gpl` trong script build FFmpeg; pin version + hash; ghi `FFMPEG_BUILD.md`.
- **Tài liệu pháp lý:** giữ `NOTICE`/`COPYING` của LGPL components trong bản phân phối + link source tương ứng.

> **Trạng thái:** ✅ Q-P0-4 **ĐÃ GIẢI QUYẾT** (kết luận: LGPL cho FFmpeg/SoundTouch cần dynamic-link + notice; tránh GPL encoder; MPL của mediabunny chấp nhận được nhưng không dùng).

---

## 6. Hoàn thiện Product Specification (P6-T6 `ad2eec8a`)

### 6.1 Truy vết task → mục spec
| Task P6 | Mục |
|---|---|
| `c00611c0` Phạm vi & nhóm người dùng | §1 |
| `48ef7927` Product Requirements & Feature Spec | §2 |
| `683a0a9b` Phi chức năng & hiệu năng | §3 |
| `c6fc75d0` Chiến lược kiểm thử & benchmark | §4 |
| `18ce5ccb` Rà soát license & kế hoạch mã nguồn | §5 |
| `ad2eec8a` Hoàn thiện Product Specification | §6 |

### 6.2 Ma trận tiêu chí nghiệm thu (Acceptance Criteria) — tóm tắt
| Nhóm (F) | Tiêu chí nghiệm thu cốt lõi |
|---|---|
| F01 | Tạo→lưu→mở lại project giữ nguyên timeline/settings; crash giả lập ⇒ recovery không mất > autosave interval |
| F02 | Import ≥ 5 định dạng; metadata đúng; thumbnail/waveform sinh; relink khi file đổi chỗ |
| F03/F04 | Mọi thao tác qua command; undo/redo khôi phục chính xác; split/move/snap đúng frame |
| F05 | Transform áp đúng; fit modes đúng; canvas/background đúng |
| F06 | Volume/mute/solo/fade hoạt động; retime giữ pitch; A/V sync ≤ 40 ms |
| F07 | Text render đúng font/màu; import/export SRT roundtrip (S) |
| F08 | ≥ 8 built-in effect; tham số animate được; GPU pass chạy |
| F09 | ≥ 5 transition; tiến độ p đúng theo `MediaTime`; crossfade audio; handle thiếu ⇒ cảnh báo |
| F10 | Keyframe 3 loại giá trị; step/linear/bezier; giá trị tại t đúng (đối chiếu test) |
| F11 | Play/seek/frame-step chính xác; proxy preview ≥ 30 fps |
| F12 | Xuất MP4/WebM hợp lệ (ffprobe parse được); preset đúng; batch/queue; HW encode (S) |
| F13 | Shortcut/clipboard/selection theo Classic; history nhất quán |
| F14 | Plugin host nạp/xoá plugin sandbox; CLI render ra file hợp lệ; KHÔNG plugin nào thoát sandbox |

### 6.3 Kết luận P6
Sản phẩm **DaubuoiCut** có đặc tả đầy đủ: phạm vi, personas, requirements (MoSCoW), NFR đo được, chiến lược test/bench, **license đã xác minh & kế hoạch tuân thủ**. Q-P0-4 đóng. Sẵn sàng cho P7 (bàn giao UI/UX + roadmap MVP + khóa baseline).

---

*Hết `PRODUCT_SPEC.md` (P6). Bước kế tiếp: P7 — bàn giao UI/UX Requirements, roadmap MVP/backlog, nghiệm thu & khóa baseline.*
