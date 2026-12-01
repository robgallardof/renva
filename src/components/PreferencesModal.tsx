import { useRef, useState } from "react";
import * as Dialog from "@radix-ui/react-dialog";
import { useTranslation } from "react-i18next";
import {
  AlertTriangle,
  CheckCircle2,
  ExternalLink,
  RefreshCw,
  ShieldCheck,
  X,
} from "lucide-react";
import {
  cursorStyles,
  fontSizes,
  usePreferences,
  visualThemes,
  type ColorMode,
  type CursorStyle,
  type Density,
  type VisualTheme,
} from "../lib/preferences-store";
import { APP_VERSION, checkForUpdates, type UpdateCheckResult } from "../lib/updater";
import type { Language } from "../lib/i18n";

type Props = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  runtimeLabel: string;
};

export default function PreferencesModal({ open, onOpenChange, runtimeLabel }: Props) {
  const { t, i18n } = useTranslation();
  const prefs = usePreferences();
  const [checking, setChecking] = useState(false);
  const [updateResult, setUpdateResult] = useState<UpdateCheckResult | null>(null);
  const statusRef = useRef<HTMLDivElement>(null);

  async function runCheckUpdates() {
    setChecking(true);
    try {
      const res = await checkForUpdates();
      setUpdateResult(res);
      requestAnimationFrame(() =>
        statusRef.current?.scrollIntoView({ behavior: "smooth", block: "nearest" }),
      );
    } finally {
      setChecking(false);
    }
  }

  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay className="modal-overlay" />
        <Dialog.Content className="modal preferences-modal" aria-describedby={undefined}>
          <div className="modal-header">
            <Dialog.Title>{t("preferencesTitle")}</Dialog.Title>
            <Dialog.Close className="icon-button" aria-label={t("closeLabel")}>
              <X size={16} />
            </Dialog.Close>
          </div>

          <div className="preferences-body">
            <div className="preferences">
              <label>
                <span>{t("colorModeLabel")}</span>
                <select
                  value={prefs.colorMode}
                  onChange={(e) => prefs.setColorMode(e.target.value as ColorMode)}
                >
                  <option value="dark">{t("modeDark")}</option>
                  <option value="light">{t("modeLight")}</option>
                </select>
              </label>

              <div className="pref-theme-row">
                <span className="pref-label">{t("visualThemeLabel")}</span>
                <div className="theme-swatches">
                  {visualThemes.map((th) => {
                    const color = prefs.colorMode === "light" ? th.swatchLight : th.swatchDark;
                    return (
                      <button
                        key={th.id}
                        type="button"
                        className={`theme-chip ${prefs.visualTheme === th.id ? "active" : ""}`}
                        onClick={() => prefs.setVisualTheme(th.id as VisualTheme)}
                      >
                        <span className="theme-dot" style={{ background: color }} />
                        <span>{t(`theme_${th.id}`)}</span>
                      </button>
                    );
                  })}
                </div>
              </div>

              <label>
                <span>{t("cursorStyleLabel")}</span>
                <select
                  value={prefs.cursorStyle}
                  onChange={(e) => prefs.setCursorStyle(e.target.value as CursorStyle)}
                >
                  {cursorStyles.map((style) => (
                    <option key={style} value={style}>
                      {t(`cursor_${style}`)}
                    </option>
                  ))}
                </select>
              </label>

              <label>
                <span>{t("languageToggle")}</span>
                <select
                  value={prefs.language}
                  onChange={(e) => {
                    const next = e.target.value as Language;
                    prefs.setLanguage(next);
                    void i18n.changeLanguage(next);
                  }}
                >
                  <option value="es">Español</option>
                  <option value="en">English</option>
                </select>
              </label>

              <label>
                <span>{t("densityLabel")}</span>
                <select
                  value={prefs.density}
                  onChange={(e) => prefs.setDensity(e.target.value as Density)}
                >
                  <option value="comfortable">{t("densityComfortable")}</option>
                  <option value="compact">{t("densityCompact")}</option>
                </select>
              </label>

              <label>
                <span>{t("fontSizeUiLabel")}</span>
                <select
                  value={prefs.fontSize}
                  onChange={(e) => prefs.setFontSize(Number(e.target.value))}
                >
                  {fontSizes.map((sz) => (
                    <option key={sz} value={sz}>
                      {sz} px
                    </option>
                  ))}
                </select>
              </label>
            </div>

            <section className="settings-updates">
              <h3>{t("updatesSectionTitle")}</h3>
              <p className="muted">
                {t("updatesHint")} · <strong>v{APP_VERSION}</strong>
              </p>
              <div className="update-actions">
                <button
                  type="button"
                  className="action-button action-primary"
                  disabled={checking}
                  onClick={() => void runCheckUpdates()}
                >
                  <RefreshCw size={14} className={checking ? "spin" : ""} />
                  {checking ? t("checkingUpdates") : t("checkUpdates")}
                </button>
              </div>
              {updateResult && (
                <div
                  ref={statusRef}
                  role="status"
                  className={`update-status-banner ${
                    updateResult.status === "available"
                      ? "available"
                      : updateResult.status === "up-to-date"
                        ? "current"
                        : "failed"
                  }`}
                >
                  {updateResult.status === "error" ? (
                    <AlertTriangle size={16} />
                  ) : (
                    <CheckCircle2 size={16} />
                  )}
                  <div>
                    {updateResult.status === "up-to-date" && (
                      <strong>{t("upToDate", { version: updateResult.latestVersion })}</strong>
                    )}
                    {updateResult.status === "available" && (
                      <>
                        <strong>
                          {t("updateAvailable", { version: updateResult.latestVersion })}
                        </strong>
                        <a
                          className="updater-link"
                          href={updateResult.url}
                          target="_blank"
                          rel="noreferrer"
                        >
                          <ExternalLink size={12} /> {t("openRelease")}
                        </a>
                      </>
                    )}
                    {updateResult.status === "error" && (
                      <>
                        <span className="update-status-detail">{updateResult.message}</span>
                        <a
                          className="updater-link"
                          href={updateResult.url}
                          target="_blank"
                          rel="noreferrer"
                        >
                          <ExternalLink size={12} /> {t("openRelease")}
                        </a>
                      </>
                    )}
                  </div>
                </div>
              )}
            </section>

            <footer className="preferences-footer">
              <span>
                <ShieldCheck size={14} /> {runtimeLabel} · v{APP_VERSION}
              </span>
              <Dialog.Close className="action-button">{t("closeLabel")}</Dialog.Close>
            </footer>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
