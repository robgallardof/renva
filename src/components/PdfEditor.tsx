import { useEffect, useRef, useState, type PointerEvent } from "react";
import { useTranslation } from "react-i18next";
import {
  ChevronLeft,
  ChevronRight,
  Download,
  Eraser,
  Highlighter,
  LoaderCircle,
  PenTool,
  Square,
  Type,
  Undo2,
} from "lucide-react";
import { engine } from "../engine";
import type { RectAnnotation, StrokeAnnotation, TextAnnotation } from "../engine/types";
import { downloadBytes, replaceExtension } from "../lib/format";
import { renderPdfPageToCanvas } from "../lib/pdf-render";
import { SwitchRow } from "./ui/Switch";

type EditorTool = "text" | "highlight" | "draw" | "redact";

type Props = {
  filename: string;
  bytes: Uint8Array;
  onError: (message: string) => void;
};

export default function PdfEditor({ filename, bytes, onError }: Props) {
  const { t } = useTranslation();
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const overlayRef = useRef<SVGSVGElement>(null);

  const [pageNum, setPageNum] = useState(1);
  const [totalPages, setTotalPages] = useState(1);
  const [tool, setTool] = useState<EditorTool>("draw");
  const [color, setColor] = useState("#1d4ed8");
  const [textDraft, setTextDraft] = useState("Approved");
  const [fontSize, setFontSize] = useState(16);
  const [watermarkText, setWatermarkText] = useState("");
  const [addPageNumbers, setAddPageNumbers] = useState(false);

  const [texts, setTexts] = useState<TextAnnotation[]>([]);
  const [rects, setRects] = useState<RectAnnotation[]>([]);
  const [strokes, setStrokes] = useState<StrokeAnnotation[]>([]);
  const [history, setHistory] = useState<("text" | "rect" | "stroke")[]>([]);

  const [activeStroke, setActiveStroke] = useState<[number, number][] | null>(null);
  const [dragOrigin, setDragOrigin] = useState<[number, number] | null>(null);
  const [dragCurrent, setDragCurrent] = useState<[number, number] | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    setPageNum(1);
    setTexts([]);
    setRects([]);
    setStrokes([]);
    setHistory([]);
  }, [bytes]);

  useEffect(() => {
    let active = true;
    const canvas = canvasRef.current;
    if (!canvas) return;
    void renderPdfPageToCanvas(bytes, pageNum, canvas, 1.4)
      .then((meta) => {
        if (active) setTotalPages(meta.totalPages);
      })
      .catch((err) => {
        if (active) onError(err instanceof Error ? err.message : String(err));
      });
    return () => {
      active = false;
    };
  }, [bytes, pageNum, onError]);

  function getNormalizedPoint(event: PointerEvent<SVGSVGElement>): [number, number] {
    const bounds = overlayRef.current!.getBoundingClientRect();
    const x = Math.min(1, Math.max(0, (event.clientX - bounds.left) / Math.max(1, bounds.width)));
    const y = Math.min(1, Math.max(0, (event.clientY - bounds.top) / Math.max(1, bounds.height)));
    return [x, y];
  }

  function handlePointerDown(event: PointerEvent<SVGSVGElement>) {
    event.currentTarget.setPointerCapture(event.pointerId);
    const pt = getNormalizedPoint(event);
    if (tool === "text") {
      if (!textDraft.trim()) return;
      setTexts((prev) => [
        ...prev,
        { page: pageNum, xNorm: pt[0], yNorm: pt[1], text: textDraft.trim(), fontSize, colorHex: color },
      ]);
      setHistory((prev) => [...prev, "text"]);
      return;
    }
    if (tool === "draw") {
      setActiveStroke([pt]);
      return;
    }
    setDragOrigin(pt);
    setDragCurrent(pt);
  }

  function handlePointerMove(event: PointerEvent<SVGSVGElement>) {
    const pt = getNormalizedPoint(event);
    if (activeStroke) {
      setActiveStroke((prev) => (prev ? [...prev, pt] : [pt]));
    } else if (dragOrigin) {
      setDragCurrent(pt);
    }
  }

  function handlePointerUp() {
    if (activeStroke && activeStroke.length >= 2) {
      setStrokes((prev) => [
        ...prev,
        { page: pageNum, points: activeStroke, colorHex: color, width: 2.5 },
      ]);
      setHistory((prev) => [...prev, "stroke"]);
    }
    setActiveStroke(null);

    if (dragOrigin && dragCurrent) {
      const xNorm = Math.min(dragOrigin[0], dragCurrent[0]);
      const yNorm = Math.min(dragOrigin[1], dragCurrent[1]);
      const wNorm = Math.abs(dragCurrent[0] - dragOrigin[0]);
      const hNorm = Math.abs(dragCurrent[1] - dragOrigin[1]);
      if (wNorm > 0.008 && hNorm > 0.008) {
        setRects((prev) => [
          ...prev,
          {
            page: pageNum,
            xNorm,
            yNorm,
            wNorm,
            hNorm,
            colorHex: tool === "redact" ? "#000000" : "#ffe066",
            redact: tool === "redact",
          },
        ]);
        setHistory((prev) => [...prev, "rect"]);
      }
    }
    setDragOrigin(null);
    setDragCurrent(null);
  }

  function undo() {
    const last = history.at(-1);
    if (!last) return;
    setHistory((prev) => prev.slice(0, -1));
    if (last === "text") setTexts((prev) => prev.slice(0, -1));
    if (last === "rect") setRects((prev) => prev.slice(0, -1));
    if (last === "stroke") setStrokes((prev) => prev.slice(0, -1));
  }

  function clearPage() {
    setTexts((prev) => prev.filter((item) => item.page !== pageNum));
    setRects((prev) => prev.filter((item) => item.page !== pageNum));
    setStrokes((prev) => prev.filter((item) => item.page !== pageNum));
  }

  async function exportEditedPdf() {
    setSaving(true);
    onError("");
    try {
      const output = await engine.applyPdfAnnotations(bytes, {
        texts,
        rects,
        strokes,
        watermark: watermarkText.trim()
          ? { text: watermarkText.trim(), fontSize: 42, colorHex: "#888888" }
          : undefined,
        addPageNumbers,
      });
      downloadBytes(output, replaceExtension(filename, "annotated.pdf"), "application/pdf");
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  }

  const pageTexts = texts.filter((item) => item.page === pageNum);
  const pageRects = rects.filter((item) => item.page === pageNum);
  const pageStrokes = strokes.filter((item) => item.page === pageNum);

  return (
    <div className="pdf-editor">
      <div className="card editor-toolbar-card">
        <div className="ui-tabs-list" role="toolbar" aria-label="PDF tools">
          {(
            [
              ["draw", PenTool, "pdfToolDraw"],
              ["text", Type, "pdfToolText"],
              ["highlight", Highlighter, "pdfToolHighlight"],
              ["redact", Square, "pdfToolRedact"],
            ] as const
          ).map(([id, Icon, labelKey]) => (
            <button
              key={id}
              type="button"
              data-state={tool === id ? "active" : "inactive"}
              className="ui-tabs-trigger"
              onClick={() => setTool(id)}
            >
              <Icon size={14} />
              <span>{t(labelKey)}</span>
            </button>
          ))}
        </div>

        <div className="controls-grid">
          <label className="field">
            <span>{t("colorLabel")}</span>
            <input type="color" value={color} onChange={(e) => setColor(e.target.value)} />
          </label>
          {tool === "text" && (
            <>
              <label className="field">
                <span>{t("pdfTextLabel")}</span>
                <input value={textDraft} onChange={(e) => setTextDraft(e.target.value)} />
              </label>
              <label className="field">
                <span>{t("fontSizeLabel")}</span>
                <input
                  type="number"
                  min={8}
                  max={72}
                  value={fontSize}
                  onChange={(e) => setFontSize(Number(e.target.value))}
                />
              </label>
            </>
          )}
          <label className="field">
            <span>{t("watermarkLabel")}</span>
            <input
              value={watermarkText}
              placeholder={t("watermarkPlaceholder")}
              onChange={(e) => setWatermarkText(e.target.value)}
            />
          </label>
          <SwitchRow
            checked={addPageNumbers}
            onCheckedChange={setAddPageNumbers}
            label={t("pageNumbersLabel")}
          />
        </div>

        <div className="action-bar">
          <button
            type="button"
            className="action-button"
            disabled={pageNum <= 1}
            onClick={() => setPageNum((p) => Math.max(1, p - 1))}
          >
            <ChevronLeft size={15} />
          </button>
          <span className="page-counter">
            {pageNum} / {totalPages}
          </span>
          <button
            type="button"
            className="action-button"
            disabled={pageNum >= totalPages}
            onClick={() => setPageNum((p) => Math.min(totalPages, p + 1))}
          >
            <ChevronRight size={15} />
          </button>
          <button
            type="button"
            className="action-button"
            disabled={history.length === 0}
            onClick={undo}
          >
            <Undo2 size={14} />
            {t("undo")}
          </button>
          <button type="button" className="action-button" onClick={clearPage}>
            <Eraser size={14} />
            {t("clearPage")}
          </button>
          <button
            type="button"
            className="primary-button"
            disabled={saving}
            onClick={() => void exportEditedPdf()}
          >
            {saving ? <LoaderCircle size={15} className="spin" /> : <Download size={15} />}
            {t("exportEditedPdf")}
          </button>
        </div>
      </div>

      <div className="pdf-stage-wrap card">
        <div className="pdf-stage">
          <canvas ref={canvasRef} className="pdf-canvas" />
          <svg
            ref={overlayRef}
            className={`pdf-overlay tool-${tool}`}
            viewBox="0 0 100 100"
            preserveAspectRatio="none"
            onPointerDown={handlePointerDown}
            onPointerMove={handlePointerMove}
            onPointerUp={handlePointerUp}
          >
            {pageRects.map((rect, i) => (
              <rect
                key={`r-${i}`}
                x={rect.xNorm * 100}
                y={rect.yNorm * 100}
                width={rect.wNorm * 100}
                height={rect.hNorm * 100}
                fill={rect.redact ? "#000000" : rect.colorHex}
                fillOpacity={rect.redact ? 1 : 0.35}
              />
            ))}
            {dragOrigin && dragCurrent && (
              <rect
                x={Math.min(dragOrigin[0], dragCurrent[0]) * 100}
                y={Math.min(dragOrigin[1], dragCurrent[1]) * 100}
                width={Math.abs(dragCurrent[0] - dragOrigin[0]) * 100}
                height={Math.abs(dragCurrent[1] - dragOrigin[1]) * 100}
                fill={tool === "redact" ? "#000000" : "#ffe066"}
                fillOpacity={tool === "redact" ? 0.85 : 0.35}
                stroke={tool === "redact" ? "#e06c75" : "#d97706"}
                strokeWidth={0.35}
              />
            )}
            {pageStrokes.map((stroke, i) => (
              <polyline
                key={`s-${i}`}
                fill="none"
                stroke={stroke.colorHex}
                strokeWidth={0.45}
                strokeLinecap="round"
                strokeLinejoin="round"
                points={stroke.points.map(([x, y]) => `${x * 100},${y * 100}`).join(" ")}
              />
            ))}
            {activeStroke && activeStroke.length >= 2 && (
              <polyline
                fill="none"
                stroke={color}
                strokeWidth={0.45}
                strokeLinecap="round"
                strokeLinejoin="round"
                points={activeStroke.map(([x, y]) => `${x * 100},${y * 100}`).join(" ")}
              />
            )}
            {pageTexts.map((txt, i) => (
              <text
                key={`t-${i}`}
                x={txt.xNorm * 100}
                y={txt.yNorm * 100 + 2.2}
                fill={txt.colorHex}
                fontSize={Math.max(1.8, txt.fontSize * 0.14)}
                fontFamily="sans-serif"
              >
                {txt.text}
              </text>
            ))}
          </svg>
        </div>
      </div>
    </div>
  );
}
