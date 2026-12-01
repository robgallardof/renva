# Renva Workspace Guide (English)

Renva runs 100% locally on your device — either as a native **Tauri v2 Desktop** app or as an **offline Web/Mobile PWA** powered by Rust WebAssembly in a Web Worker. No file is ever uploaded to a server.

## 1. Universal Converter (40+ extensions)

Drop one or many files into the **Converter** tab. Renva inspects actual magic bytes and ZIP container entries (distinguishing `DOCX`, `XLSX`, `PPTX`, `ODT`, `ODS`, and `EPUB` even if renamed), alerts you if the extension does not match the bytes, displays the `SHA-256` hash, and populates the target dropdown with every valid output extension:

- **Images & Vectors:** `PNG`, `JPG`, `WebP`, `SVG`, `GIF`, `BMP`, `ICO`, `TIFF`, `TGA`, `QOI`, `PNM/PPM`, `DDS`, `HDR` → raster formats, `PDF`, standalone `SVG`, `HTML`, `Base64`, `ZIP`, `GZ`.
- **Documents, PDF & Ebooks:** `PDF`, `DOCX`, `PPTX`, `ODT`, `EPUB`, `RTF`, `Markdown`, `HTML`, `TXT` → `PDF`, `DOCX`, `HTML`, `MD`, `TXT`, `RTF`, plus `PDF → PNG/JPG/WebP`.
- **Spreadsheets:** `XLSX`, `ODS` ↔ `CSV`, `TSV`, `JSON`, `YAML`, `XML`, `XLSX`, `HTML`, `MD`, `PDF`, `TXT`.
- **Data & Config:** `JSON`, `YAML`, `TOML`, `XML`, `CSV`, `TSV`, `INI`, `.ENV`, `NDJSON (.jsonl)` ↔ any structured format, `XLSX`, `HTML`, `MD`, `PDF`.
- **Archives:** `ZIP` ↔ `TAR` ↔ `TAR.GZ (.tgz)` ↔ `GZ` (safe extraction with Zip Slip and size-limit protection).
- **Audio & Video (local browser decoder):** `MP3`, `WAV`, `OGG`, `FLAC`, `M4A`, `MP4`, `WebM`, `MOV` → `WAV` (16-bit PCM), `AIFF`, `RAW PCM`, and video keyframes (`PNG`/`JPG`/`WebP`).

## 2. Lossless HD Image Studio

- **Quick HD Presets:** `Lossless HD PNG`, `Upscale 2x HD + Enhance`, `Auto Enhance HD`, `Full HD (1920px)`, and `Fast WebP`.
- **Lossless Compression:** PNG uses `Best` deflate + `Adaptive` filtering + automatic optimal color packing (`L8`/`La8`/`Rgb8`/`Rgba8`) to shrink file size without losing a single pixel. WebP encodes losslessly in pure Rust.
- **Target Max Size (KB):** For JPEG output, enter a max KB target and Renva binary-searches the highest quality that fits within your size budget.
- **Resize, Upscale & Visual Crop:** Scale `0.5x` up to `4x (4K)` using `Lanczos3` with crisp edge recovery, set exact dimensions, or open **Visual crop** (`1:1`, `16:9`, `4:3`, `9:16`, or free drag).
- **Enhance & Tone:** One-click **Auto Enhance HD** (1%–99% auto-levels + vibrance + unsharp mask), edge-preserving **Denoise**, **Sharpen**, **Brightness**, **Contrast**, **Saturation**, and custom background fill when flattening transparency to JPEG.
- **Before/After Slider & Favicon Pack:** Inspect every converted image interactively and generate a 7-asset Favicon Pack (`.ico`, PNGs `16–512px`, `site.webmanifest`) in one click.

## 3. PDF Toolkit & Visual Editor

- **Merge & Organize:** Combine multiple PDFs or load visual thumbnails to reorder, rotate (`90°`), or omit pages before exporting.
- **Visual Editor:** Draw or sign freehand (mouse & touch), place text annotations, highlight, redact permanently with solid black rectangles, stamp diagonal watermarks, and add page numbers — with undo support.
- **PDF ↔ Images & Word:** Render PDF pages to `PNG`/`JPG`/`WebP` via the bundled local `pdfjs-dist` worker, assemble multi-page PDFs from images, compress embedded images/streams, edit or strip PDF metadata, extract text/Markdown, or export to `.docx` (with honest warnings for scanned documents).
- **AES-128 Password Security:** Protect any PDF with a password (PDF 1.6 AES-128-CBC) or unlock an encrypted PDF locally.
- **Opt-in Local OCR (ES/EN):** Click **Local OCR (ES/EN)** on images or scanned PDFs to dynamically load `tesseract.js` locally only when needed.

## 4. Pipelines, Themes & Updates

- **Pipelines:** Chain multi-step batch transformations and save reusable presets in `localStorage`.
- **Bilingual & Responsive:** Switch between **EN / ES** and **Dark / Light** themes from the top bar; mobile viewports (`320px+`) use a dedicated 6-tab bottom bar.
- **Updates:** Renva never phones home automatically. Click **Check updates** in the sidebar footer anytime to compare your installed version against GitHub Releases.
