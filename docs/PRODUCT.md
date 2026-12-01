# Renva — Product Direction

**Objective:** A free, local-first universal file converter, lossless HD image studio, and visual PDF toolkit built on a single pure-Rust core compiled to both **Tauri v2 Desktop** and **WebAssembly (Web & Mobile PWA)** — with zero cloud uploads, zero accounts, and honest technical limits.

## Implemented Capabilities

- **Universal Multi-Format Converter (`core-domain` + `core-convert` + `media-convert.ts`)**:
  - Content & magic-byte detection (including OOXML/ODF/EPUB ZIP container inspection and mismatched-extension warnings), SHA-256 hashing, and batch `any → any` conversion across 40+ extensions.
  - Supports Images (`PNG`, `JPG`, `WebP`, `SVG`, `GIF`, `BMP`, `ICO`, `TIFF`, `TGA`, `QOI`, `PNM/PPM`, `DDS`, `HDR`), Documents & Ebooks (`PDF`, `DOCX`, `PPTX`, `ODT`, `EPUB`, `RTF`, `MD`, `HTML`, `TXT`), Spreadsheets (`XLSX`, `ODS`), Data & Config (`JSON`, `YAML`, `TOML`, `XML`, `CSV`, `TSV`, `INI`, `ENV`, `NDJSON`), Archives (`ZIP`, `TAR`, `TAR.GZ`, `GZ`), and local browser Audio/Video decoding (`MP3`, `WAV`, `OGG`, `FLAC`, `M4A`, `MP4`, `WebM`, `MOV` → `WAV`/`AIFF`/`RAW` and video keyframes).
- **Lossless HD Image Studio (`core-image`)**:
  - Mathematically lossless optimal PNG (`Best` deflate + `Adaptive` filtering + automatic `L8`/`La8`/`Rgb8`/`Rgba8` packing) and lossless WebP, plus JPEG target max-KB solver and custom background fill for transparent images.
  - Lanczos3 resize & `0.5x–4x (4K)` HD upscale with crisp post-upscale edge recovery, one-click **Auto Enhance HD** (1%–99% auto-levels + vibrance + unsharp mask), edge-preserving bilateral denoise, sharpen, brightness/contrast/saturation, SVG rasterization (`resvg`), interactive before/after comparison slider, EXIF stripping, and 7-asset Favicon Pack ZIP export.
- **PDF Toolkit & Visual Editor (`core-pdf` + local `pdfjs-dist` worker)**:
  - Merge PDFs, thumbnail-based visual page organizer (reorder, rotate, drop), interactive mouse/touch Visual PDF Editor (Draw/Sign, Text, Highlight, Redact, Diagonal Watermark, Page Numbers, Undo), `PDF → PNG/JPG/WebP` rendering, `Images → PDF`, PDF image/stream compression, metadata editing/stripping, text/Markdown extraction, and `PDF → Word (.docx)` with explicit scanned-PDF warnings.
- **Offline PWA & Reusable Batch Pipelines**:
  - Offline Service Worker (`public/sw.js`) caching the app shell and compiled `.wasm` bundle, plus reusable multi-step pipelines persisted in `localStorage`.
  - Bilingual (ES/EN), Dark/Light themes, and zero-overflow responsive navigation down to `320px`.

## Remaining Roadmap

| Phase | Pending Deliverables | Notes |
| --- | --- | --- |
| **Image & PDF Polish** | Pure-Rust AVIF encoding, PDF password encrypt/decrypt, interactive visual crop box overlay. | Not yet implemented; never claimed in UI. |
| **Phase 3 (Tauri Mobile)** | Tauri v2 Android (`tauri android init` / APK) & iOS packaging. | Mobile PWA + offline Service Worker are already implemented and verified. |
| **Phase 4 (Optional On-Demand Modules)** | Local OCR (Tesseract WASM ES/EN downloaded on demand for scanned PDFs) and optional full video transcoding (`ffmpeg.wasm` / native FFmpeg opt-in). | Base bundle stays lightweight until user opts in. |
| **Phase 5 (Distribution & Releases)** | Windows NSIS/MSI installer, in-app GitHub Releases updater, SHA-256 checksums, and public Web/Mobile PWA deployment. | Reproducible CI release workflow. |
