# CLASSIC_FEATURE_CATALOG.md — Kiểm kê tính năng OpenCut Classic (P1)

Nguồn: `sources/opencut-classic` @ `cf5e79e9...` (archived). Ngày: 2026-12-04.
Phương pháp: đọc cây thư mục, manifest, model types, command/action registry, tài liệu kiến trúc. Mọi mục có bằng chứng file/symbol.

Nhãn trạng thái: **implemented** · **partial** · **planned** · **not_found** · **unverified**.

> Cảnh báo tài liệu lỗi thời: `docs/actions.md`, `docs/effects-renderer.md`, `docs/keyframes.md` trỏ tới `src/lib/...` và `src/stores/...` **không còn tồn tại** ở HEAD (nay là `src/actions/`, `src/animation/`, `src/core/managers/`, `src/timeline/timeline-store.ts`). Dùng làm tham chiếu khái niệm, không phải đường dẫn hiện hành.

## 1. Bề mặt giao diện & điểm vào chức năng (task `fcf10e47`)

### 1.1 Routes (bằng chứng: `app/**/page.tsx|route.ts`)
| Route | Loại | Chức năng |
|---|---|---|
| `/` | page | Landing/marketing |
| `/editor/[project_id]` | page | **Editor chính** (route động theo project) |
| `/projects` | page | Danh sách/quản lý project |
| `/blog`, `/blog/[slug]` | page | Blog |
| `/changelog`, `/changelog/[version]` | page | Changelog |
| `/brand`, `/contributors`, `/roadmap`, `/sponsors`, `/privacy`, `/terms` | page | Trang tĩnh/marketing |
| `/api/auth/[...all]` | route | Auth (better-auth) |
| `/api/feedback` | route | Gửi phản hồi |
| `/api/health` | route | Health check |
| `/api/sounds/search` | route | Tìm kiếm sound library |
| `/rss.xml` | route | RSS |

### 1.2 Bố cục editor (bằng chứng)
- `components/editor/editor-header.tsx`, `components/editor/export-button.tsx`, `components/editor/scenes-view.tsx`, `components/editor/onboarding.tsx`, `components/editor/mobile-gate.tsx`.
- Panel trái: `components/editor/panels/assets/` (tabbar + views/assets + views/settings).
- Panel phải: `components/editor/panels/properties/` (element-params-tab, keyframe-toggle, property-param-field, hooks keyframed).
- Timeline: `timeline/components/` (index, toolbar, ruler, playhead, element, track, waveform, graph-editor/, snap-indicator).
- Preview: `preview/components/` (viewport, overlay-layer, transform-handles, mask-handles, text-edit-overlay, toolbar, context-menu, snap-guides).

## 2. Project & phiên làm việc (task `fc6eccb3`)
- Model project: `project/types.ts` — `TProject { metadata, scenes[], currentSceneId, settings, version, timelineViewState }`; `TProjectSettings { fps, canvasSize, background(color|blur), canvasSizeMode, lastCustomCanvasSize, originalCanvasSize }`.
- Manager: `core/managers/project-manager.ts`, `core/managers/save-manager.ts`, `core/managers/scenes-manager.ts`.
- Persistence: `services/storage/` — `indexeddb-adapter.ts`, `opfs-adapter.ts`, `service.ts`, `migrations/`, `quota.ts`, `use-storage-persistence.ts`. → **implemented** (IndexedDB + OPFS, có migrations + quota).
- Command project: `commands/project/update-project-settings.ts`.
- Trạng thái: **implemented** (tạo/mở/sửa/lưu project; cần xác minh runtime autosave/recovery — **unverified** runtime).

## 3. Media Library & nhập tài nguyên (task `c3f21a4f`)
- Model: `media/types.ts` — `MediaType = image|video|audio`; `MediaAsset` (extends `MediaAssetData`).
- Xử lý media: `media/` — `use-file-upload.ts`, `use-paste-media.ts`, `processing.ts`, `thumbnail.ts`, `waveform-summary.ts`, `audio.ts`, `audio-mastering.ts`, `mediabunny.ts`, `media-utils.ts`.
- Cache: `services/video-cache/`, `services/waveform-cache/`.
- Command: `commands/media/add-media-asset.ts`, `remove-media-asset.ts`.
- UI: `components/editor/panels/assets/` + `assets/views/`, `draggable-item.tsx`, `drag-overlay.tsx`, `effects/components/assets-view.tsx`.
- Trạng thái: **implemented** (import upload/paste, thumbnail, waveform, cache).

## 4. Timeline, Track và Clip (task `1df9f845`)
- Model: `timeline/types.ts` — track types `video|text|audio|graphic|effect`; `SceneTracks { overlay[], main, audio[] }`; `TimelineElement` gồm `audio|video|image|text|sticker|graphic|effect`.
- Thao tác hiện có (bằng chứng `commands/timeline/**`): insert-element, move-elements, split-elements, delete-elements, duplicate-elements, update-elements, toggle-source-audio-separation; track: add/remove/toggle-mute/toggle-visibility; clipboard: paste, paste-keyframes.
- Tính năng timeline: snapping (`timeline/snapping/`), placement/overlap (`timeline/placement/overlap.ts`), group-move/group-resize, ripple (`src/ripple`), bookmarks (`timeline/bookmarks`), scenes (`timeline/scenes.ts`), retime (`timeline/../retime`), audio-separation, graph-editor.
- Action tương ứng: split, split-left, split-right, delete, copy, paste, duplicate, toggle-snapping, toggle-ripple-editing, toggle-source-audio, toggle-bookmark.
- Trạng thái: **implemented** (rất đầy đủ). Slip/slide, lock track: **not_found** (không thấy command/action tương ứng).

## 5. Video, Transform và Canvas (task `8bd48b24`)
- Thuộc tính transform qua animation paths: `transform.positionX/Y`, `transform.scaleX/Y`, `transform.rotate`, `opacity` (`animation/types.ts`).
- Preview interaction: `preview/controllers/preview-interaction-controller.ts`, `transform-handle-controller.ts`; `preview/element-bounds.ts`, `hit-test.ts`, `preview-coords.ts`, `zoom.ts`, `overlays.ts`.
- Canvas/background: `TProjectSettings.canvasSize` + `TBackground` (color/blur); `src/canvas`, `background/`, `rendering/`.
- Trạng thái: **implemented** (move/scale/rotate/opacity + canvas size/background).

## 6. Audio & xử lý âm thanh (task `3d0e3160`)
- Element: `AudioElement` (upload | library); `retime?: RetimeConfig { rate, maintainPitch }`.
- Waveform: `timeline/components/audio-waveform.tsx`, `services/waveform-cache/`, `media/waveform-summary.ts`.
- Separation: `toggle-source-audio-separation`, `timeline/audio-separation/`; volume/mute: `timeline/audio-state.ts`, `timeline/components/audio-volume-line.tsx`.
- Retime/pitch: `src/retime`, `src/speed`, phụ thuộc `soundtouchjs`.
- Audio mastering: `media/audio-mastering.ts`; export audio: `scene-exporter.ts` (AudioBufferSource).
- Trạng thái: **implemented**.

## 7. Text, Caption và Subtitle (task `b622cf05`)
- Text primitives: `text/` — `primitives.ts`, `typography.ts`, `background.ts`, `layout.ts`, `measure-element.ts`, `components/`.
- Subtitle: `subtitles/` — `srt.ts`, `ass.ts`, `parse.ts`, `insert.ts`, `build-subtitle-text-element.ts`, `types.ts`, `components/`.
- Transcription → caption: `transcription/` (models, languages, caption, caption-defaults, diagnostics, audio), `services/transcription/service.ts` + `worker.ts`.
- Ảnh hưởng: `use-*` worker + `@huggingface/transformers`.
- Trạng thái: **implemented** (text element, subtitle SRT/ASS import, auto-caption qua transcription).

## 8. Effects, Filters và Transitions (task `7cf73526`)
- Registry: `effects/registry.ts` (`EffectsRegistry`), `effects/types.ts`, `effects/index.ts`, `params/registry`.
- Definitions: **chỉ có `effects/definitions/blur.ts`** (+ index). → danh mục effect phía TS rất mỏng.
- GPU: `services/renderer/gpu-renderer.ts`; shaders ở `rust/crates/gpu/src/shaders/` + `shader_registry.rs`.
- Command effect: add/remove/reorder/toggle/update-effect-params.
- Transitions: **not_found** (không thấy khái niệm transition riêng; chỉ có effect track & effect element).
- Trạng thái: **partial** (khung effect + pipeline GPU đầy đủ, nhưng số effect built-in ít; transitions chưa có).

## 9. Animation và Keyframes (task `0d51cb89`)
- Paths: `animation/types.ts::ANIMATION_PROPERTY_PATHS` (position/scale/rotate/opacity/volume/color/background.*).
- Interpolation: `linear | hold | bezier`; segment `step|linear|bezier`; tangent `auto|aligned|broken|flat`; extrapolation `hold|linear`.
- Module: `animation/` — `keyframes.ts`, `interpolation.ts`, `bezier.ts`, `path.ts`, `resolve.ts`, `channel-data.ts`, `curve-bridge.ts`, `effect-param-channel.ts`, `graphic-param-channel.ts`, `transform.ts`, `values.ts`, `keyframe-query.ts`.
- UI: `components/editor/panels/properties/components/keyframe-toggle.tsx`, `hooks/use-keyframed-param-property.ts`; graph editor trong `timeline/components/graph-editor/`.
- Command: upsert/remove/retime-keyframe, upsert/remove-effect-param-keyframe, update-scalar-keyframe-curve.
- Clipboard: `commands/timeline/clipboard/paste-keyframes.ts`.
- Trạng thái: **implemented** (đầy đủ, có Bezier + graph editor).

## 10. Preview và Playback (task `00da964b`)
- Manager: `core/managers/playback-manager.ts`, `core/managers/renderer-manager.ts`; `commands/preview-tracker.ts`.
- Preview: `preview/` (viewport, overlay-layer, zoom, snap, coords, hit-test).
- Actions: toggle-play (space/k), stop-playback, seek forward/backward (j/l), frame-step (←/→), jump (shift+←/→), goto start/end (home/end).
- Frame rate: `fps/`, `frameRateToFloat`, type `FrameRate` từ `opencut-wasm`.
- Trạng thái: **implemented**.

## 11. Export và Render (task `89fc3566`)
- Tuỳ chọn: `export/index.ts` — format `mp4|webm`, quality `low|medium|high|very_high`, `fps?`, `includeAudio?`; mime types ở `export/mime-types.ts`; default ở `export/defaults.ts`.
- Pipeline: `services/renderer/scene-exporter.ts` — dùng **mediabunny** (`Output`, `Mp4OutputFormat`, `WebMOutputFormat`, `BufferTarget`, `CanvasSource`, `AudioBufferSource`, QUALITY_*), sự kiện `progress|complete|error|cancelled`; `canvas-renderer.ts`, `scene-builder.ts`, `nodes/`, `compositor/`.
- UI: `components/editor/export-button.tsx`.
- Trạng thái: **implemented** — nhưng README ghi *"avoid export — being refactored with a new binary rendering approach"* → kỳ vọng thay đổi lớn; đánh dấu **partial/unstable**.

## 12. Undo/Redo, phím tắt và tiện ích (task `6e778e86`)
- Command history: `core/managers/commands.ts` (`CommandManager`: history/redoStack, ripple, selection snapshot, undo/redo).
- Command base: `commands/base-command.ts`, `batch-command.ts`.
- Actions & shortcuts: `actions/definitions.ts` (36 action, nhiều default shortcut), `keybinding.ts`, `keybindings-store.ts`, `keybindings/migrations/`, `use-keyboard-shortcuts-help.ts`.
- Tiện ích: `clipboard/` + `core/managers/clipboard-manager.ts`, `selection/` + `selection-manager.ts`, `diagnostics/` + `diagnostics-manager.ts`, `feedback/`, `guides/`, `onboarding.tsx`, `use-local-storage.ts`.
- Trạng thái: **implemented**.

## 13. Đánh giá mức độ xác minh (task `e242ed57`)
| Mức | Ý nghĩa | Áp dụng |
|---|---|---|
| implemented | Có model + command + UI rõ ràng | Timeline, Keyframes, Export (logic), Media, Project/storage, Audio, Text/Subtitle, Playback |
| partial | Có khung nhưng thiếu/đang đổi | Effects (ít effect built-in), Export (đang refactor) |
| not_found | Không thấy bằng chứng | Transitions, slip/slide, track lock |
| unverified | Có code, chưa chạy runtime | Autosave/recovery, chất lượng export thực tế |

**Giới hạn bằng chứng:** đánh giá dựa trên đọc mã nguồn tĩnh; **không chạy** ứng dụng (xem `BUILD_AND_RUN.md`, Q-P0-1). Các suy luận hành vi runtime ở mức **unverified**.

## 14. Bảng tính năng phân cấp (rút gọn)
| Nhóm | Tính năng chính | Bằng chứng | Trạng thái |
|---|---|---|---|
| Project | TProject, scenes, settings, storage IDB/OPFS, migrations | `project/types.ts`, `services/storage/*` | implemented |
| Media | upload/paste, thumbnail, waveform, cache | `media/*`, `services/*-cache` | implemented |
| Timeline | insert/move/split/delete/duplicate/update, snap, ripple, group move/resize, bookmarks, scenes | `commands/timeline/*`, `timeline/*` | implemented |
| Track | add/remove/mute/visibility | `commands/timeline/track/*` | implemented |
| Transform | position/scale/rotate/opacity | `animation/types.ts`, `preview/controllers/*` | implemented |
| Audio | retime, mute/volume, separation, mastering | `timeline/audio-*`, `media/audio-*` | implemented |
| Text/Subtitle | text element, SRT/ASS, transcription caption | `text/*`, `subtitles/*`, `transcription/*` | implemented |
| Effects | add/remove/reorder/toggle/update params + GPU shaders | `effects/*`, `services/renderer/gpu-renderer.ts` | partial |
| Keyframes | số/màu/discrete, linear/bezier, graph editor | `animation/*`, `commands/.../keyframes/*` | implemented |
| Playback | play/seek/frame-step/jump | `actions/definitions.ts`, `core/managers/playback-manager.ts` | implemented |
| Export | mp4/webm, 4 mức quality, audio | `export/*`, `services/renderer/scene-exporter.ts` | partial (refactor) |
| History | undo/redo, keybindings, clipboard, selection | `core/managers/commands.ts`, `actions/*` | implemented |
