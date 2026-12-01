import type {
  ArchiveEntryInfo,
  ArchiveFileInput,
  DataFormat,
  DetectedFile,
  ImageOutput,
  ImageTransformOptions,
  PageRotation,
  PdfInfo,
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
    workerInstance.onmessage = (event: MessageEvent<{ id: number; ok: boolean; result?: unknown; error?: string }>) => {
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
      const raw = await window.__TAURI__!.core.invoke<Omit<ImageOutput, "bytes"> & { bytes: number[] }>(
        "convert_image",
        { bytes: Array.from(bytes), options },
      );
      return { ...raw, bytes: toBytes(raw.bytes) };
    }
    const raw = await callWorker<Omit<ImageOutput, "bytes"> & { bytes: number[] | Uint8Array }>(
      "convertImage",
      { bytes, options },
    );
    return { ...raw, bytes: toBytes(raw.bytes) };
  },

  async inspectPdf(bytes: Uint8Array): Promise<PdfInfo> {
    if (isTauri()) {
      return window.__TAURI__!.core.invoke<PdfInfo>("inspect_pdf", { bytes: Array.from(bytes) });
    }
    return callWorker<PdfInfo>("inspectPdf", { bytes });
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
      const raw = await window.__TAURI__!.core.invoke<{ name: string; bytes: number[] }[]>("extract_zip", {
        bytes: Array.from(bytes),
        maxTotalBytes,
      });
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
};
