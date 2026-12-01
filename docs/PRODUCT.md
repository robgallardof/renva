# Renva — Product Direction

**Objective:** A free, local-first universal file converter, lossless HD image studio, and visual PDF toolkit built on a single pure-Rust core compiled to both **Tauri v2 Desktop** and **WebAssembly (Web & Mobile PWA)** — with zero cloud uploads, zero accounts, and honest technical limits.

## Implemented Capabilities

- **Universal Multi-Format Converter (`core-domain` + `core-convert` + `media-convert.ts`)**:
  - Content & magic-byte detection (including OOXML/ODF/EPUB ZIP container inspection and mismatched-extension warnings), SHA-256 hashing, and batch `any → any` conversion across 40+ extensions.
  - Supports Images (`PNG`, `JPG`, `WebP`, `SVG`, `GIF`, `BMP`, `ICO`, `TIFF`, `TGA`, `QOI`, `PNM/PPM`, `DDS`, `HDR`), Documents & Ebooks (`PDF`, `DOCX`, `PPTX`, `ODT`, `EPUB`, `RTF`, `MD`, `HTML`, `TXT`), Spreadsheets (`XLSX`, `ODS`), Data & Config (`JSON`, `YAML`, `TOML`, `XML`, `CSV`, `TSV`, `INI`, `ENV`, `NDJSON`), Archives (`ZIP`, `TAR`, `TAR.GZ`, `GZ`, `BR`, `TAR.BR` pure-Rust Brotli super-compression), and local browser Audio/Video decoding (`MP3`, `WAV`, `OGG`, `FLAC`, `M4A`, `MP4`, `WebM`, `MOV` → `WAV`/`AIFF`/`RAW` and video keyframes).
- **Lossless HD Image Studio, Palette Super-Compression & Real EXIF (`core-image`)**:
  - Mathematically lossless optimal PNG (`Best` deflate + `Adaptive` filtering + automatic `L8`/`La8`/`Rgb8`/`Rgba8` packing), **TinyPNG-style 8-bit indexed palette PNG super-compression** (`color_quant` + `png`), lossless WebP, JPEG target max-KB solver, and custom background fill for transparent images.
  - Real **EXIF / Camera / Lens / GPS / PNG-chunk Metadata Inspector** (`kamadak-exif`), Lanczos3 resize & `0.5x–4x (4K)` HD upscale with crisp post-upscale edge recovery, interactive **Visual Crop** overlay (`1:1`, `16:9`, `4:3`, `9:16`, or free drag), one-click **Auto Enhance HD**, edge-preserving bilateral denoise, sharpen, brightness/contrast/saturation, SVG rasterization (`resvg`), interactive before/after comparison slider, opt-in local OCR (`tesseract.js`), EXIF stripping, and 7-asset Favicon Pack ZIP export.
- **PDF Toolkit & Visual Editor (`core-pdf` + local `pdfjs-dist` worker)**:
  - Merge PDFs, thumbnail-based visual page organizer, interactive mouse/touch Visual PDF Editor (Draw/Sign, Text, Highlight, Redact, Diagonal Watermark, Page Numbers, Undo), **AES-128 PDF password encrypt & decrypt**, **Split all pages (ZIP)**, **Extract embedded images**, **Repair/clean PDFs**, `PDF → PNG/JPG/WebP` rendering, `Images → PDF`, PDF image/stream compression, metadata editing/stripping, text/Markdown extraction, opt-in local OCR, and `PDF → Word (.docx)`.
- **Pure-Rust Encoders, Unicode, JWT & Multi-Hash Studio (`core-codec`)**:
  - Bidirectional Base64, Base64URL, Base32, Base58, Hex, Binary, URL percent-encoding, Unicode escape (`\uXXXX` / `\u{...}`), HTML entities, ROT13, Morse, Unicode Code-Point Inspector (`U+XXXX`, UTF-8/UTF-16 byte breakdowns), offline JWT header/payload decoder, and simultaneous CRC32 + MD5 + SHA-256 + SHA-384 + SHA-512 multi-hasher.
- **R-Suite IDE Shell, Branded Desktop Installer & Offline PWA**:
  - 3-column IDE workspace (`62px` Icon Rail + resizable filterable `258px` Sidebar + Breadcrumb Topbar + Sub-Tool Tab Bar), self-hosted `Poppins` font, **6 independent palettes** (`Glacier`, `Cobalt`, `Aurora`, `Crimson`, `Amber`, `Graphite`) × Dark/Light, **6 Oxygen custom cursor packs**, Radix Dialog Preferences with Zustand persistence, and zero-flash branded startup splash (documented in [R-SUITE-BASE.md](R-SUITE-BASE.md)).
  - Bilingual Windows NSIS `.exe` / `.msi` installer with custom dark `installer.nsi` (`MUI_BGCOLOR "0F1318"`), custom header/sidebar artwork, English/Spanish selector, clean post-uninstall hook, user-initiated GitHub Releases updater, offline Service Worker (`public/sw.js`), reusable batch pipelines, ES/EN UI, and zero-overflow responsive mobile layout down to `320px`.

## Remaining Roadmap

| Phase | Pending Deliverables | Notes |
| --- | --- | --- |
| **Image & Media Polish** | Pure-Rust AVIF encoding and optional full video transcoding (`ffmpeg.wasm` / native FFmpeg opt-in). | Not yet implemented; never claimed in UI. |
| **Native Mobile Packaging** | Tauri v2 Android (`tauri android init` / APK) & iOS packaging (requires Android SDK/NDK / macOS Xcode). | Mobile Web PWA + offline Service Worker are already implemented and verified. |
