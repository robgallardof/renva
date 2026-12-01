import init, {
  convert_data_wasm,
  convert_image_wasm,
  create_zip_wasm,
  detect_file,
  extract_pdf_pages_wasm,
  extract_zip_wasm,
  images_to_pdf_wasm,
  inspect_pdf_wasm,
  list_zip_wasm,
  markdown_to_html_wasm,
  merge_pdfs_wasm,
} from "../wasm-pkg/renva_wasm_bridge.js";

let ready: Promise<unknown> | null = null;
function ensureReady() {
  if (!ready) ready = init();
  return ready;
}

type WorkerRequest = {
  id: number;
  method: string;
  payload: unknown;
};

self.onmessage = async (event: MessageEvent<WorkerRequest>) => {
  const { id, method, payload } = event.data;
  try {
    await ensureReady();
    let result: unknown;
    switch (method) {
      case "detectFile": {
        const { bytes, filename } = payload as { bytes: Uint8Array; filename?: string };
        result = detect_file(bytes, filename);
        break;
      }
      case "convertImage": {
        const { bytes, options } = payload as { bytes: Uint8Array; options: unknown };
        const raw = convert_image_wasm(bytes, JSON.stringify(options)) as {
          bytes: number[] | Uint8Array;
        };
        result = { ...raw, bytes: raw.bytes instanceof Uint8Array ? raw.bytes : new Uint8Array(raw.bytes) };
        break;
      }
      case "inspectPdf": {
        const { bytes } = payload as { bytes: Uint8Array };
        result = inspect_pdf_wasm(bytes);
        break;
      }
      case "mergePdfs": {
        const { files } = payload as { files: Uint8Array[] };
        result = merge_pdfs_wasm(files);
        break;
      }
      case "extractPdfPages": {
        const { bytes, pages, rotations } = payload as {
          bytes: Uint8Array;
          pages: number[];
          rotations: unknown[];
        };
        result = extract_pdf_pages_wasm(bytes, new Uint32Array(pages), JSON.stringify(rotations));
        break;
      }
      case "imagesToPdf": {
        const { files } = payload as { files: Uint8Array[] };
        result = images_to_pdf_wasm(files);
        break;
      }
      case "listZip": {
        const { bytes } = payload as { bytes: Uint8Array };
        result = list_zip_wasm(bytes);
        break;
      }
      case "createZip": {
        const { entries, compressionLevel } = payload as {
          entries: { name: string; bytes: Uint8Array }[];
          compressionLevel: number;
        };
        result = create_zip_wasm(
          entries.map((entry) => ({ name: entry.name, bytes: Array.from(entry.bytes) })),
          compressionLevel,
        );
        break;
      }
      case "extractZip": {
        const { bytes, maxTotalBytes } = payload as { bytes: Uint8Array; maxTotalBytes: number };
        const raw = extract_zip_wasm(bytes, maxTotalBytes) as { name: string; bytes: number[] }[];
        result = raw.map((item) => ({ name: item.name, bytes: new Uint8Array(item.bytes) }));
        break;
      }
      case "convertData": {
        const { input, from, to, pretty } = payload as {
          input: string;
          from: string;
          to: string;
          pretty: boolean;
        };
        result = convert_data_wasm(input, from, to, pretty);
        break;
      }
      case "markdownToHtml": {
        const { input } = payload as { input: string };
        result = markdown_to_html_wasm(input);
        break;
      }
      default:
        throw new Error(`Unknown worker method: ${method}`);
    }
    self.postMessage({ id, ok: true, result });
  } catch (error) {
    self.postMessage({
      id,
      ok: false,
      error: error instanceof Error ? error.message : String(error),
    });
  }
};
