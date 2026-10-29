import { coordinate, pathOf } from "./iso-projection.ts";
import type { SolidPaths, Tone, Vec2 } from "./iso-types.ts";

export type SolidStyle = {
  tone?: Tone;
  crease?: Tone | "none";
  lit?: boolean;
};

/* every string here is built from numbers and fixed names, never user text */
export function solidSvg(paths: SolidPaths, style: SolidStyle = {}): string {
  const { tone = "hi", crease = "faint", lit = false } = style;
  const parts = [`<path class="iso-fill" d="${paths.fill}"/>`];

  paths.shades.forEach((d, shade) => {
    if (d) {
      parts.push(`<path class="iso-shade" data-shade="${shade}" d="${d}"/>`);
    }
  });

  parts.push(`<path class="iso-top" d="${paths.top}"/>`);

  if (crease !== "none" && paths.crease) {
    parts.push(`<path class="iso-line" data-tone="${crease}" d="${paths.crease}"/>`);
  }

  if (crease !== "none" && paths.bevel) {
    parts.push(`<path class="iso-line" data-tone="${crease}" d="${paths.bevel}"/>`);
  }

  parts.push(`<path class="iso-line iso-edge" data-tone="${tone}" d="${paths.outline}"/>`);

  return `<g class="iso-solid"${lit ? ' data-lit=""' : ""}>${parts.join("")}</g>`;
}

export function lineSvg(d: string, tone: Tone = "lo"): string {
  return d ? `<path class="iso-line" data-tone="${tone}" d="${d}"/>` : "";
}

export function dotsSvg(
  points: readonly Vec2[],
  options: { size?: number; tone?: Tone; pulse?: boolean; working?: boolean } = {},
): string {
  const { size = 0.5, tone = "mid", pulse = false, working = false } = options;
  const dots = points.map(([x, y], index) => {
    const blink = pulse ? ` data-pulse="" style="--pulse-at:${(index * 137) % 1600}ms"` : "";

    return `<circle cx="${coordinate(x)}" cy="${coordinate(y)}" r="${size}"${blink}/>`;
  });

  const mark = working ? ' data-working=""' : "";

  return `<g class="iso-dots" data-tone="${tone}"${mark}>${dots.join("")}</g>`;
}

export function wireSvg(from: Vec2, to: Vec2, tone: Tone = "lo", size = 1.2): string {
  const end = ([x, y]: Vec2): string =>
    `<circle class="iso-wire-end" cx="${coordinate(x)}" cy="${coordinate(y)}" r="${size}"/>`;

  return `<g class="iso-wire" data-tone="${tone}">${lineSvg(pathOf([from, to]), tone)}${end(from)}${end(to)}</g>`;
}

/* a lit status dot: the colour is a theme variable, so it re-themes */
export function ledSvg([x, y]: Vec2, colour: string, size = 1.1): string {
  return `<circle cx="${coordinate(x)}" cy="${coordinate(y)}" r="${size}" fill="${colour}"/>`;
}
