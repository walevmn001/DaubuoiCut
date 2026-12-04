# DEPENDENCIES_AND_LICENSES.md — Kiểm kê dependency & giấy phép (P0)

Ngày: 2026-12-04 · Phạm vi: dependency trực tiếp của hai repo (từ manifest, chưa cài `node_modules`).
> Rà soát license đầy đủ & nghĩa vụ phân phối thương mại là **Task riêng ở P6** (`18ce5ccb`). Tài liệu này là bản kiểm kê nền (inventory), không phải kết luận pháp lý.

## 1. Giấy phép repository nguồn
| Repo | License file | Ghi chú |
|---|---|---|
| opencut-classic | MIT | "Copyright 2025-2026 OpenCut" |
| OpenCut (mới) | MIT | "Copyright 2026 OpenCut" |

→ Cả hai MIT: dùng/sao chép/tái sử dụng **có điều kiện giữ copyright + license notice**. Không có điều khoản copyleft ở cấp repo.

## 2. OpenCut Classic — dependency

### 2.1 Root (`package.json`)
| Gói | Version | License (đã biết) |
|---|---|---|
| next | ^16.1.3 | MIT |
| better-auth | ^1.4.15 | MIT |
| opencut-wasm | ^0.2.10 | (nội bộ, build từ `rust/wasm`) |
| typescript | ^6.0.2 | Apache-2.0 |
| turbo | ^2.8.20 | MIT |
| eslint / prettier | ^9 / ^3 | MIT |

### 2.2 `apps/web` (runtime — trọng yếu cho editor)
| Gói | Version | Vai trò | License (đã biết) |
|---|---|---|---|
| react / react-dom | ^19 | UI | MIT |
| next | 16.1.3 | framework | MIT |
| zustand | ^5.0.2 | state store | MIT |
| drizzle-orm / drizzle-kit | ^0.44 / ^0.31 | ORM + migration | Apache-2.0 |
| better-auth | ^1.2.7 | auth | MIT |
| **mediabunny** | ^1.29.1 | media decode/encode (WebCodecs) | **cần xác minh** (P6) |
| **wavesurfer.js** | ^7.9.8 | waveform/audio UI | BSD-3-Clause |
| **soundtouchjs** | ^0.3.0 | time-stretch/retime audio | **cần xác minh — RỦI RO** (họ SoundTouch thường LGPL-2.1) |
| @huggingface/transformers | ^3.8.1 | ML (transcription?) | Apache-2.0 |
| pg / postgres | ^8 / ^3 | Postgres client | MIT |
| @upstash/redis, ratelimit | ^1.35 / ^2.0 | rate limit | MIT |
| motion | ^12.18.1 | animation | MIT |
| radix-ui / nhiều @radix-ui/react-* | ^1.4 / … | UI primitives | MIT |
| lucide-react | ^0.562 | icons | ISC |
| cmdk | ^1.0 | command palette | MIT |
| sonner | ^1.7 | toast | MIT |
| zod | 4.3.6 | validation | MIT |
| react-window, react-resizable-panels, @hello-pangea/dnd, embla-carousel-react | — | UI virtualize/DnD/carousel | MIT |
| culori | ^4.0.2 | color | MIT |
| eventemitter3 | ^5.0.1 | event bus | MIT |
| nanoid | ^5.1.5 | id | MIT |
| botid | ^1.5.11 | bot protection (CF) | cần xác minh |
| feed, unified/rehype-* , react-markdown | — | blog/markdown | MIT |
| @opennextjs/cloudflare, wrangler | ^1.18 / ^4.77 | deploy CF | MIT |
| sharp, @napi-rs/canvas, cross-env, dotenv (dev) | — | tooling | Apache-2.0 / MIT |

### 2.3 `apps/desktop` + `rust/*` (Rust)
| Crate | Version | Vai trò | License (đã biết) |
|---|---|---|---|
| gpui | 0.2.2 | desktop UI | Apache-2.0 |
| wgpu | 29.0.1 | GPU abstraction | MIT / Apache-2.0 |
| bytemuck | 1.25 | POD casting | MIT / Apache-2.0 |
| thiserror | 2.0.18 | error types | MIT / Apache-2.0 |
| serde | 1.x | serialization | MIT / Apache-2.0 |
| num-traits | 0.2.19 | numeric | MIT / Apache-2.0 |
| wasm-bindgen / web-sys | 0.2.x | WASM bindings | MIT / Apache-2.0 |
| tsify-next | 0.5 | TS type gen | MIT |
| quote / syn | 1.x / 2.x | proc-macro (crate `bridge`) | MIT / Apache-2.0 |

## 3. OpenCut mới — dependency

### 3.1 `apps/web`
| Gói | License (đã biết) |
|---|---|
| react / react-dom ^19.2 | MIT |
| @tanstack/react-router, react-start, router-plugin, ssr-query | MIT |
| vite ^8, vitest ^4, @vitejs/plugin-react | MIT |
| tailwindcss ^4.1, @tailwindcss/vite, @tailwindcss/typography | MIT |
| radix-ui ^1.4, @base-ui/react ^1.4 | MIT |
| lucide-react, cmdk, sonner, vaul, embla-carousel-react, react-resizable-panels, react-day-picker | MIT |
| recharts 3.8 | MIT |
| react-hook-form, @hookform/resolvers | MIT |
| zod ^4.4 | MIT |
| class-variance-authority, clsx, tailwind-merge, shadcn, tw-animate-css | MIT |
| date-fns ^4.1 | MIT |
| input-otp, next-themes | MIT |
| @fontsource-variable/inter | OFL-1.1 |
| wrangler ^4.70, @cloudflare/vite-plugin | MIT |

### 3.2 `apps/api`
| Gói | License (đã biết) |
|---|---|
| elysia | MIT |
| wrangler, @cloudflare/workers-types | MIT |

### 3.3 Rust
| Crate | License (đã biết) |
|---|---|
| gpui 0.2.2 | Apache-2.0 |
| (workspace `crates/*` đang comment — `crates/media/setup` tồn tại) | — |

## 4. Rủi ro phân phối thương mại (sơ bộ)
| Mức | Hạng mục | Ghi chú |
|---|---|---|
| Cao | `soundtouchjs` / SoundTouch | Có khả năng LGPL — cần xác minh + xem xét thay thế nếu tĩnh-liên kết. |
| Trung bình | `mediabunny` | Cần xác minh license thực tế (MPL?) và điều kiện dùng thương mại. |
| Thấp | Phần lớn còn lại | MIT / Apache-2.0 / BSD / ISC — thân thiện thương mại, chỉ cần giữ notice. |
| Ghi chú | `@fontsource-variable/inter` | OFL-1.1 (font) — được phép nhúng. |

## 5. Việc cần làm ở P6 (LICENSE_COMPLIANCE)
- Xác minh license thực tế của: `mediabunny`, `soundtouchjs`, `botid`, `@huggingface/transformers`, và toàn bộ cây gián tiếp.
- Lập danh sách NOTICE cần đính kèm khi phân phối.
- Quyết định thay thế/thuê bao cho hạng mục rủi ro.
