import { type CSSProperties, type PointerEvent as ReactPointerEvent, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  AlertTriangle,
  Archive,
  ArrowLeft,
  ArrowRight,
  Binary,
  Braces,
  Check,
  ChevronRight,
  Code2,
  Combine,
  Copy,
  Crop,
  Download,
  FileCode2,
  FileText,
  FolderArchive,
  FolderKanban,
  FolderSearch,
  Image as ImageIcon,
  ImagePlus,
  Info,
  Layers,
  LayoutGrid,
  LoaderCircle,
  Lock,
  Moon,
  PanelLeftClose,
  PanelLeftOpen,
  PenTool,
  RotateCw,
  ScanText,
  Scissors,
  Search,
  Settings,
  SlidersHorizontal,
  Sparkles,
  Sun,
  Trash2,
  Unlock,
  Workflow,
  Wrench,
} from "lucide-react";
import { engine } from "./engine";
import type {
  ArchiveEntryInfo,
  ArchiveFileInput,
  CompressionMode,
  CropRect,
  DataFormat,
  ImageFormatTarget,
  ImageMetadataReport,
  ImageOutput,
  PdfCompressOutput,
  PdfInfo,
  PdfTextExtraction,
  ToolAction,
} from "./engine/types";
import {
  downloadBytes,
  formatBytes,
  parsePageRange,
  replaceExtension,
  savingsPercent,
} from "./lib/format";
import { recognizeImageText } from "./lib/ocr";
import {
  renderPdfPagesToImages,
  renderPdfThumbnails,
  type RenderedPdfPage,
} from "./lib/pdf-render";
import { applyAppearanceToDocument, usePreferences } from "./lib/preferences-store";
import { APP_VERSION } from "./lib/updater";
import CodecStudio from "./components/CodecStudio";
import ImageCompareSlider from "./components/ImageCompareSlider";
import ImageCropPreview from "./components/ImageCropPreview";
import PdfEditor from "./components/PdfEditor";
import PipelineRunner from "./components/PipelineRunner";
import PreferencesModal from "./components/PreferencesModal";
import UniversalConverter from "./components/UniversalConverter";
import { Button } from "./components/ui/Button";
import { FileDropzone } from "./components/ui/FileDropzone";
import { SliderField } from "./components/ui/Slider";
import { SwitchRow } from "./components/ui/Switch";
import { Tabs, TabsList, TabsTrigger } from "./components/ui/Tabs";

type Tab = "home" | "images" | "pdf" | "archive" | "data" | "pipelines";
type PdfMode = "merge" | "organize" | "editor" | "toImages" | "images" | "tools";
type LoadedFile = { id: string; name: string; bytes: Uint8Array };
type ConvertedImageItem = {
  id: string;
  sourceName: string;
  outputName: string;
  beforeUrl: string;
  afterUrl: string;
  output: ImageOutput;
};
type OrganizerPage = {
  page: number;
  dataUrl: string;
  rotation: number;
  keep: boolean;
};

const imageFormats: ImageFormatTarget[] = [
  "webp",
  "png",
  "jpeg",
  "gif",
  "bmp",
  "ico",
  "tiff",
  "tga",
  "qoi",
  "pnm",
];
const dataFormats: DataFormat[] = [
  "json",
  "yaml",
  "toml",
  "xml",
  "csv",
  "tsv",
  "ini",
  "env",
  "ndjson",
];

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

function bytesToBlobUrl(bytes: Uint8Array, mime: string) {
  const copy = new Uint8Array(bytes.byteLength);
  copy.set(bytes);
  return URL.createObjectURL(new Blob([copy], { type: mime }));
}

export default function App() {
  const { t, i18n } = useTranslation();
  const prefs = usePreferences();
  const [prefsOpen, setPrefsOpen] = useState(false);
  const [toolQuery, setToolQuery] = useState("");
  const [tab, setTab] = useState<Tab>("home");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [copied, setCopied] = useState(false);

  // Image Studio
  const [imageFiles, setImageFiles] = useState<LoadedFile[]>([]);
  const [targetFormat, setTargetFormat] = useState<ImageFormatTarget>("png");
  const [compressionMode, setCompressionMode] = useState<CompressionMode>("lossless");
  const [quality, setQuality] = useState(92);
  const [targetMaxKb, setTargetMaxKb] = useState("");
  const [scaleFactor, setScaleFactor] = useState(1);
  const [maxWidth, setMaxWidth] = useState("");
  const [maxHeight, setMaxHeight] = useState("");
  const [preserveAspect, setPreserveAspect] = useState(true);
  const [rotate, setRotate] = useState<0 | 90 | 180 | 270>(0);
  const [flipH, setFlipH] = useState(false);
  const [flipV, setFlipV] = useState(false);
  const [grayscale, setGrayscale] = useState(false);
  const [autoEnhance, setAutoEnhance] = useState(false);
  const [sharpen, setSharpen] = useState(0);
  const [denoise, setDenoise] = useState(0);
  const [brightness, setBrightness] = useState(0);
  const [contrast, setContrast] = useState(0);
  const [saturation, setSaturation] = useState(0);
  const [backgroundHex, setBackgroundHex] = useState("#ffffff");
  const [svgScale, setSvgScale] = useState(2);
  const [showVisualCrop, setShowVisualCrop] = useState(false);
  const [cropRect, setCropRect] = useState<CropRect | null>(null);
  const [cropPreviewUrl, setCropPreviewUrl] = useState("");
  const [imageOcrText, setImageOcrText] = useState("");
  const [ocrProgress, setOcrProgress] = useState<number | null>(null);
  const [imageMetaReport, setImageMetaReport] = useState<ImageMetadataReport | null>(null);
  const [imageResults, setImageResults] = useState<ConvertedImageItem[]>([]);

  // PDF Toolkit
  const [pdfMode, setPdfMode] = useState<PdfMode>("merge");
  const [pdfFiles, setPdfFiles] = useState<{ file: LoadedFile; info?: PdfInfo }[]>([]);
  const [orgPages, setOrgPages] = useState<OrganizerPage[]>([]);
  const [renderFormat, setRenderFormat] = useState<"png" | "jpeg" | "webp">("png");
  const [renderScale, setRenderScale] = useState(2);
  const [renderRange, setRenderRange] = useState("1");
  const [renderedPages, setRenderedPages] = useState<RenderedPdfPage[]>([]);
  const [pdfCompressQuality, setPdfCompressQuality] = useState(65);
  const [pdfCompressResult, setPdfCompressResult] = useState<PdfCompressOutput | null>(null);
  const [pdfExtracted, setPdfExtracted] = useState<PdfTextExtraction | null>(null);
  const [pdfDocxWarnings, setPdfDocxWarnings] = useState<string[]>([]);
  const [pdfPassword, setPdfPassword] = useState("");
  const [pdfOwnerPassword, setPdfOwnerPassword] = useState("");
  const [metaTitle, setMetaTitle] = useState("");
  const [metaAuthor, setMetaAuthor] = useState("");
  const [metaSubject, setMetaSubject] = useState("");

  // Archive
  const [archiveMode, setArchiveMode] = useState<"create" | "inspect">("create");
  const [archiveInputs, setArchiveInputs] = useState<LoadedFile[]>([]);
  const [compressionLevel, setCompressionLevel] = useState(6);
  const [zipFile, setZipFile] = useState<LoadedFile | null>(null);
  const [zipEntries, setZipEntries] = useState<ArchiveEntryInfo[]>([]);
  const [extractedFiles, setExtractedFiles] = useState<ArchiveFileInput[]>([]);

  // Data & Docs
  const [dataMode, setDataMode] = useState<"structured" | "markdown" | "codecs">("structured");
  const [fromFormat, setFromFormat] = useState<DataFormat>("json");
  const [toFormat, setToFormat] = useState<DataFormat>("yaml");
  const [pretty, setPretty] = useState(true);
  const [dataInput, setDataInput] = useState("");
  const [dataOutput, setDataOutput] = useState("");

  useEffect(() => {
    applyAppearanceToDocument({
      colorMode: prefs.colorMode,
      visualTheme: prefs.visualTheme,
      cursorStyle: prefs.cursorStyle,
      density: prefs.density,
      fontSize: prefs.fontSize,
      language: prefs.language,
    });
    if (i18n.language !== prefs.language) {
      void i18n.changeLanguage(prefs.language);
    }
  }, [
    prefs.colorMode,
    prefs.visualTheme,
    prefs.cursorStyle,
    prefs.density,
    prefs.fontSize,
    prefs.language,
    i18n,
  ]);

  useEffect(() => {
    return () => {
      for (const item of imageResults) {
        URL.revokeObjectURL(item.beforeUrl);
        URL.revokeObjectURL(item.afterUrl);
      }
    };
  }, [imageResults]);

  useEffect(() => {
    const first = imageFiles[0];
    if (!first) {
      setCropPreviewUrl("");
      setCropRect(null);
      return;
    }
    let active = true;
    let url = "";
    void engine.detectFile(first.bytes, first.name).then((info) => {
      if (!active) return;
      url = bytesToBlobUrl(first.bytes, info.mime);
      setCropPreviewUrl(url);
    });
    return () => {
      active = false;
      if (url) URL.revokeObjectURL(url);
    };
  }, [imageFiles]);

  async function loadPdfForSingleMode(file: LoadedFile, mode: PdfMode) {
    setBusy(true);
    setError("");
    try {
      const info = await engine.inspectPdf(file.bytes);
      setPdfFiles([{ file, info }]);
      setRenderRange(info.pageCount > 1 ? `1-${info.pageCount}` : "1");
      setMetaTitle(info.title ?? "");
      setMetaAuthor(info.author ?? "");
      setMetaSubject(info.subject ?? "");
      setPdfCompressResult(null);
      setPdfExtracted(null);
      setPdfDocxWarnings([]);
      setRenderedPages([]);
      if (mode === "organize") {
        const thumbs = await renderPdfThumbnails(file.bytes);
        setOrgPages(thumbs.map((th) => ({ ...th, rotation: 0, keep: true })));
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function routeAction(file: LoadedFile, action: ToolAction) {
    setError("");
    if (action === "image-convert" || action === "image-compress" || action === "image-resize") {
      setImageFiles([file]);
      setImageResults([]);
      setTab("images");
      return;
    }
    if (action === "pdf-merge" || action === "pdf-organize" || action === "pdf-to-images") {
      const nextMode: PdfMode =
        action === "pdf-organize" ? "organize" : action === "pdf-to-images" ? "toImages" : "merge";
      setPdfMode(nextMode);
      setTab("pdf");
      await loadPdfForSingleMode(file, nextMode);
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
      setZipEntries(await engine.listZip(file.bytes));
      setExtractedFiles([]);
      setTab("archive");
      return;
    }
    if (action === "data-convert" || action === "markdown-to-html") {
      const info = await engine.detectFile(file.bytes, file.name);
      const text = new TextDecoder().decode(file.bytes);
      setDataInput(text);
      setDataOutput("");
      if (action === "markdown-to-html") {
        setDataMode("markdown");
      } else {
        setDataMode("structured");
        const detectedKind = info.kind;
        if (dataFormats.includes(detectedKind as DataFormat)) {
          setFromFormat(detectedKind as DataFormat);
          setToFormat(detectedKind === "json" ? "yaml" : "json");
        }
      }
      setTab("data");
    }
  }

  function applyImagePreset(preset: "lossless" | "upscale2x" | "enhance" | "fullhd" | "webfast") {
    setRotate(0);
    setFlipH(false);
    setFlipV(false);
    setGrayscale(false);
    setBrightness(0);
    setContrast(0);
    setSaturation(0);
    setTargetMaxKb("");
    setPreserveAspect(true);
    if (preset === "lossless") {
      setTargetFormat("png");
      setCompressionMode("lossless");
      setQuality(100);
      setScaleFactor(1);
      setMaxWidth("");
      setMaxHeight("");
      setAutoEnhance(false);
      setSharpen(0);
      setDenoise(0);
    } else if (preset === "upscale2x") {
      setTargetFormat("png");
      setCompressionMode("lossless");
      setQuality(96);
      setScaleFactor(2);
      setMaxWidth("");
      setMaxHeight("");
      setAutoEnhance(true);
      setSharpen(30);
      setDenoise(20);
    } else if (preset === "enhance") {
      setTargetFormat("png");
      setCompressionMode("lossless");
      setScaleFactor(1);
      setMaxWidth("");
      setMaxHeight("");
      setAutoEnhance(true);
      setSharpen(25);
      setDenoise(15);
      setSaturation(12);
    } else if (preset === "fullhd") {
      setTargetFormat("webp");
      setCompressionMode("balanced");
      setQuality(90);
      setScaleFactor(1);
      setMaxWidth("1920");
      setMaxHeight("1080");
      setAutoEnhance(false);
      setSharpen(10);
      setDenoise(0);
    } else {
      setTargetFormat("webp");
      setCompressionMode("balanced");
      setQuality(85);
      setScaleFactor(1);
      setMaxWidth("");
      setMaxHeight("");
      setAutoEnhance(false);
      setSharpen(0);
      setDenoise(0);
    }
  }

  async function runImageBatch() {
    if (imageFiles.length === 0) return;
    setError("");
    setBusy(true);
    try {
      for (const old of imageResults) {
        URL.revokeObjectURL(old.beforeUrl);
        URL.revokeObjectURL(old.afterUrl);
      }
      const next: ConvertedImageItem[] = [];
      const mw = Number(maxWidth);
      const mh = Number(maxHeight);
      const maxKb = Number(targetMaxKb);
      for (const item of imageFiles) {
        const output = await engine.convertImage(item.bytes, {
          targetFormat,
          compressionMode,
          quality,
          targetMaxKb: maxKb > 0 ? maxKb : undefined,
          maxWidth: mw > 0 ? mw : undefined,
          maxHeight: mh > 0 ? mh : undefined,
          preserveAspect,
          scaleFactor: scaleFactor !== 1 ? scaleFactor : undefined,
          crop: cropRect ?? undefined,
          rotateDegrees: rotate,
          flipHorizontal: flipH,
          flipVertical: flipV,
          grayscale,
          autoEnhance,
          sharpen,
          denoise,
          brightness,
          contrast,
          saturation,
          backgroundHex,
          svgScale,
        });
        const detected = await engine.detectFile(item.bytes, item.name);
        const beforeUrl = bytesToBlobUrl(item.bytes, detected.mime);
        const afterUrl = bytesToBlobUrl(output.bytes, output.mime);
        next.push({
          id: crypto.randomUUID(),
          sourceName: item.name,
          outputName: replaceExtension(item.name, output.extension),
          beforeUrl,
          afterUrl,
          output,
        });
      }
      setImageResults(next);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runFaviconPack() {
    if (imageFiles.length === 0) return;
    setError("");
    setBusy(true);
    try {
      const source = imageFiles[0];
      const assets = await engine.generateFaviconPack(
        source.bytes,
        source.name.replace(/\.[^.]+$/, ""),
      );
      const zip = await engine.createZip(
        assets.map((a) => ({ name: a.name, bytes: a.bytes })),
        6,
      );
      downloadBytes(zip, "renva-favicons.zip", "application/zip");
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runImageOcr() {
    const first = imageFiles[0];
    if (!first) return;
    setError("");
    setBusy(true);
    setOcrProgress(0);
    setImageOcrText("");
    try {
      const info = await engine.detectFile(first.bytes, first.name);
      const copy = new Uint8Array(first.bytes.byteLength);
      copy.set(first.bytes);
      const blob = new Blob([copy], { type: info.mime });
      const text = await recognizeImageText(blob, "spa+eng", (pct) => setOcrProgress(pct));
      setImageOcrText(text || "(No text detected)");
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setOcrProgress(null);
      setBusy(false);
    }
  }

  async function runPdfOcr() {
    const primary = pdfFiles[0];
    if (!primary) return;
    setError("");
    setBusy(true);
    setOcrProgress(0);
    try {
      const pageCount = primary.info?.pageCount ?? 1;
      const pages = Array.from({ length: Math.min(pageCount, 25) }, (_, i) => i + 1);
      const rendered = await renderPdfPagesToImages(primary.file.bytes, pages, "png", 2, 0.95);
      const recognized: string[] = [];
      for (let i = 0; i < rendered.length; i++) {
        const copy = new Uint8Array(rendered[i].bytes.byteLength);
        copy.set(rendered[i].bytes);
        const txt = await recognizeImageText(new Blob([copy], { type: "image/png" }), "spa+eng", (pct) => {
          const overall = Math.round(((i + pct / 100) / rendered.length) * 100);
          setOcrProgress(overall);
        });
        recognized.push(txt);
      }
      setPdfExtracted({
        pageCount: recognized.length,
        pages: recognized,
        likelyScanned: false,
        warnings: [],
      });
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setOcrProgress(null);
      setBusy(false);
    }
  }

  async function runEncryptPdf() {
    const primary = pdfFiles[0];
    if (!primary || !pdfPassword.trim()) return;
    setError("");
    setBusy(true);
    try {
      const locked = await engine.encryptPdf(
        primary.file.bytes,
        pdfPassword,
        pdfOwnerPassword.trim() || undefined,
      );
      downloadBytes(locked, replaceExtension(primary.file.name, "protected.pdf"), "application/pdf");
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runDecryptPdf() {
    const primary = pdfFiles[0];
    if (!primary || !pdfPassword.trim()) return;
    setError("");
    setBusy(true);
    try {
      const unlocked = await engine.decryptPdf(primary.file.bytes, pdfPassword);
      downloadBytes(unlocked, replaceExtension(primary.file.name, "unlocked.pdf"), "application/pdf");
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runInspectImageMeta() {
    const first = imageFiles[0];
    if (!first) return;
    setError("");
    setBusy(true);
    try {
      setImageMetaReport(await engine.inspectImageMetadata(first.bytes));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runSplitPdfAll() {
    const primary = pdfFiles[0];
    if (!primary) return;
    setError("");
    setBusy(true);
    try {
      const pages = await engine.splitPdfAll(primary.file.bytes);
      const zip = await engine.createZip(
        pages.map((p) => ({ name: p.name, bytes: p.bytes })),
        6,
      );
      downloadBytes(zip, replaceExtension(primary.file.name, "split-pages.zip"), "application/zip");
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runExtractPdfImages() {
    const primary = pdfFiles[0];
    if (!primary) return;
    setError("");
    setBusy(true);
    try {
      const imgs = await engine.extractPdfImages(primary.file.bytes);
      if (imgs.length === 0) {
        setError(t("noEmbeddedImages"));
        return;
      }
      if (imgs.length === 1) {
        downloadBytes(imgs[0].bytes, imgs[0].name, imgs[0].mime);
      } else {
        const zip = await engine.createZip(
          imgs.map((img) => ({ name: img.name, bytes: img.bytes })),
          6,
        );
        downloadBytes(zip, replaceExtension(primary.file.name, "images.zip"), "application/zip");
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runRepairPdf() {
    const primary = pdfFiles[0];
    if (!primary) return;
    setError("");
    setBusy(true);
    try {
      const repaired = await engine.repairPdf(primary.file.bytes);
      downloadBytes(repaired, replaceExtension(primary.file.name, "repaired.pdf"), "application/pdf");
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  function startSidebarResize(e: ReactPointerEvent<HTMLButtonElement>) {
    e.preventDefault();
    const startX = e.clientX;
    const startWidth = prefs.sidebarWidth;
    const onMove = (ev: PointerEvent) => {
      prefs.setSidebarWidth(startWidth + (ev.clientX - startX));
    };
    const onUp = () => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
    };
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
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
    if (files.length === 0) return;
    setError("");
    if (pdfMode === "images") {
      setPdfFiles((prev) => [...prev, ...files.map((file) => ({ file }))]);
      return;
    }
    if (pdfMode !== "merge") {
      await loadPdfForSingleMode(files[0], pdfMode);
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
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runPdfMergeOrImages() {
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
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function exportOrganizedPdf() {
    const primary = pdfFiles[0];
    if (!primary) return;
    const kept = orgPages.filter((p) => p.keep);
    if (kept.length === 0) {
      setError("Keep at least one page.");
      return;
    }
    setError("");
    setBusy(true);
    try {
      const pages = kept.map((p) => p.page);
      const rotations = kept
        .filter((p) => p.rotation !== 0)
        .map((p) => ({ page: p.page, degrees: p.rotation }));
      const output = await engine.extractPdfPages(primary.file.bytes, pages, rotations);
      downloadBytes(output, replaceExtension(primary.file.name, "organized.pdf"), "application/pdf");
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runPdfToImages() {
    const primary = pdfFiles[0];
    if (!primary) return;
    setError("");
    setBusy(true);
    try {
      const total = primary.info?.pageCount ?? (await engine.inspectPdf(primary.file.bytes)).pageCount;
      const pages = parsePageRange(renderRange, total);
      const rendered = await renderPdfPagesToImages(
        primary.file.bytes,
        pages,
        renderFormat,
        renderScale,
        0.92,
      );
      setRenderedPages(rendered);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function downloadRenderedPagesZip() {
    if (renderedPages.length === 0) return;
    const zip = await engine.createZip(
      renderedPages.map((p) => ({ name: `page-${p.page}.${p.extension}`, bytes: p.bytes })),
      6,
    );
    downloadBytes(zip, "renva-pdf-pages.zip", "application/zip");
  }

  async function runPdfCompress() {
    const primary = pdfFiles[0];
    if (!primary) return;
    setError("");
    setBusy(true);
    try {
      const result = await engine.compressPdf(primary.file.bytes, pdfCompressQuality);
      setPdfCompressResult(result);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runPdfToDocx() {
    const primary = pdfFiles[0];
    if (!primary) return;
    setError("");
    setBusy(true);
    try {
      const result = await engine.pdfToDocx(
        primary.file.bytes,
        primary.info?.title ?? primary.file.name.replace(/\.pdf$/i, ""),
      );
      setPdfDocxWarnings(result.warnings);
      downloadBytes(
        result.bytes,
        replaceExtension(primary.file.name, "docx"),
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
      );
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runPdfExtractText() {
    const primary = pdfFiles[0];
    if (!primary) return;
    setError("");
    setBusy(true);
    try {
      setPdfExtracted(await engine.extractPdfText(primary.file.bytes));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function runSavePdfMetadata(stripAll: boolean) {
    const primary = pdfFiles[0];
    if (!primary) return;
    setError("");
    setBusy(true);
    try {
      const updated = await engine.updatePdfMetadata(primary.file.bytes, {
        title: metaTitle,
        author: metaAuthor,
        subject: metaSubject,
        stripAll,
      });
      downloadBytes(updated, replaceExtension(primary.file.name, "meta.pdf"), "application/pdf");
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

  async function exportMarkdownDoc(format: "pdf" | "docx") {
    if (!dataInput.trim()) return;
    setError("");
    setBusy(true);
    try {
      if (format === "pdf") {
        const bytes = await engine.textToPdf(dataInput);
        downloadBytes(bytes, "renva-document.pdf", "application/pdf");
      } else {
        const bytes = await engine.markdownToDocx(dataInput);
        downloadBytes(
          bytes,
          "renva-document.docx",
          "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        );
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  const navItems: { id: Tab; badge: string; label: string; icon: typeof Sparkles }[] = useMemo(
    () => [
      { id: "home", badge: "40+", label: t("navHome"), icon: Sparkles },
      { id: "images", badge: "IMG", label: t("navImages"), icon: ImageIcon },
      { id: "pdf", badge: "PDF", label: t("navPdf"), icon: FileText },
      { id: "archive", badge: "ZIP", label: t("navArchive"), icon: Archive },
      { id: "data", badge: "DEV", label: t("navData"), icon: Code2 },
      { id: "pipelines", badge: "RUN", label: t("navPipelines"), icon: Workflow },
    ],
    [t],
  );

  const quickShortcuts = useMemo(
    () => [
      {
        id: "shortcut-exif",
        badge: "EXIF",
        label: "EXIF / Metadata & HD",
        active: tab === "images",
        onClick: () => {
          setError("");
          setTab("images");
        },
      },
      {
        id: "shortcut-pdf-edit",
        badge: "SIGN",
        label: "PDF Sign & Annotate",
        active: tab === "pdf" && pdfMode === "editor",
        onClick: () => {
          setError("");
          setTab("pdf");
          setPdfMode("editor");
        },
      },
      {
        id: "shortcut-pdf-word",
        badge: "DOCX",
        label: "PDF → Word / Split / Lock",
        active: tab === "pdf" && pdfMode === "tools",
        onClick: () => {
          setError("");
          setTab("pdf");
          setPdfMode("tools");
        },
      },
      {
        id: "shortcut-codecs",
        badge: "B64",
        label: "Base64 · URL · Unicode · JWT",
        active: tab === "data" && dataMode === "codecs",
        onClick: () => {
          setError("");
          setTab("data");
          setDataMode("codecs");
        },
      },
      {
        id: "shortcut-md",
        badge: "MD",
        label: "Markdown → PDF / DOCX",
        active: tab === "data" && dataMode === "markdown",
        onClick: () => {
          setError("");
          setTab("data");
          setDataMode("markdown");
        },
      },
    ],
    [tab, pdfMode, dataMode],
  );

  const normalizedQuery = toolQuery.trim().toLowerCase();
  const filteredNavItems = navItems.filter(
    (item) =>
      !normalizedQuery ||
      item.label.toLowerCase().includes(normalizedQuery) ||
      item.badge.toLowerCase().includes(normalizedQuery),
  );
  const filteredShortcuts = quickShortcuts.filter(
    (item) =>
      !normalizedQuery ||
      item.label.toLowerCase().includes(normalizedQuery) ||
      item.badge.toLowerCase().includes(normalizedQuery),
  );

  const primaryPdf = pdfFiles[0];
  const runtimeLabel = engine.runtime() === "desktop" ? t("runtimeDesktop") : t("runtimeWasm");
  const activeNavItem = navItems.find((item) => item.id === tab) ?? navItems[0];

  const activeSubModeLabel =
    tab === "pdf"
      ? t(
          pdfMode === "merge"
            ? "pdfModeMerge"
            : pdfMode === "organize"
              ? "pdfModeOrganize"
              : pdfMode === "editor"
                ? "pdfModeEditor"
                : pdfMode === "toImages"
                  ? "pdfModeToImages"
                  : pdfMode === "images"
                    ? "pdfModeImages"
                    : "pdfModeTools",
        )
      : tab === "archive"
        ? t(archiveMode === "create" ? "archiveModeCreate" : "archiveModeInspect")
        : tab === "data"
          ? t(
              dataMode === "structured"
                ? "dataModeStructured"
                : dataMode === "markdown"
                  ? "dataModeMarkdown"
                  : "dataModeCodecs",
            )
          : null;

  return (
    <div
      className={`app-shell ${prefs.sidebarCollapsed ? "sidebar-collapsed" : ""}`}
      style={{ "--sidebar-width": `${prefs.sidebarWidth}px` } as CSSProperties}
    >
      {/* Rivest-style 62px Icon Rail */}
      <nav className="rail" aria-label="Renva navigation rail">
        <div className="brand-mark" title="Renva">
          <img src={`${import.meta.env.BASE_URL}renva.svg`} width="34" height="34" alt="Renva" />
        </div>
        {navItems.map((item) => {
          const Icon = item.icon;
          return (
            <button
              key={item.id}
              type="button"
              className={`rail-button ${tab === item.id ? "active" : ""}`}
              title={item.label}
              aria-label={item.label}
              aria-current={tab === item.id ? "page" : undefined}
              onClick={() => {
                setError("");
                setTab(item.id);
              }}
            >
              <Icon size={18} />
            </button>
          );
        })}
        <div className="rail-spacer" />
        <button
          type="button"
          className="rail-button"
          title={t("preferencesTitle")}
          aria-label={t("preferencesTitle")}
          onClick={() => setPrefsOpen(true)}
        >
          <Settings size={18} />
        </button>
      </nav>

      {/* Rivest-style Resizable Workspace Sidebar */}
      {!prefs.sidebarCollapsed && (
        <>
          <aside className="sidebar" aria-label="Renva tools sidebar">
            <div className="wordmark">renva</div>
            <button
              type="button"
              className="workspace-label"
              onClick={() => setPrefsOpen(true)}
            >
              <span className="workspace-icon">
                <FolderKanban size={15} />
              </span>
              <span>
                <strong>{t("workspaceTitle")}</strong>
                <small>
                  {t(`theme_${prefs.visualTheme}`)} · {t("privacyBadge")}
                </small>
              </span>
            </button>

            <label className="search">
              <Search size={14} />
              <input
                type="text"
                value={toolQuery}
                placeholder={t("searchToolsPlaceholder")}
                onChange={(e) => setToolQuery(e.target.value)}
              />
            </label>

            <div className="request-tree">
              {filteredNavItems.length > 0 && (
                <div className="collection">
                  <div className="collection-title">{t("sidebarToolsHeading")}</div>
                  {filteredNavItems.map((item) => {
                    const Icon = item.icon;
                    return (
                      <button
                        key={item.id}
                        type="button"
                        className={`request-item ${tab === item.id ? "selected" : ""}`}
                        onClick={() => {
                          setError("");
                          setTab(item.id);
                        }}
                      >
                        <span className="method-badge">{item.badge}</span>
                        <Icon size={14} />
                        <span>{item.label}</span>
                      </button>
                    );
                  })}
                </div>
              )}

              {filteredShortcuts.length > 0 && (
                <div className="collection">
                  <div className="collection-title">{t("quickPresetsHeading")}</div>
                  {filteredShortcuts.map((item) => (
                    <button
                      key={item.id}
                      type="button"
                      className={`request-item ${item.active ? "selected" : ""}`}
                      onClick={item.onClick}
                    >
                      <span className="method-badge">{item.badge}</span>
                      <span>{item.label}</span>
                    </button>
                  ))}
                </div>
              )}
            </div>

            <footer className="sidebar-footer">
              <span className="online-dot" />
              <span>{t("privacyBadge")}</span>
              <span className="sidebar-version">v{APP_VERSION}</span>
            </footer>
          </aside>

          <button
            type="button"
            className="sidebar-divider"
            aria-label="Resize sidebar"
            onPointerDown={startSidebarResize}
          />
        </>
      )}

      {/* Main IDE Workspace Column */}
      <main className="workspace-main">
        <header className="topbar">
          <div className="breadcrumb">
            <span className="mobile-brand">
              <img src={`${import.meta.env.BASE_URL}renva.svg`} width="24" height="24" alt="Renva" />
              <strong>renva</strong>
            </span>
            <button
              type="button"
              className="icon-button desktop-only"
              title={t("toggleSidebarLabel")}
              aria-label={t("toggleSidebarLabel")}
              onClick={() => prefs.toggleSidebarCollapsed()}
            >
              {prefs.sidebarCollapsed ? <PanelLeftOpen size={16} /> : <PanelLeftClose size={16} />}
            </button>
            <span className="desktop-only">renva</span>
            <ChevronRight size={14} className="desktop-only" />
            <strong>{activeNavItem.label}</strong>
            {activeSubModeLabel && (
              <>
                <ChevronRight size={14} className="desktop-only" />
                <span className="desktop-only">{activeSubModeLabel}</span>
              </>
            )}
          </div>
          <div className="topbar-actions">
            <span className="runtime-pill">
              <Layers size={13} />
              {runtimeLabel}
            </span>
            <div className="divider desktop-only" />
            <button
              type="button"
              className="action-button"
              aria-label={t("languageToggle")}
              onClick={() => prefs.setLanguage(prefs.language === "es" ? "en" : "es")}
            >
              {prefs.language.toUpperCase()}
            </button>
            <button
              type="button"
              className="icon-button"
              aria-label={t("themeToggle")}
              onClick={() => prefs.setColorMode(prefs.colorMode === "dark" ? "light" : "dark")}
            >
              {prefs.colorMode === "dark" ? <Sun size={17} /> : <Moon size={17} />}
            </button>
          </div>
        </header>

        {/* Shadcn Radix Sub-Tool Tabs Bar */}
        {tab === "pdf" && (
          <div className="studio-tabs-bar">
            <Tabs
              value={pdfMode}
              onValueChange={(val) => {
                const mode = val as PdfMode;
                setPdfMode(mode);
                setError("");
                if (mode === "organize" && primaryPdf) {
                  void loadPdfForSingleMode(primaryPdf.file, "organize");
                }
              }}
            >
              <TabsList aria-label={t("pdfTitle")}>
                {(
                  [
                    ["merge", Combine, "pdfModeMerge"],
                    ["organize", LayoutGrid, "pdfModeOrganize"],
                    ["editor", PenTool, "pdfModeEditor"],
                    ["toImages", ImageIcon, "pdfModeToImages"],
                    ["images", ImagePlus, "pdfModeImages"],
                    ["tools", SlidersHorizontal, "pdfModeTools"],
                  ] as const
                ).map(([mode, Icon, key]) => (
                  <TabsTrigger key={mode} value={mode}>
                    <Icon size={14} />
                    <span>{t(key)}</span>
                  </TabsTrigger>
                ))}
              </TabsList>
            </Tabs>
          </div>
        )}

        {tab === "archive" && (
          <div className="studio-tabs-bar">
            <Tabs
              value={archiveMode}
              onValueChange={(val) => setArchiveMode(val as "create" | "inspect")}
            >
              <TabsList aria-label={t("archiveTitle")}>
                <TabsTrigger value="create">
                  <FolderArchive size={14} />
                  <span>{t("archiveModeCreate")}</span>
                </TabsTrigger>
                <TabsTrigger value="inspect">
                  <FolderSearch size={14} />
                  <span>{t("archiveModeInspect")}</span>
                </TabsTrigger>
              </TabsList>
            </Tabs>
          </div>
        )}

        {tab === "data" && (
          <div className="studio-tabs-bar">
            <Tabs
              value={dataMode}
              onValueChange={(val) => {
                const mode = val as "structured" | "markdown" | "codecs";
                setDataMode(mode);
                setError("");
                if (mode !== "codecs") setDataOutput("");
              }}
            >
              <TabsList aria-label={t("dataTitle")}>
                <TabsTrigger value="structured">
                  <Braces size={14} />
                  <span>{t("dataModeStructured")}</span>
                </TabsTrigger>
                <TabsTrigger value="markdown">
                  <FileCode2 size={14} />
                  <span>{t("dataModeMarkdown")}</span>
                </TabsTrigger>
                <TabsTrigger value="codecs">
                  <Binary size={14} />
                  <span>{t("dataModeCodecs")}</span>
                </TabsTrigger>
              </TabsList>
            </Tabs>
          </div>
        )}

        <div className="renva-content">
          {error && (
            <div role="alert" className="error-banner">
              <AlertTriangle size={16} />
              <span>{error}</span>
            </div>
          )}

          {tab === "home" && <UniversalConverter onOpenStudio={routeAction} onError={setError} />}

          {tab === "images" && (
            <section className="tool-section">
              <header className="section-header">
                <h1>{t("imageTitle")}</h1>
                <p className="muted">{t("imageHint")}</p>
              </header>

              <div className="preset-strip">
                <Button size="sm" variant="outline" onClick={() => applyImagePreset("lossless")}>
                  {t("presetLosslessHd")}
                </Button>
                <Button size="sm" variant="outline" onClick={() => applyImagePreset("upscale2x")}>
                  {t("presetUpscale2x")}
                </Button>
                <Button size="sm" variant="outline" onClick={() => applyImagePreset("enhance")}>
                  {t("presetEnhanceHd")}
                </Button>
                <Button size="sm" variant="outline" onClick={() => applyImagePreset("fullhd")}>
                  {t("presetFullHd")}
                </Button>
                <Button size="sm" variant="outline" onClick={() => applyImagePreset("webfast")}>
                  {t("presetWebFast")}
                </Button>
              </div>

              <div className="studio-split">
                <div className="studio-stage">
                  <FileDropzone
                    compact={imageFiles.length > 0}
                    title={
                      imageFiles.length > 0
                        ? `${imageFiles.length} ${imageFiles.length === 1 ? imageFiles[0].name : "images queued"}`
                        : t("chooseFiles")
                    }
                    subtitle="PNG · JPG · WebP · SVG · TIFF · TGA · QOI · ICO · GIF · BMP"
                    buttonLabel={t("chooseFiles")}
                    accept="image/*,.svg,.tga,.qoi,.ppm,.pnm,.tiff,.tif"
                    multiple
                    badges={
                      imageFiles.length === 0
                        ? ["Lossless PNG", "TinyPNG 8-bit", "Lanczos 4K", "Real EXIF"]
                        : undefined
                    }
                    onFiles={(files) => {
                      void readBrowserFiles(files).then((loaded) => {
                        setImageFiles((prev) => [...prev, ...loaded]);
                        setImageResults([]);
                      });
                    }}
                  />

                  {imageFiles.length > 0 && (
                    <div className="action-bar">
                      <Button
                        size="sm"
                        variant={showVisualCrop ? "secondary" : "outline"}
                        disabled={busy}
                        onClick={() => setShowVisualCrop((v) => !v)}
                      >
                        <Crop size={14} />
                        {t("visualCropToggle")}
                      </Button>
                      <Button
                        size="sm"
                        variant="outline"
                        disabled={busy}
                        onClick={() => void runInspectImageMeta()}
                      >
                        <Info size={14} />
                        {t("inspectMetaBtn")}
                      </Button>
                      <Button
                        size="sm"
                        variant="outline"
                        disabled={busy}
                        onClick={() => void runImageOcr()}
                      >
                        <ScanText size={14} />
                        {ocrProgress !== null
                          ? t("ocrRunning", { pct: ocrProgress })
                          : t("ocrRunButton")}
                      </Button>
                      <Button
                        size="sm"
                        variant="outline"
                        disabled={busy}
                        onClick={() => void runFaviconPack()}
                      >
                        <Sparkles size={14} />
                        {t("faviconPack")}
                      </Button>
                      {imageResults.length > 1 && (
                        <Button
                          size="sm"
                          variant="outline"
                          disabled={busy}
                          onClick={() => void downloadImagesAsZip()}
                        >
                          <Archive size={14} />
                          {t("downloadZip")}
                        </Button>
                      )}
                      <Button
                        size="sm"
                        variant="ghost"
                        onClick={() => {
                          setImageFiles([]);
                          setImageResults([]);
                          setCropRect(null);
                          setImageOcrText("");
                          setImageMetaReport(null);
                        }}
                      >
                        <Trash2 size={14} />
                        {t("clear")}
                      </Button>
                    </div>
                  )}

                  {showVisualCrop && cropPreviewUrl && (
                    <ImageCropPreview
                      imageUrl={cropPreviewUrl}
                      crop={cropRect}
                      onChange={setCropRect}
                    />
                  )}

                  {imageMetaReport && (
                    <div className="card">
                      <span className="eyebrow">{t("metaReportTitle")}</span>
                      <div className="meta-summary-grid">
                        <span className="format-badge">
                          {imageMetaReport.format} · {imageMetaReport.width}×{imageMetaReport.height}
                        </span>
                        <span className="format-badge">
                          {imageMetaReport.colorType} · {formatBytes(imageMetaReport.fileSize)}
                        </span>
                        {imageMetaReport.camera && (
                          <span className="format-badge">{imageMetaReport.camera}</span>
                        )}
                        {imageMetaReport.dateTaken && (
                          <span className="format-badge">{imageMetaReport.dateTaken}</span>
                        )}
                        {imageMetaReport.gpsCoordinates && (
                          <span className="format-badge">GPS: {imageMetaReport.gpsCoordinates}</span>
                        )}
                      </div>
                      {imageMetaReport.entries.length === 0 ? (
                        <p className="muted">{t("metaNoExif")}</p>
                      ) : (
                        <div className="table-scroll">
                          <table className="meta-table">
                            <thead>
                              <tr>
                                <th>Group</th>
                                <th>Tag</th>
                                <th>Value</th>
                              </tr>
                            </thead>
                            <tbody>
                              {imageMetaReport.entries.map((entry, idx) => (
                                <tr key={idx}>
                                  <td>{entry.group}</td>
                                  <td>
                                    <strong>{entry.tag}</strong>
                                  </td>
                                  <td>
                                    <code>{entry.value}</code>
                                  </td>
                                </tr>
                              ))}
                            </tbody>
                          </table>
                        </div>
                      )}
                    </div>
                  )}

                  {imageOcrText && (
                    <div className="code-pane">
                      <div className="code-pane-header">
                        <span>{t("ocrResultLabel")}</span>
                      </div>
                      <textarea rows={6} readOnly value={imageOcrText} />
                    </div>
                  )}

                  {imageResults.length > 0 && (
                    <div className="results-grid">
                      {imageResults.map((item) => {
                        const pct = savingsPercent(item.output.originalSize, item.output.outputSize);
                        return (
                          <article className="card result-card" key={item.id}>
                            <ImageCompareSlider
                              beforeUrl={item.beforeUrl}
                              afterUrl={item.afterUrl}
                              beforeSize={item.output.originalSize}
                              afterSize={item.output.outputSize}
                              alt={item.outputName}
                            />
                            <div className="result-meta">
                              <strong>{item.outputName}</strong>
                              <small className="muted">
                                {item.output.width}×{item.output.height} ·{" "}
                                {pct >= 0
                                  ? t("savedPct", { pct })
                                  : t("largerPct", { pct: Math.abs(pct) })}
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
                            <Button
                              size="sm"
                              variant="outline"
                              onClick={() =>
                                downloadBytes(item.output.bytes, item.outputName, item.output.mime)
                              }
                            >
                              <Download size={14} />
                              {t("download")}
                            </Button>
                          </article>
                        );
                      })}
                    </div>
                  )}
                </div>

                <aside className="card studio-inspector">
                  <div className="inspector-group">
                    <span className="eyebrow">{t("targetFormat")}</span>
                    <div className="inspector-row-2">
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
                        <span>{t("compressionMode")}</span>
                        <select
                          value={compressionMode}
                          onChange={(e) => setCompressionMode(e.target.value as CompressionMode)}
                        >
                          <option value="lossless">{t("modeLossless")}</option>
                          <option value="balanced">{t("modeBalanced")}</option>
                          <option value="max">{t("modeMax")}</option>
                        </select>
                      </label>
                    </div>
                    <SliderField
                      label={t("quality")}
                      valueLabel={`${quality}%`}
                      value={quality}
                      min={15}
                      max={100}
                      onChange={setQuality}
                    />
                    <div className="inspector-row-2">
                      <label className="field">
                        <span>{t("targetMaxKb")}</span>
                        <input
                          type="number"
                          min={1}
                          placeholder="Auto"
                          value={targetMaxKb}
                          onChange={(e) => setTargetMaxKb(e.target.value)}
                        />
                      </label>
                      <label className="field">
                        <span>{t("bgFillLabel")}</span>
                        <input
                          type="color"
                          value={backgroundHex}
                          onChange={(e) => setBackgroundHex(e.target.value)}
                        />
                      </label>
                    </div>
                  </div>

                  <div className="inspector-group">
                    <span className="eyebrow">{t("upscaleFactor")}</span>
                    <div className="inspector-row-2">
                      <label className="field">
                        <span>{t("upscaleFactor")}</span>
                        <select
                          value={scaleFactor}
                          onChange={(e) => setScaleFactor(Number(e.target.value))}
                        >
                          <option value={0.5}>0.5x</option>
                          <option value={1}>1x (Original)</option>
                          <option value={1.5}>1.5x</option>
                          <option value={2}>2x (HD)</option>
                          <option value={3}>3x</option>
                          <option value={4}>4x (4K)</option>
                        </select>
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
                    </div>
                    <div className="inspector-row-2">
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
                    </div>
                    <SliderField
                      label={t("svgScale")}
                      valueLabel={`${svgScale}x`}
                      value={svgScale}
                      min={1}
                      max={6}
                      step={0.5}
                      onChange={setSvgScale}
                    />
                  </div>

                  <div className="inspector-group">
                    <span className="eyebrow">{t("autoEnhanceHd")}</span>
                    <SwitchRow
                      checked={autoEnhance}
                      onCheckedChange={setAutoEnhance}
                      label={t("autoEnhanceHd")}
                    />
                    <SwitchRow
                      checked={preserveAspect}
                      onCheckedChange={setPreserveAspect}
                      label={t("preserveAspect")}
                    />
                    <div className="inspector-row-2">
                      <SwitchRow checked={flipH} onCheckedChange={setFlipH} label={t("flipH")} />
                      <SwitchRow checked={flipV} onCheckedChange={setFlipV} label={t("flipV")} />
                    </div>
                    <SwitchRow
                      checked={grayscale}
                      onCheckedChange={setGrayscale}
                      label={t("grayscale")}
                    />
                    <SliderField
                      label={t("sharpenLabel")}
                      valueLabel={`${sharpen}%`}
                      value={sharpen}
                      min={0}
                      max={100}
                      onChange={setSharpen}
                    />
                    <SliderField
                      label={t("denoiseLabel")}
                      valueLabel={`${denoise}%`}
                      value={denoise}
                      min={0}
                      max={100}
                      onChange={setDenoise}
                    />
                    <SliderField
                      label={t("brightnessLabel")}
                      valueLabel={`${brightness}`}
                      value={brightness}
                      min={-50}
                      max={50}
                      onChange={setBrightness}
                    />
                    <SliderField
                      label={t("contrastLabel")}
                      valueLabel={`${contrast}`}
                      value={contrast}
                      min={-50}
                      max={50}
                      onChange={setContrast}
                    />
                    <SliderField
                      label={t("saturationLabel")}
                      valueLabel={`${saturation}%`}
                      value={saturation}
                      min={-100}
                      max={100}
                      onChange={setSaturation}
                    />
                  </div>

                  <Button
                    variant="primary"
                    size="lg"
                    className="full-width"
                    disabled={busy || imageFiles.length === 0}
                    onClick={() => void runImageBatch()}
                  >
                    {busy ? <LoaderCircle size={16} className="spin" /> : <ImageIcon size={16} />}
                    {busy ? t("converting") : `${t("convertAll")} (${imageFiles.length})`}
                  </Button>
                </aside>
              </div>
            </section>
          )}

          {tab === "pdf" && (
            <section className="tool-section">
              <header className="section-header">
                <h1>{t("pdfTitle")}</h1>
                <p className="muted">{t("pdfHint")}</p>
              </header>

              <FileDropzone
                compact={pdfFiles.length > 0}
                title={
                  primaryPdf
                    ? `${primaryPdf.file.name}${primaryPdf.info ? ` · ${t("pagesCount", { count: primaryPdf.info.pageCount })}` : ""}`
                    : t("chooseFiles")
                }
                subtitle={pdfMode === "images" ? "PNG · JPG · WebP · SVG" : "PDF · 100% Local"}
                buttonLabel={t("chooseFiles")}
                accept={pdfMode === "images" ? "image/*" : "application/pdf,.pdf"}
                multiple={pdfMode === "merge" || pdfMode === "images"}
                badges={
                  pdfFiles.length === 0
                    ? ["Merge", "Sign & Redact", "AES-128", "PDF → Word"]
                    : undefined
                }
                onFiles={(files) => {
                  void readBrowserFiles(files).then(addPdfInputFiles);
                }}
              />

              {pdfMode === "toImages" && (
                <div className="card controls-grid">
                  <label className="field">
                    <span>{t("pagesLabel")}</span>
                    <input
                      value={renderRange}
                      onChange={(e) => setRenderRange(e.target.value)}
                    />
                  </label>
                  <label className="field">
                    <span>{t("targetFormat")}</span>
                    <select
                      value={renderFormat}
                      onChange={(e) => setRenderFormat(e.target.value as "png" | "jpeg" | "webp")}
                    >
                      <option value="png">PNG</option>
                      <option value="jpeg">JPEG</option>
                      <option value="webp">WEBP</option>
                    </select>
                  </label>
                  <label className="field">
                    <span>{t("dpiScale")}: {renderScale}x</span>
                    <select
                      value={renderScale}
                      onChange={(e) => setRenderScale(Number(e.target.value))}
                    >
                      <option value={1}>1x (72 DPI)</option>
                      <option value={1.5}>1.5x (108 DPI)</option>
                      <option value={2}>2x (144 DPI)</option>
                      <option value={3}>3x (216 DPI)</option>
                    </select>
                  </label>
                </div>
              )}

              {(pdfMode === "merge" || pdfMode === "images") && (
                <>
                  {pdfFiles.length > 0 && (
                    <ul className="file-list card">
                      {pdfFiles.map((entry, idx) => (
                        <li key={entry.file.id}>
                          <span>
                            <strong>{entry.file.name}</strong>
                            <small className="muted">
                              {formatBytes(entry.file.bytes.length)}
                              {entry.info
                                ? ` · ${t("pagesCount", { count: entry.info.pageCount })}`
                                : ""}
                            </small>
                          </span>
                          <div className="action-bar">
                            <button
                              type="button"
                              className="icon-button"
                              disabled={idx === 0}
                              onClick={() =>
                                setPdfFiles((prev) => {
                                  const copy = [...prev];
                                  [copy[idx - 1], copy[idx]] = [copy[idx], copy[idx - 1]];
                                  return copy;
                                })
                              }
                            >
                              <ArrowLeft size={14} />
                            </button>
                            <button
                              type="button"
                              className="icon-button"
                              disabled={idx === pdfFiles.length - 1}
                              onClick={() =>
                                setPdfFiles((prev) => {
                                  const copy = [...prev];
                                  [copy[idx], copy[idx + 1]] = [copy[idx + 1], copy[idx]];
                                  return copy;
                                })
                              }
                            >
                              <ArrowRight size={14} />
                            </button>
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
                          </div>
                        </li>
                      ))}
                    </ul>
                  )}
                  <div className="action-bar">
                    <button
                      type="button"
                      className="primary-button"
                      disabled={busy || pdfFiles.length === 0}
                      onClick={() => void runPdfMergeOrImages()}
                    >
                      {busy ? <LoaderCircle size={16} className="spin" /> : <FileText size={16} />}
                      {t(pdfMode === "merge" ? "runPdfMerge" : "runImagesToPdf")}
                    </button>
                  </div>
                </>
              )}

              {pdfMode === "organize" && orgPages.length > 0 && (
                <>
                  <div className="thumb-grid">
                    {orgPages.map((pg, idx) => (
                      <article
                        className={`card thumb-card ${pg.keep ? "" : "skipped"}`}
                        key={`${pg.page}-${idx}`}
                      >
                        <img
                          className="pdf-thumb"
                          src={pg.dataUrl}
                          alt={`Page ${pg.page}`}
                          style={{ transform: `rotate(${pg.rotation}deg)` }}
                        />
                        <div className="thumb-footer">
                          <strong>#{pg.page}</strong>
                          <div className="thumb-controls">
                            <button
                              type="button"
                              className="icon-button"
                              disabled={idx === 0}
                              onClick={() =>
                                setOrgPages((prev) => {
                                  const copy = [...prev];
                                  [copy[idx - 1], copy[idx]] = [copy[idx], copy[idx - 1]];
                                  return copy;
                                })
                              }
                            >
                              <ArrowLeft size={13} />
                            </button>
                            <button
                              type="button"
                              className="icon-button"
                              disabled={idx === orgPages.length - 1}
                              onClick={() =>
                                setOrgPages((prev) => {
                                  const copy = [...prev];
                                  [copy[idx], copy[idx + 1]] = [copy[idx + 1], copy[idx]];
                                  return copy;
                                })
                              }
                            >
                              <ArrowRight size={13} />
                            </button>
                            <button
                              type="button"
                              className="icon-button"
                              onClick={() =>
                                setOrgPages((prev) =>
                                  prev.map((item, i) =>
                                    i === idx
                                      ? { ...item, rotation: (item.rotation + 90) % 360 }
                                      : item,
                                  ),
                                )
                              }
                            >
                              <RotateCw size={13} />
                            </button>
                            <button
                              type="button"
                              className="action-button"
                              onClick={() =>
                                setOrgPages((prev) =>
                                  prev.map((item, i) =>
                                    i === idx ? { ...item, keep: !item.keep } : item,
                                  ),
                                )
                              }
                            >
                              {pg.keep ? t("keepPage") : t("removePage")}
                            </button>
                          </div>
                        </div>
                      </article>
                    ))}
                  </div>
                  <div className="action-bar">
                    <button
                      type="button"
                      className="primary-button"
                      disabled={busy}
                      onClick={() => void exportOrganizedPdf()}
                    >
                      <Download size={15} />
                      {t("runPdfOrganize")}
                    </button>
                  </div>
                </>
              )}

              {pdfMode === "editor" && primaryPdf && (
                <PdfEditor
                  filename={primaryPdf.file.name}
                  bytes={primaryPdf.file.bytes}
                  onError={setError}
                />
              )}

              {pdfMode === "toImages" && (
                <>
                  <div className="action-bar">
                    <button
                      type="button"
                      className="primary-button"
                      disabled={busy || !primaryPdf}
                      onClick={() => void runPdfToImages()}
                    >
                      {busy ? <LoaderCircle size={15} className="spin" /> : <ImageIcon size={15} />}
                      {t("runPdfToImages")}
                    </button>
                    {renderedPages.length > 1 && (
                      <button
                        type="button"
                        className="action-button"
                        onClick={() => void downloadRenderedPagesZip()}
                      >
                        <Archive size={15} />
                        {t("downloadZip")}
                      </button>
                    )}
                  </div>
                  {renderedPages.length > 0 && (
                    <div className="results-grid">
                      {renderedPages.map((pg) => (
                        <article className="card result-card" key={pg.page}>
                          <img className="result-thumb" src={pg.dataUrl} alt={`Page ${pg.page}`} />
                          <div className="result-meta">
                            <strong>
                              page-{pg.page}.{pg.extension}
                            </strong>
                            <small className="muted">
                              {pg.width}×{pg.height} · {formatBytes(pg.bytes.length)}
                            </small>
                          </div>
                          <button
                            type="button"
                            className="action-button"
                            onClick={() =>
                              downloadBytes(pg.bytes, `page-${pg.page}.${pg.extension}`, pg.mime)
                            }
                          >
                            <Download size={14} />
                            {t("download")}
                          </button>
                        </article>
                      ))}
                    </div>
                  )}
                </>
              )}

              {pdfMode === "tools" && primaryPdf && (
                <div className="tools-stack">
                  <div className="card">
                    <span className="eyebrow">{t("runPdfCompress")}</span>
                    <div className="controls-grid">
                      <label className="field">
                        <span>
                          {t("quality")}: {pdfCompressQuality}%
                        </span>
                        <input
                          type="range"
                          min={25}
                          max={90}
                          value={pdfCompressQuality}
                          onChange={(e) => setPdfCompressQuality(Number(e.target.value))}
                        />
                      </label>
                      <button
                        type="button"
                        className="primary-button"
                        disabled={busy}
                        onClick={() => void runPdfCompress()}
                      >
                        {t("runPdfCompress")}
                      </button>
                    </div>
                    {pdfCompressResult && (
                      <div className="action-bar" style={{ marginTop: "0.75rem" }}>
                        <span className="muted">
                          {formatBytes(pdfCompressResult.originalSize)} →{" "}
                          {formatBytes(pdfCompressResult.outputSize)} (
                          {savingsPercent(
                            pdfCompressResult.originalSize,
                            pdfCompressResult.outputSize,
                          )}
                          %)
                        </span>
                        <button
                          type="button"
                          className="action-button"
                          onClick={() =>
                            downloadBytes(
                              pdfCompressResult.bytes,
                              replaceExtension(primaryPdf.file.name, "compressed.pdf"),
                              "application/pdf",
                            )
                          }
                        >
                          <Download size={14} />
                          {t("download")}
                        </button>
                      </div>
                    )}
                  </div>

                  <div className="card">
                    <span className="eyebrow">{t("pdfExtraToolsTitle")}</span>
                    <div className="action-bar">
                      <button
                        type="button"
                        className="action-button"
                        disabled={busy}
                        onClick={() => void runSplitPdfAll()}
                      >
                        <Scissors size={15} />
                        {t("splitPdfAllBtn")}
                      </button>
                      <button
                        type="button"
                        className="action-button"
                        disabled={busy}
                        onClick={() => void runExtractPdfImages()}
                      >
                        <ImageIcon size={15} />
                        {t("extractPdfImagesBtn")}
                      </button>
                      <button
                        type="button"
                        className="action-button"
                        disabled={busy}
                        onClick={() => void runRepairPdf()}
                      >
                        <Wrench size={15} />
                        {t("repairPdfBtn")}
                      </button>
                    </div>
                  </div>

                  <div className="card">
                    <div className="card-header">
                      <span className="eyebrow">{t("pdfSecurityTitle")}</span>
                      {primaryPdf.info?.encrypted && (
                        <span className="format-badge">
                          <Lock size={12} /> {t("pdfEncryptedBadge")}
                        </span>
                      )}
                    </div>
                    <div className="controls-grid">
                      <label className="field">
                        <span>{t("pdfPasswordPlaceholder")}</span>
                        <input
                          type="password"
                          value={pdfPassword}
                          placeholder={t("pdfPasswordPlaceholder")}
                          onChange={(e) => setPdfPassword(e.target.value)}
                        />
                      </label>
                      <label className="field">
                        <span>{t("pdfOwnerPlaceholder")}</span>
                        <input
                          type="password"
                          value={pdfOwnerPassword}
                          placeholder={t("pdfOwnerPlaceholder")}
                          onChange={(e) => setPdfOwnerPassword(e.target.value)}
                        />
                      </label>
                    </div>
                    <div className="action-bar" style={{ marginTop: "0.75rem" }}>
                      <button
                        type="button"
                        className="primary-button"
                        disabled={busy || !pdfPassword.trim() || Boolean(primaryPdf.info?.encrypted)}
                        onClick={() => void runEncryptPdf()}
                      >
                        <Lock size={15} />
                        {t("lockPdfBtn")}
                      </button>
                      <button
                        type="button"
                        className="action-button"
                        disabled={busy || !pdfPassword.trim()}
                        onClick={() => void runDecryptPdf()}
                      >
                        <Unlock size={15} />
                        {t("unlockPdfBtn")}
                      </button>
                    </div>
                  </div>

                  <div className="card">
                    <span className="eyebrow">PDF → Word (.docx) / Markdown / OCR</span>
                    <div className="action-bar">
                      <button
                        type="button"
                        className="primary-button"
                        disabled={busy}
                        onClick={() => void runPdfToDocx()}
                      >
                        <FileText size={15} />
                        {t("runPdfToDocx")}
                      </button>
                      <button
                        type="button"
                        className="action-button"
                        disabled={busy}
                        onClick={() => void runPdfExtractText()}
                      >
                        <FileCode2 size={15} />
                        {t("runPdfExtractText")}
                      </button>
                      <button
                        type="button"
                        className="action-button"
                        disabled={busy}
                        onClick={() => void runPdfOcr()}
                      >
                        <ScanText size={15} />
                        {ocrProgress !== null
                          ? t("ocrRunning", { pct: ocrProgress })
                          : t("ocrRunButton")}
                      </button>
                    </div>
                    {pdfDocxWarnings.map((w, i) => (
                      <p key={i} className="warning-banner" style={{ marginTop: "0.65rem" }}>
                        <AlertTriangle size={14} />
                        {w}
                      </p>
                    ))}
                    {pdfExtracted && (
                      <div style={{ marginTop: "0.75rem" }}>
                        {pdfExtracted.warnings.map((w, i) => (
                          <p key={i} className="warning-banner" style={{ marginBottom: "0.5rem" }}>
                            <AlertTriangle size={14} />
                            {w}
                          </p>
                        ))}
                        <label className="field">
                          <textarea
                            rows={8}
                            readOnly
                            value={pdfExtracted.pages
                              .map((p, i) => `## Page ${i + 1}\n\n${p}`)
                              .join("\n\n---\n\n")}
                          />
                        </label>
                      </div>
                    )}
                  </div>

                  <div className="card">
                    <span className="eyebrow">{t("runPdfMetadata")}</span>
                    <div className="controls-grid">
                      <label className="field">
                        <span>{t("pdfTitleField")}</span>
                        <input value={metaTitle} onChange={(e) => setMetaTitle(e.target.value)} />
                      </label>
                      <label className="field">
                        <span>{t("pdfAuthorField")}</span>
                        <input value={metaAuthor} onChange={(e) => setMetaAuthor(e.target.value)} />
                      </label>
                      <label className="field">
                        <span>{t("pdfSubjectField")}</span>
                        <input
                          value={metaSubject}
                          onChange={(e) => setMetaSubject(e.target.value)}
                        />
                      </label>
                    </div>
                    <div className="action-bar" style={{ marginTop: "0.75rem" }}>
                      <button
                        type="button"
                        className="primary-button"
                        disabled={busy}
                        onClick={() => void runSavePdfMetadata(false)}
                      >
                        {t("runPdfMetadata")}
                      </button>
                      <button
                        type="button"
                        className="action-button"
                        disabled={busy}
                        onClick={() => void runSavePdfMetadata(true)}
                      >
                        {t("stripMetadata")}
                      </button>
                    </div>
                  </div>
                </div>
              )}
            </section>
          )}

          {tab === "archive" && (
            <section className="tool-section">
              <header className="section-header">
                <h1>{t("archiveTitle")}</h1>
                <p className="muted">{t("archiveHint")}</p>
              </header>

              {archiveMode === "create" ? (
                <div className="studio-split">
                  <div className="studio-stage">
                    <FileDropzone
                      compact={archiveInputs.length > 0}
                      title={
                        archiveInputs.length > 0
                          ? `${archiveInputs.length} files ready to archive`
                          : t("chooseFiles")
                      }
                      subtitle="ZIP · Deflate 0–9 · Zip-Slip Safe"
                      buttonLabel={t("chooseFiles")}
                      multiple
                      badges={archiveInputs.length === 0 ? ["ZIP", "Brotli .br", "100% Local"] : undefined}
                      onFiles={(files) => {
                        void readBrowserFiles(files).then((loaded) =>
                          setArchiveInputs((prev) => [...prev, ...loaded]),
                        );
                      }}
                    />
                    {archiveInputs.length > 0 && (
                      <ul className="file-list card">
                        {archiveInputs.map((item) => (
                          <li key={item.id}>
                            <span>
                              <strong>{item.name}</strong>
                              <small className="muted">{formatBytes(item.bytes.length)}</small>
                            </span>
                            <Button
                              size="icon"
                              variant="ghost"
                              onClick={() =>
                                setArchiveInputs((prev) => prev.filter((x) => x.id !== item.id))
                              }
                            >
                              <Trash2 size={14} />
                            </Button>
                          </li>
                        ))}
                      </ul>
                    )}
                  </div>
                  <aside className="card studio-inspector">
                    <div className="inspector-group">
                      <span className="eyebrow">{t("compressionLevel")}</span>
                      <SliderField
                        label={t("compressionLevel")}
                        valueLabel={`${compressionLevel} / 9`}
                        value={compressionLevel}
                        min={0}
                        max={9}
                        onChange={setCompressionLevel}
                      />
                    </div>
                    <Button
                      variant="primary"
                      size="lg"
                      className="full-width"
                      disabled={busy || archiveInputs.length === 0}
                      onClick={() => void runCreateZip()}
                    >
                      <Archive size={16} />
                      {t("buildZip")}
                    </Button>
                  </aside>
                </div>
              ) : (
                <>
                  <FileDropzone
                    compact={Boolean(zipFile)}
                    title={zipFile ? zipFile.name : `${t("chooseFiles")} (.zip)`}
                    subtitle="Safe inspection with Zip-Slip path guard"
                    buttonLabel={t("chooseFiles")}
                    accept=".zip,application/zip"
                    onFiles={(files) => {
                      void readBrowserFiles(files).then((loaded) => {
                        if (loaded[0]) void handleInspectZip(loaded[0]);
                      });
                    }}
                  />
                  {zipEntries.length > 0 && (
                    <ul className="file-list card">
                      {zipEntries.map((entry) => (
                        <li key={entry.name}>
                          <span>
                            <strong>{entry.name}</strong>
                            <small className="muted">
                              {formatBytes(entry.uncompressedSize)} →{" "}
                              {formatBytes(entry.compressedSize)}
                            </small>
                          </span>
                          {!entry.safePath && <span className="warn-text">{t("unsafePath")}</span>}
                        </li>
                      ))}
                    </ul>
                  )}
                  {zipFile && (
                    <div className="action-bar">
                      <Button variant="primary" disabled={busy} onClick={() => void runExtractZip()}>
                        <Download size={16} />
                        {t("extractAll")}
                      </Button>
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
                          <Button
                            size="sm"
                            variant="outline"
                            onClick={() =>
                              downloadBytes(
                                file.bytes,
                                file.name.split("/").pop() || file.name,
                                "application/octet-stream",
                              )
                            }
                          >
                            <Download size={14} />
                            {t("download")}
                          </Button>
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

              {dataMode === "codecs" ? (
                <CodecStudio onError={setError} />
              ) : (
                <>
                  {dataMode === "structured" && (
                <div className="card toolbar-card">
                  <div className="toolbar-fields">
                    <label className="field field-inline">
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
                    <label className="field field-inline">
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
                    <SwitchRow
                      checked={pretty}
                      onCheckedChange={setPretty}
                      label={t("prettyPrint")}
                    />
                  </div>
                  <Button
                    variant="primary"
                    disabled={busy || !dataInput.trim()}
                    onClick={() => void runDataConvert()}
                  >
                    <FileCode2 size={15} />
                    {t("convert")}
                  </Button>
                </div>
              )}

              <div className="split-editors">
                <div className="code-pane">
                  <div className="code-pane-header">
                    <span>{t("inputLabel")}</span>
                    <small className="muted">{dataInput.length} chars</small>
                  </div>
                  <textarea
                    rows={12}
                    spellCheck={false}
                    value={dataInput}
                    onChange={(e) => setDataInput(e.target.value)}
                  />
                </div>
                <div className="code-pane">
                  <div className="code-pane-header">
                    <span>{t("outputLabel")}</span>
                    {dataOutput && (
                      <Button
                        size="sm"
                        variant="ghost"
                        onClick={() => {
                          void navigator.clipboard.writeText(dataOutput).then(() => {
                            setCopied(true);
                            setTimeout(() => setCopied(false), 1500);
                          });
                        }}
                      >
                        {copied ? <Check size={13} /> : <Copy size={13} />}
                        {t(copied ? "copied" : "copy")}
                      </Button>
                    )}
                  </div>
                  <textarea rows={12} readOnly spellCheck={false} value={dataOutput} />
                </div>
              </div>

              {dataMode === "markdown" && (
                <div className="action-bar">
                  <Button
                    variant="primary"
                    disabled={busy || !dataInput.trim()}
                    onClick={() => void runDataConvert()}
                  >
                    <FileCode2 size={15} />
                    {t("convert")}
                  </Button>
                  <Button
                    variant="outline"
                    disabled={busy || !dataInput.trim()}
                    onClick={() => void exportMarkdownDoc("pdf")}
                  >
                    <FileText size={15} />
                    {t("exportPdf")}
                  </Button>
                  <Button
                    variant="outline"
                    disabled={busy || !dataInput.trim()}
                    onClick={() => void exportMarkdownDoc("docx")}
                  >
                    <Download size={15} />
                    {t("exportDocx")}
                  </Button>
                </div>
              )}
                </>
              )}
            </section>
          )}

          {tab === "pipelines" && <PipelineRunner onError={setError} />}
        </div>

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
                <Icon size={17} />
                <span>{item.label}</span>
              </button>
            );
          })}
        </nav>
      </main>

      <PreferencesModal open={prefsOpen} onOpenChange={setPrefsOpen} runtimeLabel={runtimeLabel} />
    </div>
  );
}
