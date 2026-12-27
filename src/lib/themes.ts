// Themes (decision 0016): every colour and font is a named token, set as a CSS variable on
// <html>. Components only ever use `var(--token)`, so switching theme is just setting new
// values. The built-in themes come from the designs in pencil/comilito.pen.
//
// A token can be "accent" instead of a colour (decision 0050): it then takes whatever accent is
// in use (the theme's, the desktop's or the user's), and the text on it follows (see
// ACCENT_PAIRS). A theme with `fixedAccent` always uses its own accent.
//
// User themes have the same shape and are stored by Rust (src-tauri/src/themes.rs).

import { api } from "./api";
import type { Appearance, DesktopAppearance, Theme } from "./types";

/** Every colour token, with what it's for (shown in the theme editor). */
export const COLOR_TOKENS: { key: string; label: string }[] = [
  { key: "bg", label: "Page" },
  { key: "surface", label: "Cards and fields" },
  { key: "text", label: "Text" },
  { key: "muted", label: "Secondary text" },
  { key: "rule", label: "Borders" },
  { key: "gold", label: "Gold (ornaments, capitals)" },
  { key: "accent", label: "Accent (what's live)" },
  { key: "header-bg", label: "Header" },
  { key: "header-text", label: "Header text" },
  { key: "side-bg", label: "Side panel" },
  { key: "side-text", label: "Side panel text" },
  { key: "side-muted", label: "Side panel secondary text" },
  { key: "fx-bg", label: "Effects and drawer" },
  { key: "mixer-bg", label: "Mixer bar" },
  { key: "mixer-text", label: "Mixer bar text" },
  { key: "track", label: "Slider tracks" },
  { key: "warn", label: "Warnings" },
  { key: "danger", label: "Danger" },
];

/** Display fonts bundled with the app (src/main.ts imports them). */
export const DISPLAY_FONTS = ["Grenze Gotisch", "Pirata One", "MedievalSharp", "Inter"];
export const BODY_FONTS = ["Inter", "system-ui"];

export const BUILT_IN_THEMES: Theme[] = [
  {
    id: "codex",
    name: "Codex",
    dark: false,
    fonts: { display: "Grenze Gotisch", body: "Inter" },
    colors: {
      bg: "#f4f2e9",
      surface: "#fbfaf4",
      text: "#281d1b",
      muted: "#7a6a5e",
      rule: "#c6b88f",
      gold: "#c6b88f",
      accent: "#dd4b2e",
      // The header is the accent (decision 0050), so it follows a desktop or custom accent.
      "header-bg": "accent",
      "header-text": "#fbf4e8",
      "side-bg": "#e8e3c8",
      "side-text": "#281d1b",
      "side-muted": "#76665a",
      "fx-bg": "#ede8d2",
      "mixer-bg": "#281d1b",
      "mixer-text": "#f4f2e9",
      track: "#e3dcc4",
      warn: "#a8620e",
      danger: "#b3261e",
    },
  },
  {
    id: "ironwood",
    name: "Ironwood",
    dark: true,
    fonts: { display: "Grenze Gotisch", body: "Inter" },
    colors: {
      bg: "#1e1614",
      surface: "#2a1f1c",
      text: "#efe8d6",
      muted: "#a3937f",
      rule: "#4a3a33",
      gold: "#8c7a55",
      accent: "#e2583b",
      "header-bg": "#120d0c",
      "header-text": "#efe8d6",
      "side-bg": "#171110",
      "side-text": "#efe8d6",
      "side-muted": "#a3937f",
      "fx-bg": "#171110",
      "mixer-bg": "#0e0a09",
      "mixer-text": "#efe8d6",
      track: "#3a2c28",
      warn: "#e0a43a",
      danger: "#ff7a6b",
    },
  },
  {
    // Ironwood's light sibling (decision 0050): clear and bright, cool white instead of
    // Codex's parchment, the same ember accent and headings.
    id: "birch",
    name: "Birch",
    dark: false,
    fonts: { display: "Grenze Gotisch", body: "Inter" },
    colors: {
      bg: "#f7f5f2",
      surface: "#ffffff",
      text: "#2a201d",
      muted: "#75675e",
      rule: "#ddd4ca",
      gold: "#b8a27c",
      accent: "#d1492b",
      "header-bg": "#ebe6e0",
      "header-text": "#2a201d",
      "side-bg": "#f0ece7",
      "side-text": "#2a201d",
      "side-muted": "#75675e",
      "fx-bg": "#f0ece7",
      "mixer-bg": "#e6e0d8",
      "mixer-text": "#2a201d",
      track: "#e4ddd3",
      warn: "#a8620e",
      danger: "#b3261e",
    },
  },
];

/** Backgrounds that may follow the accent, and the text tokens on them. When the background
 *  follows it, so do those, worked out to stay readable on whatever accent is chosen. */
export const ACCENT_PAIRS: Record<string, string[]> = {
  "header-bg": ["header-text"],
  "side-bg": ["side-text", "side-muted"],
  "mixer-bg": ["mixer-text"],
};
/** Tokens the theme editor lets follow the accent: those backgrounds, and the ornaments. */
export const ACCENT_FOLLOWERS = [...Object.keys(ACCENT_PAIRS), "gold", "rule"];

/**
 * UnifrakturMaguntia came with the app, as Codex's font, until decision 0097. A saved or imported
 * theme that names it without bringing the file would fall back to a plain serif, so it gets
 * Codex's font of today instead.
 */
export function replaceRemovedFonts(theme: Theme): Theme {
  const { display } = theme.fonts;
  if (display !== "UnifrakturMaguntia" || theme.fontFiles?.[display]) return theme;
  return { ...theme, fonts: { ...theme.fonts, display: BUILT_IN_THEMES[0].fonts.display } };
}

/** Hearth was a built-in theme until decision 0050 (now in extras/themes/); chosen, it gives Codex. */
export function findTheme(id: string, userThemes: Theme[]): Theme {
  return [...BUILT_IN_THEMES, ...userThemes].find((t) => t.id === id) ?? BUILT_IN_THEMES[0];
}

/** The theme to show now: fixed, or the light/dark pair following the desktop. */
export function activeTheme(appearance: Appearance, desktop: DesktopAppearance | null, userThemes: Theme[]): Theme {
  if (appearance.mode === "fixed") return findTheme(appearance.theme, userThemes);
  const dark = desktop?.dark ?? window.matchMedia("(prefers-color-scheme: dark)").matches;
  return findTheme(dark ? appearance.darkTheme : appearance.lightTheme, userThemes);
}

/**
 * A theme's colours as they'll be shown: tokens it lacks filled in from the built-in theme of
 * the same lightness, the accent chosen in Preferences (unless the theme keeps its own), and
 * every "accent" token replaced by it. Also adds `accent-text`, the text colour on the accent.
 */
export function resolveColors(theme: Theme, appearance: Appearance, desktop: DesktopAppearance | null): Record<string, string> {
  const base = BUILT_IN_THEMES.find((t) => t.id === (theme.dark ? "ironwood" : "codex"))!;
  const colors = { ...base.colors, ...theme.colors };
  // The theme's own accent; a theme can't have "accent" as its accent, so fall back to the base's.
  let accent = colors.accent === "accent" ? base.colors.accent : colors.accent;
  if (!theme.fixedAccent) {
    if (appearance.accent === "desktop" && desktop?.accent) accent = desktop.accent;
    if (appearance.accent === "custom" && /^#[0-9a-f]{6}$/i.test(appearance.customAccent)) accent = appearance.customAccent;
  }
  // Keep the accent readable against the page (3:1, the guideline for UI elements).
  colors.accent = ensureContrast(accent, colors.bg, 3);
  colors["accent-text"] = bestTextOn(colors.accent);
  for (const [key, value] of Object.entries(colors)) if (value === "accent") colors[key] = colors.accent;
  // Text on a background that follows the accent follows too: the theme's own text colour was
  // chosen for its own accent and may not read on another.
  for (const [bg, texts] of Object.entries(ACCENT_PAIRS)) {
    if ((theme.colors[bg] ?? base.colors[bg]) !== "accent") continue;
    for (const text of texts) {
      colors[text] = text.endsWith("muted") ? mix(colors["accent-text"], colors.accent, 0.72) : colors["accent-text"];
    }
  }
  return colors;
}

/** Sets the CSS variables and switches for a theme. */
export function applyTheme(theme: Theme, appearance: Appearance, desktop: DesktopAppearance | null) {
  const root = document.documentElement;
  const colors = resolveColors(theme, appearance, desktop);
  for (const [key, value] of Object.entries(colors)) root.style.setProperty(`--${key}`, value);
  root.style.setProperty("--font-display", `${fontStack(theme.fonts.display)}, serif`);
  root.style.setProperty("--font-body", `${fontStack(theme.fonts.body)}, system-ui, sans-serif`);
  root.style.colorScheme = theme.dark ? "dark" : "light";
  root.dataset.dark = String(theme.dark);
  root.classList.toggle("no-capitals", !appearance.capitals);
  root.classList.toggle("no-watermark", !appearance.watermark);
  root.classList.toggle("no-rules", !appearance.rules);
  root.classList.toggle("no-blackletter", !appearance.blackletter);
}

// ---- Files a theme brings with it (decision 0025) ---------------------------------------------
// A user theme can come with font files and its own watermark. Rust stores them and hands us
// their bytes; here they become a FontFace (fonts) or a blob: URL (the watermark). Each file is
// loaded once per run and cached: the same name always means the same bytes (it's a hash).

const loadedFonts = new Map<string, Promise<void>>();
const watermarkUrls = new Map<string, Promise<string>>();

const IMAGE_TYPES: Record<string, string> = { png: "image/png", webp: "image/webp", svg: "image/svg+xml" };

export function loadFont(family: string, file: string): Promise<void> {
  const key = `${family}\n${file}`;
  let loading = loadedFonts.get(key);
  if (!loading) {
    loading = api.readThemeAsset(file).then(async (bytes) => {
      const face = new FontFace(family, bytes);
      await face.load();
      // Once added, everything already styled with this family re-renders in it.
      document.fonts.add(face);
    });
    // A font that fails to load shouldn't stop the others, and shouldn't be retried forever.
    loading.catch((e) => console.warn(`theme font ${family} didn't load:`, e));
    loadedFonts.set(key, loading);
  }
  return loading;
}

export function watermarkUrl(file: string): Promise<string> {
  let url = watermarkUrls.get(file);
  if (!url) {
    const type = IMAGE_TYPES[file.split(".").pop() ?? ""] ?? "application/octet-stream";
    url = api.readThemeAsset(file).then((bytes) => URL.createObjectURL(new Blob([bytes], { type })));
    watermarkUrls.set(file, url);
  }
  return url;
}

/** Loads a theme's own fonts and returns its watermark's URL (null: use the horse). */
export async function loadThemeFiles(theme: Theme): Promise<string | null> {
  for (const [family, file] of Object.entries(theme.fontFiles ?? {})) void loadFont(family, file);
  if (!theme.watermark) return null;
  try {
    return await watermarkUrl(theme.watermark);
  } catch (e) {
    console.warn("theme watermark didn't load:", e);
    return null;
  }
}

/** CSS font-family for a font name. The bundled Inter registers itself as "Inter Variable". */
function fontStack(name: string): string {
  if (name === "Inter") return `"Inter Variable", "Inter"`;
  if (name === "system-ui") return "system-ui";
  return `"${name}"`;
}

// ---- Colour maths -----------------------------------------------------------------------------
// Contrast follows WCAG: compare the relative luminance of two colours. To fix a low-contrast
// accent we change only its lightness in OKLCH (a colour space where lightness steps look even),
// so it keeps its hue.

type Rgb = [number, number, number];

function hexToRgb(hex: string): Rgb {
  const h = hex.replace("#", "");
  const full = h.length === 3 ? h.split("").map((c) => c + c).join("") : h;
  const n = parseInt(full, 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => v / 255) as Rgb;
}

function rgbToHex([r, g, b]: Rgb): string {
  const to = (v: number) => Math.round(Math.min(1, Math.max(0, v)) * 255).toString(16).padStart(2, "0");
  return `#${to(r)}${to(g)}${to(b)}`;
}

const toLinear = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const fromLinear = (c: number) => (c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055);

function luminance(hex: string): number {
  const [r, g, b] = hexToRgb(hex).map(toLinear);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

/** `a` mixed with `b`, `amount` of the way towards `a` (in sRGB, like CSS color-mix). */
function mix(a: string, b: string, amount: number): string {
  const [x, y] = [hexToRgb(a), hexToRgb(b)];
  return rgbToHex(x.map((v, i) => v * amount + y[i] * (1 - amount)) as Rgb);
}

/** Near-white or near-black, whichever reads better on `bg`. */
export function bestTextOn(bg: string): string {
  return contrast(bg, "#ffffff") >= contrast(bg, "#1a1412") ? "#ffffff" : "#1a1412";
}

function toOklch(hex: string): [number, number, number] {
  const [r, g, b] = hexToRgb(hex).map(toLinear);
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const B = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  return [L, Math.hypot(A, B), Math.atan2(B, A)];
}

function fromOklch([L, C, h]: [number, number, number]): string {
  const A = C * Math.cos(h);
  const B = C * Math.sin(h);
  const l = (L + 0.3963377774 * A + 0.2158037573 * B) ** 3;
  const m = (L - 0.1055613458 * A - 0.0638541728 * B) ** 3;
  const s = (L - 0.0894841775 * A - 1.291485548 * B) ** 3;
  const r = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s;
  const g = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s;
  const b = -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s;
  return rgbToHex([fromLinear(r), fromLinear(g), fromLinear(b)]);
}

/** `color`, lightened or darkened only as much as needed to reach `ratio` against `bg`. */
export function ensureContrast(color: string, bg: string, ratio: number): string {
  if (contrast(color, bg) >= ratio) return color;
  const [L, C, h] = toOklch(color);
  const direction = luminance(bg) > 0.5 ? -1 : 1; // darken on light pages, lighten on dark
  for (let step = 1; step <= 40; step++) {
    const candidate = fromOklch([Math.min(1, Math.max(0, L + direction * step * 0.015)), C, h]);
    if (contrast(candidate, bg) >= ratio) return candidate;
  }
  return direction < 0 ? "#000000" : "#ffffff";
}
