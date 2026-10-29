import { boxCorners, dotGrid } from "../iso/iso-plan.ts";
import { cylinder, slabOf } from "../iso/iso-solids.ts";
import { lineOnTop } from "../iso/iso-strokes.ts";
import { dotsSvg, ledSvg, lineSvg, solidSvg } from "../iso/iso-svg.ts";
import type { Plan, Vec3 } from "../iso/iso-types.ts";
import { deckScreen, type ScreenInk } from "./look-monitor-screen.ts";
import { plate, rig, type ObjectArt, type Rig } from "./object-rig.ts";

export type MonitorShows =
  | { kind: "one"; ink: ScreenInk }
  | { kind: "split"; left: ScreenInk; right: ScreenInk };

const PLATE: Plan = { x: -58, y: -30, w: 116, d: 62, r: 6 };

const FRAME = "M-41 -70H41V-22H-41Z";

function screen(R: Rig, id: string, shows: MonitorShows): string {
  const left = shows.kind === "one" ? shows.ink : shows.left;
  const right = shows.kind === "one" ? null : shows.right;
  const half = `<clipPath id="${id}-half"><rect x="0" y="-70" width="41" height="48"/></clipPath>`;
  const split = right
    ? `${half}<g clip-path="url(#${id}-half)">${deckScreen(right)}</g><path class="iso-line" data-tone="faint" d="M0 -70V-22"/>`
    : "";

  return [
    `<clipPath id="${id}"><path transform="${R.face(2)}" d="${FRAME}"/></clipPath>`,
    `<g clip-path="url(#${id})"><g transform="${R.face(2)}">${deckScreen(left)}${split}</g></g>`,
    `<g transform="${R.face(2)}"><path class="iso-line" data-tone="lo" d="${FRAME}"/></g>`,
  ].join("");
}

function keyboard(R: Rig): string {
  const { P } = R;
  const kb: Plan = { x: -34, y: 12, w: 68, d: 15, r: 2 };
  const keys = dotGrid([kb.x + 4, kb.y + 3], { columns: 15, rows: 3, gap: 4.3 }, 2.4, P);

  return [
    solidSvg(slabOf(kb, 0, 2.4, P, 3, 0.4), { tone: "mid" }),
    dotsSvg(keys, { size: 0.5, tone: "lo" }),
    lineSvg(lineOnTop([kb.x + 18, kb.y + 12.2], [kb.x + 50, kb.y + 12.2], 2.4, P), "lo"),
    solidSvg(cylinder({ cx: 46, cy: 18, radius: 5 }, 0, 2.6, P, 24, 0.5), { tone: "mid" }),
    lineSvg(lineOnTop([46, 13.4], [46, 17], 2.6, P), "faint"),
  ].join("");
}

function stand(R: Rig): string {
  const { P } = R;

  return [
    solidSvg(slabOf({ x: -18, y: -16, w: 36, d: 20, r: 4 }, 0, 2.2, P, 5, 0.6), { tone: "mid" }),
    solidSvg(slabOf({ x: -4, y: -9, w: 8, d: 5, r: 1.5 }, 2.2, 18, P, 3), {
      tone: "mid",
      crease: "none",
    }),
    solidSvg(slabOf({ x: -46, y: -4, w: 92, d: 6, r: 2 }, 18, 56, P, 4, 0.6), { tone: "mid" }),
  ].join("");
}

/* a desk monitor whose screen shows the Deck in a theme */
export function lookMonitor(
  shows: MonitorShows,
  id: string,
  size: { w: number; h: number },
): ObjectArt {
  const corners: Vec3[] = [...boxCorners(PLATE, -8, 0), [-46, -4, 76], [46, 2, 76]];
  const R = rig(corners, size.w, size.h, 62, 10);
  const led = ledSvg(R.at([40, 2, 19.6]), "var(--tone-green)", 0.8);
  const body = [plate(R, PLATE), stand(R), screen(R, id, shows), led, keyboard(R)].join("");

  return { label: "A desk monitor showing the Deck", body };
}
