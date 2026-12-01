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
| **Accessible Modals** | `@radix-ui/react-dialog` for Preferences and dialogs |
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

## 4. Branded Windows Installer (NSIS + Tauri v2)

Standardize every R-Suite Windows installer under `src-tauri/`:

1. `src-tauri/installer/installer.nsi` — Custom dark NSIS Modern UI 2 template with app-specific `MUI_BGCOLOR` and `MUI_TEXTCOLOR`.
2. `src-tauri/installer-hooks.nsh` — Lifecycle hooks (`NSIS_HOOK_PREINSTALL`, `NSIS_HOOK_POSTINSTALL`, etc.).
3. `src-tauri/installer/header.bmp` (`150×57` 24bpp BMP) and `sidebar.bmp` (`164×314` 24bpp BMP) rendered in the app's brand palette.
4. `src-tauri/icons/` — Full icon set (`32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.ico`, `icon.icns`, Windows Store logos, Android/iOS).
5. `src-tauri/tauri.conf.json` — `"languages": ["English", "Spanish"]`, `"displayLanguageSelector": true`, `"template": "installer/installer.nsi"`.
6. Root `Launch-<App>.cmd` — Quick local launcher for developers/portable builds.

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
