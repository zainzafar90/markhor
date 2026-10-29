import { boxCorners } from "../iso/iso-plan.ts";
import { sideMatrix } from "../iso/iso-matrix.ts";
import { pathOf } from "../iso/iso-projection.ts";
import { slabOf } from "../iso/iso-solids.ts";
import { planOutline } from "../iso/iso-strokes.ts";
import { dotsSvg, lineSvg, solidSvg } from "../iso/iso-svg.ts";
import type { Plan, Vec3 } from "../iso/iso-types.ts";
import { AGENT_MARK, type DockAgent } from "./agent-marks.ts";
import { plate, rig, type Rig } from "./object-rig.ts";
import { screenRise } from "./object-rise.ts";

export const RACK_SLOTS: readonly number[] = [-75, -45, -15, 15, 45, 75];

const PLATE: Plan = { x: -104, y: -34, w: 208, d: 68, r: 6 };

const BLOCK: Plan = { x: -94, y: -22, w: 188, d: 40, r: 4 };

const FRONT = 18;

export type RackSize = { w: number; h: number };

function rackRig(size: RackSize): Rig {
  const points: Vec3[] = [...boxCorners(PLATE, -8, 0), [-90, 0, 52], [90, 0, 52]];

  return rig(points, size.w, size.h, 56, 16);
}

function slots(R: Rig): string {
  const { P, at } = R;

  return RACK_SLOTS.map((x) => {
    const well = [
      at([x - 3, -18, 10]),
      at([x + 3, -18, 10]),
      at([x + 3, 14, 10]),
      at([x - 3, 14, 10]),
    ];

    return [
      `<path class="iso-shade" data-shade="0" d="${pathOf(well, true)}"/>`,
      lineSvg(planOutline({ x: x - 3, y: -18, w: 6, d: 32, r: 0.6 }, 10, P, 2), "lo"),
    ].join("");
  }).join("");
}

function fronts(R: Rig, filled: number): string {
  const { P, at } = R;

  return RACK_SLOTS.map((x, i) => {
    const pips = Array.from({ length: i + 1 }, (_, j) =>
      at([x - (i * 1.6) / 2 + j * 1.6, FRONT + 1, 5]),
    );

    return [
      solidSvg(slabOf({ x: x - 7, y: FRONT, w: 14, d: 1, r: 0.8 }, 2, 6, P, 2), {
        tone: "lo",
        crease: "none",
      }),
      dotsSvg(pips, { size: 0.45, tone: i < filled ? "hi" : "lo" }),
    ].join("");
  }).join("");
}

function dividers(R: Rig): string {
  const { P } = R;

  return [-90, -60, -30, 0, 30, 60, 90]
    .map((x) =>
      solidSvg(slabOf({ x: x - 1, y: -20, w: 2, d: 36, r: 0.6 }, 10, 12, P, 2, 0.3), {
        tone: "mid",
        crease: "none",
      }),
    )
    .join("");
}

/* the rack without cards; the card is its own group so it can drop in */
export function rackBase(size: RackSize, filled: number): string {
  const R = rackRig(size);
  const { P, at } = R;

  return [
    plate(R, PLATE),
    solidSvg(slabOf(BLOCK, 0, 10, P, 5, 0.8), { tone: "mid" }),
    slots(R),
    fronts(R, filled),
    dividers(R),
    dotsSvg([at([-90, 14, 22]), at([90, 14, 22])], { size: 0.4 }),
  ].join("");
}

/* the first card, seated in slot one, marked with its agent when known */
export function rackCard(size: RackSize, agent: DockAgent | null): string {
  const R = rackRig(size);
  const { P } = R;
  const x = RACK_SLOTS[0] ?? 0;
  const card: Plan = { x: x - 1.5, y: -16, w: 3, d: 30, r: 0.8 };
  const face = sideMatrix([x + 1.5, 0], 6, P, "right");
  const mark = agent ? `<g transform="translate(-10 -38) scale(.7)">${AGENT_MARK[agent]}</g>` : "";
  const art = `<g transform="${face}">${mark}<rect x="-10" y="-26" width="18" height="1.4" rx=".7" fill="var(--anatomy-hi)"/><rect x="-10" y="-21" width="12" height="1.2" rx=".6" fill="var(--anatomy-mid)"/><circle cx="-8.4" cy="-12" r="1.8" fill="none" stroke="var(--anatomy-mid)" stroke-width=".6"/></g>`;

  return solidSvg(slabOf(card, 6, 42, P, 2, 0.4), { tone: "hi", crease: "lo", lit: true }) + art;
}

/* how far above its slot the card starts, in floor units */
const CARD_HOVER = 36;

export function rackRise(size: RackSize): number {
  return screenRise(CARD_HOVER, rackRig(size).P);
}
