import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Download, LoaderCircle, Play, Plus, Trash2, Workflow } from "lucide-react";
import { engine } from "../engine";
import type { ImageFormatTarget } from "../engine/types";
import { downloadBytes, formatBytes, replaceExtension } from "../lib/format";

export type PipelinePreset = {
  id: string;
  name: string;
  kind: "image-zip" | "images-to-watermarked-pdf";
  targetFormat: ImageFormatTarget;
  quality: number;
  maxWidth: number;
  grayscale: boolean;
  watermark: string;
  addPageNumbers: boolean;
};

const STORAGE_KEY = "renva-pipelines-v1";

function loadPresets(): PipelinePreset[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    return raw ? (JSON.parse(raw) as PipelinePreset[]) : [];
  } catch {
    return [];
  }
}

type Props = {
  onError: (message: string) => void;
};

export default function PipelineRunner({ onError }: Props) {
  const { t } = useTranslation();
  const [presets, setPresets] = useState<PipelinePreset[]>(loadPresets);
  const [name, setName] = useState("");
  const [kind, setKind] = useState<PipelinePreset["kind"]>("image-zip");
  const [targetFormat, setTargetFormat] = useState<ImageFormatTarget>("webp");
  const [quality, setQuality] = useState(82);
  const [maxWidth, setMaxWidth] = useState(1600);
  const [grayscale, setGrayscale] = useState(false);
  const [watermark, setWatermark] = useState("");
  const [addPageNumbers, setAddPageNumbers] = useState(true);
  const [files, setFiles] = useState<{ name: string; bytes: Uint8Array }[]>([]);
  const [running, setRunning] = useState(false);
  const [summary, setSummary] = useState("");

  function persist(next: PipelinePreset[]) {
    setPresets(next);
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(next));
    } catch {
      // Ignore storage quota errors
    }
  }

  function savePreset() {
    const preset: PipelinePreset = {
      id: crypto.randomUUID(),
      name: name.trim() || `${kind === "image-zip" ? targetFormat.toUpperCase() : "PDF"} preset`,
      kind,
      targetFormat,
      quality,
      maxWidth,
      grayscale,
      watermark,
      addPageNumbers,
    };
    persist([...presets, preset]);
    setName("");
  }

  function applyPreset(preset: PipelinePreset) {
    setKind(preset.kind);
    setTargetFormat(preset.targetFormat);
    setQuality(preset.quality);
    setMaxWidth(preset.maxWidth);
    setGrayscale(preset.grayscale);
    setWatermark(preset.watermark);
    setAddPageNumbers(preset.addPageNumbers);
  }

  async function runPipeline() {
    if (files.length === 0) return;
    setRunning(true);
    setSummary("");
    onError("");
    try {
      if (kind === "image-zip") {
        const outputs: { name: string; bytes: Uint8Array }[] = [];
        let origTotal = 0;
        let outTotal = 0;
        for (const item of files) {
          origTotal += item.bytes.length;
          const converted = await engine.convertImage(item.bytes, {
            targetFormat,
            quality,
            maxWidth: maxWidth > 0 ? maxWidth : undefined,
            rotateDegrees: 0,
            flipHorizontal: false,
            flipVertical: false,
            grayscale,
          });
          outTotal += converted.outputSize;
          outputs.push({
            name: replaceExtension(item.name, converted.extension),
            bytes: converted.bytes,
          });
        }
        const zip = await engine.createZip(outputs, 6);
        downloadBytes(zip, "renva-pipeline.zip", "application/zip");
        setSummary(
          `${outputs.length} files · ${formatBytes(origTotal)} → ${formatBytes(outTotal)} (ZIP ${formatBytes(zip.length)})`,
        );
      } else {
        const pdf = await engine.imagesToPdf(files.map((f) => f.bytes));
        const annotated = await engine.applyPdfAnnotations(pdf, {
          texts: [],
          rects: [],
          strokes: [],
          watermark: watermark.trim()
            ? { text: watermark.trim(), fontSize: 42, colorHex: "#888888" }
            : undefined,
          addPageNumbers,
        });
        const compressed = await engine.compressPdf(annotated, quality);
        downloadBytes(compressed.bytes, "renva-pipeline.pdf", "application/pdf");
        setSummary(
          `${files.length} pages · ${formatBytes(compressed.originalSize)} → ${formatBytes(compressed.outputSize)}`,
        );
      }
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    } finally {
      setRunning(false);
    }
  }

  return (
    <section className="tool-section">
      <header className="section-header">
        <h1>{t("pipelinesTitle")}</h1>
        <p className="muted">{t("pipelinesHint")}</p>
      </header>

      <div className="card controls-grid">
        <label className="field">
          <span>{t("pipelineType")}</span>
          <select
            value={kind}
            onChange={(e) => setKind(e.target.value as PipelinePreset["kind"])}
          >
            <option value="image-zip">{t("pipelineImageZip")}</option>
            <option value="images-to-watermarked-pdf">{t("pipelineImagesPdf")}</option>
          </select>
        </label>
        {kind === "image-zip" ? (
          <>
            <label className="field">
              <span>{t("targetFormat")}</span>
              <select
                value={targetFormat}
                onChange={(e) => setTargetFormat(e.target.value as ImageFormatTarget)}
              >
                <option value="webp">WEBP</option>
                <option value="jpeg">JPEG</option>
                <option value="png">PNG</option>
              </select>
            </label>
            <label className="field">
              <span>{t("maxWidth")}</span>
              <input
                type="number"
                min={0}
                value={maxWidth}
                onChange={(e) => setMaxWidth(Number(e.target.value))}
              />
            </label>
            <label className="checkbox-field">
              <input
                type="checkbox"
                checked={grayscale}
                onChange={(e) => setGrayscale(e.target.checked)}
              />
              <span>{t("grayscale")}</span>
            </label>
          </>
        ) : (
          <>
            <label className="field">
              <span>{t("watermarkLabel")}</span>
              <input
                value={watermark}
                placeholder={t("watermarkPlaceholder")}
                onChange={(e) => setWatermark(e.target.value)}
              />
            </label>
            <label className="checkbox-field">
              <input
                type="checkbox"
                checked={addPageNumbers}
                onChange={(e) => setAddPageNumbers(e.target.checked)}
              />
              <span>{t("pageNumbersLabel")}</span>
            </label>
          </>
        )}
        <label className="field">
          <span>
            {t("quality")}: {quality}%
          </span>
          <input
            type="range"
            min={20}
            max={95}
            value={quality}
            onChange={(e) => setQuality(Number(e.target.value))}
          />
        </label>
        <label className="field">
          <span>{t("chooseFiles")}</span>
          <input
            type="file"
            accept="image/*"
            multiple
            onChange={(e) => {
              const list = e.target.files;
              if (!list) return;
              void Promise.all(
                Array.from(list).map(async (f) => ({
                  name: f.name,
                  bytes: new Uint8Array(await f.arrayBuffer()),
                })),
              ).then((loaded) => setFiles((prev) => [...prev, ...loaded]));
              e.target.value = "";
            }}
          />
        </label>
      </div>

      <div className="action-bar">
        <button
          type="button"
          className="primary-button"
          disabled={running || files.length === 0}
          onClick={() => void runPipeline()}
        >
          {running ? <LoaderCircle size={15} className="spin" /> : <Play size={15} />}
          {t("runPipeline")} ({files.length})
        </button>
        <input
          className="preset-name-input"
          placeholder={t("presetNamePlaceholder")}
          value={name}
          onChange={(e) => setName(e.target.value)}
        />
        <button type="button" className="action-button" onClick={savePreset}>
          <Plus size={15} />
          {t("savePreset")}
        </button>
      </div>

      {summary && (
        <div role="status" className="card ok-banner">
          <Download size={15} />
          <span>{summary}</span>
        </div>
      )}

      {presets.length > 0 && (
        <div className="card">
          <span className="eyebrow">{t("savedPresets")}</span>
          <ul className="file-list">
            {presets.map((preset) => (
              <li key={preset.id}>
                <span>
                  <strong>
                    <Workflow size={14} /> {preset.name}
                  </strong>
                  <small className="muted">
                    {preset.kind === "image-zip"
                      ? `${preset.targetFormat.toUpperCase()} · ${preset.quality}% · max ${preset.maxWidth}px → ZIP`
                      : `Images → PDF · ${preset.quality}%${preset.watermark ? ` · "${preset.watermark}"` : ""}`}
                  </small>
                </span>
                <div className="action-bar">
                  <button
                    type="button"
                    className="action-button"
                    onClick={() => applyPreset(preset)}
                  >
                    {t("loadPreset")}
                  </button>
                  <button
                    type="button"
                    className="icon-button"
                    aria-label={t("clear")}
                    onClick={() => persist(presets.filter((p) => p.id !== preset.id))}
                  >
                    <Trash2 size={14} />
                  </button>
                </div>
              </li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}
