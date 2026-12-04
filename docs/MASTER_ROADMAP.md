# MASTER_ROADMAP.md — DaubuoiCut Research Program

> Mục tiêu: Nghiên cứu toàn diện OpenCut Classic & OpenCut (bản viết lại) để thiết kế engine độc lập cho phần mềm chỉnh sửa video Windows Desktop (mã nội bộ: **DaubuoiCut**).
>
> Trạng thái tổng: **HOÀN TẤT (P0–P7, 81/81 task)** — bộ nghiên cứu đã nghiệm thu & khóa baseline; sẵn sàng thi công theo `ROADMAP_AND_BACKLOG.md`.

## Quy tắc bất biến (BẮT BUỘC)

1. **CHỈ dùng DUY NHẤT 1 AI Agent** xuyên suốt dự án. Không sub-agent, không multi-agent, không agent song song. Mọi việc làm tuần tự.
2. **Không sửa đổi** hai repository OpenCut nguồn. Chỉ đọc và nghiên cứu (clone read-only dưới `sources/`, đã `.gitignore`).
3. Duy trì 5 tài liệu: `MASTER_ROADMAP.md`, `PROGRESS.md`, `CHECKPOINT_LOG.md`, `DECISION_LOG.md`, `OPEN_QUESTIONS.md`.
4. Sau **mỗi Task**: cập nhật trạng thái, kết quả, bằng chứng, vấn đề tồn đọng.
5. Sau khi hoàn thành **mỗi Phase**: cập nhật toàn bộ tài liệu tiến độ, tạo checkpoint (web API + local), commit và **push lên branch `main`**; xác minh `HEAD` trùng `origin/main` và ghi lại commit hash.
6. Nếu push thất bại → ghi rõ lỗi và trạng thái **BLOCKED**, tuyệt đối không tuyên bố đã push thành công.
7. Chỉ đánh dấu `done_verified` khi có **bằng chứng thực tế**.
8. Không tự ý bỏ qua Task/Phase.
9. Không ghi token vào bất kỳ tài liệu, log, hay commit nào.

## Nguồn nghiên cứu (đã cố định phiên bản)

| Nguồn | URL | Branch | Commit SHA | Ngày kiểm tra | Archived | License |
|---|---|---|---|---|---|---|
| OpenCut Classic | https://github.com/OpenCut-app/opencut-classic | main | `cf5e79e919144200294fb9fed22a222592a0aeea` | 2026-12-04 | Có (2026-05-17) | MIT |
| OpenCut (rewrite) | https://github.com/OpenCut-app/OpenCut | main | `e668010778568641babef2cc40be4703ae6916d6` | 2026-12-04 | Không | MIT |

## Sơ đồ Phase → Task

### P0 — Khởi tạo nghiên cứu và kiểm toán hai repository
- [x] T1 `da407172` Thiết lập workspace nghiên cứu
- [x] T2 `f39d843c` Clone và cố định phiên bản hai repository
- [x] T3 `8b43c86d` Kiểm kê cấu trúc thư mục và công nghệ
- [x] T4 `c4a910b8` Kiểm kê dependencies và giấy phép
- [x] T5 `ea6a46fe` Xác định quy trình build và chạy thử
- [x] T6 `e6f6eec7` Lập bản đồ module cấp cao của hai repository
- [x] T7 `fa5f8127` Khởi tạo hệ thống Roadmap, Checkpoint và Git

### P1 — Kiểm kê toàn bộ tính năng OpenCut Classic (16 task)
- [x] `fcf10e47` Khám phá bề mặt giao diện & điểm vào chức năng
- [x] `fc6eccb3` Project & quản lý phiên làm việc
- [x] `c3f21a4f` Media Library & nhập tài nguyên
- [x] `1df9f845` Timeline, Track và Clip
- [x] `8bd48b24` Video, Transform và Canvas
- [x] `3d0e3160` Audio và xử lý âm thanh
- [x] `b622cf05` Text, Caption và Subtitle
- [x] `7cf73526` Effects, Filters và Transitions
- [x] `0d51cb89` Animation và Keyframes
- [x] `00da964b` Preview và Playback
- [x] `89fc3566` Export và Render
- [x] `6e778e86` Undo/Redo, phím tắt và tiện ích
- [x] `3b686541` Truy vết source code từng tính năng Classic
- [x] `e242ed57` Đánh giá trạng thái & mức độ xác minh Classic
- [x] `b1c4b397` Hoàn thiện danh mục tính năng Classic
- [x] `8c073547` Checkpoint P1 — Roadmap & push main

### P2 — Kiểm kê toàn bộ tính năng OpenCut mới (11 task)
- [x] `87bd5b8a` Khám phá module & điểm vào OpenCut mới
- [x] `008bd116` Application shell & khả năng editor
- [x] `72a07b76` Rust core & data model
- [x] `4a38dd73` Media, Timeline, Preview & Playback
- [x] `720fc3a2` Audio, Effects, Animation & Rendering
- [x] `5563accc` Export, CLI & headless processing
- [x] `6cc5548c` Plugin System, Editor API & Scripting
- [x] `41c94924` Desktop, mobile & đa nền tảng
- [x] `302166a8` Truy vết source code & trạng thái từng tính năng
- [x] `b35f55af` Hoàn thiện danh mục tính năng OpenCut mới
- [x] `cf8e2879` Checkpoint P2 — Roadmap & push main

### P3 — Đối chiếu Classic và OpenCut mới (7 task)
- [x] `2e4bb738` Chuẩn hóa taxonomy tính năng hai phiên bản
- [x] `7a81dd27` Ma trận tính năng hai phiên bản
- [x] `5039f4fb` Phân tích thay đổi kiến trúc & data model
- [x] `398384b5` Xác định tính năng thiếu, mới và thay đổi
- [x] `66021933` Đề xuất lựa chọn kỹ thuật cho sản phẩm riêng
- [x] `9e3e8787` Hoàn thiện báo cáo so sánh
- [x] `688699a7` Checkpoint P3 — Roadmap & push main

### P4 — Phân tích thuật toán và luồng xử lý chuyên sâu (16 task) — HOÀN TẤT
Bằng chứng: `docs/ALGORITHM_REPORT.md` (§1–§15).
- [x] `f5c20ec3` Timebase, frame rate và timecode
- [x] `d8c6c88a` Timeline và Clip Operations
- [x] `c018103d` Project State, serialization và recovery
- [x] `8555cb47` Media ingest, metadata và thumbnail
- [x] `dbc96969` Video decode, transform và compositing
- [x] `9f69fdaf` Audio Engine
- [x] `8fbff479` Keyframe và interpolation
- [x] `55878074` Effects và Transitions
- [x] `24681548` Preview và playback scheduling
- [x] `7242159e` Render và Export pipeline
- [x] `3a9d0ed7` Undo/Redo và command history
- [x] `c205f905` Plugin API, scripting và automation
- [x] `27ea11d3` Pseudocode và sơ đồ thuật toán trọng yếu
- [x] `2093b5d4` Bộ test case thuật toán
- [x] `1e98b933` Hoàn thiện báo cáo thuật toán
- [x] `61873de7` Checkpoint P4 — Roadmap & push main

### P5 — Thiết kế engine độc lập cho sản phẩm riêng (11 task) — HOÀN TẤT
Bằng chứng: `docs/ENGINE_SPEC.md` (§0–§10 + Phụ lục A–C).
- [x] `d987ebc4` Ranh giới module & kiến trúc tổng thể
- [x] `05fe33fa` Project Engine và định dạng project
- [x] `a9b2de84` Timeline Engine
- [x] `847f9eb5` Media Engine
- [x] `26970cfb` Audio và Video Engine
- [x] `5479d8c8` Effects, Animation và Transition Engine
- [x] `f71a76fc` Preview, Render và Export Engine
- [x] `0a8d385b` Đánh giá công nghệ và thư viện
- [x] `eab0e2bd` Bảo mật, ổn định và quản lý tài nguyên
- [x] `61f8f5b9` Hoàn thiện Independent Engine Specification
- [x] `29efd89d` Checkpoint P5 — Roadmap & push main

### P6 — Đặc tả sản phẩm và tiêu chí nghiệm thu (7 task) — HOÀN TẤT
Bằng chứng: `docs/PRODUCT_SPEC.md` (§1–§6).
- [x] `c00611c0` Phạm vi sản phẩm và nhóm người dùng
- [x] `48ef7927` Product Requirements & Feature Specification
- [x] `683a0a9b` Phi chức năng và hiệu năng
- [x] `c6fc75d0` Chiến lược kiểm thử và benchmark
- [x] `18ce5ccb` Rà soát license & kế hoạch sử dụng mã nguồn
- [x] `ad2eec8a` Hoàn thiện Product Specification
- [x] `96147156` Checkpoint P6 — Roadmap & push main

### P7 — Bàn giao yêu cầu UI/UX và roadmap phát triển (6 task) — HOÀN TẤT
Bằng chứng: `docs/UI_UX_REQUIREMENTS.md`, `docs/ROADMAP_AND_BACKLOG.md`, `docs/RESEARCH_ACCEPTANCE.md`.
- [x] `0e19e3df` Xác định yêu cầu UX không áp đặt thiết kế
- [x] `17ba1cc1` Bàn giao UI/UX Requirements để chủ dự án tự thiết kế
- [x] `be8d2f08` Roadmap MVP và các giai đoạn mở rộng
- [x] `c5621830` Backlog phát triển có dependency
- [x] `26ea7907` Nghiệm thu bộ nghiên cứu và khóa baseline
- [x] `fc9ac5b9` Checkpoint P7 — Nghiệm thu cuối và push main

## Cấu trúc tài liệu nghiên cứu
```
/workspace
├── README.md                     # tên dự án
├── docs/
│   ├── MASTER_ROADMAP.md         # tài liệu này
│   ├── PROGRESS.md               # trạng thái từng task
│   ├── CHECKPOINT_LOG.md         # lịch sử checkpoint
│   ├── DECISION_LOG.md           # nhật ký quyết định
│   ├── OPEN_QUESTIONS.md         # câu hỏi mở
│   ├── P0_REPOSITORY_AUDIT.md    # kiểm toán 2 repo
│   ├── DEPENDENCIES_AND_LICENSES.md
│   ├── MODULE_MAP.md
│   ├── BUILD_AND_RUN.md
│   ├── CLASSIC_FEATURE_CATALOG.md      # danh mục tính năng OpenCut Classic (P1)
│   ├── OPENCUT_NEW_FEATURE_CATALOG.md  # danh mục tính năng OpenCut mới (P2)
│   ├── COMPARISON_REPORT.md            # đối chiếu Classic vs mới (P3)
│   ├── ALGORITHM_REPORT.md             # phân tích thuật toán & luồng xử lý (P4)
│   ├── ENGINE_SPEC.md                  # đặc tả engine độc lập (P5)
│   ├── PRODUCT_SPEC.md                 # đặc tả sản phẩm & nghiệm thu (P6)
│   ├── UI_UX_REQUIREMENTS.md           # yêu cầu UI/UX (không áp đặt thiết kế) (P7)
│   ├── ROADMAP_AND_BACKLOG.md          # roadmap MVP + backlog dependency (P7)
│   └── RESEARCH_ACCEPTANCE.md          # nghiệm thu & khóa baseline (P7)
└── sources/                      # (gitignore) clone read-only 2 repo
    ├── opencut-classic/
    └── opencut/
```
