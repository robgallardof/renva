import { useEffect, useRef, useState, type PointerEvent } from "react";
import { useTranslation } from "react-i18next";
import { Crop, RotateCcw } from "lucide-react";
import type { CropRect } from "../engine/types";

type Props = {
  imageUrl: string;
  crop: CropRect | null;
  onChange: (crop: CropRect | null) => void;
};

type NormBox = { x: number; y: number; w: number; h: number };

export default function ImageCropPreview({ imageUrl, crop, onChange }: Props) {
  const { t } = useTranslation();
  const imgRef = useRef<HTMLImageElement>(null);
  const overlayRef = useRef<SVGSVGElement>(null);
  const [natural, setNatural] = useState<{ w: number; h: number }>({ w: 0, h: 0 });
  const [dragStart, setDragStart] = useState<[number, number] | null>(null);
  const [box, setBox] = useState<NormBox | null>(null);

  useEffect(() => {
    if (!crop) setBox(null);
  }, [crop]);

  function toPixelCrop(norm: NormBox, nat: { w: number; h: number }): CropRect | null {
    if (nat.w <= 0 || nat.h <= 0 || norm.w < 0.02 || norm.h < 0.02) return null;
    return {
      x: Math.round(norm.x * nat.w),
      y: Math.round(norm.y * nat.h),
      width: Math.max(1, Math.round(norm.w * nat.w)),
      height: Math.max(1, Math.round(norm.h * nat.h)),
    };
  }

  function getPoint(e: PointerEvent<SVGSVGElement>): [number, number] {
    const rect = overlayRef.current!.getBoundingClientRect();
    const x = Math.min(1, Math.max(0, (e.clientX - rect.left) / Math.max(1, rect.width)));
    const y = Math.min(1, Math.max(0, (e.clientY - rect.top) / Math.max(1, rect.height)));
    return [x, y];
  }

  function handleDown(e: PointerEvent<SVGSVGElement>) {
    e.currentTarget.setPointerCapture(e.pointerId);
    const pt = getPoint(e);
    setDragStart(pt);
    setBox({ x: pt[0], y: pt[1], w: 0, h: 0 });
  }

  function handleMove(e: PointerEvent<SVGSVGElement>) {
    if (!dragStart) return;
    const pt = getPoint(e);
    setBox({
      x: Math.min(dragStart[0], pt[0]),
      y: Math.min(dragStart[1], pt[1]),
      w: Math.abs(pt[0] - dragStart[0]),
      h: Math.abs(pt[1] - dragStart[1]),
    });
  }

  function handleUp() {
    if (box) {
      const px = toPixelCrop(box, natural);
      onChange(px);
      if (!px) setBox(null);
    }
    setDragStart(null);
  }

  function applyRatioPreset(ratioW: number, ratioH: number) {
    if (natural.w <= 0 || natural.h <= 0) return;
    const imgRatio = natural.w / natural.h;
    const targetRatio = ratioW / ratioH;
    let wNorm = 1;
    let hNorm = 1;
    if (imgRatio > targetRatio) {
      wNorm = targetRatio / imgRatio;
    } else {
      hNorm = imgRatio / targetRatio;
    }
    const next: NormBox = {
      x: (1 - wNorm) / 2,
      y: (1 - hNorm) / 2,
      w: wNorm,
      h: hNorm,
    };
    setBox(next);
    onChange(toPixelCrop(next, natural));
  }

  return (
    <div className="card crop-card">
      <div className="card-header">
        <div>
          <span className="eyebrow">
            <Crop size={12} /> {t("visualCropTitle")}
          </span>
          <small className="muted">
            {crop
              ? `${crop.width}×${crop.height} px @ (${crop.x}, ${crop.y})`
              : t("visualCropHint")}
          </small>
        </div>
        <div className="action-bar">
          <button type="button" className="action-button" onClick={() => applyRatioPreset(1, 1)}>
            1:1
          </button>
          <button type="button" className="action-button" onClick={() => applyRatioPreset(16, 9)}>
            16:9
          </button>
          <button type="button" className="action-button" onClick={() => applyRatioPreset(4, 3)}>
            4:3
          </button>
          <button type="button" className="action-button" onClick={() => applyRatioPreset(9, 16)}>
            9:16
          </button>
          {crop && (
            <button
              type="button"
              className="action-button"
              onClick={() => {
                setBox(null);
                onChange(null);
              }}
            >
              <RotateCcw size={13} />
              {t("resetCrop")}
            </button>
          )}
        </div>
      </div>
      <div className="crop-stage-wrap">
        <div className="crop-stage">
          <img
            ref={imgRef}
            src={imageUrl}
            alt="Crop preview"
            className="crop-img"
            onLoad={(e) => {
              const el = e.currentTarget;
              setNatural({ w: el.naturalWidth, h: el.naturalHeight });
            }}
          />
          <svg
            ref={overlayRef}
            className="crop-overlay"
            viewBox="0 0 100 100"
            preserveAspectRatio="none"
            onPointerDown={handleDown}
            onPointerMove={handleMove}
            onPointerUp={handleUp}
          >
            {box && box.w > 0.01 && box.h > 0.01 && (
              <>
                <rect x={0} y={0} width={100} height={box.y * 100} fill="rgba(0,0,0,0.52)" />
                <rect
                  x={0}
                  y={(box.y + box.h) * 100}
                  width={100}
                  height={(1 - box.y - box.h) * 100}
                  fill="rgba(0,0,0,0.52)"
                />
                <rect
                  x={0}
                  y={box.y * 100}
                  width={box.x * 100}
                  height={box.h * 100}
                  fill="rgba(0,0,0,0.52)"
                />
                <rect
                  x={(box.x + box.w) * 100}
                  y={box.y * 100}
                  width={(1 - box.x - box.w) * 100}
                  height={box.h * 100}
                  fill="rgba(0,0,0,0.52)"
                />
                <rect
                  x={box.x * 100}
                  y={box.y * 100}
                  width={box.w * 100}
                  height={box.h * 100}
                  fill="none"
                  stroke="#c9f081"
                  strokeWidth={0.7}
                  strokeDasharray="2 1.2"
                />
              </>
            )}
          </svg>
        </div>
      </div>
    </div>
  );
}
