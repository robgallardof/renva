import { useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  AlertTriangle,
  Archive,
  ArrowRight,
  CheckCircle2,
  Download,
  LoaderCircle,
  RefreshCw,
  Trash2,
  Upload,
} from "lucide-react";
import { engine } from "../engine";
import type { DetectedFile, ToolAction, UniversalConvertOutput } from "../engine/types";
import { downloadBytes, formatBytes, replaceExtension } from "../lib/format";

export type UniversalLoadedFile = {
  id: string;
  name: string;
  bytes: Uint8Array;
};

type QueueItem = {
  file: UniversalLoadedFile;
  info: DetectedFile;
  targetExt: string;
  status: "ready" | "converting" | "done" | "error";
  output?: UniversalConvertOutput;
  outputName?: string;
  error?: string;
};

type Props = {
  onOpenStudio: (file: UniversalLoadedFile, action: ToolAction) => Promise<void>;
  onError: (msg: string) => void;
};

const FORMAT_GROUPS = [
  {
    key: "catImages",
    inputs: "PNG, JPG, WebP, SVG, GIF, BMP, ICO, TIFF, TGA, QOI, PNM/PPM, DDS, HDR",
    outputs: "WebP, PNG, JPG, GIF, BMP, ICO, TIFF, TGA, QOI, PPM, PDF, SVG, HTML, Base64, ZIP, GZ",
  },
  {
    key: "catDocs",
    inputs: "PDF, DOCX, PPTX, ODT, EPUB, RTF, Markdown (.md), HTML, TXT",
    outputs: "PDF, DOCX, HTML, MD, TXT, RTF, PNG/JPG/WebP (desde PDF), Base64, ZIP, GZ",
  },
  {
    key: "catSheets",
    inputs: "XLSX, ODS",
    outputs: "CSV, TSV, JSON, YAML, XML, XLSX, HTML, MD, PDF, TXT, ZIP, GZ",
  },
  {
    key: "catData",
    inputs: "JSON, YAML, TOML, XML, CSV, TSV, INI, .ENV, NDJSON (.jsonl)",
    outputs: "JSON, YAML, TOML, XML, CSV, TSV, INI, ENV, JSONL, XLSX, HTML, MD, PDF, TXT",
  },
  {
    key: "catArchives",
    inputs: "ZIP, TAR, TAR.GZ (.tgz), GZ",
    outputs: "ZIP, TAR, TAR.GZ, GZ, descompresión local segura",
  },
  {
    key: "catMedia",
    inputs: "MP3, WAV, OGG, FLAC, M4A, MP4, WebM, MOV",
    outputs: "WAV (PCM 16-bit), AIFF, RAW PCM, fotograma PNG/JPG/WebP (desde video)",
  },
] as const;

function buildOutputFilename(sourceName: string, targetExt: string, outputExt: string): string {
  const cleanSource = sourceName.replace(/\.tar\.gz$/i, "");
  if (targetExt === "b64") return replaceExtension(cleanSource, "base64.txt");
  if (targetExt === "hex") return replaceExtension(cleanSource, "hex.txt");
  if (targetExt === "gz") return `${sourceName}.gz`;
  return replaceExtension(cleanSource, outputExt);
}

export default function UniversalConverter({ onOpenStudio, onError }: Props) {
  const { t } = useTranslation();
  const [items, setItems] = useState<QueueItem[]>([]);
  const [quality, setQuality] = useState(85);
  const [busy, setBusy] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);

  const actionKey = (action: ToolAction) =>
    `action_${action.replace(/-([a-z])/g, (_, ch: string) => ch.toUpperCase())}`;

  async function ingestFiles(fileList: FileList | null) {
    if (!fileList || fileList.length === 0) return;
    setBusy(true);
    onError("");
    try {
      const loaded = await Promise.all(
        Array.from(fileList).map(async (f) => {
          const bytes = new Uint8Array(await f.arrayBuffer());
          const info = await engine.detectFile(bytes, f.name);
          const targetExt = info.supportedTargets[0] ?? "zip";
          return {
            file: { id: crypto.randomUUID(), name: f.name, bytes },
            info,
            targetExt,
            status: "ready" as const,
          };
        }),
      );
      setItems((prev) => [...prev, ...loaded]);
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function convertItem(id: string) {
    const targetItem = items.find((it) => it.file.id === id);
    if (!targetItem) return;
    setItems((prev) =>
      prev.map((it) => (it.file.id === id ? { ...it, status: "converting", error: undefined } : it)),
    );
    try {
      const output = await engine.convertFile(
        targetItem.file.bytes,
        targetItem.file.name,
        targetItem.targetExt,
        { quality, pretty: true, svgScale: 2, compressionLevel: 6 },
      );
      const outputName = buildOutputFilename(
        targetItem.file.name,
        targetItem.targetExt,
        output.extension,
      );
      setItems((prev) =>
        prev.map((it) =>
          it.file.id === id ? { ...it, status: "done", output, outputName } : it,
        ),
      );
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setItems((prev) =>
        prev.map((it) => (it.file.id === id ? { ...it, status: "error", error: msg } : it)),
      );
    }
  }

  async function convertAll() {
    if (items.length === 0) return;
    setBusy(true);
    onError("");
    try {
      for (const item of items) {
        await convertItem(item.file.id);
      }
    } finally {
      setBusy(false);
    }
  }

  async function downloadAllZip() {
    const readyOutputs = items.filter((it) => it.output && it.outputName);
    if (readyOutputs.length === 0) return;
    setBusy(true);
    try {
      const zip = await engine.createZip(
        readyOutputs.map((it) => ({ name: it.outputName!, bytes: it.output!.bytes })),
        6,
      );
      downloadBytes(zip, "renva-converted.zip", "application/zip");
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  const completedCount = items.filter((it) => it.status === "done" && it.output).length;

  return (
    <section className="tool-section">
      <div
        className="dropzone"
        onDragOver={(e) => e.preventDefault()}
        onDrop={(e) => {
          e.preventDefault();
          void ingestFiles(e.dataTransfer.files);
        }}
      >
        <div className="dropzone-icon">
          <Upload size={26} />
        </div>
        <h1>{t("dropTitle")}</h1>
        <p className="muted">{t("dropHint")}</p>
        <button
          type="button"
          className="primary-button"
          onClick={() => inputRef.current?.click()}
        >
          <Upload size={16} />
          {t("chooseFiles")}
        </button>
        <input
          ref={inputRef}
          type="file"
          multiple
          hidden
          onChange={(e) => {
            void ingestFiles(e.target.files);
            e.target.value = "";
          }}
        />
      </div>

      {items.length > 0 && (
        <div className="universal-queue">
          <div className="card universal-toolbar">
            <label className="field">
              <span>
                {t("quality")}: {quality}%
              </span>
              <input
                type="range"
                min={20}
                max={100}
                value={quality}
                onChange={(e) => setQuality(Number(e.target.value))}
              />
            </label>
            <div className="action-bar">
              <button
                type="button"
                className="primary-button"
                disabled={busy}
                onClick={() => void convertAll()}
              >
                {busy ? <LoaderCircle size={15} className="spin" /> : <RefreshCw size={15} />}
                {t("convertAll")} ({items.length})
              </button>
              {completedCount > 1 && (
                <button
                  type="button"
                  className="action-button"
                  disabled={busy}
                  onClick={() => void downloadAllZip()}
                >
                  <Archive size={15} />
                  {t("downloadZip")} ({completedCount})
                </button>
              )}
              <button
                type="button"
                className="action-button"
                onClick={() => setItems([])}
              >
                <Trash2 size={15} />
                {t("clear")}
              </button>
            </div>
          </div>

          <div className="universal-list">
            {items.map((item) => (
              <article className="card inspected-card" key={item.file.id}>
                <div className="card-header">
                  <div>
                    <span className="eyebrow">
                      {t("detectedHeading")} · {item.info.category.toUpperCase()}
                    </span>
                    <h2>{item.file.name}</h2>
                  </div>
                  <div className="universal-row-controls">
                    <span className="format-badge">
                      {item.info.kind.toUpperCase()} · {formatBytes(item.info.sizeBytes)}
                    </span>
                    <ArrowRight size={15} className="muted" />
                    <select
                      aria-label={t("targetFormat")}
                      className="target-ext-select"
                      value={item.targetExt}
                      onChange={(e) => {
                        const nextExt = e.target.value;
                        setItems((prev) =>
                          prev.map((it) =>
                            it.file.id === item.file.id
                              ? { ...it, targetExt: nextExt, status: "ready", output: undefined, error: undefined }
                              : it,
                          ),
                        );
                      }}
                    >
                      {item.info.supportedTargets.map((ext) => (
                        <option key={ext} value={ext}>
                          .{ext.toUpperCase()}
                        </option>
                      ))}
                    </select>
                    <button
                      type="button"
                      className="primary-button"
                      disabled={item.status === "converting"}
                      onClick={() => void convertItem(item.file.id)}
                    >
                      {item.status === "converting" ? (
                        <LoaderCircle size={14} className="spin" />
                      ) : (
                        <RefreshCw size={14} />
                      )}
                      {t("convert")}
                    </button>
                    <button
                      type="button"
                      className="icon-button"
                      aria-label={t("clear")}
                      onClick={() =>
                        setItems((prev) => prev.filter((it) => it.file.id !== item.file.id))
                      }
                    >
                      <Trash2 size={14} />
                    </button>
                  </div>
                </div>

                {item.info.extensionMismatch && (
                  <p className="warning-banner">
                    <AlertTriangle size={14} />
                    {t("magicMismatch")}
                  </p>
                )}

                {item.error && (
                  <p className="error-banner" role="alert">
                    <AlertTriangle size={14} />
                    {item.error}
                  </p>
                )}

                {item.status === "done" && item.output && item.outputName && (
                  <div className="universal-result-row">
                    <span className="ok-tag">
                      <CheckCircle2 size={14} />
                      <strong>{item.outputName}</strong> · {formatBytes(item.output.outputSize)}
                    </span>
                    <button
                      type="button"
                      className="action-button"
                      onClick={() =>
                        downloadBytes(item.output!.bytes, item.outputName!, item.output!.mime)
                      }
                    >
                      <Download size={14} />
                      {t("download")}
                    </button>
                  </div>
                )}

                {item.output?.warnings.map((w, idx) => (
                  <small key={idx} className="warn-text">
                    {w}
                  </small>
                ))}

                <div className="hash-row">
                  <span>{t("sha256")}</span>
                  <code>{item.info.sha256}</code>
                </div>

                <div className="suggested-actions">
                  {item.info.suggestedTools
                    .filter((action) => action !== "hash-file")
                    .map((action) => (
                      <button
                        key={action}
                        type="button"
                        className="action-button"
                        onClick={() => void onOpenStudio(item.file, action)}
                      >
                        {t(actionKey(action))}
                      </button>
                    ))}
                </div>
              </article>
            ))}
          </div>
        </div>
      )}

      <div className="card format-catalog">
        <span className="eyebrow">{t("supportedFormatsTitle")}</span>
        <div className="catalog-grid">
          {FORMAT_GROUPS.map((group) => (
            <div key={group.key} className="catalog-item">
              <strong>{t(group.key)}</strong>
              <small className="muted">{group.inputs}</small>
              <small className="catalog-arrow">→ {group.outputs}</small>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
