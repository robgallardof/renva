import { expect, test } from "@playwright/test";
import fs from "node:fs";

test.use({ locale: "es-MX", colorScheme: "dark" });

const SAMPLE_SVG = Buffer.from(
  `<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96" viewBox="0 0 96 96">
    <rect width="96" height="96" rx="18" fill="#181b20"/>
    <circle cx="48" cy="48" r="28" fill="#c9f081"/>
  </svg>`,
  "utf8",
);

test("data conversion, markdown exports, theme/language toggle, and mobile 360px layout", async ({
  page,
}) => {
  const errors: string[] = [];
  page.on("pageerror", (err) => errors.push(err.message));

  await page.goto("/");
  await expect(page.getByText("Worker Rust WASM")).toBeVisible();
  await expect(
    page.getByRole("heading", { name: /Suelta cualquier archivo/i }),
  ).toBeVisible();

  // Structured JSON -> YAML via Rust WASM worker
  await page.getByRole("button", { name: "Datos y Docs", exact: true }).first().click();
  await page.locator("textarea").first().fill('{"app":"renva","local":true}');
  await page.getByRole("button", { name: "Convertir", exact: true }).click();
  await expect(page.locator("textarea").nth(1)).toHaveValue(/app: renva/);
  await expect(page.locator("textarea").nth(1)).toHaveValue(/local: true/);

  // Markdown -> HTML and DOCX export
  await page.getByRole("button", { name: /Markdown → HTML/i }).click();
  await page.locator("textarea").first().fill("# Renva Report\n\nLocal processing without uploads.");
  await page.getByRole("button", { name: "Convertir", exact: true }).click();
  await expect(page.locator("textarea").nth(1)).toHaveValue(/<h1>Renva Report<\/h1>/);

  const docxDownloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: /Exportar Word/i }).click();
  const docxDownload = await docxDownloadPromise;
  expect(docxDownload.suggestedFilename()).toBe("renva-document.docx");

  // Toggle theme and language
  await page.getByRole("button", { name: "Cambiar tema", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
  await page.getByRole("button", { name: "Idioma", exact: true }).click();
  await expect(page.getByText("Rust WASM Worker")).toBeVisible();

  // Verify narrow mobile viewport has zero horizontal overflow
  await page.setViewportSize({ width: 360, height: 740 });
  await expect(page.locator(".mobile-bottom-nav")).toBeVisible();
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth),
  ).toBe(true);
  expect(errors).toEqual([]);
});

test("smart drop detects magic-byte mismatch, rasterizes SVG with compare slider, and builds favicon pack", async ({
  page,
}) => {
  const errors: string[] = [];
  page.on("pageerror", (err) => errors.push(err.message));

  await page.goto("/");

  // Upload SVG bytes disguised with a .jpg extension
  await page.locator('input[type="file"]').setInputFiles({
    name: "disguised-logo.jpg",
    mimeType: "image/jpeg",
    buffer: SAMPLE_SVG,
  });

  await expect(page.locator(".format-badge")).toContainText("SVG");
  await expect(page.locator(".warning-banner")).toContainText(/no coinciden/i);
  await expect(page.locator(".hash-row code")).toHaveText(/^[a-f0-9]{64}$/);

  // Route into Image Studio
  await page.getByRole("button", { name: "Convertir imagen", exact: true }).click();
  await expect(page.getByRole("heading", { name: /compresión HD sin pérdida/i })).toBeVisible();

  // Open visual cropper and apply 1:1 ratio preset
  await page.getByRole("button", { name: "Recorte visual", exact: true }).click();
  await expect(page.locator(".crop-card")).toBeVisible();
  await page.getByRole("button", { name: "1:1", exact: true }).click();
  await expect(page.locator(".crop-card")).toContainText("96×96 px");

  // Inspect real image metadata
  await page.getByRole("button", { name: /Ver metadata real/i }).click();
  await expect(page.getByText(/Metadata real de la imagen/i)).toBeVisible();
  await expect(page.locator(".meta-summary-grid")).toContainText("96×96");

  // Reset crop, apply Upscale 2x HD + Enhance preset, convert SVG (96x96 @ 2x svgScale = 192 -> 2x upscale = 384x384), and verify compare slider renders
  await page.getByRole("button", { name: "Quitar recorte", exact: true }).click();
  await page.getByRole("button", { name: "Upscale 2x HD + Enhance", exact: true }).click();
  await page.getByRole("button", { name: /Convertir archivos \(1\)/i }).click();
  await expect(page.locator(".compare-box")).toBeVisible();
  await expect(page.getByRole("slider", { name: /Comparar imagen/i })).toBeVisible();
  await expect(page.locator(".result-meta")).toContainText("384×384");
  await expect(page.locator(".ok-tag")).toContainText(/EXIF/i);

  // Generate Favicon pack ZIP
  const faviconPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: /Generar pack Favicon/i }).click();
  const faviconDownload = await faviconPromise;
  expect(faviconDownload.suggestedFilename()).toBe("renva-favicons.zip");

  expect(errors).toEqual([]);
});

test("PDF toolkit: organize thumbnails, visual editor annotations, PDF to images, and text/DOCX export", async ({
  page,
}) => {
  const errors: string[] = [];
  page.on("pageerror", (err) => errors.push(err.message));

  await page.goto("/");

  // First generate a real PDF locally using Markdown -> PDF
  await page.getByRole("button", { name: "Datos y Docs", exact: true }).first().click();
  await page.getByRole("button", { name: /Markdown → HTML/i }).click();
  await page.locator("textarea").first().fill("# Renva PDF Test\n\nSecond paragraph for extraction.");
  const pdfDownloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Exportar PDF", exact: true }).click();
  const pdfDownload = await pdfDownloadPromise;
  const pdfPath = await pdfDownload.path();
  expect(pdfPath).toBeTruthy();
  const pdfBytes = fs.readFileSync(pdfPath!);
  expect(pdfBytes.subarray(0, 5).toString("ascii")).toBe("%PDF-");

  // Open PDF tab -> Organize and load the PDF (verifies local pdfjs-dist worker!)
  await page.getByRole("button", { name: "PDF", exact: true }).first().click();
  await page.getByRole("button", { name: "Organizar", exact: true }).click();
  await page.locator('input[type="file"]').setInputFiles({
    name: "renva-sample.pdf",
    mimeType: "application/pdf",
    buffer: pdfBytes,
  });
  await expect(page.locator(".pdf-thumb")).toHaveCount(1, { timeout: 15_000 });

  // Switch to Visual Editor -> draw & add text & watermark -> export annotated PDF
  await page.getByRole("button", { name: "Editor visual", exact: true }).click();
  const overlay = page.locator(".pdf-overlay");
  await expect(overlay).toBeVisible();

  await page.getByRole("button", { name: "Texto", exact: true }).click();
  const box = await overlay.boundingBox();
  expect(box).toBeTruthy();
  await page.mouse.click(box!.x + box!.width * 0.3, box!.y + box!.height * 0.3);
  await expect(overlay.locator("text")).toHaveCount(1);

  await page.getByPlaceholder(/CONFIDENCIAL/i).fill("DRAFT");
  const editedPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Exportar PDF editado", exact: true }).click();
  const editedDownload = await editedPromise;
  expect(editedDownload.suggestedFilename()).toBe("renva-sample.annotated.pdf");

  // Switch to PDF -> Images and render page 1 to PNG
  await page.getByRole("button", { name: "PDF → Imágenes", exact: true }).click();
  await page.getByRole("button", { name: "Convertir PDF a imágenes", exact: true }).click();
  await expect(page.getByText("page-1.png")).toBeVisible({ timeout: 15_000 });

  // Switch to Compress & Word -> split all pages (ZIP), repair PDF, extract text and export .docx
  await page.getByRole("button", { name: "Comprimir y Word", exact: true }).click();
  const splitZipPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: /Dividir cada página/i }).click();
  expect((await splitZipPromise).suggestedFilename()).toBe("renva-sample.split-pages.zip");

  const repairPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: /Reparar y limpiar PDF/i }).click();
  expect((await repairPromise).suggestedFilename()).toBe("renva-sample.repaired.pdf");

  await page.getByRole("button", { name: "Extraer texto / Markdown", exact: true }).click();
  await expect(page.locator("textarea")).toHaveValue(/Renva PDF Test/);

  const pdfDocxPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Exportar a Word (.docx)", exact: true }).click();
  const pdfDocxDownload = await pdfDocxPromise;
  expect(pdfDocxDownload.suggestedFilename()).toBe("renva-sample.docx");

  // Protect PDF with AES-128 password, reload protected PDF, verify badge, and unlock it
  await page.getByPlaceholder("Escribe la contraseña").fill("renva-2026");
  const lockPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Proteger PDF", exact: true }).click();
  const lockDownload = await lockPromise;
  expect(lockDownload.suggestedFilename()).toBe("renva-sample.protected.pdf");
  const lockedPath = await lockDownload.path();
  const lockedBytes = fs.readFileSync(lockedPath!);

  await page.locator('input[type="file"]').setInputFiles({
    name: "locked.pdf",
    mimeType: "application/pdf",
    buffer: lockedBytes,
  });
  await expect(page.getByText("Protegido con contraseña")).toBeVisible();
  await page.getByPlaceholder("Escribe la contraseña").fill("renva-2026");
  const unlockPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Desbloquear PDF", exact: true }).click();
  const unlockDownload = await unlockPromise;
  expect(unlockDownload.suggestedFilename()).toBe("locked.unlocked.pdf");

  expect(errors).toEqual([]);
});

test("archives ZIP creation and reusable batch pipelines persist presets", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (err) => errors.push(err.message));

  await page.goto("/");

  // Create ZIP in Archives tab
  await page.getByRole("button", { name: "Archivos", exact: true }).first().click();
  await page.locator('input[type="file"]').setInputFiles({
    name: "notes.txt",
    mimeType: "text/plain",
    buffer: Buffer.from("Hello Renva ZIP!", "utf8"),
  });
  const zipPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Crear ZIP", exact: true }).last().click();
  const zipDownload = await zipPromise;
  expect(zipDownload.suggestedFilename()).toBe("renva-archive.zip");

  // Save a preset in Pipelines, reload, verify persistence, and run batch pipeline
  await page.getByRole("button", { name: "Pipelines", exact: true }).first().click();
  await page.getByPlaceholder(/Nombre del preset/i).fill("Web Pack");
  await page.getByRole("button", { name: "Guardar preset", exact: true }).click();
  await expect(page.getByText("Web Pack")).toBeVisible();

  await page.reload();
  await page.getByRole("button", { name: "Pipelines", exact: true }).first().click();
  await expect(page.getByText("Web Pack")).toBeVisible();

  await page.locator('input[type="file"]').setInputFiles({
    name: "icon.svg",
    mimeType: "image/svg+xml",
    buffer: SAMPLE_SVG,
  });
  const pipePromise = page.waitForEvent("download");
  await page.getByRole("button", { name: /Ejecutar pipeline \(1\)/i }).click();
  const pipeDownload = await pipePromise;
  expect(pipeDownload.suggestedFilename()).toBe("renva-pipeline.zip");
  await expect(page.locator('[role="status"]')).toContainText(/1 files/i);

  expect(errors).toEqual([]);
});

test("universal converter transforms CSV -> XLSX, SVG -> PDF, and displays 40+ format catalog", async ({
  page,
}) => {
  const errors: string[] = [];
  page.on("pageerror", (err) => errors.push(err.message));

  await page.goto("/");
  await expect(page.locator(".format-catalog")).toBeVisible();

  // Upload a CSV file and convert directly to XLSX via the universal target dropdown
  await page.locator('input[type="file"]').setInputFiles({
    name: "ventas.csv",
    mimeType: "text/csv",
    buffer: Buffer.from("producto,precio\nLaptop,1200\nMouse,45\n", "utf8"),
  });

  await expect(page.locator(".format-badge")).toContainText("CSV");
  await page.locator(".target-ext-select").selectOption("xlsx");
  await page.getByRole("button", { name: "Convertir", exact: true }).click();
  await expect(page.locator(".universal-result-row")).toContainText("ventas.xlsx");

  const xlsxDownloadPromise = page.waitForEvent("download");
  await page.locator(".universal-result-row").getByRole("button", { name: "Descargar" }).click();
  const xlsxDownload = await xlsxDownloadPromise;
  expect(xlsxDownload.suggestedFilename()).toBe("ventas.xlsx");

  // Upload SVG and convert directly to PDF
  await page.getByRole("button", { name: "Limpiar", exact: true }).first().click();
  await page.locator('input[type="file"]').setInputFiles({
    name: "logo.svg",
    mimeType: "image/svg+xml",
    buffer: SAMPLE_SVG,
  });
  await page.locator(".target-ext-select").selectOption("pdf");
  await page.getByRole("button", { name: "Convertir", exact: true }).click();
  await expect(page.locator(".universal-result-row")).toContainText("logo.pdf");

  expect(errors).toEqual([]);
});

test("encoders studio: Base64, URL, Unicode escape & inspector, offline JWT, and multi-hash", async ({
  page,
}) => {
  const errors: string[] = [];
  page.on("pageerror", (err) => errors.push(err.message));

  await page.goto("/");
  await page.getByRole("button", { name: "Datos y Docs", exact: true }).first().click();
  await page.getByRole("button", { name: /Codificadores/i }).click();

  // Base64 encode & decode
  await page.locator("textarea").first().fill("Hola Renva 🚀");
  await page.getByRole("button", { name: "Codificar", exact: true }).click();
  await expect(page.locator("textarea").nth(1)).toHaveValue("SG9sYSBSZW52YSDwn5qA");

  // Unicode escape decode
  await page.locator("select").first().selectOption("unicode-escape");
  await page.locator("textarea").first().fill("\\u{1F680} caf\\u00e9");
  await page.getByRole("button", { name: "Decodificar", exact: true }).click();
  await expect(page.locator("textarea").nth(1)).toHaveValue("🚀 café");

  // Unicode code point inspector
  await page.getByRole("button", { name: /Inspector Unicode/i }).click();
  await page.locator("textarea").first().fill("🚀");
  await page.getByRole("button", { name: /Inspeccionar Unicode/i }).click();
  await expect(page.locator(".meta-table")).toContainText("U+1F680");

  // Offline JWT decoder
  await page.getByRole("button", { name: /Decodificador JWT/i }).click();
  await page
    .locator("textarea")
    .first()
    .fill("eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhcHAiOiJyZW52YSJ9.sig");
  await page.getByRole("button", { name: /Decodificar JWT/i }).click();
  await expect(page.locator("textarea").nth(1)).toHaveValue(/HS256/);
  await expect(page.locator("textarea").nth(2)).toHaveValue(/"app": "renva"/);

  // Multi-hash (CRC32 + MD5 + SHA-256 + SHA-512)
  await page.getByRole("button", { name: /Multi-Hash/i }).click();
  await page.locator("textarea").first().fill("renva");
  await page.getByRole("button", { name: /Calcular hashes/i }).click();
  await expect(page.locator(".hash-grid")).toContainText("SHA-512");
  await expect(page.locator(".hash-grid")).toContainText("CRC32");

  expect(errors).toEqual([]);
});

test("preferences modal switches palette, Oxygen cursor pack, and persists across reload", async ({
  page,
}) => {
  const errors: string[] = [];
  page.on("pageerror", (err) => errors.push(err.message));

  await page.goto("/");
  await expect(page.locator(".rail")).toBeVisible();
  await expect(page.locator(".sidebar")).toBeVisible();

  // Filter sidebar tools
  await page.locator(".search input").fill("EXIF");
  await expect(page.locator(".request-tree")).toContainText("EXIF / Metadata");
  await page.locator(".search input").fill("");

  // Open Preferences modal (Radix Dialog) from the icon rail
  await page.getByRole("button", { name: "Preferencias", exact: true }).click();
  await expect(page.getByRole("dialog")).toBeVisible();

  // Switch visual palette to Cobalt and Oxygen cursor pack to Cherry
  await page.getByRole("button", { name: "Cobalto", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("data-palette", "cobalt");

  const cursorSelect = page.getByLabel("Puntero del ratón");
  await cursorSelect.selectOption("cherry");
  const cursorVar = await page.evaluate(() =>
    document.documentElement.style.getPropertyValue("--renva-cursor-default"),
  );
  expect(cursorVar).toContain("oxy-cherry/left_ptr.cur");

  // Close dialog, reload, and confirm Zustand persistence restored palette + cursor
  await page.getByRole("button", { name: "Cerrar", exact: true }).first().click();
  await expect(page.getByRole("dialog")).toHaveCount(0);

  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-palette", "cobalt");
  const persistedCursor = await page.evaluate(() =>
    document.documentElement.style.getPropertyValue("--renva-cursor-default"),
  );
  expect(persistedCursor).toContain("oxy-cherry/left_ptr.cur");

  expect(errors).toEqual([]);
});
