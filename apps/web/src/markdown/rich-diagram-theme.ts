import type { DiagramTheme } from "./rich-diagram-protocol.ts";

/* the app colours a diagram needs, as #rrggbb */
export type Palette = {
  bg: string;
  raised: string;
  subtle: string;
  border: string;
  text: string;
  muted: string;
  accent: string;
  blue: string;
  green: string;
  amber: string;
  red: string;
};

const HEX = /^#([0-9a-f]{6})$/i;

const SHORT_HEX = /^#([0-9a-f])([0-9a-f])([0-9a-f])$/i;

const RGB =
  /^rgba?\(\s*(\d{1,3}(?:\.\d+)?)\s*,\s*(\d{1,3}(?:\.\d+)?)\s*,\s*(\d{1,3}(?:\.\d+)?)\s*(?:,\s*[\d.]+\s*)?\)$/i;

const SRGB = /^color\(srgb\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)(?:\s*\/\s*[\d.]+)?\)$/i;

function channel(value: number): string {
  return Math.min(255, Math.max(0, Math.round(value)))
    .toString(16)
    .padStart(2, "0");
}

/* only the forms a browser reports a resolved colour in */
export function toHex(css: string): string | null {
  const text = css.trim();

  if (HEX.test(text)) {
    return text.toLowerCase();
  }

  const short = SHORT_HEX.exec(text);

  if (short !== null) {
    return `#${short[1]}${short[1]}${short[2]}${short[2]}${short[3]}${short[3]}`.toLowerCase();
  }

  const rgb = RGB.exec(text);

  if (rgb !== null) {
    return `#${channel(Number(rgb[1]))}${channel(Number(rgb[2]))}${channel(Number(rgb[3]))}`;
  }

  const srgb = SRGB.exec(text);

  if (srgb !== null) {
    return `#${channel(Number(srgb[1]) * 255)}${channel(Number(srgb[2]) * 255)}${channel(Number(srgb[3]) * 255)}`;
  }

  return null;
}

export function isDarkColor(hex: string): boolean {
  const value = parseInt(hex.slice(1), 16);
  const luma = 0.299 * (value >> 16) + 0.587 * ((value >> 8) & 255) + 0.114 * (value & 255);

  return luma < 128;
}

/* mermaid's base theme, filled from the app's tokens */
export function diagramTheme(palette: Palette): DiagramTheme {
  const vars: Record<string, string> = {
    background: palette.bg,
    primaryColor: palette.raised,
    primaryTextColor: palette.text,
    primaryBorderColor: palette.border,
    secondaryColor: palette.subtle,
    secondaryTextColor: palette.text,
    secondaryBorderColor: palette.border,
    tertiaryColor: palette.bg,
    tertiaryTextColor: palette.text,
    tertiaryBorderColor: palette.border,
    mainBkg: palette.raised,
    nodeBorder: palette.border,
    nodeTextColor: palette.text,
    textColor: palette.text,
    titleColor: palette.text,
    lineColor: palette.muted,
    clusterBkg: palette.subtle,
    clusterBorder: palette.border,
    edgeLabelBackground: palette.bg,
    noteBkgColor: palette.subtle,
    noteTextColor: palette.text,
    noteBorderColor: palette.border,
    actorBkg: palette.raised,
    actorBorder: palette.border,
    actorTextColor: palette.text,
    actorLineColor: palette.muted,
    signalColor: palette.muted,
    signalTextColor: palette.text,
    labelBoxBkgColor: palette.subtle,
    labelBoxBorderColor: palette.border,
    labelTextColor: palette.text,
    activationBkgColor: palette.subtle,
    pie1: palette.blue,
    pie2: palette.green,
    pie3: palette.amber,
    pie4: palette.red,
    pie5: palette.accent,
  };

  return {
    signature: JSON.stringify(palette),
    dark: isDarkColor(palette.bg),
    vars,
  };
}
