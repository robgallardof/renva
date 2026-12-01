# Renva — Product Direction

**Objective:** A free, local-first universal file converter, lossless HD image studio, and visual PDF toolkit built on a single pure-Rust core compiled to both **Tauri v2 Desktop** and **WebAssembly (Web & Mobile PWA)** — with zero cloud uploads, zero accounts, and honest technical limits.

## Implemented Capabilities

- **Universal Multi-Format Converter (`core-domain` + `core-convert` + `media-convert.ts`)**:
  - Content & magic-byte detection (including OOXML/ODF/EPUB ZIP container inspection and mismatched-extension warnings), SHA-256 hashing, and batch `any → any` conversion across 40+ extensions.
  - Supports Images (`PNG`, `JPG`, `WebP`, `SVG`, `GIF`, `BMP`, `ICO`, `TIFF`, `TGA`, `QOI`, `PNM/PPM`, `DDS`, `HDR`), Documents & Ebooks (`PDF`, `DOCX`, `PPTX`, `ODT`, `EPUB`, `RTF`, `MD`, `HTML`, `TXT`), Spreadsheets (`XLSX`, `ODS`), Data & Config (`JSON`, `YAML`, `TOML`, `XML`, `CSV`, `TSV`, `INI`, `ENV`, `NDJSON`), Archives (`ZIP`, `TAR`, `TAR.GZ`, `GZ`), and local browser Audio/Video decoding (`MP3`, `WAV`, `OGG`, `FLAC`, `M4A`, `MP4`, `WebM`, `MOV` → `WAV`/`AIFF`/`RAW` and video keyframes).
- **Lossless HD Image Studio (`core-image`)**:
  - Mathematically lossless optimal PNG (`Best` deflate + `Adaptive` filtering + automatic `L8`/`La8`/`Rgb8`/`Rgba8` packing) and lossless WebP, plus JPEG target max-KB solver and custom background fill for transparent images.
  - Lanczos3 resize & `0.5x–4x (4K)` HD upscale with crisp post-upscale edge recovery, interactive **Visual Crop** overlay (`1:1`, `16:9`, `4:3`, `9:16`, or free drag), one-click **Auto Enhance HD** (1%–99% auto-levels + vibrance + unsharp mask), edge-preserving bilateral denoise, sharpen, brightness/contrast/saturation, SVG rasterization (`resvg`), interactive before/after comparison slider, opt-in local OCR (`tesseract.js`, dynamically loaded only on demand), EXIF stripping, and 7-asset Favicon Pack ZIP export.
- **PDF Toolkit & Visual Editor (`core-pdf` + local `pdfjs-dist` worker)**:
  - Merge PDFs, thumbnail-based visual page organizer (reorder, rotate, drop), interactive mouse/touch Visual PDF Editor (Draw/Sign, Text, Highlight, Redact, Diagonal Watermark, Page Numbers, Undo), **AES-128 PDF password encrypt & decrypt**, `PDF → PNG/JPG/WebP` rendering, `Images → PDF`, PDF image/stream compression, metadata editing/stripping, text/Markdown extraction, opt-in local OCR for scanned PDFs, and `PDF → Word (.docx)` with explicit scanned-PDF warnings.
- **Desktop Installer, Offline PWA & Batch Pipelines**:
  - Bilingual Windows NSIS `.exe` / `.msi` installer (`Renva_x.y.z_x64-setup.exe`, custom header/sidebar artwork, English/Spanish selector, clean post-uninstall hook), user-initiated GitHub Releases updater, and CI release (`release.yml`) + GitHub Pages PWA (`pages.yml`) workflows.
  - Offline Service Worker (`public/sw.js`) caching the app shell and compiled `.wasm` bundle, reusable multi-step pipelines persisted in `localStorage`, ES/EN UI, Dark/Light themes, and zero-overflow responsive navigation down to `320px`.

## Remaining Roadmap

| Phase | Pending Deliverables | Notes |
| --- | --- | --- |
| **Image & Media Polish** | Pure-Rust AVIF encoding and optional full video transcoding (`ffmpeg.wasm` / native FFmpeg opt-in). | Not yet implemented; never claimed in UI. |
| **Native Mobile Packaging** | Tauri v2 Android (`tauri android init` / APK) & iOS packaging (requires Android SDK/NDK / macOS Xcode). | Mobile Web PWA + offline Service Worker are already implemented and verified. |
