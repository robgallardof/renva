export type OcrLanguage = "spa" | "eng" | "spa+eng";

/**
 * Dynamically imports tesseract.js ONLY when the user opts in to local OCR,
 * keeping the base Renva bundle lightweight until requested.
 */
export async function recognizeImageText(
  source: Blob | string | HTMLCanvasElement,
  lang: OcrLanguage,
  onProgress?: (pct: number, status: string) => void,
): Promise<string> {
  const Tesseract = await import("tesseract.js");
  const worker = await Tesseract.createWorker(lang, 1, {
    logger: (m) => {
      if (onProgress && typeof m.progress === "number") {
        onProgress(Math.round(m.progress * 100), m.status ?? "recognizing");
      }
    },
  });
  try {
    const result = await worker.recognize(source);
    return result.data.text.trim();
  } finally {
    await worker.terminate();
  }
}
