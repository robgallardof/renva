# Renva

**Local-first universal file converter, compressor, and PDF toolkit.**  
Powered by a single Rust core compiled to **Tauri v2 (Desktop)** and **WebAssembly Web Workers (Web & Mobile PWA)**.

> Your files never leave your device. No accounts, no watermarks, no daily quotas.

## Current Capabilities

- **Smart Drop & Magic-Byte Detection** — detects real file types (catching mismatched extensions), computes SHA-256 hashes, and routes files to the right tool.
- **Images** — convert PNG, JPEG, WebP, ICO, BMP, GIF; resize, rotate, grayscale, strip EXIF metadata automatically, batch convert, and export as ZIP.
- **PDF** — inspect metadata/page count, merge multiple PDFs, split/extract/rotate pages, and build multi-page PDFs from images.
- **Archives** — create compressed ZIP bundles (level 0–9), inspect entries, and extract with Zip Slip protection.
- **Data & Docs** — convert JSON ↔ YAML ↔ CSV ↔ TOML and render Markdown → HTML.
- **Bilingual & Responsive** — Spanish and English UI, Dark and Light themes, desktop sidebar + mobile bottom navigation (`320px+`).

## Architecture

- `crates/core-domain` — magic-byte detection, SHA-256, tool routing contracts
- `crates/core-image` — pure-Rust image decoding, transforms, and encoding
- `crates/core-pdf` — pure-Rust PDF inspection, merging, page extraction/rotation, and image-to-PDF
- `crates/core-archive` — pure-Rust ZIP creation, inspection, and Zip-Slip-safe extraction
- `crates/core-docs` — pure-Rust JSON/YAML/CSV/TOML and Markdown-to-HTML
- `crates/wasm-bridge` — `wasm-bindgen` exports run inside a dedicated Web Worker
- `src-tauri` — thin Tauri v2 native desktop adapter

## Development

```bash
pnpm install
pnpm run wasm:build
pnpm run dev
```

### Verification

```bash
cargo test --workspace --exclude renva
pnpm run wasm:build
pnpm test
pnpm run build
pnpm run test:e2e
```

## License

MIT © Roberto Gallardo
