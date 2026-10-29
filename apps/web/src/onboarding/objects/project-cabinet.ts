import { boxCorners } from "../iso/iso-plan.ts";
import { iso } from "../iso/iso-projection.ts";
import { haloOf, slabOf } from "../iso/iso-solids.ts";
import { dotsSvg, solidSvg } from "../iso/iso-svg.ts";
import type { Plan, Vec2 } from "../iso/iso-types.ts";
import { rig, type Rig } from "./object-rig.ts";

export const DRAWER_TRAVEL = 36;

const CASE: Plan = { x: -46, y: -34, w: 92, d: 68, r: 2 };

const FOOT: Plan = { x: -50, y: -36, w: 100, d: 72, r: 3 };

export type CabinetSize = { w: number; h: number };

function cabinetRig(size: CabinetSize): Rig {
  return rig(boxCorners({ ...FOOT, d: 112 }, 0, 100), size.w, size.h, 50, 14);
}

function front(R: Rig, y: number, span: { z0: number; z1: number }, lit: boolean): string {
  const { P, at } = R;
  const { z0, z1 } = span;
  const yf = y + 2.4;
  const mid = (z0 + z1) / 2;
  const style = {
    tone: lit ? ("hi" as const) : ("mid" as const),
    crease: lit ? ("lo" as const) : ("faint" as const),
    lit,
  };
  const plateWidth = lit ? 18 : 12;
  const label = `<g transform="${R.face(yf)}"><rect x="-16" y="${-(z1 - 4)}" width="32" height="7" rx="1" fill="var(--anatomy-shade-1)" stroke="var(--anatomy-lo)" stroke-width=".6"/><rect x="-12" y="${-(z1 - 6.4)}" width="${plateWidth}" height="1.4" rx=".7" fill="var(--anatomy-${lit ? "hi" : "mid"})"/></g>`;
  const knob = (x: number): string =>
    solidSvg(slabOf({ x, y: yf, w: 3, d: 3, r: 0.8 }, mid - 5, 3, P, 2), {
      tone: "mid",
      crease: "none",
    });

  return [
    solidSvg(slabOf({ x: -42, y, w: 84, d: 2.4, r: 0.8 }, z0, z1 - z0, P, 2, 0.4), style),
    label,
    dotsSvg([at([-14, yf, z1 - 4.6]), at([14, yf, z1 - 4.6])], { size: 0.4 }),
    knob(-12),
    knob(9),
    solidSvg(slabOf({ x: -13, y: yf + 3, w: 26, d: 2.4, r: 1.2 }, mid - 5.4, 3.6, P, 3), {
      tone: "mid",
      crease: "none",
    }),
  ].join("");
}

/* the carcase with its two shut drawers; never moves */
export function cabinetBase(size: CabinetSize): string {
  const R = cabinetRig(size);
  const { P } = R;

  return [
    `<path class="iso-halo" d="${haloOf(FOOT, 0, 6, P)}"/>`,
    solidSvg(slabOf(FOOT, 0, 6, P, 4, 0.8), { tone: "lo" }),
    solidSvg(slabOf(CASE, 6, 92, P, 3, 1), { tone: "mid" }),
    solidSvg(slabOf({ x: -48, y: -35, w: 96, d: 70, r: 2.5 }, 98, 3, P, 3, 0.8), { tone: "mid" }),
    front(R, 34, { z0: 70, z1: 94 }, false),
    front(R, 34, { z0: 10, z1: 34 }, false),
  ].join("");
}

function files(R: Rig, y0: number): string {
  const { P } = R;
  const out: string[] = [];

  for (let i = 0; i < 6; i++) {
    const y = y0 + 6 + i * 7.6;
    const on = i === 3;
    const style = {
      tone: on ? ("hi" as const) : ("mid" as const),
      crease: "none" as const,
      lit: on,
    };

    out.push(solidSvg(slabOf({ x: -33, y, w: 66, d: 1.2, r: 0.4 }, 41.6, 11, P, 2), style));
    out.push(
      solidSvg(slabOf({ x: -30 + (i % 3) * 20, y, w: 14, d: 1.2, r: 0.4 }, 52.6, 3, P, 2), style),
    );
  }

  return out.join("");
}

/* the middle drawer built shut; the page slides it out */
export function cabinetDrawer(size: CabinetSize): string {
  const R = cabinetRig(size);
  const { P } = R;
  const y0 = -24;
  const yF = 34;
  const wall = (x: number, w: number, d: number, y: number): string =>
    solidSvg(slabOf({ x, y, w, d, r: 0.6 }, 41.6, 14, P, 2), { tone: "mid" });

  return [
    solidSvg(slabOf({ x: -40, y: y0, w: 80, d: yF - y0, r: 0.8 }, 40, 1.6, P, 2), { tone: "lo" }),
    wall(-40, 80, 2, y0),
    wall(-40, 2, yF - y0, y0),
    files(R, y0),
    wall(38, 2, yF - y0, y0),
    front(R, yF, { z0: 38, z1: 62 }, true),
  ].join("");
}

/* screen offset of the full pull, as a CSS translate */
export function drawerSlide(size: CabinetSize): Vec2 {
  const { P } = cabinetRig(size);
  const from = iso([0, 0, 0], P);
  const to = iso([0, DRAWER_TRAVEL, 0], P);

  return [to[0] - from[0], to[1] - from[1]];
}

export const CABINET_LABEL = "A drawer cabinet; the middle drawer opens when a project is chosen";
