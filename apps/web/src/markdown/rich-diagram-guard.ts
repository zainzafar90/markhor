export const MAX_DIAGRAM_BYTES = 16 * 1024;

export const MAX_DIAGRAM_LINES = 256;

export const MAX_SVG_CHARS = 2 * 1024 * 1024;

export type SvgCheck = { kind: "safe"; width: number | null } | { kind: "unsafe"; reason: string };

const SCRIPT = /<script[\s>]/i;

const HANDLER = /\son[a-z]+\s*=/i;

/* only fragments and inline images may be referenced */
const OUTSIDE_REF = /(?:href|src)\s*=\s*["']\s*(?!#|data:image\/)/i;

const OUTSIDE_URL = /url\(\s*["']?\s*(?!#|data:image\/)/i;

const IMPORT = /@import/i;

const VIEW_BOX =
  /\bviewBox\s*=\s*["']\s*[-\d.e]+[\s,]+[-\d.e]+[\s,]+([\d.e]+)[\s,]+[\d.e]+\s*["']/i;

const WIDTH = /<svg\b[^>]*?\swidth\s*=\s*["']([\d.]+)(?:px)?["']/i;

/* why a source cannot be drawn, or null */
export function diagramLimitReason(source: string): string | null {
  const bytes = new TextEncoder().encode(source).length;

  if (bytes > MAX_DIAGRAM_BYTES) {
    return `too large (${Math.ceil(bytes / 1024)} KiB, limit ${MAX_DIAGRAM_BYTES / 1024} KiB)`;
  }

  const lines = source.split("\n").length;

  return lines > MAX_DIAGRAM_LINES ? `too many lines (${lines}, limit ${MAX_DIAGRAM_LINES})` : null;
}

function naturalWidth(svg: string): number | null {
  const value = Number(VIEW_BOX.exec(svg)?.[1] ?? WIDTH.exec(svg)?.[1]);

  return Number.isFinite(value) && value > 0 ? value : null;
}

/* defence in depth: the result is shown as an image, which runs nothing */
export function checkSvg(svg: string): SvgCheck {
  if (svg.length > MAX_SVG_CHARS) {
    return { kind: "unsafe", reason: "the drawing is over 2 MiB" };
  }

  if (!svg.trimStart().startsWith("<svg")) {
    return { kind: "unsafe", reason: "the engine returned something that is not an image" };
  }

  const bad = [SCRIPT, HANDLER, OUTSIDE_REF, OUTSIDE_URL, IMPORT].some((rule) => rule.test(svg));

  return bad
    ? { kind: "unsafe", reason: "the drawing reaches outside itself" }
    : { kind: "safe", width: naturalWidth(svg) };
}

/* a data URL has no lifetime to manage, and an image never runs it */
export function svgDataUrl(svg: string): string {
  return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
}
