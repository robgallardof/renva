# Guía del Espacio de Trabajo de Renva (Español)

Renva funciona 100% de forma local en tu dispositivo — ya sea como aplicación nativa de escritorio (**Tauri v2**) o como **PWA Web/Móvil sin conexión** impulsada por Rust WebAssembly en un Web Worker. Ningún archivo se sube jamás a un servidor.

## 1. Conversor Universal (+40 extensiones)

Suelta uno o varios archivos en la pestaña **Conversor**. Renva analiza los bytes mágicos reales y el contenido de contenedores ZIP (distinguiendo `DOCX`, `XLSX`, `PPTX`, `ODT`, `ODS` y `EPUB` aunque hayan sido renombrados), te avisa si la extensión no coincide con el archivo real, calcula el hash `SHA-256` y muestra solo las extensiones de destino válidas:

- **Imágenes y vectores:** `PNG`, `JPG`, `WebP`, `SVG`, `GIF`, `BMP`, `ICO`, `TIFF`, `TGA`, `QOI`, `PNM/PPM`, `DDS`, `HDR` → formatos raster, `PDF`, `SVG` embebido, `HTML`, `Base64`, `ZIP`, `GZ`.
- **Documentos, PDF y Ebooks:** `PDF`, `DOCX`, `PPTX`, `ODT`, `EPUB`, `RTF`, `Markdown`, `HTML`, `TXT` → `PDF`, `DOCX`, `HTML`, `MD`, `TXT`, `RTF`, además de `PDF → PNG/JPG/WebP`.
- **Hojas de cálculo:** `XLSX`, `ODS` ↔ `CSV`, `TSV`, `JSON`, `YAML`, `XML`, `XLSX`, `HTML`, `MD`, `PDF`, `TXT`.
- **Datos y configuración:** `JSON`, `YAML`, `TOML`, `XML`, `CSV`, `TSV`, `INI`, `.ENV`, `NDJSON (.jsonl)` ↔ cualquier formato estructurado, `XLSX`, `HTML`, `MD`, `PDF`.
- **Archivos:** `ZIP` ↔ `TAR` ↔ `TAR.GZ (.tgz)` ↔ `GZ` ↔ **Brotli (`.br` / `.tar.br`)** (extracción segura con protección contra Zip Slip y límites de tamaño).
- **Audio y Video (decodificador local):** `MP3`, `WAV`, `OGG`, `FLAC`, `M4A`, `MP4`, `WebM`, `MOV` → `WAV` (PCM 16-bit), `AIFF`, `RAW PCM` y fotograma `PNG`/`JPG`/`WebP`.

## 2. Estudio de Imágenes HD, Supercompresión e Inspector EXIF

- **Presets rápidos HD:** `PNG HD sin pérdida`, `Upscale 2x HD + Enhance`, `Auto Enhance HD`, `Full HD (1920px)` y `WebP rápido`.
- **Compresión sin pérdida y súper paleta PNG:** PNG ofrece modo sin pérdida (`Best` + `Adaptive` + empaquetado óptimo de canales) y modo **Compresión máxima** con cuantización indexada de 8 bits estilo TinyPNG (`color_quant` + `png`). WebP se codifica sin pérdida en Rust puro.
- **Inspector de metadata real:** Extrae tags EXIF reales, cámara/lente, fecha, coordenadas GPS y chunks PNG localmente (`kamadak-exif`), mientras las exportaciones limpian el EXIF por defecto para proteger tu privacidad.
- **Peso máximo objetivo (KB):** En JPEG puedes indicar un límite en KB y Renva busca automáticamente la mayor calidad posible que cabe en ese peso.
- **Redimensionar, Upscale y Recorte visual:** Escala de `0.5x` hasta `4x (4K)` con `Lanczos3` y recuperación de nitidez en bordes, define ancho/alto exactos o abre **Recorte visual** (`1:1`, `16:9`, `4:3`, `9:16` o arrastre libre).
- **Enhance y tono:** **Auto Enhance HD** en un clic, **Quitar ruido** (filtro bilateral que preserva bordes), **Nitidez**, **Brillo**, **Contraste**, **Saturación** y color de fondo personalizado al exportar transparencias a JPG.
- **Comparador antes/después y Pack Favicon:** Arrastra el comparador interactivo sobre cada resultado y genera un paquete de 7 archivos de Favicon (`.ico`, PNGs `16–512px`, `site.webmanifest`) en ZIP.

## 3. Herramientas PDF y Editor Visual

- **Unir y Organizar:** Combina varios PDF o carga miniaturas visuales para reordenar, rotar (`90°`) u omitir páginas antes de exportar.
- **Editor visual:** Dibuja o firma a mano alzada (mouse y táctil), inserta texto, resalta, censura con rectángulos sólidos, agrega marcas de agua diagonales y numera páginas — con deshacer.
- **PDF ↔ Imágenes, Word y herramientas avanzadas:** Renderiza páginas PDF a `PNG`/`JPG`/`WebP` mediante el worker local de `pdfjs-dist`, arma PDFs desde imágenes, **Divide cada página en PDFs individuales (ZIP)**, **Extrae imágenes incrustadas**, **Repara/limpia el PDF**, comprime streams, edita o borra metadatos, extrae texto/Markdown o exporta a `.docx` (con aviso claro si el PDF es escaneado).
- **Seguridad AES-128:** Protege cualquier PDF con contraseña (PDF 1.6 AES-128-CBC) o desbloquea un PDF cifrado de forma local.
- **OCR local bajo demanda (ES/EN):** Pulsa **OCR local (ES/EN)** en imágenes o PDFs escaneados para cargar `tesseract.js` localmente solo cuando lo necesites.

## 4. Datos, Markdown y Estudio de Codificadores (Rust puro)

- **Datos estructurados y Markdown:** Convierte `JSON`, `YAML`, `TOML`, `XML`, `CSV`, `TSV`, `INI`, `.ENV` y `NDJSON` de forma determinista, o exporta Markdown a `HTML`, `PDF` o `Word (.docx)`.
- **Codificadores, Unicode, JWT y Multi-Hash (`core-codec`):** Codifica y decodifica Base64, Base64URL, Base32, Base58, Hex, Binario, URL, escapes Unicode (`\uXXXX` / `\u{...}`), Entidades HTML, ROT13 y Morse; inspecciona puntos de código Unicode (`U+XXXX`, bytes UTF-8/UTF-16); decodifica tokens JWT sin conexión; y calcula CRC32, MD5, SHA-256, SHA-384 y SHA-512 a la vez.

## 5. Pipelines, Preferencias, Punteros y Actualizaciones

- **Pipelines:** Encadena transformaciones por lote y guarda presets reutilizables en `localStorage`.
- **Shell IDE y Preferencias:** Redimensiona o colapsa la barra lateral, filtra herramientas en vivo, cambia entre **ES / EN**, **Oscuro / Claro**, **6 paletas independientes**, **6 paquetes de punteros Oxygen**, densidad visual y tamaño de fuente desde **Preferencias** (engrane en la barra de iconos). En móvil (`320px+`) se activa la barra inferior de 6 accesos.
- **Actualizaciones:** Renva nunca realiza peticiones automáticas en segundo plano. Abre **Preferencias** y pulsa **Buscar actualizaciones** cuando quieras comprobar nuevas versiones en GitHub Releases.
