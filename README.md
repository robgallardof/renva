<a id="top"></a>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/hero-dark.svg" /><img src="assets/readme/hero-light.svg" alt="Renva — Local-first universal file converter, lossless HD image studio, and visual PDF editor." width="100%" /></picture></p>

<p align="center"><strong>Convert 40+ formats, enhance &amp; compress images losslessly, and edit PDFs — 100% on your device.</strong></p>

<p align="center"><a href="#preview"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/btn-preview-dark.svg" /><img src="assets/readme/btn-preview-light.svg" alt="Workspace preview" height="34" /></picture></a>&nbsp;
<a href="https://robgallardof.github.io/renva/"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/btn-web-dark.svg" /><img src="assets/readme/btn-web-light.svg" alt="Open Web PWA" height="34" /></picture></a>&nbsp;
<a href="#installers"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/btn-installers-dark.svg" /><img src="assets/readme/btn-installers-light.svg" alt="Windows .exe" height="34" /></picture></a>&nbsp;
<a href="#start"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/btn-start-dark.svg" /><img src="assets/readme/btn-start-light.svg" alt="Run locally" height="34" /></picture></a>&nbsp;
<a href="#verify"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/btn-verify-dark.svg" /><img src="assets/readme/btn-verify-light.svg" alt="Verify changes" height="34" /></picture></a></p>

<a id="preview"></a>

## <img src="assets/readme/icons/layers.svg" width="24" height="24" alt="" /> Workspace preview

<p align="center"><img src="public/renva.svg" width="112" alt="Renva logo"></p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/capabilities-dark.svg" /><img src="assets/readme/capabilities-light.svg" alt="Universal Converter (40+ extensions) · Lossless HD Studio · Visual PDF & AES-128 Security · Desktop + Offline Mobile PWA" width="100%" /></picture></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/desktop-dark.png">
  <img src="docs/screenshots/desktop-light.png" alt="Renva universal multi-format converter workspace">
</picture>

<p align="center"><img src="docs/screenshots/image-studio-dark.png" width="900" alt="Renva Lossless HD Image Studio with 2x Upscale, Auto Enhance HD, and interactive before/after comparison slider"></p>

<p align="center"><img src="docs/screenshots/mobile-dark.png" width="320" alt="Compact mobile PWA layout with bottom navigation and zero horizontal overflow"></p>

<p align="center"><img src="assets/readme/wave.svg" alt="" width="100%" /></p>

<a id="start"></a>

## <img src="assets/readme/icons/rocket.svg" width="24" height="24" alt="" /> Run locally

Use Node.js 24, pnpm 12, stable Rust (`wasm32-unknown-unknown` target + `wasm-bindgen-cli 0.2.130`), and the Tauri v2 desktop prerequisites for your platform.

```sh
pnpm install
pnpm run wasm:build
pnpm run dev
```

To run the native Desktop shell:

```sh
pnpm run tauri dev
```

On Windows, `Launch-Renva.cmd` opens the local release binary. Create it with `pnpm run tauri build --no-bundle` (or build the full installer with `pnpm run tauri build --bundles nsis`).

<p align="center"><img src="assets/readme/wave.svg" alt="" width="100%" /></p>

<a id="verify"></a>

## <img src="assets/readme/icons/terminal.svg" width="24" height="24" alt="" /> Verify changes

```sh
cargo test --workspace --exclude renva
pnpm run wasm:build
cargo check -p renva
pnpm test
pnpm run build
pnpm exec playwright install chromium
pnpm run test:e2e
```

<p align="center"><img src="assets/readme/wave.svg" alt="" width="100%" /></p>

<a id="scope"></a>

## <img src="assets/readme/icons/shield.svg" width="24" height="24" alt="" /> Use the workspace

1. **Universal Converter (40+ formats) & Brotli:** Drop one or multiple files of any type — Renva detects actual magic bytes and OOXML/ODF/EPUB containers (flagging spoofed extensions), computes `SHA-256`, and converts across Images, PDF, Office (`DOCX`/`XLSX`/`PPTX`/`ODT`/`ODS`/`EPUB`/`RTF`), Data (`JSON`/`YAML`/`TOML`/`XML`/`CSV`/`TSV`/`INI`/`.ENV`/`NDJSON`), Archives (`ZIP`/`TAR`/`TAR.GZ`/`GZ` + pure-Rust **Brotli `.br` / `.tar.br`** super-compression), and local Audio/Video decoding (`MP3`/`WAV`/`OGG`/`FLAC`/`M4A`/`MP4`/`WebM`/`MOV`).
2. **Lossless HD Image Studio, Super-Compression & Real EXIF Inspector:** Optimize PNG losslessly (`Best` + `Adaptive` + automatic channel packing) OR run **TinyPNG-style 8-bit indexed palette PNG super-compression** (`color_quant`), encode lossless WebP, target a max KB size for JPEG, upscale `2x–4x (4K)` with `Lanczos3`, run **Auto Enhance HD**, denoise, crop visually, inspect **real EXIF / Camera / GPS / PNG chunks** (`kamadak-exif`), strip EXIF automatically, compare before/after with an interactive slider, or generate a 7-file **Favicon Pack (ZIP)**.
3. **Visual PDF Editor, iLovePDF Parity & AES-128 Security:** Merge PDFs, organize visual page thumbnails, draw/sign/highlight/redact/watermark/paginate on canvas, convert `PDF ↔ Images` or `PDF → Word (.docx)`, **Split every page into a ZIP**, **Extract embedded images**, **Repair/clean PDFs**, compress streams, edit/strip metadata, protect/unlock PDFs with **AES-128** passwords, and run opt-in **Local OCR (ES/EN)**.
4. **Encoders, Unicode, JWT & Multi-Hash Studio (`core-codec`):** Encode & decode **Base64**, **Base64URL**, **Base32**, **Base58**, **Hex**, **Binary**, **URL percent**, **Unicode `\uXXXX` / `\u{...}`** + full **Unicode Code-Point Inspector** (`U+XXXX`, UTF-8/UTF-16 bytes), **HTML Entities**, **ROT13**, **Morse**, inspect **JWT tokens offline**, and compute **CRC32 / MD5 / SHA-256 / SHA-384 / SHA-512** hashes simultaneously — 100% pure Rust.
5. **IDE-Grade UX, Themes, Cursors & Offline PWA:** 3-column IDE shell (Icon Rail + resizable filterable Sidebar + Breadcrumb Topbar + Sub-Tool Tabs), self-hosted **Poppins** typography, **6 independent color palettes** (`Glacier`, `Cobalt`, `Aurora`, `Crimson`, `Amber`, `Graphite`) × Dark/Light modes, **6 Oxygen custom cursor packs**, batch pipelines, and an offline-first PWA powered by the same Rust engine compiled to WebAssembly.

Read the complete workspace guide in [English](docs/WORKSPACE.md) or [Español](docs/WORKSPACE.es.md), or see the reusable [R-Suite Architecture Base](docs/R-SUITE-BASE.md).

<p align="center"><img src="assets/readme/wave.svg" alt="" width="100%" /></p>

<a id="installers"></a>

## <img src="assets/readme/icons/box.svg" width="24" height="24" alt="" /> Desktop builds &amp; Web PWA

- **Windows x64 Modern Rust + Tauri Installer (`.exe`):** Download a versioned bilingual installer from [GitHub Releases](https://github.com/robgallardof/renva/releases/latest). Every release includes `SHA256SUMS.txt`. Built with Rust + Tauri v2 (`installer-ui/`), it installs Renva for the current Windows user (English & Spanish), lets you launch Renva immediately on finish, and cleans up local `dev.renva.desktop` user folders on regular uninstall.
- **Web & Mobile PWA:** Open [Renva Web](https://robgallardof.github.io/renva/) in any desktop or mobile browser and install it to your home screen for 100% offline use — zero cloud uploads, zero accounts, zero quotas.

Renva is free and open source under the [MIT License](LICENSE).

<p align="center"><a href="#top"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/btn-top-dark.svg" /><img src="assets/readme/btn-top-light.svg" alt="Back to top" height="34" /></picture></a></p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/footer-dark.svg" /><img src="assets/readme/footer-light.svg" alt="Renva" width="100%" /></picture></p>
