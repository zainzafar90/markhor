import { STEPS, type FieldFrame, type FieldSpec } from "./field-frame.ts";

export type Rgb = readonly [number, number, number];

const FALLBACK: Rgb = [138, 143, 152];

const ALPHA = [0.14, 0.22, 0.32, 0.45, 0.6, 0.76] as const;

/* a computed colour back to numbers; rgb() and color(srgb) both resolve this way */
export function parseRgb(css: string): Rgb {
  const channels = css.match(/-?\d*\.?\d+/g)?.map(Number) ?? [];
  const [a, b, c] = channels;

  if (a === undefined || b === undefined || c === undefined) {
    return FALLBACK;
  }

  if (css.startsWith("color(")) {
    return [Math.round(a * 255), Math.round(b * 255), Math.round(c * 255)];
  }

  return [a, b, c];
}

export function alphaOf(step: number, strength: number): number {
  const level = ALPHA[Math.min(STEPS, Math.max(1, step)) - 1] ?? 0;

  return Math.round(255 * level * strength);
}

/* one pixel per cell; the page scales it up and masks it to dots */
export function paintField(
  ctx: CanvasRenderingContext2D,
  spec: FieldSpec,
  frame: FieldFrame,
  colours: readonly Rgb[],
): void {
  const image = ctx.createImageData(spec.cols, spec.rows);
  const { data } = image;

  frame.step.forEach((step, index) => {
    if (step === 0) {
      return;
    }

    const [r, g, b] = colours[frame.hue[index] ?? 0] ?? FALLBACK;
    const at = index * 4;

    data[at] = r;
    data[at + 1] = g;
    data[at + 2] = b;
    data[at + 3] = alphaOf(step, spec.alpha);
  });

  ctx.putImageData(image, 0, 0);
}
