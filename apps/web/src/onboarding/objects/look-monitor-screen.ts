import type { Theme } from "../../theme/theme-roles.ts";

/* the colours a theme paints its own Deck with */
export type ScreenInk = {
  bg: string;
  panel: string;
  card: string;
  line: string;
  acc: string;
  text: string;
  fa: string;
};

export function inkOf(theme: Theme): ScreenInk {
  const c = theme.colors;

  return {
    bg: c["bg-sidebar"],
    panel: c.bg,
    card: c["bg-raised"],
    line: c["border-strong"],
    acc: c["accent-tint"],
    text: c.text,
    fa: c["text-faint"],
  };
}

/* rx follows the live roundness through CSS; the attribute is the fallback */
function box(
  x: number,
  y: number,
  size: [number, number],
  fill: string,
  stroke: string,
  scale: string,
): string {
  return `<rect class="iso-rx" style="--rx-k:${scale}" x="${x}" y="${y}" width="${size[0]}" height="${size[1]}" rx="2" fill="${fill}" stroke="${stroke}" stroke-width=".5"/>`;
}

function bar(
  x: number,
  y: number,
  width: number,
  height: number,
  fill: string,
  opacity: number,
): string {
  return `<rect x="${x}" y="${y}" width="${width}" height="${height}" rx="${height / 2}" fill="${fill}" opacity="${opacity}"/>`;
}

function sideCard(ink: ScreenInk, z: number, on: boolean): string {
  const x = -38.5;
  const line = on ? ink.acc : ink.line;

  return [
    box(x, -z, [24, 9], ink.card, line, "1"),
    bar(x + 2.5, -z + 2.2, 12, 1.4, ink.text, 0.8),
    bar(x + 2.5, -z + 5.4, on ? 16 : 9, 1.2, on ? ink.acc : ink.fa, 0.9),
  ].join("");
}

function panel(ink: ScreenInk): string {
  return [
    box(-11.5, -67, [50, 43], ink.panel, ink.line, "1.2"),
    bar(-7.5, -63.5, 18, 1.4, ink.text, 0.85),
    box(-7.5, -59, [40, 12], ink.card, ink.line, "1"),
    `<circle cx="-4.5" cy="-55" r="1.3" fill="none" stroke="${ink.acc}" stroke-width=".6"/>`,
    bar(-1.5, -55.6, 20, 1.2, ink.fa, 1),
    bar(-1.5, -51.6, 14, 1.2, ink.fa, 1),
    box(-7.5, -33, [40, 7], ink.card, ink.line, "1.4"),
    `<circle cx="29" cy="-29.5" r="2" fill="${ink.text}"/>`,
  ].join("");
}

/* the Deck as one theme paints it: card list left, open chat right */
export function deckScreen(ink: ScreenInk): string {
  const cards = [66, 55, 44].map((z, index) => sideCard(ink, z, index === 0)).join("");

  return `<rect x="-41" y="-70" width="82" height="48" fill="${ink.bg}"/>${cards}${panel(ink)}`;
}
