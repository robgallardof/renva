import init, {
  apply_pdf_annotations_wasm,
  base64_to_bytes_wasm,
  compress_pdf_wasm,
  compute_hashes_wasm,
  convert_data_wasm,
  convert_file_wasm,
  convert_image_wasm,
  create_zip_wasm,
  decode_jwt_wasm,
  decrypt_pdf_wasm,
  detect_file,
  encrypt_pdf_wasm,
  extract_pdf_images_wasm,
  extract_pdf_pages_wasm,
  extract_pdf_text_wasm,
  extract_zip_wasm,
  generate_favicon_pack_wasm,
  images_to_pdf_wasm,
  inspect_image_metadata_wasm,
  inspect_pdf_wasm,
  inspect_unicode_wasm,
  list_zip_wasm,
  markdown_to_docx_wasm,
  markdown_to_html_wasm,
  merge_pdfs_wasm,
  pdf_to_docx_wasm,
  repair_pdf_wasm,
  split_pdf_all_wasm,
  text_to_pdf_wasm,
  transform_codec_wasm,
  update_pdf_metadata_wasm,
} from "../wasm-pkg/renva_wasm_bridge.js";

let ready: Promise<unknown> | null = null;
function ensureReady() {
  if (!ready) ready = init();
  return ready;
}

function toBytes(value: number[] | Uint8Array): Uint8Array {
  return value instanceof Uint8Array ? value : new Uint8Array(value);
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
        result = { ...raw, bytes: toBytes(raw.bytes) };
        break;
      }
      case "generateFaviconPack": {
        const { bytes, appName } = payload as { bytes: Uint8Array; appName: string };
        const raw = generate_favicon_pack_wasm(bytes, appName) as {
          name: string;
          mime: string;
          bytes: number[] | Uint8Array;
        }[];
        result = raw.map((item) => ({ ...item, bytes: toBytes(item.bytes) }));
        break;
      }
      case "inspectPdf": {
        const { bytes } = payload as { bytes: Uint8Array };
        result = inspect_pdf_wasm(bytes);
        break;
      }
      case "updatePdfMetadata": {
        const { bytes, patch } = payload as { bytes: Uint8Array; patch: unknown };
        result = update_pdf_metadata_wasm(bytes, JSON.stringify(patch));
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
      case "compressPdf": {
        const { bytes, imageQuality } = payload as { bytes: Uint8Array; imageQuality: number };
        const raw = compress_pdf_wasm(bytes, imageQuality) as { bytes: number[] | Uint8Array };
        result = { ...raw, bytes: toBytes(raw.bytes) };
        break;
      }
      case "extractPdfText": {
        const { bytes } = payload as { bytes: Uint8Array };
        result = extract_pdf_text_wasm(bytes);
        break;
      }
      case "pdfToDocx": {
        const { bytes, title } = payload as { bytes: Uint8Array; title?: string };
        const raw = pdf_to_docx_wasm(bytes, title) as { bytes: number[] | Uint8Array };
        result = { ...raw, bytes: toBytes(raw.bytes) };
        break;
      }
      case "textToPdf": {
        const { text, title } = payload as { text: string; title?: string };
        result = text_to_pdf_wasm(text, title);
        break;
      }
      case "applyPdfAnnotations": {
        const { bytes, edits } = payload as { bytes: Uint8Array; edits: unknown };
        result = apply_pdf_annotations_wasm(bytes, JSON.stringify(edits));
        break;
      }
      case "encryptPdf": {
        const { bytes, userPassword, ownerPassword } = payload as {
          bytes: Uint8Array;
          userPassword: string;
          ownerPassword?: string;
        };
        result = encrypt_pdf_wasm(bytes, userPassword, ownerPassword);
        break;
      }
      case "decryptPdf": {
        const { bytes, password } = payload as { bytes: Uint8Array; password: string };
        result = decrypt_pdf_wasm(bytes, password);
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
        result = raw.map((item) => ({ name: item.name, bytes: toBytes(item.bytes) }));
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
      case "markdownToDocx": {
        const { input, title } = payload as { input: string; title?: string };
        result = markdown_to_docx_wasm(input, title);
        break;
      }
      case "convertFile": {
        const { bytes, filename, targetExt, options } = payload as {
          bytes: Uint8Array;
          filename: string;
          targetExt: string;
          options: unknown;
        };
        const raw = convert_file_wasm(bytes, filename, targetExt, JSON.stringify(options ?? {})) as {
          bytes: number[] | Uint8Array;
        };
        result = { ...raw, bytes: toBytes(raw.bytes) };
        break;
      }
      case "inspectImageMetadata": {
        const { bytes } = payload as { bytes: Uint8Array };
        result = inspect_image_metadata_wasm(bytes);
        break;
      }
      case "splitPdfAll": {
        const { bytes } = payload as { bytes: Uint8Array };
        const raw = split_pdf_all_wasm(bytes) as {
          page: number;
          name: string;
          bytes: number[] | Uint8Array;
        }[];
        result = raw.map((p) => ({ ...p, bytes: toBytes(p.bytes) }));
        break;
      }
      case "extractPdfImages": {
        const { bytes } = payload as { bytes: Uint8Array };
        const raw = extract_pdf_images_wasm(bytes) as {
          name: string;
          mime: string;
          width: number;
          height: number;
          bytes: number[] | Uint8Array;
        }[];
        result = raw.map((img) => ({ ...img, bytes: toBytes(img.bytes) }));
        break;
      }
      case "repairPdf": {
        const { bytes } = payload as { bytes: Uint8Array };
        result = repair_pdf_wasm(bytes);
        break;
      }
      case "transformCodec": {
        const { input, codec, direction } = payload as {
          input: string;
          codec: string;
          direction: string;
        };
        result = transform_codec_wasm(input, JSON.stringify(codec), JSON.stringify(direction));
        break;
      }
      case "computeHashes": {
        const { bytes } = payload as { bytes: Uint8Array };
        result = compute_hashes_wasm(bytes);
        break;
      }
      case "inspectUnicode": {
        const { input } = payload as { input: string };
        result = inspect_unicode_wasm(input);
        break;
      }
      case "decodeJwt": {
        const { token } = payload as { token: string };
        result = decode_jwt_wasm(token);
        break;
      }
      case "base64ToBytes": {
        const { input } = payload as { input: string };
        result = base64_to_bytes_wasm(input);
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
