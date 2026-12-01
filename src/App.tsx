import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  AlertTriangle,
  Archive,
  Check,
  Code2,
  Copy,
  Download,
  FileCode2,
  FileText,
  Image as ImageIcon,
  Layers,
  LoaderCircle,
  Moon,
  ShieldCheck,
  Sparkles,
  Sun,
  Trash2,
  Upload,
} from "lucide-react";
import { engine } from "./engine";
import type {
  ArchiveEntryInfo,
  ArchiveFileInput,
  DataFormat,
  DetectedFile,
  ImageFormatTarget,
  ImageOutput,
  PdfInfo,
  ToolAction,
} from "./engine/types";
import {
  downloadBytes,
  formatBytes,
  parsePageRange,
  replaceExtension,
  savingsPercent,
} from "./lib/format";

type Tab = "home" | "images" | "pdf" | "archive" | "data";
type LoadedFile = { id: string; name: string; bytes: Uint8Array };
type ConvertedImageItem = {
  id: string;
  sourceName: string;
  outputName: string;
  output: ImageOutput;
  previewUrl: string;
};

const imageFormats: ImageFormatTarget[] = ["webp", "png", "jpeg", "ico", "bmp", "gif"];
const dataFormats: DataFormat[] = ["json", "yaml", "csv", "toml"];

async function readBrowserFiles(fileList: FileList | null): Promise<LoadedFile[]> {
  if (!fileList || fileList.length === 0) return [];
  return Promise.all(
    Array.from(fileList).map(async (file) => ({
      id: crypto.randomUUID(),
      name: file.name,
      bytes: new Uint8Array(await file.arrayBuffer()),
    })),
  );
}

export default function App() {
  const { t, i18n } = useTranslation();
  const [theme, setTheme] = useState<"dark" | "light">(() =>
    window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark",
  );
  const [tab, setTab] = useState<Tab>("home");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [copied, setCopied] = useState(false);

  // Home smart drop state
  const [inspected, setInspected] = useState<{ file: LoadedFile; info: DetectedFile } | null>(null);

  // Image studio state
  const [imageFiles, setImageFiles] = useState<LoadedFile[]>([]);
  const [targetFormat, setTargetFormat] = useState<ImageFormatTarget>("webp");
  const [quality, setQuality] = useState(85);
  const [maxWidth, setMaxWidth] = useState("");
  const [maxHeight, setMaxHeight] = useState("");
  const [rotate, setRotate] = useState<0 | 90 | 180 | 270>(0);
  const [grayscale, setGrayscale] = useState(false);
  const [imageResults, setImageResults] = useState<ConvertedImageItem[]>([]);

  // PDF toolkit state
  const [pdfMode, setPdfMode] = useState<"merge" | "organize" | "images">("merge");
  const [pdfFiles, setPdfFiles] = useState<{ file: LoadedFile; info?: PdfInfo }[]>([]);
  const [pageSpec, setPageSpec] = useState("1");
  const [pdfRotate, setPdfRotate] = useState(0);

  // Archive state
  const [archiveMode, setArchiveMode] = useState<"create" | "inspect">("create");
  const [archiveInputs, setArchiveInputs] = useState<LoadedFile[]>([]);
  const [compressionLevel, setCompressionLevel] = useState(6);
  const [zipFile, setZipFile] = useState<LoadedFile | null>(null);
  const [zipEntries, setZipEntries] = useState<ArchiveEntryInfo[]>([]);
  const [extractedFiles, setExtractedFiles] = useState<ArchiveFileInput[]>([]);

  // Data & Docs state
  const [dataMode, setDataMode] = useState<"structured" | "markdown">("structured");
  const [fromFormat, setFromFormat] = useState<DataFormat>("json");
  const [toFormat, setToFormat] = useState<DataFormat>("yaml");
  const [pretty, setPretty] = useState(true);
  const [dataInput, setDataInput] = useState("");
  const [dataOutput, setDataOutput] = useState("");

  const dropInputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  useEffect(() => {
    document.documentElement.lang = i18n.language;
  }, [i18n.language]);

  useEffect(() => {
    return () => {
      for (const item of imageResults) URL.revokeObjectURL(item.previewUrl);
    };
  }, [imageResults]);

  async function handleSmartDrop(files: LoadedFile[]) {
    if (files.length === 0) return;
    setError("");
    setBusy(true);
    try {
      const primary = files[0];
      const info = await engine.detectFile(primary.bytes, primary.name);
      setInspected({ file: primary, info });
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function routeAction(action: ToolAction) {
    if (!inspected) return;
    const { file } = inspected;
    setError("");
    if (action === "image-convert" || action === "image-compress" || action === "image-resize") {
      setImageFiles([file]);
      setImageResults([]);
      setTab("images");
      return;
    }
    if (action === "pdf-merge" || action === "pdf-organize" || action === "pdf-to-images") {
      setPdfMode(action === "pdf-organize" ? "organize" : "merge");
      const info = await engine.inspectPdf(file.bytes).catch(() => undefined);
      setPdfFiles([{ file, info }]);
      if (info) setPageSpec(info.pageCount > 1 ? `1-${info.pageCount}` : "1");
      setTab("pdf");
      return;
    }
    if (action === "images-to-pdf") {
      setPdfMode("images");
      setPdfFiles([{ file }]);
      setTab("pdf");
      return;
    }
    if (action === "archive-create") {
      setArchiveMode("create");
      setArchiveInputs([file]);
      setTab("archive");
      return;
    }
    if (action === "archive-inspect") {
      setArchiveMode("inspect");
      setZipFile(file);
      const entries = await engine.listZip(file.bytes);
      setZipEntries(entries);
      setExtractedFiles([]);
      setTab("archive");
      return;
    }
    if (action === "data-convert" || action === "markdown-to-html") {
      const text = new TextDecoder().decode(file.bytes);
      setDataInput(text);
      setDataOutput("");
      if (action === "markdown-to-html") {
        setDataMode("markdown");
      } else {
        setDataMode("structured");
        const detectedKind = inspected.info.kind;
        if (detectedKind === "json" || detectedKind === "yaml" || detectedKind === "csv" || detectedKind === "toml") {
          setFromFormat(detectedKind);
          setToFormat(detectedKind === "json" ? "yaml" : "json");
        }
      }
      setTab("data");
    }
  }

  async function runImageBatch() {
    if (imageFiles.length === 0) return;
    setError("");
    setBusy(true);
    try {
      for (const old of imageResults) URL.revokeObjectURL(old.previewUrl);
      const next: ConvertedImageItem[] = [];
      const mw = Number(maxWidth);
      const mh = Number(maxHeight);
      for (const item of imageFiles) {
        const output = await engine.convertImage(item.bytes, {
          targetFormat,
          quality,
          maxWidth: mw > 0 ? mw : undefined,
          maxHeight: mh > 0 ? mh : undefined,
          rotateDegrees: rotate,
          flipHorizontal: false,
          flipVertical: false,
          grayscale,
        });
        const copy = new Uint8Array(output.bytes.byteLength);
        copy.set(output.bytes);
        const previewUrl = URL.createObjectURL(new Blob([copy], { type: output.mime }));
        next.push({
          id: crypto.randomUUID(),
          sourceName: item.name,
          outputName: replaceExtension(item.name, output.extension),
          output,
          previewUrl,
        });
      }
      setImageResults(next);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function downloadImagesAsZip() {
    if (imageResults.length === 0) return;
    setError("");
    setBusy(true);
    try {
      const zip = await engine.createZip(
        imageResults.map((item) => ({ name: item.outputName, bytes: item.output.bytes })),
        6,
      );
      downloadBytes(zip, "renva-images.zip", "application/zip");
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function addPdfInputFiles(files: LoadedFile[]) {
    setError("");
    if (pdfMode === "images") {
      setPdfFiles((prev) => [...prev, ...files.map((file) => ({ file }))]);
      return;
    }
    setBusy(true);
    try {
      const enriched = await Promise.all(
        files.map(async (file) => ({
          file,
          info: await engine.inspectPdf(file.bytes),
        })),
      );
      setPdfFiles((prev) => [...prev, ...enriched]);
      if (enriched[0]?.info && pdfFiles.length === 0) {
        const count = enriched[0].info.pageCount;
        setPageSpec(count > 1 ? `1-${count}` : "1");
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runPdfAction() {
    if (pdfFiles.length === 0) return;
    setError("");
    setBusy(true);
    try {
      if (pdfMode === "merge") {
        const merged = await engine.mergePdfs(pdfFiles.map((entry) => entry.file.bytes));
        downloadBytes(merged, "renva-merged.pdf", "application/pdf");
      } else if (pdfMode === "images") {
        const built = await engine.imagesToPdf(pdfFiles.map((entry) => entry.file.bytes));
        downloadBytes(built, "renva-images.pdf", "application/pdf");
      } else {
        const target = pdfFiles[0];
        const total = target.info?.pageCount ?? (await engine.inspectPdf(target.file.bytes)).pageCount;
        const pages = parsePageRange(pageSpec, total);
        const rotations = pdfRotate
          ? pages.map((page) => ({ page, degrees: pdfRotate }))
          : [];
        const output = await engine.extractPdfPages(target.file.bytes, pages, rotations);
        downloadBytes(output, replaceExtension(target.file.name, "edited.pdf"), "application/pdf");
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runCreateZip() {
    if (archiveInputs.length === 0) return;
    setError("");
    setBusy(true);
    try {
      const zip = await engine.createZip(
        archiveInputs.map((item) => ({ name: item.name, bytes: item.bytes })),
        compressionLevel,
      );
      downloadBytes(zip, "renva-archive.zip", "application/zip");
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function handleInspectZip(file: LoadedFile) {
    setError("");
    setBusy(true);
    try {
      setZipFile(file);
      setZipEntries(await engine.listZip(file.bytes));
      setExtractedFiles([]);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runExtractZip() {
    if (!zipFile) return;
    setError("");
    setBusy(true);
    try {
      setExtractedFiles(await engine.extractZip(zipFile.bytes));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runDataConvert() {
    setError("");
    setBusy(true);
    try {
      if (dataMode === "markdown") {
        setDataOutput(await engine.markdownToHtml(dataInput));
      } else {
        setDataOutput(await engine.convertData(dataInput, fromFormat, toFormat, pretty));
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  const navItems: { id: Tab; label: string; icon: typeof Sparkles }[] = [
    { id: "home", label: t("navHome"), icon: Sparkles },
    { id: "images", label: t("navImages"), icon: ImageIcon },
    { id: "pdf", label: t("navPdf"), icon: FileText },
    { id: "archive", label: t("navArchive"), icon: Archive },
    { id: "data", label: t("navData"), icon: Code2 },
  ];

  const actionKey = (action: ToolAction) =>
    `action_${action.replace(/-([a-z])/g, (_, ch: string) => ch.toUpperCase())}`;

  return (
    <div className="renva-shell">
      <aside className="renva-sidebar" aria-label="Renva navigation">
        <div className="renva-brand">
          <img src="/renva.svg" width="32" height="32" alt="Renva" />
          <span className="wordmark">renva</span>
        </div>
        <nav className="renva-nav">
          {navItems.map((item) => {
            const Icon = item.icon;
            return (
              <button
                key={item.id}
                type="button"
                className={`nav-button ${tab === item.id ? "active" : ""}`}
                aria-current={tab === item.id ? "page" : undefined}
                onClick={() => {
                  setError("");
                  setTab(item.id);
                }}
              >
                <Icon size={18} />
                <span>{item.label}</span>
              </button>
            );
          })}
        </nav>
        <div className="sidebar-footer">
          <div className="privacy-pill">
            <ShieldCheck size={14} />
            <span>{t("privacyBadge")}</span>
          </div>
        </div>
      </aside>

      <div className="renva-main-wrap">
        <header className="renva-topbar">
          <div className="topbar-title">
            <span className="mobile-brand">
              <img src="/renva.svg" width="24" height="24" alt="Renva" />
              <strong>renva</strong>
            </span>
            <span className="runtime-pill">
              <Layers size={13} />
              {engine.runtime() === "desktop" ? t("runtimeDesktop") : t("runtimeWasm")}
            </span>
          </div>
          <div className="topbar-controls">
            <button
              type="button"
              className="action-button"
              aria-label={t("languageToggle")}
              onClick={() => void i18n.changeLanguage(i18n.language === "es" ? "en" : "es")}
            >
              {i18n.language.toUpperCase()}
            </button>
            <button
              type="button"
              className="icon-button"
              aria-label={t("themeToggle")}
              onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
            >
              {theme === "dark" ? <Sun size={17} /> : <Moon size={17} />}
            </button>
          </div>
        </header>

        <main className="renva-content">
          {error && (
            <div role="alert" className="error-banner">
              <AlertTriangle size={16} />
              <span>{error}</span>
            </div>
          )}

          {tab === "home" && (
            <section className="tool-section">
              <div
                className="dropzone"
                onDragOver={(e) => e.preventDefault()}
                onDrop={(e) => {
                  e.preventDefault();
                  void readBrowserFiles(e.dataTransfer.files).then(handleSmartDrop);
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
                  onClick={() => dropInputRef.current?.click()}
                >
                  <Upload size={16} />
                  {t("chooseFiles")}
                </button>
                <input
                  ref={dropInputRef}
                  type="file"
                  hidden
                  onChange={(e) => {
                    void readBrowserFiles(e.target.files).then(handleSmartDrop);
                    e.target.value = "";
                  }}
                />
              </div>

              {inspected && (
                <div className="card inspected-card">
                  <div className="card-header">
                    <div>
                      <span className="eyebrow">{t("detectedHeading")}</span>
                      <h2>{inspected.file.name}</h2>
                    </div>
                    <span className="format-badge">
                      {inspected.info.kind.toUpperCase()} · {formatBytes(inspected.info.sizeBytes)}
                    </span>
                  </div>
                  {inspected.info.extensionMismatch && (
                    <p className="warning-banner">
                      <AlertTriangle size={14} />
                      {t("magicMismatch")}
                    </p>
                  )}
                  <div className="hash-row">
                    <span>{t("sha256")}</span>
                    <code>{inspected.info.sha256}</code>
                  </div>
                  <div className="suggested-actions">
                    {inspected.info.suggestedTools
                      .filter((action) => action !== "hash-file")
                      .map((action) => (
                        <button
                          key={action}
                          type="button"
                          className="action-button"
                          onClick={() => void routeAction(action)}
                        >
                          {t(actionKey(action))}
                        </button>
                      ))}
                  </div>
                </div>
              )}
            </section>
          )}

          {tab === "images" && (
            <section className="tool-section">
              <header className="section-header">
                <h1>{t("imageTitle")}</h1>
                <p className="muted">{t("imageHint")}</p>
              </header>
              <div className="card controls-grid">
                <label className="field">
                  <span>{t("chooseFiles")}</span>
                  <input
                    type="file"
                    accept="image/*"
                    multiple
                    onChange={(e) => {
                      void readBrowserFiles(e.target.files).then((loaded) => {
                        setImageFiles((prev) => [...prev, ...loaded]);
                        setImageResults([]);
                      });
                      e.target.value = "";
                    }}
                  />
                </label>
                <label className="field">
                  <span>{t("targetFormat")}</span>
                  <select
                    value={targetFormat}
                    onChange={(e) => setTargetFormat(e.target.value as ImageFormatTarget)}
                  >
                    {imageFormats.map((fmt) => (
                      <option key={fmt} value={fmt}>
                        {fmt.toUpperCase()}
                      </option>
                    ))}
                  </select>
                </label>
                <label className="field">
                  <span>
                    {t("quality")}: {quality}%
                  </span>
                  <input
                    type="range"
                    min={10}
                    max={100}
                    value={quality}
                    onChange={(e) => setQuality(Number(e.target.value))}
                  />
                </label>
                <label className="field">
                  <span>{t("maxWidth")}</span>
                  <input
                    type="number"
                    min={1}
                    placeholder="Auto"
                    value={maxWidth}
                    onChange={(e) => setMaxWidth(e.target.value)}
                  />
                </label>
                <label className="field">
                  <span>{t("maxHeight")}</span>
                  <input
                    type="number"
                    min={1}
                    placeholder="Auto"
                    value={maxHeight}
                    onChange={(e) => setMaxHeight(e.target.value)}
                  />
                </label>
                <label className="field">
                  <span>{t("rotate")}</span>
                  <select
                    value={rotate}
                    onChange={(e) => setRotate(Number(e.target.value) as 0 | 90 | 180 | 270)}
                  >
                    <option value={0}>0°</option>
                    <option value={90}>90°</option>
                    <option value={180}>180°</option>
                    <option value={270}>270°</option>
                  </select>
                </label>
                <label className="checkbox-field">
                  <input
                    type="checkbox"
                    checked={grayscale}
                    onChange={(e) => setGrayscale(e.target.checked)}
                  />
                  <span>{t("grayscale")}</span>
                </label>
              </div>

              <div className="action-bar">
                <button
                  type="button"
                  className="primary-button"
                  disabled={busy || imageFiles.length === 0}
                  onClick={() => void runImageBatch()}
                >
                  {busy ? <LoaderCircle size={16} className="spin" /> : <ImageIcon size={16} />}
                  {busy ? t("converting") : `${t("convertAll")} (${imageFiles.length})`}
                </button>
                {imageResults.length > 1 && (
                  <button
                    type="button"
                    className="action-button"
                    disabled={busy}
                    onClick={() => void downloadImagesAsZip()}
                  >
                    <Archive size={15} />
                    {t("downloadZip")}
                  </button>
                )}
                {imageFiles.length > 0 && (
                  <button
                    type="button"
                    className="action-button"
                    onClick={() => {
                      setImageFiles([]);
                      setImageResults([]);
                    }}
                  >
                    <Trash2 size={15} />
                    {t("clear")}
                  </button>
                )}
              </div>

              {imageResults.length > 0 && (
                <div className="results-grid">
                  {imageResults.map((item) => {
                    const pct = savingsPercent(item.output.originalSize, item.output.outputSize);
                    return (
                      <article className="card result-card" key={item.id}>
                        <img
                          className="result-thumb"
                          src={item.previewUrl}
                          alt={item.outputName}
                        />
                        <div className="result-meta">
                          <strong>{item.outputName}</strong>
                          <small className="muted">
                            {item.output.width}×{item.output.height} ·{" "}
                            {formatBytes(item.output.originalSize)} →{" "}
                            {formatBytes(item.output.outputSize)} (
                            {pct >= 0
                              ? t("savedPct", { pct })
                              : t("largerPct", { pct: Math.abs(pct) })}
                            )
                          </small>
                          {item.output.metadataStripped && (
                            <small className="ok-tag">{t("exifStripped")}</small>
                          )}
                          {item.output.warnings.map((w, i) => (
                            <small key={i} className="warn-text">
                              {w}
                            </small>
                          ))}
                        </div>
                        <button
                          type="button"
                          className="action-button"
                          onClick={() =>
                            downloadBytes(item.output.bytes, item.outputName, item.output.mime)
                          }
                        >
                          <Download size={14} />
                          {t("download")}
                        </button>
                      </article>
                    );
                  })}
                </div>
              )}
            </section>
          )}

          {tab === "pdf" && (
            <section className="tool-section">
              <header className="section-header">
                <h1>{t("pdfTitle")}</h1>
                <p className="muted">{t("pdfHint")}</p>
              </header>
              <div className="segmented">
                {(["merge", "organize", "images"] as const).map((mode) => (
                  <button
                    key={mode}
                    type="button"
                    className={pdfMode === mode ? "active" : ""}
                    onClick={() => {
                      setPdfMode(mode);
                      setPdfFiles([]);
                      setError("");
                    }}
                  >
                    {t(
                      mode === "merge"
                        ? "pdfModeMerge"
                        : mode === "organize"
                          ? "pdfModeOrganize"
                          : "pdfModeImages",
                    )}
                  </button>
                ))}
              </div>

              <div className="card controls-grid">
                <label className="field">
                  <span>{t("chooseFiles")}</span>
                  <input
                    type="file"
                    accept={pdfMode === "images" ? "image/*" : "application/pdf,.pdf"}
                    multiple={pdfMode !== "organize"}
                    onChange={(e) => {
                      void readBrowserFiles(e.target.files).then(addPdfInputFiles);
                      e.target.value = "";
                    }}
                  />
                </label>
                {pdfMode === "organize" && (
                  <>
                    <label className="field">
                      <span>{t("pagesLabel")}</span>
                      <input
                        value={pageSpec}
                        onChange={(e) => setPageSpec(e.target.value)}
                        placeholder="1, 3-5"
                      />
                    </label>
                    <label className="field">
                      <span>{t("rotatePagesLabel")}</span>
                      <select
                        value={pdfRotate}
                        onChange={(e) => setPdfRotate(Number(e.target.value))}
                      >
                        <option value={0}>0°</option>
                        <option value={90}>90°</option>
                        <option value={180}>180°</option>
                        <option value={270}>270°</option>
                      </select>
                    </label>
                  </>
                )}
              </div>

              {pdfFiles.length > 0 && (
                <ul className="file-list card">
                  {pdfFiles.map((entry, idx) => (
                    <li key={entry.file.id}>
                      <span>
                        <strong>{entry.file.name}</strong>
                        <small className="muted">
                          {formatBytes(entry.file.bytes.length)}
                          {entry.info ? ` · ${t("pagesCount", { count: entry.info.pageCount })}` : ""}
                        </small>
                      </span>
                      <button
                        type="button"
                        className="icon-button"
                        aria-label={t("clear")}
                        onClick={() =>
                          setPdfFiles((prev) => prev.filter((_, i) => i !== idx))
                        }
                      >
                        <Trash2 size={14} />
                      </button>
                    </li>
                  ))}
                </ul>
              )}

              <div className="action-bar">
                <button
                  type="button"
                  className="primary-button"
                  disabled={busy || pdfFiles.length === 0}
                  onClick={() => void runPdfAction()}
                >
                  {busy ? <LoaderCircle size={16} className="spin" /> : <FileText size={16} />}
                  {t(
                    pdfMode === "merge"
                      ? "runPdfMerge"
                      : pdfMode === "organize"
                        ? "runPdfOrganize"
                        : "runImagesToPdf",
                  )}
                </button>
              </div>
            </section>
          )}

          {tab === "archive" && (
            <section className="tool-section">
              <header className="section-header">
                <h1>{t("archiveTitle")}</h1>
                <p className="muted">{t("archiveHint")}</p>
              </header>
              <div className="segmented">
                <button
                  type="button"
                  className={archiveMode === "create" ? "active" : ""}
                  onClick={() => setArchiveMode("create")}
                >
                  {t("archiveModeCreate")}
                </button>
                <button
                  type="button"
                  className={archiveMode === "inspect" ? "active" : ""}
                  onClick={() => setArchiveMode("inspect")}
                >
                  {t("archiveModeInspect")}
                </button>
              </div>

              {archiveMode === "create" ? (
                <>
                  <div className="card controls-grid">
                    <label className="field">
                      <span>{t("chooseFiles")}</span>
                      <input
                        type="file"
                        multiple
                        onChange={(e) => {
                          void readBrowserFiles(e.target.files).then((loaded) =>
                            setArchiveInputs((prev) => [...prev, ...loaded]),
                          );
                          e.target.value = "";
                        }}
                      />
                    </label>
                    <label className="field">
                      <span>
                        {t("compressionLevel")}: {compressionLevel}
                      </span>
                      <input
                        type="range"
                        min={0}
                        max={9}
                        value={compressionLevel}
                        onChange={(e) => setCompressionLevel(Number(e.target.value))}
                      />
                    </label>
                  </div>
                  {archiveInputs.length > 0 && (
                    <ul className="file-list card">
                      {archiveInputs.map((item) => (
                        <li key={item.id}>
                          <span>
                            <strong>{item.name}</strong>
                            <small className="muted">{formatBytes(item.bytes.length)}</small>
                          </span>
                          <button
                            type="button"
                            className="icon-button"
                            onClick={() =>
                              setArchiveInputs((prev) => prev.filter((x) => x.id !== item.id))
                            }
                          >
                            <Trash2 size={14} />
                          </button>
                        </li>
                      ))}
                    </ul>
                  )}
                  <div className="action-bar">
                    <button
                      type="button"
                      className="primary-button"
                      disabled={busy || archiveInputs.length === 0}
                      onClick={() => void runCreateZip()}
                    >
                      <Archive size={16} />
                      {t("buildZip")}
                    </button>
                  </div>
                </>
              ) : (
                <>
                  <div className="card controls-grid">
                    <label className="field">
                      <span>{t("chooseFiles")} (.zip)</span>
                      <input
                        type="file"
                        accept=".zip,application/zip"
                        onChange={(e) => {
                          void readBrowserFiles(e.target.files).then((loaded) => {
                            if (loaded[0]) void handleInspectZip(loaded[0]);
                          });
                          e.target.value = "";
                        }}
                      />
                    </label>
                  </div>
                  {zipEntries.length > 0 && (
                    <ul className="file-list card">
                      {zipEntries.map((entry) => (
                        <li key={entry.name}>
                          <span>
                            <strong>{entry.name}</strong>
                            <small className="muted">
                              {formatBytes(entry.uncompressedSize)} → {formatBytes(entry.compressedSize)}
                            </small>
                          </span>
                          {!entry.safePath && <span className="warn-text">{t("unsafePath")}</span>}
                        </li>
                      ))}
                    </ul>
                  )}
                  {zipFile && (
                    <div className="action-bar">
                      <button
                        type="button"
                        className="primary-button"
                        disabled={busy}
                        onClick={() => void runExtractZip()}
                      >
                        <Download size={16} />
                        {t("extractAll")}
                      </button>
                    </div>
                  )}
                  {extractedFiles.length > 0 && (
                    <ul className="file-list card">
                      {extractedFiles.map((file) => (
                        <li key={file.name}>
                          <span>
                            <strong>{file.name}</strong>
                            <small className="muted">{formatBytes(file.bytes.length)}</small>
                          </span>
                          <button
                            type="button"
                            className="action-button"
                            onClick={() =>
                              downloadBytes(file.bytes, file.name.split("/").pop() || file.name, "application/octet-stream")
                            }
                          >
                            <Download size={14} />
                            {t("download")}
                          </button>
                        </li>
                      ))}
                    </ul>
                  )}
                </>
              )}
            </section>
          )}

          {tab === "data" && (
            <section className="tool-section">
              <header className="section-header">
                <h1>{t("dataTitle")}</h1>
                <p className="muted">{t("dataHint")}</p>
              </header>
              <div className="segmented">
                <button
                  type="button"
                  className={dataMode === "structured" ? "active" : ""}
                  onClick={() => {
                    setDataMode("structured");
                    setDataOutput("");
                  }}
                >
                  {t("dataModeStructured")}
                </button>
                <button
                  type="button"
                  className={dataMode === "markdown" ? "active" : ""}
                  onClick={() => {
                    setDataMode("markdown");
                    setDataOutput("");
                  }}
                >
                  {t("dataModeMarkdown")}
                </button>
              </div>

              {dataMode === "structured" && (
                <div className="card controls-grid">
                  <label className="field">
                    <span>{t("fromFormat")}</span>
                    <select
                      value={fromFormat}
                      onChange={(e) => setFromFormat(e.target.value as DataFormat)}
                    >
                      {dataFormats.map((fmt) => (
                        <option key={fmt} value={fmt}>
                          {fmt.toUpperCase()}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label className="field">
                    <span>{t("toFormat")}</span>
                    <select
                      value={toFormat}
                      onChange={(e) => setToFormat(e.target.value as DataFormat)}
                    >
                      {dataFormats.map((fmt) => (
                        <option key={fmt} value={fmt}>
                          {fmt.toUpperCase()}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label className="checkbox-field">
                    <input
                      type="checkbox"
                      checked={pretty}
                      onChange={(e) => setPretty(e.target.checked)}
                    />
                    <span>{t("prettyPrint")}</span>
                  </label>
                </div>
              )}

              <div className="split-editors">
                <label className="field card editor-card">
                  <span>{t("inputLabel")}</span>
                  <textarea
                    rows={10}
                    spellCheck={false}
                    value={dataInput}
                    onChange={(e) => setDataInput(e.target.value)}
                  />
                </label>
                <label className="field card editor-card">
                  <span className="output-header">
                    <span>{t("outputLabel")}</span>
                    {dataOutput && (
                      <button
                        type="button"
                        className="action-button"
                        onClick={() => {
                          void navigator.clipboard.writeText(dataOutput).then(() => {
                            setCopied(true);
                            setTimeout(() => setCopied(false), 1500);
                          });
                        }}
                      >
                        {copied ? <Check size={13} /> : <Copy size={13} />}
                        {t(copied ? "copied" : "copy")}
                      </button>
                    )}
                  </span>
                  <textarea rows={10} readOnly spellCheck={false} value={dataOutput} />
                </label>
              </div>

              <div className="action-bar">
                <button
                  type="button"
                  className="primary-button"
                  disabled={busy || !dataInput.trim()}
                  onClick={() => void runDataConvert()}
                >
                  <FileCode2 size={16} />
                  {t("convert")}
                </button>
              </div>
            </section>
          )}
        </main>

        <nav className="mobile-bottom-nav" aria-label="Mobile navigation">
          {navItems.map((item) => {
            const Icon = item.icon;
            return (
              <button
                key={item.id}
                type="button"
                className={tab === item.id ? "active" : ""}
                onClick={() => {
                  setError("");
                  setTab(item.id);
                }}
              >
                <Icon size={18} />
                <span>{item.label}</span>
              </button>
            );
          })}
        </nav>
      </div>
    </div>
  );
}
