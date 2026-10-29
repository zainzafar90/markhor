import { boxCorners, dotGrid, insetPlan } from "../iso/iso-plan.ts";
import { cylinder, haloOf, slabOf } from "../iso/iso-solids.ts";
import { planOutline, sideSeam } from "../iso/iso-strokes.ts";
import { dotsSvg, ledSvg, lineSvg, solidSvg } from "../iso/iso-svg.ts";
import type { Plan } from "../iso/iso-types.ts";
import type { MachineLook } from "./machine-look.ts";
import { rig, type ObjectArt } from "./object-rig.ts";

const BOX: Plan = { x: -30, y: -30, w: 60, d: 60, r: 9 };

export function machineMiniPc(look: MachineLook, size: { w: number; h: number }): ObjectArt {
  const awake = look === "awake";
  const R = rig(boxCorners({ x: -36, y: -36, w: 72, d: 72, r: 9 }, -2, 18), size.w, size.h, 58, 20);
  const { P } = R;
  const vents = dotGrid([-12, -12], { columns: 7, rows: 7, gap: 4 }, 16, P);
  const spot = R.at([20, 30, 9]);
  const light =
    look === "checking"
      ? dotsSvg([spot], { size: 0.9, tone: "hi", pulse: true, working: true })
      : ledSvg(spot, awake ? "var(--tone-green)" : "var(--anatomy-faint)", 0.9);
  const port = `<g transform="${R.face(30)}"><rect x="-14" y="-10" width="10" height="2.4" rx="1.2" fill="var(--anatomy-shade-0)" stroke="var(--anatomy-lo)" stroke-width=".6"/></g>`;
  const body = [
    `<path class="iso-halo" d="${haloOf(BOX, 0, 2, P)}"/>`,
    solidSvg(cylinder({ cx: 0, cy: 0, radius: 22 }, 0, 2, P, 48), { tone: "lo" }),
    solidSvg(slabOf(BOX, 2, 12, P, 9, 1.2), { tone: awake ? "hi" : "mid", crease: "lo" }),
    lineSvg(planOutline(insetPlan(BOX, 3), 16, P, 9), "faint"),
    lineSvg(sideSeam(BOX, 5, P, 9), "faint"),
    dotsSvg(vents, { size: 0.4, tone: "faint" }),
    solidSvg(slabOf({ x: 4, y: 30, w: 8, d: 1, r: 0.5 }, 7, 3, P, 2), {
      tone: "lo",
      crease: "none",
    }),
    port,
    light,
  ];

  return { label: `A computer, ${look}`, body: body.join("") };
}
