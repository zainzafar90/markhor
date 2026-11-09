import { parseFamilies } from "../terminal/terminal-font-family.ts";

export type SizeKind = "ui" | "prompt" | "code";

type SizeSpec = { min: number; max: number; fallback: number };

export const SIZE_SPECS: Record<SizeKind, SizeSpec> = {
  ui: { min: 12, max: 20, fallback: 14 },
  prompt: { min: 12, max: 20, fallback: 14 },
  code: { min: 10, max: 18, fallback: 12.5 },
};

export const SMOOTHING_VALUES = ["antialiased", "auto"] as const;
export const CHAT_WIDTH_VALUES = ["comfortable", "wide", "full"] as const;

export type Smoothing = (typeof SMOOTHING_VALUES)[number];
export type ChatWidth = (typeof CHAT_WIDTH_VALUES)[number];

/* half-pixel steps inside the range */
export function clampSize(kind: SizeKind, size: number): number {
  const { min, max } = SIZE_SPECS[kind];

  return Math.min(max, Math.max(min, Math.round(size * 2) / 2));
}

/* null: unset, unreadable or the default */
export function parseSize(kind: SizeKind, raw: string | null): number | null {
  const size = raw === null || raw.trim() === "" ? Number.NaN : Number(raw);

  if (!Number.isFinite(size) || size <= 0) {
    return null;
  }

  const clamped = clampSize(kind, size);

  return clamped === SIZE_SPECS[kind].fallback ? null : clamped;
}

export function parseSmoothing(raw: string | null): Smoothing {
  return SMOOTHING_VALUES.find((value) => value === raw) ?? "antialiased";
}

export function parseChatWidth(raw: string | null): ChatWidth {
  return CHAT_WIDTH_VALUES.find((value) => value === raw) ?? "comfortable";
}

/* trailing comma lets the base stack follow */
export function fontStack(raw: string | null): string | null {
  const names = parseFamilies(raw ?? "");

  return names.length === 0 ? null : names.map((name) => `"${name}", `).join("");
}
