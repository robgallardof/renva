import { convertAudioLocally, extractVideoFrameLocally } from "../lib/media-convert";
import { renderPdfPagesToImages } from "../lib/pdf-render";
import type {
  ArchiveEntryInfo,
  ArchiveFileInput,
  CodecDirection,
  CodecKind,
  DataFormat,
  DetectedFile,
  ExtractedPdfImage,
  FaviconAsset,
  ImageMetadataReport,
  ImageOutput,
  ImageTransformOptions,
  JwtDecoded,
  MultiHashOutput,
  PageRotation,
  PdfCompressOutput,
  PdfDocxOutput,
  PdfEditRequest,
  PdfInfo,
  PdfMetadataPatch,
  PdfSplitPage,
  PdfTextExtraction,
  UnicodeCharInfo,
  UniversalConvertOptions,
  UniversalConvertOutput,
} from "./types";

declare global {
  interface Window {
    __TAURI__?: {
      core: {
        invoke: <T>(command: string, args?: Record<string, unknown>) => Promise<T>;
      };
    };
  }
}

export const isTauri = () => typeof window !== "undefined" && Boolean(window.__TAURI__);

let workerInstance: Worker | null = null;
let nextId = 1;
const pending = new Map<number, { resolve: (v: unknown) => void; reject: (e: Error) => void }>();

function getWorker(): Worker {
  if (!workerInstance) {
    workerInstance = new Worker(new URL("../workers/wasm.worker.ts", import.meta.url), {
      type: "module",
    });
    workerInstance.onmessage = (
      event: MessageEvent<{ id: number; ok: boolean; result?: unknown; error?: string }>,
    ) => {
      const entry = pending.get(event.data.id);
      if (!entry) return;
      pending.delete(event.data.id);
      if (event.data.ok) entry.resolve(event.data.result);
      else entry.reject(new Error(event.data.error ?? "WASM worker error"));
    };
    workerInstance.onerror = (event) => {
      const error = new Error(event.message || "WASM worker failed");
      for (const entry of pending.values()) entry.reject(error);
      pending.clear();
    };
  }
  return workerInstance;
}

function callWorker<T>(method: string, payload: unknown): Promise<T> {
  const id = nextId++;
  return new Promise<T>((resolve, reject) => {
    pending.set(id, { resolve: resolve as (v: unknown) => void, reject });
    getWorker().postMessage({ id, method, payload });
  });
}

function toBytes(value: number[] | Uint8Array): Uint8Array {
  return value instanceof Uint8Array ? value : new Uint8Array(value);
}

export const engine = {
  runtime(): "desktop" | "wasm" {
    return isTauri() ? "desktop" : "wasm";
  },

  async detectFile(bytes: Uint8Array, filename?: string): Promise<DetectedFile> {
    if (isTauri()) {
      return window.__TAURI__!.core.invoke<DetectedFile>("detect_file", {
        bytes: Array.from(bytes),
        filename: filename ?? null,
      });
    }
    return callWorker<DetectedFile>("detectFile", { bytes, filename });
  },

  async convertImage(bytes: Uint8Array, options: ImageTransformOptions): Promise<ImageOutput> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<
        Omit<ImageOutput, "bytes"> & { bytes: number[] }
      >("convert_image", { bytes: Array.from(bytes), options });
      return { ...raw, bytes: toBytes(raw.bytes) };
    }
    const raw = await callWorker<Omit<ImageOutput, "bytes"> & { bytes: number[] | Uint8Array }>(
      "convertImage",
      { bytes, options },
    );
    return { ...raw, bytes: toBytes(raw.bytes) };
  },

  async generateFaviconPack(bytes: Uint8Array, appName: string): Promise<FaviconAsset[]> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<
        (Omit<FaviconAsset, "bytes"> & { bytes: number[] })[]
      >("generate_favicon_pack", { bytes: Array.from(bytes), appName });
      return raw.map((item) => ({ ...item, bytes: toBytes(item.bytes) }));
    }
    const raw = await callWorker<(Omit<FaviconAsset, "bytes"> & { bytes: number[] | Uint8Array })[]>(
      "generateFaviconPack",
      { bytes, appName },
    );
    return raw.map((item) => ({ ...item, bytes: toBytes(item.bytes) }));
  },

  async inspectPdf(bytes: Uint8Array): Promise<PdfInfo> {
    if (isTauri()) {
      return window.__TAURI__!.core.invoke<PdfInfo>("inspect_pdf", { bytes: Array.from(bytes) });
    }
    return callWorker<PdfInfo>("inspectPdf", { bytes });
  },

  async updatePdfMetadata(bytes: Uint8Array, patch: PdfMetadataPatch): Promise<Uint8Array> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<number[]>("update_pdf_metadata", {
        bytes: Array.from(bytes),
        patch,
      });
      return toBytes(raw);
    }
    return toBytes(await callWorker<Uint8Array>("updatePdfMetadata", { bytes, patch }));
  },

  async mergePdfs(files: Uint8Array[]): Promise<Uint8Array> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<number[]>("merge_pdfs", {
        files: files.map((f) => Array.from(f)),
      });
      return toBytes(raw);
    }
    return toBytes(await callWorker<Uint8Array>("mergePdfs", { files }));
  },

  async extractPdfPages(
    bytes: Uint8Array,
    pages: number[],
    rotations: PageRotation[] = [],
  ): Promise<Uint8Array> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<number[]>("extract_pdf_pages", {
        bytes: Array.from(bytes),
        pages,
        rotations,
      });
      return toBytes(raw);
    }
    return toBytes(await callWorker<Uint8Array>("extractPdfPages", { bytes, pages, rotations }));
  },

  async imagesToPdf(files: Uint8Array[]): Promise<Uint8Array> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<number[]>("images_to_pdf", {
        files: files.map((f) => Array.from(f)),
      });
      return toBytes(raw);
    }
    return toBytes(await callWorker<Uint8Array>("imagesToPdf", { files }));
  },

  async compressPdf(bytes: Uint8Array, imageQuality = 65): Promise<PdfCompressOutput> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<
        Omit<PdfCompressOutput, "bytes"> & { bytes: number[] }
      >("compress_pdf", { bytes: Array.from(bytes), imageQuality });
      return { ...raw, bytes: toBytes(raw.bytes) };
    }
    const raw = await callWorker<Omit<PdfCompressOutput, "bytes"> & { bytes: number[] | Uint8Array }>(
      "compressPdf",
      { bytes, imageQuality },
    );
    return { ...raw, bytes: toBytes(raw.bytes) };
  },

  async extractPdfText(bytes: Uint8Array): Promise<PdfTextExtraction> {
    if (isTauri()) {
      return window.__TAURI__!.core.invoke<PdfTextExtraction>("extract_pdf_text", {
        bytes: Array.from(bytes),
      });
    }
    return callWorker<PdfTextExtraction>("extractPdfText", { bytes });
  },

  async pdfToDocx(bytes: Uint8Array, title?: string): Promise<PdfDocxOutput> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<
        Omit<PdfDocxOutput, "bytes"> & { bytes: number[] }
      >("pdf_to_docx", { bytes: Array.from(bytes), title: title ?? null });
      return { ...raw, bytes: toBytes(raw.bytes) };
    }
    const raw = await callWorker<Omit<PdfDocxOutput, "bytes"> & { bytes: number[] | Uint8Array }>(
      "pdfToDocx",
      { bytes, title },
    );
    return { ...raw, bytes: toBytes(raw.bytes) };
  },

  async textToPdf(text: string, title?: string): Promise<Uint8Array> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<number[]>("text_to_pdf", {
        text,
        title: title ?? null,
      });
      return toBytes(raw);
    }
    return toBytes(await callWorker<Uint8Array>("textToPdf", { text, title }));
  },

  async applyPdfAnnotations(bytes: Uint8Array, edits: PdfEditRequest): Promise<Uint8Array> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<number[]>("apply_pdf_annotations", {
        bytes: Array.from(bytes),
        edits,
      });
      return toBytes(raw);
    }
    return toBytes(await callWorker<Uint8Array>("applyPdfAnnotations", { bytes, edits }));
  },

  async encryptPdf(
    bytes: Uint8Array,
    userPassword: string,
    ownerPassword?: string,
  ): Promise<Uint8Array> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<number[]>("encrypt_pdf", {
        bytes: Array.from(bytes),
        userPassword,
        ownerPassword: ownerPassword ?? null,
      });
      return toBytes(raw);
    }
    return toBytes(
      await callWorker<Uint8Array>("encryptPdf", { bytes, userPassword, ownerPassword }),
    );
  },

  async decryptPdf(bytes: Uint8Array, password: string): Promise<Uint8Array> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<number[]>("decrypt_pdf", {
        bytes: Array.from(bytes),
        password,
      });
      return toBytes(raw);
    }
    return toBytes(await callWorker<Uint8Array>("decryptPdf", { bytes, password }));
  },

  async listZip(bytes: Uint8Array): Promise<ArchiveEntryInfo[]> {
    if (isTauri()) {
      return window.__TAURI__!.core.invoke<ArchiveEntryInfo[]>("list_zip", {
        bytes: Array.from(bytes),
      });
    }
    return callWorker<ArchiveEntryInfo[]>("listZip", { bytes });
  },

  async createZip(entries: ArchiveFileInput[], compressionLevel = 6): Promise<Uint8Array> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<number[]>("create_zip", {
        entries: entries.map((e) => ({ name: e.name, bytes: Array.from(e.bytes) })),
        compressionLevel,
      });
      return toBytes(raw);
    }
    return toBytes(await callWorker<Uint8Array>("createZip", { entries, compressionLevel }));
  },

  async extractZip(bytes: Uint8Array, maxTotalBytes = 128 * 1024 * 1024): Promise<ArchiveFileInput[]> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<{ name: string; bytes: number[] }[]>(
        "extract_zip",
        { bytes: Array.from(bytes), maxTotalBytes },
      );
      return raw.map((item) => ({ name: item.name, bytes: toBytes(item.bytes) }));
    }
    return callWorker<ArchiveFileInput[]>("extractZip", { bytes, maxTotalBytes });
  },

  async convertData(input: string, from: DataFormat, to: DataFormat, pretty = true): Promise<string> {
    if (isTauri()) {
      return window.__TAURI__!.core.invoke<string>("convert_data", { input, from, to, pretty });
    }
    return callWorker<string>("convertData", { input, from, to, pretty });
  },

  async markdownToHtml(input: string): Promise<string> {
    if (isTauri()) {
      return window.__TAURI__!.core.invoke<string>("markdown_to_html", { input });
    }
    return callWorker<string>("markdownToHtml", { input });
  },

  async markdownToDocx(input: string, title?: string): Promise<Uint8Array> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<number[]>("markdown_to_docx", {
        input,
        title: title ?? null,
      });
      return toBytes(raw);
    }
    return toBytes(await callWorker<Uint8Array>("markdownToDocx", { input, title }));
  },

  async convertFile(
    bytes: Uint8Array,
    filename: string,
    targetExt: string,
    options: UniversalConvertOptions = {},
  ): Promise<UniversalConvertOutput> {
    const normalized = targetExt.trim().replace(/^\./, "").toLowerCase();
    const detected = await this.detectFile(bytes, filename);

    // PDF -> raster image(s) via local bundled pdfjs-dist worker
    if (detected.kind === "pdf" && (normalized === "png" || normalized === "jpg" || normalized === "jpeg" || normalized === "webp")) {
      const pdfInfo = await this.inspectPdf(bytes);
      const format = normalized === "jpg" || normalized === "jpeg" ? "jpeg" : normalized;
      const pageNums = Array.from({ length: pdfInfo.pageCount }, (_, i) => i + 1);
      const rendered = await renderPdfPagesToImages(
        bytes,
        pageNums,
        format,
        2,
        (options.quality ?? 90) / 100,
      );
      if (rendered.length === 1) {
        const single = rendered[0];
        return {
          bytes: single.bytes,
          mime: single.mime,
          extension: single.extension,
          sourceKind: "pdf",
          originalSize: bytes.length,
          outputSize: single.bytes.length,
          warnings: [],
        };
      }
      const zip = await this.createZip(
        rendered.map((p) => ({ name: `page-${p.page}.${p.extension}`, bytes: p.bytes })),
        options.compressionLevel ?? 6,
      );
      return {
        bytes: zip,
        mime: "application/zip",
        extension: "zip",
        sourceKind: "pdf",
        originalSize: bytes.length,
        outputSize: zip.length,
        warnings: [`Multi-page PDF (${rendered.length} pages) bundled as ZIP of ${normalized.toUpperCase()} images.`],
      };
    }

    // Audio & Video local browser decoders
    const isAudio = ["mp3", "wav", "ogg", "flac", "m4a"].includes(detected.kind);
    const isVideo = ["mp4", "webm", "mov"].includes(detected.kind);
    if ((isAudio || isVideo) && (normalized === "wav" || normalized === "aiff" || normalized === "raw")) {
      return convertAudioLocally(bytes, detected.kind, normalized);
    }
    if (isVideo && (normalized === "png" || normalized === "jpg" || normalized === "jpeg" || normalized === "webp")) {
      const fmt = normalized === "jpeg" ? "jpg" : normalized;
      return extractVideoFrameLocally(
        bytes,
        detected.kind,
        detected.mime,
        fmt,
        (options.quality ?? 90) / 100,
      );
    }

    const opts: Required<UniversalConvertOptions> = {
      quality: options.quality ?? 85,
      pretty: options.pretty ?? true,
      svgScale: options.svgScale ?? 2,
      compressionLevel: options.compressionLevel ?? 6,
    };

    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<
        Omit<UniversalConvertOutput, "bytes"> & { bytes: number[] }
      >("convert_file", {
        bytes: Array.from(bytes),
        filename,
        targetExt: normalized,
        options: opts,
      });
      return { ...raw, bytes: toBytes(raw.bytes) };
    }
    const raw = await callWorker<
      Omit<UniversalConvertOutput, "bytes"> & { bytes: number[] | Uint8Array }
    >("convertFile", { bytes, filename, targetExt: normalized, options: opts });
    return { ...raw, bytes: toBytes(raw.bytes) };
  },

  async inspectImageMetadata(bytes: Uint8Array): Promise<ImageMetadataReport> {
    if (isTauri()) {
      return window.__TAURI__!.core.invoke<ImageMetadataReport>("inspect_image_metadata", {
        bytes: Array.from(bytes),
      });
    }
    return callWorker<ImageMetadataReport>("inspectImageMetadata", { bytes });
  },

  async splitPdfAll(bytes: Uint8Array): Promise<PdfSplitPage[]> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<
        (Omit<PdfSplitPage, "bytes"> & { bytes: number[] })[]
      >("split_pdf_all", { bytes: Array.from(bytes) });
      return raw.map((p) => ({ ...p, bytes: toBytes(p.bytes) }));
    }
    const raw = await callWorker<(Omit<PdfSplitPage, "bytes"> & { bytes: number[] | Uint8Array })[]>(
      "splitPdfAll",
      { bytes },
    );
    return raw.map((p) => ({ ...p, bytes: toBytes(p.bytes) }));
  },

  async extractPdfImages(bytes: Uint8Array): Promise<ExtractedPdfImage[]> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<
        (Omit<ExtractedPdfImage, "bytes"> & { bytes: number[] })[]
      >("extract_pdf_images", { bytes: Array.from(bytes) });
      return raw.map((img) => ({ ...img, bytes: toBytes(img.bytes) }));
    }
    const raw = await callWorker<
      (Omit<ExtractedPdfImage, "bytes"> & { bytes: number[] | Uint8Array })[]
    >("extractPdfImages", { bytes });
    return raw.map((img) => ({ ...img, bytes: toBytes(img.bytes) }));
  },

  async repairPdf(bytes: Uint8Array): Promise<Uint8Array> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<number[]>("repair_pdf", {
        bytes: Array.from(bytes),
      });
      return toBytes(raw);
    }
    return toBytes(await callWorker<Uint8Array>("repairPdf", { bytes }));
  },

  async transformCodec(
    input: string,
    codec: CodecKind,
    direction: CodecDirection,
  ): Promise<string> {
    if (isTauri()) {
      return window.__TAURI__!.core.invoke<string>("transform_codec", { input, codec, direction });
    }
    return callWorker<string>("transformCodec", { input, codec, direction });
  },

  async computeHashes(bytes: Uint8Array): Promise<MultiHashOutput> {
    if (isTauri()) {
      return window.__TAURI__!.core.invoke<MultiHashOutput>("compute_hashes", {
        bytes: Array.from(bytes),
      });
    }
    return callWorker<MultiHashOutput>("computeHashes", { bytes });
  },

  async inspectUnicode(input: string): Promise<UnicodeCharInfo[]> {
    if (isTauri()) {
      return window.__TAURI__!.core.invoke<UnicodeCharInfo[]>("inspect_unicode", { input });
    }
    return callWorker<UnicodeCharInfo[]>("inspectUnicode", { input });
  },

  async decodeJwt(token: string): Promise<JwtDecoded> {
    if (isTauri()) {
      return window.__TAURI__!.core.invoke<JwtDecoded>("decode_jwt", { token });
    }
    return callWorker<JwtDecoded>("decodeJwt", { token });
  },

  async base64ToBytes(input: string): Promise<Uint8Array> {
    if (isTauri()) {
      const raw = await window.__TAURI__!.core.invoke<number[]>("base64_to_bytes", { input });
      return toBytes(raw);
    }
    return toBytes(await callWorker<Uint8Array>("base64ToBytes", { input }));
  },
};
