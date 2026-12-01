import * as pdfjsLib from "pdfjs-dist";
import workerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";

pdfjsLib.GlobalWorkerOptions.workerSrc = workerUrl;

export type RenderedPdfPage = {
  page: number;
  width: number;
  height: number;
  bytes: Uint8Array;
  mime: string;
  extension: string;
  dataUrl: string;
};

function openPdfTask(bytes: Uint8Array) {
  const copy = new Uint8Array(bytes.byteLength);
  copy.set(bytes);
  return pdfjsLib.getDocument({ data: copy });
}

export async function renderPdfPageToCanvas(
  bytes: Uint8Array,
  pageNumber: number,
  canvas: HTMLCanvasElement,
  scale = 1.4,
): Promise<{ width: number; height: number; totalPages: number }> {
  const task = openPdfTask(bytes);
  try {
    const pdf = await task.promise;
    const page = await pdf.getPage(pageNumber);
    const viewport = page.getViewport({ scale });
    canvas.width = Math.max(1, Math.floor(viewport.width));
    canvas.height = Math.max(1, Math.floor(viewport.height));
    const ctx = canvas.getContext("2d");
    if (!ctx) throw new Error("Canvas 2D context unavailable");
    await page.render({ canvasContext: ctx, viewport, canvas }).promise;
    return {
      width: canvas.width,
      height: canvas.height,
      totalPages: pdf.numPages,
    };
  } finally {
    await task.destroy();
  }
}

export async function renderPdfThumbnails(
  bytes: Uint8Array,
  scale = 0.32,
): Promise<{ page: number; dataUrl: string }[]> {
  const task = openPdfTask(bytes);
  try {
    const pdf = await task.promise;
    const out: { page: number; dataUrl: string }[] = [];
    for (let p = 1; p <= pdf.numPages; p++) {
      const page = await pdf.getPage(p);
      const viewport = page.getViewport({ scale });
      const canvas = document.createElement("canvas");
      canvas.width = Math.max(1, Math.floor(viewport.width));
      canvas.height = Math.max(1, Math.floor(viewport.height));
      const ctx = canvas.getContext("2d");
      if (!ctx) continue;
      await page.render({ canvasContext: ctx, viewport, canvas }).promise;
      out.push({ page: p, dataUrl: canvas.toDataURL("image/png") });
    }
    return out;
  } finally {
    await task.destroy();
  }
}

export async function renderPdfPagesToImages(
  bytes: Uint8Array,
  pages: number[],
  format: "png" | "jpeg" | "webp",
  scale = 2,
  quality = 0.9,
): Promise<RenderedPdfPage[]> {
  const task = openPdfTask(bytes);
  const mime = format === "jpeg" ? "image/jpeg" : format === "webp" ? "image/webp" : "image/png";
  const extension = format === "jpeg" ? "jpg" : format;
  try {
    const pdf = await task.promise;
    const results: RenderedPdfPage[] = [];
    for (const p of pages) {
      const page = await pdf.getPage(p);
      const viewport = page.getViewport({ scale });
      const canvas = document.createElement("canvas");
      canvas.width = Math.max(1, Math.floor(viewport.width));
      canvas.height = Math.max(1, Math.floor(viewport.height));
      const ctx = canvas.getContext("2d");
      if (!ctx) throw new Error("Canvas 2D context unavailable");
      if (format === "jpeg") {
        ctx.fillStyle = "#ffffff";
        ctx.fillRect(0, 0, canvas.width, canvas.height);
      }
      await page.render({ canvasContext: ctx, viewport, canvas }).promise;
      const blob = await new Promise<Blob>((resolve, reject) =>
        canvas.toBlob(
          (b) => (b ? resolve(b) : reject(new Error("Could not encode rendered page"))),
          mime,
          quality,
        ),
      );
      const buf = new Uint8Array(await blob.arrayBuffer());
      results.push({
        page: p,
        width: canvas.width,
        height: canvas.height,
        bytes: buf,
        mime,
        extension,
        dataUrl: canvas.toDataURL(mime, quality),
      });
    }
    return results;
  } finally {
    await task.destroy();
  }
}
