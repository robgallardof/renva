import { useState } from "react";
import { useTranslation } from "react-i18next";
import { formatBytes } from "../lib/format";

type Props = {
  beforeUrl: string;
  afterUrl: string;
  beforeSize: number;
  afterSize: number;
  alt: string;
};

export default function ImageCompareSlider({
  beforeUrl,
  afterUrl,
  beforeSize,
  afterSize,
  alt,
}: Props) {
  const { t } = useTranslation();
  const [split, setSplit] = useState(50);

  return (
    <div className="compare-box">
      <div className="compare-stage">
        <img className="compare-img" src={afterUrl} alt={`${alt} (${t("result")})`} />
        <div className="compare-clip" style={{ clipPath: `inset(0 ${100 - split}% 0 0)` }}>
          <img className="compare-img" src={beforeUrl} alt={`${alt} (${t("original")})`} />
        </div>
        <div className="compare-divider" style={{ left: `${split}%` }} aria-hidden="true" />
        <span className="compare-pill compare-pill-left">
          {t("original")} · {formatBytes(beforeSize)}
        </span>
        <span className="compare-pill compare-pill-right">
          {t("result")} · {formatBytes(afterSize)}
        </span>
      </div>
      <input
        type="range"
        className="compare-range"
        aria-label={t("compareSlider")}
        min={0}
        max={100}
        value={split}
        onChange={(e) => setSplit(Number(e.target.value))}
      />
    </div>
  );
}
