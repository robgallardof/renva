import { create } from "zustand";
import { persist } from "zustand/middleware";
import type { Language } from "./i18n";
import { detectLanguage } from "./i18n";

export type ColorMode = "dark" | "light";
export type VisualTheme = "glacier" | "cobalt" | "crimson" | "amber" | "aurora" | "graphite";
export type CursorStyle =
  | "auto"
  | "system"
  | "blue"
  | "bluecurve"
  | "chrome"
  | "black"
  | "cherry"
  | "brown";
export type Density = "comfortable" | "compact";

export const visualThemes: { id: VisualTheme; swatchDark: string; swatchLight: string }[] = [
  { id: "glacier", swatchDark: "#38bdf8", swatchLight: "#0284c7" },
  { id: "cobalt", swatchDark: "#818cf8", swatchLight: "#4f46e5" },
  { id: "aurora", swatchDark: "#2dd4bf", swatchLight: "#0d9488" },
  { id: "crimson", swatchDark: "#fb7185", swatchLight: "#e11d48" },
  { id: "amber", swatchDark: "#fbbf24", swatchLight: "#d97706" },
  { id: "graphite", swatchDark: "#cbd5e1", swatchLight: "#334155" },
];

export const cursorStyles: CursorStyle[] = [
  "auto",
  "system",
  "blue",
  "bluecurve",
  "chrome",
  "black",
  "cherry",
  "brown",
];

export const fontSizes = [12, 13, 14, 15, 16] as const;

export function resolveCursorPack(
  style: CursorStyle,
  theme: VisualTheme,
  colorMode: ColorMode,
): Exclude<CursorStyle, "auto"> {
  if (style !== "auto") return style;
  if (theme === "glacier" || theme === "aurora") return "blue";
  if (theme === "cobalt") return "bluecurve";
  if (theme === "crimson") return "cherry";
  if (theme === "amber") return "brown";
  return colorMode === "light" ? "chrome" : "black";
}

export function applyAppearanceToDocument(state: {
  colorMode: ColorMode;
  visualTheme: VisualTheme;
  cursorStyle: CursorStyle;
  density: Density;
  fontSize: number;
  language: Language;
}) {
  const root = document.documentElement;
  root.dataset.theme = state.colorMode;
  root.dataset.palette = state.visualTheme;
  root.dataset.density = state.density;
  root.lang = state.language;
  root.style.setProperty("--ui-text-size", `${state.fontSize}px`);

  const pack = resolveCursorPack(state.cursorStyle, state.visualTheme, state.colorMode);
  if (pack === "system") {
    root.style.removeProperty("--renva-cursor-default");
    root.style.removeProperty("--renva-cursor-pointer");
    root.style.removeProperty("--renva-cursor-text");
    root.style.removeProperty("--renva-cursor-horizontal");
    root.style.removeProperty("--renva-cursor-cross");
    return;
  }

  const base = `${import.meta.env.BASE_URL}cursors/oxy-${pack}`;
  root.style.setProperty("--renva-cursor-default", `url("${base}/left_ptr.cur") 2 2, auto`);
  root.style.setProperty("--renva-cursor-pointer", `url("${base}/pointing_hand.cur") 7 2, pointer`);
  root.style.setProperty("--renva-cursor-text", `url("${base}/Text.cur") 12 12, text`);
  root.style.setProperty("--renva-cursor-horizontal", `url("${base}/size_hor.cur") 12 12, col-resize`);
  root.style.setProperty("--renva-cursor-cross", `url("${base}/cross.cur") 12 12, crosshair`);
}

type PreferencesState = {
  colorMode: ColorMode;
  visualTheme: VisualTheme;
  cursorStyle: CursorStyle;
  density: Density;
  fontSize: number;
  sidebarWidth: number;
  sidebarCollapsed: boolean;
  language: Language;
  setColorMode: (mode: ColorMode) => void;
  setVisualTheme: (theme: VisualTheme) => void;
  setCursorStyle: (style: CursorStyle) => void;
  setDensity: (density: Density) => void;
  setFontSize: (size: number) => void;
  setSidebarWidth: (width: number) => void;
  toggleSidebarCollapsed: () => void;
  setLanguage: (lang: Language) => void;
};

export const usePreferences = create<PreferencesState>()(
  persist(
    (set) => ({
      colorMode:
        typeof window !== "undefined" &&
        window.matchMedia("(prefers-color-scheme: light)").matches
          ? "light"
          : "dark",
      visualTheme: "glacier",
      cursorStyle: "auto",
      density: "comfortable",
      fontSize: 13,
      sidebarWidth: 258,
      sidebarCollapsed: false,
      language: detectLanguage(),
      setColorMode: (colorMode) => set({ colorMode }),
      setVisualTheme: (visualTheme) => set({ visualTheme }),
      setCursorStyle: (cursorStyle) => set({ cursorStyle }),
      setDensity: (density) => set({ density }),
      setFontSize: (fontSize) => set({ fontSize: Math.min(16, Math.max(12, fontSize)) }),
      setSidebarWidth: (sidebarWidth) =>
        set({ sidebarWidth: Math.min(380, Math.max(210, sidebarWidth)) }),
      toggleSidebarCollapsed: () =>
        set((s) => ({ sidebarCollapsed: !s.sidebarCollapsed })),
      setLanguage: (language) => set({ language }),
    }),
    {
      name: "renva-preferences-v1",
    },
  ),
);
