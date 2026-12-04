# ALGORITHM_REPORT.md — Phân tích thuật toán & luồng xử lý (OpenCut Classic)

> **Mục tiêu (P4):** Phân tích chuyên sâu thuật toán và luồng xử lý của OpenCut Classic để làm nền thiết kế engine độc lập cho DaubuoiCut.
>
> **Nguồn:** OpenCut Classic @ `cf5e79e919144200294fb9fed22a222592a0aeea` (archived, MIT). Đường dẫn dưới đây tương đối từ `sources/opencut-classic/`.
>
> **Phương pháp:** đọc trực tiếp mã nguồn (Rust core + TypeScript UI shell + services). Mức độ xác minh: **phân tích tĩnh dựa trên mã nguồn đã đọc**; các giá trị số (hằng số, kết quả test) trích từ chính mã nguồn. Không chạy runtime (kế thừa Q-P0-1).
>
> **Nguyên tắc kiến trúc nguồn** (`AGENTS.md`): *"All business logic into `rust/`. Each app is a UI shell"* — nhưng nhiều thuật toán biên tập (keyframe, ripple, snapping, retime) hiện vẫn nằm ở TS, chưa migrate hết.

## 0. Bản đồ file bằng chứng chính

| Chủ đề | File nguồn (Classic) |
|---|---|
| Timebase | `rust/crates/time/src/{media_time,frame_rate,timecode}.rs`; `apps/web/src/wasm/media-time.ts` |
| Timeline / Clip | `apps/web/src/timeline/types.ts`, `timeline/placement/overlap.ts`, `timeline/snapping/{threshold,resolve}.ts`, `timeline/group-move/resolve-move.ts`, `core/managers/timeline-manager.ts` |
| Project / Storage | `apps/web/src/project/types.ts`, `services/storage/service.ts`, `services/storage/migrations/{index,runner}.ts`, `core/managers/{project,save}-manager.ts` |
| Media ingest | `apps/web/src/media/{processing,mediabunny,waveform-summary}.ts` |
| Decode / Composite | `apps/web/src/services/renderer/{canvas-renderer,resolve,scene-builder,scene-exporter}.ts`, `.../compositor/{frame-descriptor,wasm-compositor}.ts`, `rust/crates/compositor/src/{compositor,frame,blend_mode}.rs` + shaders `{layer,blend,mask}.wgsl` |
| Audio | `apps/web/src/core/managers/audio-manager.ts`, `media/audio.ts`, `retime/{resolve,audio-stretch}.ts` |
| Keyframe | `apps/web/src/animation/{types,interpolation,bezier,keyframes,resolve}.ts` |
| Effects | `apps/web/src/effects/{types,registry}.ts`, `effects/definitions/blur.ts` |
| Playback | `apps/web/src/core/managers/playback-manager.ts` |
| Command | `apps/web/src/commands/{base,batch}-command.ts`, `core/managers/commands.ts`, `ripple/{apply,diff,shift}.ts` |

---

## 1. Timebase, frame rate và timecode

### 1.1 Mô hình thời gian
- Hằng số gốc: `TICKS_PER_SECOND: i64 = 120_000` (`rust/crates/time/src/media_time.rs`).
- `struct MediaTime(i64)` — thời gian biểu diễn bằng **số tick nguyên**, tránh sai số dấu phẩy động.
- 120 000 chia hết cho hầu hết mẫu số frame-rate phổ biến (24, 25, 30, 48, 50, 60, 120, và các biến thể /1001), nên tick-per-frame luôn là số nguyên.

### 1.2 Frame rate hữu tỉ
- `struct FrameRate { numerator: u32, denominator: u32 }` (`frame_rate.rs`), có sẵn hằng: `FPS_23_976 = 24000/1001`, `FPS_29_97 = 30000/1001`, `FPS_59_94 = 60000/1001`, và 24/25/30/48/50/60/120.
- `ticks_per_frame() = TICKS_PER_SECOND * denominator / numerator`. **Ràng buộc cứng:** phép chia phải hết (`tick_numerator % tick_denominator != 0` → trả `None`). Do đó các frame-rate "lạ" (ví dụ 23.976 lẻ khác) có thể bị từ chối.
  - `FPS_30` → `120000·1/30 = 4000` tick/frame.
  - `FPS_23_976` → `120000·1001/24000 = 5005` tick/frame.
- `frame_number_upper_bound() = ceil(num/den)` — dùng cho UI.

### 1.3 Làm tròn về frame (không dấu phẩy động)
- `to_frame_round()` dùng `rem_euclid`/`div_euclid`; làm tròn nửa lên khi `remainder*2 >= ticks_per_frame`.
- `to_frame_floor()`, `round_to_frame()`, `floor_to_frame()`, `is_frame_aligned()` (`rem_euclid == 0`), `last_frame_time()`.
- Phía WASM/TS: `type MediaTime = number & { readonly __mediaTime }` (branded number), `roundMediaTime` làm tròn **half-away-from-zero**, `mediaTimeFromSeconds`, `snapSeekMediaTime`, `parseMediaTimecode` (`apps/web/src/wasm/media-time.ts`).

### 1.4 Timecode
`timecode.rs`: `TimeCodeFormat { MmSs, HhMmSs, HhMmSsCs, HhMmSsFf }`, `TICKS_PER_CENTISECOND = 1200`; `format_timecode`, `parse_timecode`, `guess_timecode_format`.

### 1.5 Pseudocode
```text
function secondsToMediaTime(s): ticks = round(s * 120000)
function mediaTimeToSeconds(t): t / 120000
function ticksPerFrame(rate): 120000 * rate.den / rate.num   // phải chia hết
function roundToFrame(t, rate):
    npf = ticksPerFrame(rate)
    r = t mod npf ; f = t div npf
    return fromFrame(f + (1 if r*2 >= npf else 0), rate)
```

### 1.6 Hàm ý cho DaubuoiCut
Giữ nguyên mô hình **tick nguyên + FrameRate hữu tỉ** là quyết định kỹ thuật cốt lõi (xem `DECISION_LOG` D-006 ở phase sau). Cân nhắc giá trị tick lớn hơn (ví dụ 705 600 000) hoặc cho phép `ticks_per_frame` không nguyên nếu muốn hỗ trợ mọi frame-rate, nhưng sẽ đánh đổi tính tất định.

---

## 2. Timeline & Clip Operations

### 2.1 Data model
`timeline/types.ts`:
- `SceneTracks { overlay: OverlayTrack[]; main: VideoTrack; audio: AudioTrack[] }` — mô hình 3 tầng (overlay trên/dưới, main, audio).
- `TrackType = "video" | "text" | "audio" | "graphic" | "effect"`; mỗi track có `id, name, elements[]` và cờ `muted`/`hidden` tùy loại.
- `BaseTimelineElement { id, name, duration: MediaTime, startTime: MediaTime, trimStart: MediaTime, trimEnd: MediaTime, sourceDuration?, animations?, params }`.
  - `trimStart/trimEnd` là **khoảng offset trong nguồn**; `startTime/duration` là vị trí/độ dài trên timeline.
- Biến thể element: video/image/text/sticker/graphic/effect; `RetimeConfig { rate, maintainPitch? }`; `effects?: Effect[]`; `masks?: Mask[]`.

### 2.2 Thao tác clip (đều qua Command pattern — xem §11)
`core/managers/timeline-manager.ts` điều phối: `insertElement`, `updateElementTrim`, `updateElementRetime`, `moveElements`, `splitElements`, `deleteElements`, `duplicateElements`, `addClipEffect`, mask ops, keyframe ops, `upsertEffectParamKeyframe`, `toggleSourceAudioSeparation`.

**Split:** `splitElements({elements, splitTime, retainSide})` → `SplitElementsCommand`; trả về nửa phải qua `getRightSideElements()`. Ý tưởng: cắt cửa sổ [startTime, startTime+duration) tại `splitTime`:
- Nửa trái: `duration = splitTime - startTime`, giữ `trimStart`.
- Nửa phải: `startTime = splitTime`, `trimStart += (splitTime - oldStart)` **đã điều chỉnh theo retime** (offset nguồn = `getSourceTimeAtClipTime`).
- Animations/keyframes được tách bằng `splitAnimationsAtTime` (de Casteljau cho bezier — xem §7).

**Overlap guard** `timeline/placement/overlap.ts`:
```text
function wouldOverlap(el, start, end, excludeId):
    return any(e: e.id != excludeId AND start < e.end AND end > e.start)
function canPlaceTimeSpansOnTrack(track, spans):
    return spans.every(s -> !wouldOverlap(track.elements, s.start, s.start+s.duration, s.exclude))
```

**Snapping** `timeline/snapping/`:
- Ngưỡng tính bằng pixel → tick: `(snapThresholdPx / (BASE_PPS * zoomLevel)) * TICKS_PER_SECOND`, mặc định **10 px**.
- `resolveTimelineSnap`: chọn điểm gần nhất trong bán kính ngưỡng (khoảng cách ≤ ngưỡng và nhỏ nhất).

**Group move** `timeline/group-move/resolve-move.ts` (~497 dòng) — `resolveGroupMove`:
- Hai chế độ: `existingTrack` (di chuyển sang track có sẵn theo `displayIndex`) và `newTracks` (tạo track mới, `newTrackIds[]`).
- Tính `timeOffset` của từng member so với anchor; clamp anchor theo ràng buộc; kiểm tra không overlap; với newTracks: audio và non-audio **không được trộn** trong cùng khối; tính `blockStartIndex` theo section.

### 2.3 Pseudocode split (đơn giản hóa, giả định rate=1)
```text
function splitClip(el, t):
    left  = clone(el); left.duration = t - el.startTime
    right = clone(el)
    right.startTime = t
    right.trimStart = el.trimStart + (t - el.startTime)   // nguồn
    right.duration  = el.startTime + el.duration - t
    left.animations  = splitAnimationsAtTime(el.animations, left.duration)
    right.animations = splitAnimationsAtTime(el.animations, t - el.startTime).shift(-(t-el.startTime))
```

---

## 3. Project State, serialization và recovery

### 3.1 Model
`project/types.ts`: `TProject { metadata, scenes: TScene[], currentSceneId, settings, version, timelineViewState? }`.
- `TProjectSettings { fps: FrameRate, canvasSize, background: {color}|{blur,blurIntensity} }`.
- `TProjectMetadata { id, name, thumbnail?, duration: MediaTime, createdAt, updatedAt }`.
- `TScene { id, name, isMain, tracks: SceneTracks, bookmarks, createdAt, updatedAt }`.

### 3.2 Serialization
`services/storage/service.ts`:
- Adapter: `IndexedDBAdapter` cho projects + saved-sounds; media assets dùng **OPFS** (`media-files-<projectId>`) + metadata trong IndexedDB (`media-metadata`).
- `saveProject`: chuyển `Date` → ISO string, và **loại bỏ `AudioBuffer`** khỏi audio elements (`stripAudioBuffers`) vì buffer là dữ liệu runtime không serialize được.
- `loadProject`: bảo vệ **entry hỏng** (thiếu `metadata` → bỏ qua + cảnh báo), chuẩn hóa bookmarks (`normalizeBookmarks` chấp nhận cả số cũ và object mới), `roundMediaTime` cho duration.

### 3.3 Migrations
`services/storage/migrations/`: chuỗi **v0→v31** (`CURRENT_PROJECT_VERSION = 31`), mỗi bước là 1 `StorageMigration { from, to, run }`.
- `runner.ts`: sort theo `from`; lấy version hiện tại (`version` field, hoặc suy luận v1/v0); chỉ chạy các bước liên tiếp khớp `from`; lưu lại sau mỗi bước; báo `MigrationProgress{isMigrating,fromVersion,toVersion,projectName}`; ép dialog hiển thị tối thiểu 1 s.
- **Chính sách (AGENTS.md):** migration **chỉ cộng thêm** (additive-only), không xóa/đổi tên dữ liệu đã lưu.
- Có bộ test cho từng bước (`__tests__/vX-to-vY.test.ts` + fixtures).

### 3.4 Auto-save & recovery
`core/managers/save-manager.ts`: debounce **800 ms**; `pause()/resume()`; `markDirty({force})`; `flush()`. Save bị chặn khi `project.getIsLoading()` hoặc `getMigrationState().isMigrating`.
`project-manager.ts`: `loadProject` pause save → ensure migrations → clear media/scenes → load → nạp media files → preload font → tạo thumbnail nếu thiếu → `resume()`. Có `invalidProjectIds` để đánh dấu project lỗi.

### 3.5 Hàm ý
- Mô hình lưu trữ của Classic gắn chặt trình duyệt (IndexedDB/OPFS). DaubuoiCut (desktop) nên thay bằng hệ thống file (project bundle = JSON + thư mục media), nhưng **giữ nguyên ý tưởng**: version hoá schema + chuỗi migration additive-only + autosave debounce + tạo lại thumbnail.

---

## 4. Media ingest, metadata và thumbnail

`media/processing.ts` — `processMediaAssets({files,onProgress})`:
1. Nhận diện loại file (`getMediaTypeFromFile`), bỏ qua loại không hỗ trợ (toast lỗi).
2. Kiểm tra quota (`storageService.canStoreFile`) — từ chối nếu vượt dung lượng an toàn.
3. Xử lý theo loại:
   - **image**: tạo thumbnail (`generateImageThumbnail`) qua `Image` + objectURL; lấy `naturalWidth/Height`.
   - **video**: `readVideoFile` (mediabunny) → xem dưới.
   - **audio**: đo duration qua thẻ `<audio>` (`getMediaDuration`).
4. `yield` event loop (`setTimeout 0`) giữa các file + báo `onProgress` phần trăm.

`media/mediabunny.ts` — `readVideoFile({file})`:
- `Input({source: BlobSource, formats: ALL_FORMATS})`.
- `input.computeDuration()`, `getPrimaryVideoTrack()`, `getPrimaryAudioTrack()`.
- `videoTrack.canDecode()` → quyết định có preview được không; `computePacketStats(100)` → `averagePacketRate` (fps).
- Thumbnail: `VideoSampleSink.getSample(1)` → vẽ frame đầu vào canvas → data URL.
- Trả `{duration,width,height,fps,hasAudio,codec,canDecode,thumbnailUrl}`.
- Cảnh báo codec không hỗ trợ (đặc biệt HEVC) qua mô tả trong `processing.ts`.

`media/waveform-summary.ts`: dựng summary dạng **bucket biên độ đỉnh** (`computePeakBuckets`, `bucketSize=128`) và **RMS** (`computeRmsBuckets`, cửa sổ 20 ms). `buildWaveformSampleBuckets` ánh xạ bucket theo pixel → thời gian nguồn **có tính retime** (`getSourceTimeAtClipTime`).

**Hàm ý:** pipeline ingest của Classic phụ thuộc WebCodecs/mediabunny (đọc container + decode trong trình duyệt). DaubuoiCut nên dùng **FFmpeg (libavformat/libavcodec)** cho probe metadata + decode; giữ ý tưởng: probe → metadata (duration/size/fps/hasAudio/codec) → thumbnail → waveform cache.

---

## 5. Video decode, transform và compositing

### 5.1 Dựng render tree
`services/renderer/scene-builder.ts` — `buildScene`:
- Tạo `RootNode(duration)`; sắp track hiển thị **dưới→trên**: `[...overlay(visible), main].reverse()`.
- Background: nếu `blur` → thêm `BlurBackgroundNode` cho từng element của main track; nếu `color` → `ColorNode`.
- Với mỗi element visible: tạo node tương ứng (Video/Image/Text/Sticker/Graphic/EffectLayer). Preview giới hạn ảnh nguồn ≤ 2048 px (`PREVIEW_MAX_IMAGE_SIZE`).

### 5.2 Resolve (giải trạng thái theo thời gian)
`services/renderer/resolve.ts` — `resolveRenderTree` duyệt cây song song (`Promise.all` children), mỗi node tính `resolved`:
- `clipTime = time - timeOffset`; loại nếu ngoài `[0, duration)`.
- `localTime = getElementLocalTime(...)` → `resolveTransformAtTime`, `resolveOpacityAtTime`, `resolveColorAtTime`.
- Time nguồn video: `sourceTimeTicks = trimStart + getSourceTimeAtClipTime({clipTime, retime})` → `videoCache.getFrameAt({mediaId,file,time})` (giây).
- **Fit:** `containScale = min(rendererW/sourceW, rendererH/sourceH)`; kích thước hiệu ứng = `round(|sourceW·containScale·scaleX|)` — dùng cho việc chọn sigma/kích thước pass.
- Text: đo chữ (`measureTextElement`) + background + color animation.

### 5.3 Compositing (GPU qua WASM)
`canvas-renderer.ts` `.render()` theo 4 pha có đo hiệu năng:
1. `resolve` (resolveRenderTree)
2. `buildFrame` → `buildFrameDescriptor`
3. `syncTextures`
4. `renderFrame`

`compositor/frame-descriptor.ts`: duyệt cây → `FrameDescriptor { width, height, clear:[0,0,0,1], items[] }` + danh sách `textures[]`:
- `ColorNode` → texture "rendered" (contentHash theo màu + kích thước), item `layer` phủ toàn canvas.
- `EffectLayerNode` → item `sceneEffect`.
- `BlurBackgroundNode` → texture nền + passes.
- visual node → item `layer` với `transform`, `opacity`, `blendMode`, `effectPassGroups`, `mask`.
- Mọi item mang `LayerMaskDescriptor`/`QuadTransformDescriptor`.

`compositor/wasm-compositor.ts` `WasmCompositor`:
- Cache texture theo slot: `rendered` (contentHash + kích thước; tái dùng OffscreenCanvas để tránh upload mỗi frame) và `external` (theo identity source + kích thước).
- `syncTextures` giải phóng texture không còn dùng (`releaseTexture`) và upload texture mới (`uploadTexture`) — counter `textureCacheHit/textureUpload`.
- `render(frame)` → `renderFrame(frame)` (wgpu trong Rust).
- Rust: `rust/crates/compositor/src/{compositor,frame,blend_mode,texture_pool,texture_store}.rs` + shaders `layer.wgsl` (biến đổi + blend), `blend.wgsl` (blend mode), `mask.wgsl` (mask + feather). Effect áp qua `gpu-renderer.ts` (`applyEffectPasses`, `applyMaskFeather`) — fallback "degraded" khi GPU không khả dụng (`isDegraded`).

### 5.4 Hàm ý
Kiến trúc **"descriptor hóa frame rồi đẩy vào GPU compositor"** là điểm rất đáng tái dùng: engine render tách rời khỏi UI, frame là dữ liệu thuần. GPU backend (wgpu) + texture cache theo content-hash là mô hình hiệu quả cho preview desktop.

---

## 6. Audio Engine

### 6.1 Model nguồn
`media/audio.ts` gom clip (`collectAudioClips`) và dựng `AudioBuffer` tổng hợp cho timeline (`createTimelineAudioBuffer`, dùng cho export + monitoring). `retime/audio-stretch.ts` dùng `soundtouchjs` `PitchShifter` trong `OfflineAudioContext` để **giữ cao độ khi đổi tốc độ**.

### 6.2 Lập lịch phát realtime
`core/managers/audio-manager.ts` (`AudioManager`):
- Chuỗi mastering: `createAudioContext()` → `createAudioMasteringChain` → `masterGain` (điều khiển volume master).
- **Lookahead scheduling:** `lookaheadSeconds=2`, `scheduleIntervalMs=500`; timer quét clip chưa active trong cửa sổ `[currentTime, currentTime+2s]`.
- Hai đường phát:
  - `schedulePreparedClip` (buffer đã render retime/pitch/volume automation) — dùng `AudioBufferSourceNode.start(when, offset)`.
  - `runClipIterator` (stream chunk qua `AudioBufferSink.buffers(sourceStartTime)` từ mediabunny) — dùng khi không cần prepared buffer.
- Công thức mốc phát: `startTimestamp = playbackStartContextTime + latencyCompensation + (timelineTime - playbackStartTime)`.
- **Chống trễ (Jitter/Latency):** nếu buffer bị trễ (start quá khứ): tính `offset = currentTime - startTimestamp`; nếu `offset < buffer.duration` → phát lệch offset; nếu lỡ > buffer → tăng `consecutiveDroppedBufferCount`; sau **5 lần** liên tiếp tăng `playbackLatencyCompensationSeconds` (tối đa 0.25 s) và **resync** clip (`runClipIterator` lại từ `getPlaybackTime()`).
- **Backpressure:** nếu phát trước > 1 s (`aheadTime >= 1`), chờ tới khi bắt kịp (`waitUntilCaughtUp`, poll 100 ms).
- **Volume automation:** `scheduleClipGainAutomation` bật `GainNode.gain` với `setValueAtTime` + `linearRampToValueAtTime` theo `buildAudioGainAutomation` (keyframe volume).
- Session id (`playbackSessionId`) vô hiệu hoá callback cũ khi dừng/seek/đổi timeline; cache `decodedBuffers` (theo `sourceKey`) và `preparedClipBuffers` (theo key JSON của clip).

### 6.3 Hàm ý
Mô hình **lookahead + latency compensation + resync** là "xương sống" phát audio realtime; DaubuoiCut nên tái dùng (với audio backend native như WASAPI/CoreAudio qua FFmpeg/cpal). Volume automation thực hiện ở gain node là cách gọn để áp keyframe.

---

## 7. Keyframe và interpolation

`animation/types.ts`:
- Kênh `scalar` và `discrete`.
- `ContinuousKeyframeInterpolation = linear | hold | bezier`; `ScalarSegmentType = step | linear | bezier`.
- `TangentMode = auto | aligned | broken | flat`; `ChannelExtrapolationMode = hold | linear`; `CurveHandle`.
- `ANIMATION_PROPERTY_PATHS` (14 đường dẫn: transform, opacity, color, background.color, ...).

`animation/interpolation.ts`:
- `getScalarChannelValueAtTime` — nội suy scalar: `step` (giữ), `linear` (lerp), `bezier` (giải tiến độ rồi lerp); `extrapolateScalarEdge` cho hai đầu (hold/linear).
- `getDiscreteChannelValueAtTime` — chọn key gần nhất phía trước.
- `normalizeScalarChannel`.

`animation/bezier.ts` (cubic bezier qua trục thời gian):
- Hằng `BEZIER_SOLVE_ITERATIONS = 20`; `getBezierPoint` theo dạng cubic; `solveBezierProgressForTime` = **binary search** tìm `t` sao cho `x(t) = progress` (20 vòng lặp → sai số ~1e-6).
- Handle mặc định `getDefaultLeftHandle/getDefaultRightHandle` = **span/3** (đường cong mượt mặc định).

`animation/keyframes.ts` (~1361 dòng): `upsertKeyframe`, `removeKeyframe` (giữ giá trị tại playhead — "WYSIWYG", xem `timeline-manager.removeKeyframes`), `retimeKeyframe`, `cloneAnimations`, **`splitAnimationsAtTime`** (bezier dùng **de Casteljau** để tách), `clampAnimationsToDuration`.

`animation/resolve.ts`: `getElementLocalTime`, `resolveAnimationPathValueAtTime` (ghép composite cho color r/g/b/a).

### Pseudocode bezier solve
```text
function solveProgress(p, x1, x2, iters=20):
    lo=0, hi=1
    repeat iters:
        mid=(lo+hi)/2
        if bezierX(mid, x1, x2) < p: lo=mid else hi=mid
    return (lo+hi)/2
function valueAt(t, keys):
    find segment [k0,k1) containing t
    if seg.type==hold: return k0.value
    p=(t-k0.t)/(k1.t-k0.t)
    if seg.type==linear: return lerp(k0.v,k1.v,p)
    if seg.type==bezier:
        q=solveProgress(p, k0.rightHandle.x, k1.leftHandle.x)
        return lerp(k0.v,k1.v, bezierY(q, k0.rightHandle.y, k1.leftHandle.y))
```

**Hàm ý:** mô hình keyframe đa dạng (segment + tangent + extrapolation) là "tài sản" lớn — DaubuoiCut nên port gần nguyên, đặc biệt giải bezier bằng binary search 20 vòng (đủ chính xác, chi phí thấp).

---

## 8. Effects và Transitions

### 8.1 Effects
`effects/types.ts`: `EffectDefinition { type, name, keywords, params: ParamDefinition[], renderer: EffectRendererConfig }`; `EffectRendererConfig { passes: EffectPassTemplate[]; buildPasses? }`; `EffectPass { shader, uniforms }`.
`effects/registry.ts`: `effectsRegistry` + `resolveEffectPasses({definition, effectParams, width, height})`.

Ví dụ `effects/definitions/blur.ts` (Gaussian blur đa pass):
- Hằng: `MAX_SINGLE_PASS_SIGMA=10`, `MAX_STEP=4`, `MAX_EFFECTIVE_SIGMA=40`, `MAX_ITERATIONS=8`.
- Số vòng: `iterations = clamp(ceil(maxSigma² / effectiveSigma²), 1, 8)`; sigma mỗi vòng chia `sqrt(iterations)` → tổng phương sai bảo toàn.
- Mỗi vòng 2 pass tách chiều (X rồi Y), `u_step = max(1, perPassSigma/10)` (tăng bước lấy mẫu cho sigma lớn).
- `intensityToSigma = (intensity/5) * (resolution/reference)`, reference 1920×1080 → **chuẩn hoá theo độ phân giải**.
- Effects áp cả lên clip (qua `resolveEffectPassGroups` trong `resolve.ts`) và lên track (`EffectLayerNode` → item `sceneEffect`).
- **Keyframe tham số effect:** `resolveEffectParamsAtTime` + commands `UpsertEffectParamKeyframeCommand`/`RemoveEffectParamKeyframeCommand` (`interpolation: linear|hold`).

### 8.2 Transitions — KHÔNG có
Kết quả grep `transition|plugin|scripting|automation` trên `apps/web/src`: các match đều là **CSS transition / UI** (navigation-menu, select, sheet, breadcrumb, audio-volume-line, guide-popover, globals.css) — **không có hệ thống transition chuyển cảnh video**. Đây là **khoảng trống chiến lược đã xác định ở P3**; DaubuoiCut nên định nghĩa transition như một loại node/bộ xử lý riêng (cross-dissolve, wipe, slide...) ở tầng compositing.

**Hàm ý:** Tái dùng mô hình pass-shader + chuẩn hoá theo độ phân giải; **bổ sung** engine transition (điểm khác biệt của sản phẩm).

---

## 9. Preview và playback scheduling

`core/managers/playback-manager.ts` (`PlaybackManager`):
- Đồng hồ dựa **wall-clock**: `playbackStartWallTime = performance.now()`, `rawTime = playbackStartTime + (now - startWall)`; làm tròn về frame theo `fps` (`roundFrameTime`).
- Vòng lặp `requestAnimationFrame` (`updateTime`), tự pause khi `newTime >= maxTime`.
- `seek` clamp về `[0, getTotalDuration()]`; khi đang phát thì reset gốc thời gian.
- `reconcileTimelineScope` (đăng ký với timeline & scenes): clamp lại khi duration đổi, tự pause nếu vượt cuối → **đảm bảo playhead luôn hợp lệ** khi timeline thay đổi.
- Volume/mute/unmute với `previousVolume`; `isScrubbing` để tạm ngắt audio.
- Preview **tách rời** khỏi audio: render đọc `getCurrentTime()`, audio do `AudioManager` lo theo event seek/play.

**Hàm ý:** Cơ chế "wall-clock + rAF + làm tròn frame" đơn giản và ổn cho preview. Desktop nên thay rAF bằng timer VSync của cửa sổ, nhưng giữ nguyên hợp đồng "playhead là nguồn sự thật duy nhất".

---

## 10. Render và Export pipeline

`services/renderer/scene-exporter.ts` (`SceneExporter`):
- `ticksPerFrame = round(TICKS_PER_SECOND * fps.den / fps.num)`; `frameCount = floor(rootNode.duration / ticksPerFrame)`.
- Dùng **mediabunny**: `Output` + `CanvasSource` (codec `vp9` cho WebM / `avc` cho MP4; `qualityMap` low/medium/high/very_high phơi bitrate).
- Audio (nếu bật): `AudioBufferSource` codec `opus` (WebM) / `aac` (MP4); có **kiểm tra hỗ trợ AAC** (`AudioEncoder.isConfigSupported`) và **fallback sang opus**.
- Vòng lặp: `timeTicks = i*ticksPerFrame` → `renderer.render({node,time:timeTicks})` → `videoSource.add(timeSeconds, 1/fpsFloat)` → emit `progress`.
- **Hủy:** `cancel()` kiểm tra mỗi frame → `output.cancel()`.
- Audio cho export: `createTimelineAudioBuffer` (buffer tổng hợp) hoặc `extractTimelineAudio` (WAV fallback; `media/mediabunny.ts` viết header RIFF/WAVE thủ công, 44.1 kHz, 2 kênh, 16-bit).

`core/managers/renderer-manager.ts` (`RendererManager`): `exportProject` build scene → tạo `SceneExporter` → progress 0.05 + 0.95·render khi có audio; `saveSnapshot`/`copySnapshot` render 1 frame ra PNG.

**Hàm ý:** Kiến trúc "render từng frame theo tick → encoder" rất phù hợp để thay encoder browser bằng **FFmpeg** (với filter graph cho effects/transition). Giữ mô hình hủy + tiến độ + chọn codec/quality.

---

## 11. Undo/Redo và command history

- `commands/base-command.ts`: `abstract class Command { execute(); undo(); redo() }`; `CommandResult { selection }` — command trả về selection để khôi phục.
- `commands/batch-command.ts`: `BatchCommand` — undo đảo ngược thứ tự các command con.
- `core/managers/commands.ts` (`CommandManager`): `history`, `redoStack`, `reactors` (thông báo), cờ `isRippleEnabled`, `execute/undo/redo`, thực thi ripple qua `applyRippleIfEnabled`; snapshot selection.
- `timeline-manager.ts` dùng: `TracksSnapshotCommand` (commit preview overlay), `BatchCommand` khi thao tác nhiều keyframe cùng lúc, `pushHistory=false` để **thực thi không ghi history** (kéo-thả trực tiếp).
- **Preview overlay:** `previewElements` giữ overlay tạm; `commitPreview` tạo `TracksSnapshotCommand(before, after)`; `discardPreview` bỏ overlay — cho phép kéo/đổi tham số mượt mà vẫn gộp undo thành 1 bước.
- **Ripple** (`ripple/{apply,diff,shift}.ts`): khi bật, thao tác (chèn/xóa/trim) tự **dịch chuyển** các element phía sau. Lõi là **trừ khoảng (interval subtraction)**: biểu diễn vùng thời gian của element, merge các interval, trừ vùng bị ảnh hưởng → tính delta áp cho các element sau (`computeRippleAdjustments`, `rippleShiftElements`, `diff.ts` so sánh trước/sau).

### Pseudocode ripple (trừ khoảng)
```text
function computeRippleAdjustments(before, after):
    affected = intervalsRemovedOrAdded(before, after)   // merge khoảng
    for el in elementsAfter(affected):
        el.startTime += deltaSignedFor(el, affected)
```

**Hàm ý:** Command pattern + snapshot là nền tảng bắt buộc cho editor. DaubuoiCut nên giữ: mỗi thao tác là command có `execute/undo/redo`; batch cho thao tác gộp; ripple là tuỳ chọn toàn cục.

---

## 12. Plugin API, scripting và automation

- **Không tồn tại.** Grep `plugin|scripting|automation` không tìm thấy hạ tầng plugin/script nào (chỉ CSS/Tailwind/UI). Không có manifest plugin, không có API mở rộng, không có sandbox scripting, không có CLI/headless. Có trang `/roadmap` (UI tĩnh) — chỉ mang tính tuyên bố.
- Classic **không** có Editor API cho bên thứ ba. Đây là **khoảng trống đã xác định ở P2/P3**.

**Hàm ý:** DaubuoiCut cần tự thiết kế ranh giới plugin (xem P5): định nghĩa interface command/node/effect mở, cơ chế load động an toàn, và có thể một lớp scripting (ví dụ embedded engine) — **vùng khác biệt hoá** so với Classic.

---

## 13. Pseudocode và sơ đồ thuật toán trọng yếu

### 13.1 Sơ đồ pipeline preview (một frame)
```mermaid
flowchart LR
  A[PlaybackManager\nwall-clock + rAF] -->|time| B[buildScene\nRootNode]
  B --> C[resolveRenderTree\nresolveVisualState]
  C --> D[videoCache.getFrameAt\nsource = trimStart + retime]
  D --> E[buildFrameDescriptor\nitems + textures]
  E --> F[wasmCompositor.syncTextures\ncontentHash cache]
  F --> G[renderFrame\nwgpu layer/blend/mask]
  G --> H[getOutputCanvas -> hiển thị]
```

### 13.2 Sơ đồ export
```mermaid
flowchart LR
  P[start export] --> Q[buildScene]
  Q --> R[createTimelineAudioBuffer]
  R --> S[SceneExporter loop i in frameCount]
  S --> T[renderer.render timeTicks]
  T --> U[CanvasSource.add]
  U --> V[mediabunny Output.finalize]
  V --> W[ArrayBuffer -> tải về]
```

### 13.3 Sơ đồ command & ripple
```mermaid
flowchart TD
  X[UI action] --> Y[Command.execute]
  Y --> Z[mutate SceneTracks]
  Z --> AA{ripple enabled?}
  AA -- yes --> AB[computeRippleAdjustments\ninterval subtraction]
  AA -- no --> AC[commit]
  AB --> AC
  AC --> AD[push history + notify reactors]
```

Các pseudocode rải ở §1.5, §2.3, §7, §11; bổ sung: audio scheduling (§6), export loop (§10).

---

## 14. Bộ test case thuật toán

Bộ test dưới đây là **test đề xuất** (đặc tả) cho engine DaubuoiCut; kèm giá trị kỳ vọng suy ra từ mã nguồn Classic đã đọc.

### 14.1 Timebase
| ID | Input | Kỳ vọng |
|---|---|---|
| TB-1 | `ticksPerFrame(FPS_30)` | `4000` |
| TB-2 | `ticksPerFrame(FPS_23_976)` | `5005` |
| TB-3 | `ticksPerFrame(FPS_60)` | `2000` |
| TB-4 | `fromSeconds(1.0).ticks` | `120000` |
| TB-5 | `roundToFrame(t=5005, 30fps)` (giữa frame) | `8000` (half-up) |
| TB-6 | `is_frame_aligned(4000,30)` | `true` |
| TB-7 | frame rate có `ticks_per_frame` không chia hết | trả `None/null` (từ chối) |

### 14.2 Clip / Split
| ID | Input | Kỳ vọng |
|---|---|---|
| CL-1 | clip [start=1000,dur=5000], split tại 3000 | trái dur=2000; phải start=3000, trimStart+=2000, dur=3000 |
| CL-2 | split tại đúng startTime | nửa trái rỗng bị loại |
| CL-3 | split với retime rate=2 | offcet nguồn nửa phải = `2·(splitTime-start)` |
| CL-4 | keyframe rơi đúng điểm split | bị tách, giá trị hai phía bằng nhau (liên tục) |
| CL-5 | split bezier segment | de Casteljau cho curve tương đương 2 nửa |

### 14.3 Overlap / Placement
| ID | Input | Kỳ vọng |
|---|---|---|
| OV-1 | span chạm mép clip khác (end==start) | KHÔNG overlap |
| OV-2 | span giao trong lòng clip | overlap |
| OV-3 | span trùng chính element (excludeElementId) | KHÔNG overlap |
| OV-4 | group move newTracks trộn audio + video | trả `null` |

### 14.4 Snapping
| ID | Input | Kỳ vọng |
|---|---|---|
| SN-1 | zoom=1, threshold 10px → tick | `(10/(BASE_PPS*1))*120000` |
| SN-2 | target cách snap 5px | snap |
| SN-3 | target cách snap 15px | không snap (giữ nguyên) |
| SN-4 | nhiều snap point | chọn khoảng cách nhỏ nhất |

### 14.5 Keyframe / Bezier
| ID | Input | Kỳ vọng |
|---|---|---|
| KF-1 | 2 key linear (t0=0,v=0)-(t1=100,v=100), t=50 | 50 |
| KF-2 | segment hold tại t giữa | giá trị key trái |
| KF-3 | bezier mặc định (handle span/3) | đơn điệu tăng, solve hội tụ 20 vòng |
| KF-4 | extrapolation hold trước key đầu | giá trị key đầu |
| KF-5 | extrapolation linear sau key cuối | ngoại suy tuyến tính |

### 14.6 Audio
| ID | Input | Kỳ vọng |
|---|---|---|
| AU-1 | `startTimestamp` khi không trễ | `playbackStartContextTime + (timelineTime - playbackStartTime)` |
| AU-2 | 5 buffer lỡ liên tiếp | tăng latencyCompensation (≤0.25s) + resync |
| AU-3 | volume keyframe | GainNode ramps tuyến tính theo điểm |
| AU-4 | retime maintainPitch=true | dùng prepared buffer (soundtouch) |
| AU-5 | backpressure ahead≥1s | chờ `waitUntilCaughtUp` |

### 14.7 Effects / Export
| ID | Input | Kỳ vọng |
|---|---|---|
| EF-1 | blur sigma nhỏ | iterations=1, 2 pass (X,Y) |
| EF-2 | blur sigma lớn | iterations≤8, tổng variance bảo toàn |
| EF-3 | intensityToSigma | `(intensity/5)*(res/reference)` |
| EX-1 | duration=12000, fps=30 | ticksPerFrame=4000, frameCount=3 |
| EX-2 | format=webm | codec video=vp9, audio=opus |
| EX-3 | format=mp4 + AAC không hỗ trợ | fallback audio=opus |
| EX-4 | cancel giữa chừng | emit `cancelled`, trả `null` |

### 14.8 Migration / Storage
| ID | Input | Kỳ vọng |
|---|---|---|
| MG-1 | project version 0 | chạy v0→v31 tuần tự |
| MG-2 | project version 31 | không migrate |
| MG-3 | entry thiếu `metadata` | bỏ qua + cảnh báo (không crash) |
| MG-4 | audio element có `buffer` | buffer bị loại khỏi bản serialize |

### 14.9 Command / Ripple
| ID | Input | Kỳ vọng |
|---|---|---|
| CM-1 | execute rồi undo | trạng thái trở về trước |
| CM-2 | BatchCommand undo | đảo ngược đúng thứ tự |
| CM-3 | commitPreview | gộp thành 1 entry history (snapshot) |
| RP-1 | chèn clip giữa (ripple on) | các clip sau dịch đúng delta |
| RP-2 | xóa clip (ripple on) | khoảng trống được lấp đúng |

---

## 15. Kết luận & hàm ý cho DaubuoiCut

1. **Timebase:** giữ `MediaTime` tick nguyên (120 000/s) + `FrameRate` hữu tỉ. Đây là nền tảng tất định cho mọi thao tác.
2. **Data model:** `SceneTracks` 3 tầng + element `trimStart/trimEnd/startTime/duration` là mô hình gọn, đủ diễn đạt; nên kế thừa.
3. **Command pattern + snapshot + preview overlay + ripple** là nền tảng bắt buộc; tái dùng gần nguyên.
4. **Keyframe đa dạng** (segment/tangent/extrapolation + bezier solve 20 vòng) là tài sản lớn, nên port.
5. **Render pipeline "descriptor → GPU compositor + texture cache"** rất đáng tái dùng; thay WebGL/WASM bằng backend native (wgpu).
6. **Audio realtime** (lookahead 2 s + latency compensation + resync) là mô hình tham chiếu tốt.
7. **Khoảng trống cần tự xây:** Transitions, hệ thống Effects phong phú hơn, Plugin API/Scripting, track lock, headless/CLI — xem `COMPARISON_REPORT.md §4–5` và `ENGINE_SPEC.md` (P5).
8. **Giới hạn phân tích:** dựa trên đọc mã nguồn tĩnh; chưa chạy runtime (Q-P0-1). Một số chi tiết Rust GPU chỉ suy ra từ tên shader/API export, chưa line-by-line.

---

## Phụ lục — Tương ứng task P4

| Task P4 | Mục trong báo cáo |
|---|---|
| `f5c20ec3` Timebase, frame rate, timecode | §1 |
| `d8c6c88a` Timeline & Clip Operations | §2 |
| `c018103d` Project State, serialization, recovery | §3 |
| `8555cb47` Media ingest, metadata, thumbnail | §4 |
| `dbc96969` Video decode, transform, compositing | §5 |
| `9f69fdaf` Audio Engine | §6 |
| `8fbff479` Keyframe & interpolation | §7 |
| `55878074` Effects & Transitions | §8 |
| `24681548` Preview & playback scheduling | §9 |
| `7242159e` Render & Export pipeline | §10 |
| `3a9d0ed7` Undo/Redo & command history | §11 |
| `c205f905` Plugin API, scripting, automation | §12 |
| `27ea11d3` Pseudocode & sơ đồ | §13 |
| `2093b5d4` Bộ test case | §14 |
| `1e98b933` Hoàn thiện báo cáo | Toàn bộ tài liệu |
