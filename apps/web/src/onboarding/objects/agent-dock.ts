import { boxCorners, circleRing } from "../iso/iso-plan.ts";
import { pathOf } from "../iso/iso-projection.ts";
import { topMatrix } from "../iso/iso-matrix.ts";
import { cylinder, slabOf } from "../iso/iso-solids.ts";
import { knurl, ring, sideArc, sideSeam, topTicks } from "../iso/iso-strokes.ts";
import { dotsSvg, lineSvg, solidSvg } from "../iso/iso-svg.ts";
import type { Plan, Vec3 } from "../iso/iso-types.ts";
import { AGENT_MARK, type DockAgent } from "./agent-marks.ts";
import { plate, rig, type Rig } from "./object-rig.ts";
import { screenRise } from "./object-rise.ts";

export const SOCKETS: readonly number[] = [-84, -28, 28, 84];

const PLATE: Plan = { x: -126, y: -30, w: 252, d: 60, r: 6 };

const RAIL: Plan = { x: -116, y: -17, w: 232, d: 34, r: 4 };

const SEAT = 5;

/* how high a token waits above its socket, in floor units */
const HOVER = 22;

export type DockSize = { w: number; h: number };

function dockRig(size: DockSize): Rig {
  const points: Vec3[] = [...boxCorners(PLATE, -8, 0), [-100, 0, 40], [100, 0, 40]];

  return rig(points, size.w, size.h, 72, 18);
}

function frame(R: Rig): string {
  const { P, at } = R;
  const strip: Plan = { x: -100, y: 19.5, w: 200, d: 6, r: 1 };
  const ticks = topTicks(
    { from: strip.x + 3, to: strip.x + strip.w - 3, step: 4, every: 7 },
    { at: strip.y + 0.6, z: 0.6 },
    [1.6, 3.2],
    P,
  );
  const posts = [-120, 114].map((x) =>
    solidSvg(slabOf({ x, y: -19, w: 6, d: 38, r: 1.5 }, 0, 12, P, 3, 0.5), { tone: "mid" }),
  );

  return [
    solidSvg(slabOf(RAIL, 0, 8, P, 5, 0.8), { tone: "mid" }),
    lineSvg(sideSeam(RAIL, 4, P, 5), "faint"),
    ...posts,
    dotsSvg([at([-117, -12, 12]), at([-117, 12, 12]), at([117, -12, 12]), at([117, 12, 12])], {
      size: 0.45,
    }),
    solidSvg(slabOf(strip, 0, 0.6, P, 3), { tone: "lo", crease: "none" }),
    lineSvg(ticks.minor, "lo"),
    lineSvg(ticks.major, "mid"),
  ].join("");
}

function socket(R: Rig, x: number): string {
  const { P, at } = R;
  const well = pathOf(
    circleRing(x, 0, 13.5, 40).map(([a, b]) => at([a, b, 8])),
    true,
  );

  return [
    `<path class="iso-shade" data-shade="0" d="${well}"/>`,
    lineSvg(ring({ cx: x, cy: 0, radius: 13.5 }, 8, P, 40), "lo"),
    lineSvg(ring({ cx: x, cy: 0, radius: 10 }, 8, P, 32), "faint"),
    `<g transform="${R.face(17)}"><circle cx="${x}" cy="-4" r="1.5" fill="var(--anatomy-shade-0)" stroke="var(--anatomy-lo)" stroke-width=".5"/></g>`,
  ].join("");
}

/* everything that never moves: plate, rail, ruler and the empty sockets */
export function dockBase(size: DockSize): string {
  const R = dockRig(size);

  return [plate(R, PLATE), frame(R), ...SOCKETS.map((x) => socket(R, x))].join("");
}

/* the signed-in light over a socket; fades in when it is lit */
export function dockLed(size: DockSize, index: number): string {
  const R = dockRig(size);
  const x = SOCKETS[index] ?? 0;

  return `<g transform="${R.face(17)}"><circle cx="${x}" cy="-4" r="1.5" fill="var(--tone-green)"/></g>`;
}

/* a token seated in its socket; the page lifts it with a translate */
export function dockToken(size: DockSize, index: number, agent: DockAgent, lit: boolean): string {
  const R = dockRig(size);
  const { P } = R;
  const x = SOCKETS[index] ?? 0;
  const top = SEAT + 8;
  const at = { cx: x, cy: 0, radius: 12 };
  const mark = `<g transform="${topMatrix([x, 0], top, P)}"><g transform="translate(-6.4 -6.4) scale(.8)">${AGENT_MARK[agent]}</g></g>`;

  return [
    solidSvg(cylinder(at, SEAT, 8, P, 40, 0.8), { tone: "hi", crease: "lo", lit }),
    lineSvg(sideArc(at, SEAT + 3, P, 28), "faint"),
    lineSvg(knurl(at, { z0: SEAT + 3.6, z1: top - 0.8 }, 30, P, 0.4), "faint"),
    lineSvg(ring({ cx: x, cy: 0, radius: 9.5 }, top, P, 32), "faint"),
    mark,
  ].join("");
}

/* screen pixels a token hovers above its seat */
export function dockRise(size: DockSize): number {
  return screenRise(HOVER, dockRig(size).P);
}
