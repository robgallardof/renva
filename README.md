# Renva

**Local-first universal file converter (40+ formats), lossless HD image studio, and visual PDF editor.**  
Powered by a single pure-Rust core compiled to **Tauri v2 (Desktop)** and **WebAssembly Web Workers (Web & Mobile PWA)**.

> Your files never leave your device. No accounts, no watermarks, no daily quotas.

## Current Capabilities

- **Universal Converter (`40+` extensions)** — drop any file(s) to inspect magic bytes/containers (detecting mismatched extensions & computing SHA-256) and convert directly across:
  - **Images & Vectors:** `PNG`, `JPG`, `WebP`, `SVG` (`resvg`), `GIF`, `BMP`, `ICO`, `TIFF`, `TGA`, `QOI`, `PNM/PPM`, `DDS`, `HDR` → raster targets, `PDF`, `SVG` wrapper, `HTML`, `Base64`, `ZIP`, `GZ`
  - **Documents, PDF & Ebooks:** `PDF`, `DOCX`, `PPTX`, `ODT`, `EPUB`, `RTF`, `Markdown`, `HTML`, `TXT` → `PDF`, `DOCX`, `HTML`, `MD`, `TXT`, `RTF`, and `PDF → PNG/JPG/WebP`
  - **Spreadsheets:** `XLSX`, `ODS` ↔ `CSV`, `TSV`, `JSON`, `YAML`, `XML`, `XLSX`, `HTML`, `MD`, `PDF`, `TXT`
  - **Data & Config:** `JSON`, `YAML`, `TOML`, `XML`, `CSV`, `TSV`, `INI`, `.ENV`, `NDJSON (.jsonl)` ↔ any structured format, `XLSX`, `HTML`, `MD`, `PDF`
  - **Archives:** `ZIP` ↔ `TAR` ↔ `TAR.GZ (.tgz)` ↔ `GZ` (safe Zip-Slip-protected extraction)
  - **Local Audio & Video:** decode `MP3`, `WAV`, `OGG`, `FLAC`, `M4A`, `MP4`, `WebM`, `MOV` locally via browser Web Audio/Video to `WAV` (16-bit PCM), `AIFF`, `RAW PCM`, or video keyframe (`PNG`/`JPG`/`WebP`)
- **Lossless HD Image Studio** — mathematically lossless optimal PNG (`Best` + `Adaptive` + automatic `L8`/`La8`/`Rgb8`/`Rgba8` packing) & lossless WebP, target max-KB JPEG solver, `0.5x–4x (4K)` Lanczos3 upscale with post-upscale edge recovery, **Auto Enhance HD** (1%–99% auto-levels + vibrance + crisp unsharp mask), edge-preserving denoise, sharpen, brightness/contrast/saturation, interactive **Visual Crop** (`1:1`, `16:9`, `4:3`, `9:16`, or free drag), custom JPG background fill, interactive before/after comparison slider, opt-in local OCR (`ES/EN`), automatic EXIF stripping, and 7-file **Favicon Pack** generator (`.ico` + PNGs + `site.webmanifest`).
- **PDF Toolkit & Visual Editor** — merge multiple PDFs, visual page thumbnail organizer (reorder, rotate, drop pages), interactive canvas+SVG visual PDF editor (Draw/Sign with mouse & touch, Text, Highlight, Redact, Diagonal Watermark, Page Numbers, Undo), **AES-128 PDF password protection & unlocking**, local `pdfjs-dist` worker rendering (`PDF → PNG/JPG/WebP`), `Images → PDF`, PDF image/stream compression, metadata editor/stripper, text/Markdown extraction, opt-in local OCR for scanned PDFs, and `PDF → Word (.docx)` with honest scanned-PDF warnings.
- **Desktop Installer & Offline Web/Mobile PWA** — ships both as a bilingual Windows NSIS `.exe` / `.msi` installer (`Renva_x.y.z_x64-setup.exe`, with custom installer branding, clean uninstall hook, SHA-256 checksums, and user-initiated GitHub Releases update checker) and as an offline-first Web/Mobile PWA via GitHub Pages (Service Worker caching the app shell and `.wasm` bundle), plus reusable `localStorage` batch pipelines.
- **Bilingual & Responsive** — Spanish and English UI, Dark and Light themes, desktop sidebar + mobile 6-tab bottom navigation (`320px+`).

## Architecture

- `crates/core-domain` — magic-byte & OOXML/ODF/EPUB container detection, SHA-256, supported target matrix
- `crates/core-image` — pure-Rust image decoding/encoding (10 targets + SVG `resvg`), optimal lossless PNG, Lanczos3 upscale, Auto Enhance HD, bilateral denoise, favicon pack
- `crates/core-pdf` — pure-Rust PDF inspection, merge, true page reorder/rotate, image-to-PDF, compression, text extraction, PDF → DOCX, text → PDF, visual annotations/watermark/page numbers
- `crates/core-archive` — pure-Rust `ZIP`, `TAR`, `TAR.GZ`, `GZIP` with Zip Slip & size-limit protection
- `crates/core-docs` — pure-Rust `JSON`/`YAML`/`TOML`/`XML`/`CSV`/`TSV`/`INI`/`ENV`/`NDJSON`, Markdown, HTML, RTF, and OOXML/ODF/EPUB (`DOCX`, `XLSX`, `PPTX`, `ODT`, `ODS`, `EPUB`) readers/writers
- `crates/core-convert` — pure-Rust universal `convert_file` application orchestrator across all format families
- `crates/wasm-bridge` — `wasm-bindgen` exports executed inside a dedicated Web Worker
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
cargo check -p renva
pnpm test
pnpm run build
pnpm run test:e2e
```

## License

MIT © Roberto Gallardo
