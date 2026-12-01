# R-Suite Architecture & Reusable Base Guide

**R-Suite** is the shared engineering, visual design, and packaging foundation behind our local-first Rust + Tauri v2 + Web applications (starting with **Rivest** and **Renva**). Every app in the suite starts with an **`R`**, owns an **independent flagship brand color**, runs **100% locally with zero mandatory cloud uploads**, and shares the same flagship IDE-grade UI/UX polish.

---

## 1. Brand Identity Matrix

| App | Domain | Default Theme | Accent (Dark / Light) | Installer `MUI_BGCOLOR` |
| --- | --- | --- | --- | --- |
| **Rivest** | Local API & HTTP Client | Forest Obsidian (Green) | `#6be68d` / `#16803c` | `101916` |
| **Renva** | Universal File, Image, PDF & Codec Toolkit | Glacier Cyan-Obsidian | `#38bdf8` / `#0284c7` | `0F1318` |
| **Future `R*` App** | Assign distinct domain | Distinct non-colliding palette (e.g., Amber Gold, Violet Cobalt, Coral Crimson) | Custom dark + light pair | Matching dark hex |

Every R-Suite app provides **6 curated independent themes** (`data-palette`) × **2 color modes** (`dark` / `light`), persisted via Zustand (`persist`).

---

## 2. Shared Frontend Stack & UX Pillars

All R-Suite apps standardize on the exact same battle-tested frontend libraries and shell anatomy:

| Pillar | Standard Implementation |
| --- | --- |
| **Framework & Build** | React 19 + TypeScript + Vite 6 + pnpm (`pnpm-workspace.yaml` with explicit `allowBuilds`) |
| **State & Persistence** | `zustand` (`persist` middleware) for theme, palette, cursor pack, density, font size (`12–16px`), sidebar width, and language |
| **Shadcn / Radix UI Kit** | Reusable `src/components/ui/` primitives built on `@radix-ui/react-dialog`, `@radix-ui/react-tabs`, `@radix-ui/react-switch`, `@radix-ui/react-slider`, `class-variance-authority`, and `clsx` (`Button`, `Tabs`, `SwitchRow`, `SliderField`, `FileDropzone`) — zero raw `<input type="file">` or native checkboxes |
| **Icons** | `lucide-react` |
| **Localization** | `i18next` + `react-i18next` with full **ES + EN** parity |
| **Typography** | Self-hosted `Poppins` (`400`, `500`, `600`, `700` `.woff2` in `src/assets/fonts/`) — zero Google Fonts requests |
| **Custom Cursors** | Self-hosted Oxygen `.cur` cursor packs (`public/cursors/oxy-*`) applied via CSS variables on `@media (pointer: fine) and (forced-colors: none)` with `auto` (palette-matched) and `system` options |
| **Startup Splash** | Branded zero-flash `#startup-loader` (`index.html`, `public/startup.css`, `public/startup.js`) dismissed on `<app>-ready` custom event |
| **Shell Layout** | 3-column IDE shell: `62px` `.rail` + resizable `258px` `.sidebar` (live filter + tree + status footer) + `8px` draggable `.sidebar-divider` + `main.workspace-main` (`54px` `.topbar` breadcrumb + `44px` `.tabs` sub-tool bar) |
| **Responsive Mobile** | Clean collapse at `≤ 860px` to fixed bottom tab bar with **zero horizontal overflow at `360px` width** |
| **Privacy & Telemetry** | Zero background telemetry; manual user-triggered GitHub Releases update check inside Preferences |

---

## 3. Shared Rust Core Architecture (Desktop + Web WASM)

Keep Rust dependencies pointing strictly inward:

```
crates/
├── core-domain/     # Pure types, validation, format detection, domain errors (zero UI/IO)
├── core-<feature>/  # Pure Rust feature crates (compiled to x64 native AND wasm32-unknown-unknown)
├── wasm-bridge/     # wasm-bindgen adapter for Web Worker PWA deployment
src-tauri/           # Thin Tauri v2 desktop boundary invoking the same core-* crates
```

- **Never duplicate business logic in TypeScript** when pure Rust compiles cleanly to both native Tauri and WASM.
- **Dual delivery:** Every app ships BOTH a **Windows `.exe` (NSIS) / `.msi` Desktop installer** AND an **offline-capable Web PWA** (GitHub Pages with `VITE_BASE_PATH="/<repo>/"`).
- **Subpath-safe assets:** Always reference `public/` assets with `${import.meta.env.BASE_URL}` and place `@font-face` files in `src/assets/fonts/` so Vite rewrites asset URLs automatically for both `/` and `/<repo>/`.

---

## 4. Modern Rust + Tauri v2 Windows Installer (`installer-ui/`)

Every R-Suite app ships a **2-stage modern Rust + Tauri v2 GUI installer** (matching Rivest):

1. **Stage 1 — Silent NSIS Payload (`src-tauri/`):** Tauri builds the standard per-user NSIS payload with `src-tauri/installer-hooks.nsh` (clean `dev.<app>.desktop` data removal on uninstall, preserving data on `/UPDATE`), `src-tauri/installer/installer.nsi`, and `src-tauri/icons/`.
2. **Stage 2 — Custom Rust + Tauri GUI Wrapper (`installer-ui/`):**
   - A standalone lightweight Tauri v2 + Rust binary (`installer-ui/src-tauri/src/main.rs`) that embeds the Stage-1 payload at compile time via `include_bytes!(env!("<APP>_INSTALLER_PAYLOAD"))`.
   - Presents a modern split-panel dark UI (`installer-ui/ui/`) styled in the app's flagship palette with self-hosted `Poppins`, bilingual EN/ES selector, animated progress bar, one-click **Install** (runs payload silently with `/S` + `CREATE_NO_WINDOW`), and post-install **Open App** / **Close** actions.
   - Supports `/S`, `/UPDATE`, `/NS`, and `/D=<path>` forwarding for silent/automated CI install-and-uninstall verification.
3. Root `Launch-<App>.cmd` — Quick local launcher for developers/portable builds.

---

## 5. Verification & Release Checklist for Any R-Suite App

Before tagging a release (`vX.Y.Z`):

1. `cargo test --workspace --exclude <tauri-bin>` — Rust unit + cross-crate integration tests pass.
2. `node scripts/build-wasm.mjs` — WASM worker bundle compiles cleanly.
3. `cargo check -p <tauri-bin>` — Tauri desktop binary compiles cleanly.
4. `pnpm test` — Vitest unit tests pass.
5. `pnpm run build` — TypeScript + Vite production build succeeds with bundled Poppins fonts.
6. `pnpm run test:e2e` — Playwright E2E suite verifies core user flows, theme/cursor/language toggles, Preferences modal persistence, and `360px` zero horizontal overflow.
7. `pnpm tauri build --bundles nsis` — Branded Windows `.exe` installer builds cleanly with `installer.nsi`.
8. CI/CD workflows (`.github/workflows/ci.yml`, `pages.yml`, `release.yml`) pinned to Node 24 + `pnpm/action-setup@v5` (`12.23.0`).
