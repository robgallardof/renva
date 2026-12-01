# Renva — Product Direction

**Objective:** A free, local-first universal file converter, compressor, and PDF toolkit built on a single pure-Rust core compiled to both **Tauri v2 Desktop** and **WebAssembly (Web & Mobile PWA)** — with zero cloud uploads, zero accounts, and honest technical limits.

## Implemented in Phase 0 / Initial Foundation

- **Smart Drop & File Inspector (`core-domain`)**: Detects real formats via magic bytes (reporting extension mismatches), computes SHA-256 hashes, and routes files to compatible tools.
- **Image Converter & Compressor (`core-image`)**: PNG, JPEG, WebP, ICO, BMP, and GIF conversion, JPEG quality control, proportional resize, rotation, grayscale, automatic EXIF metadata stripping, batch processing, and ZIP bundle export.
- **PDF Structural Toolkit (`core-pdf`)**: Inspect page counts/metadata, merge multiple PDFs, extract/split/rotate pages by range, and build multi-page PDFs from images.
- **Archive & ZIP Compressor (`core-archive`)**: Create compressed ZIP bundles (level 0–9), inspect archive entries, and safely extract files with Zip Slip and size-limit protection.
- **Data & Markdown Converter (`core-docs`)**: Deterministic JSON ↔ YAML ↔ CSV ↔ TOML conversion and GFM Markdown → HTML rendering.
- **Dual Execution Engine**: Runs natively via Tauri v2 on Desktop and via a Rust WASM Web Worker on Web and Mobile PWA (`320px+` responsive UI, ES/EN, Dark/Light).

## Planned Phases

| Phase | Deliverables | Acceptance criteria |
| --- | --- | --- |
| **Phase 1 (Complete Image & PDF)** | SVG → raster (`resvg`), AVIF support, visual before/after compression slider, crop/watermark, PDF page thumbnails & PDF → PNG/JPG/WebP rendering worker, drag-and-drop page reordering. | Real fixtures tested in native Rust, WASM Worker, and Playwright desktop + mobile. |
| **Phase 2 (Visual PDF Editor & Docs)** | Interactive PDF editor (text, highlight, freehand draw, handwritten/image signature, watermark, page numbers, true redaction), PDF compression, password protect/unlock, PDF → DOCX/Markdown/Text with honest layout warnings, Markdown/HTML → PDF/DOCX. | Validated output PDFs and `.docx` files with visible lossy-conversion reports. |
| **Phase 3 (Mobile PWA Offline, Pipelines & Tauri Mobile)** | Offline Service Worker caching WASM assets, reusable multi-step batch pipelines, Tauri v2 Android/iOS packaging. | Verified offline PWA run on narrow viewports + Android build check. |
| **Phase 4 (Optional On-Demand Modules)** | Local OCR (Tesseract WASM ES/EN downloaded on demand) and optional audio/video media tools. | Base bundle stays lightweight until user opts in. |
| **Phase 5 (Distribution & Releases)** | Modern Windows installer + auto-updater + GitHub Releases with SHA-256 + public Web/Mobile PWA deployment. | Reproducible CI release artifacts and checksums. |
