import { boxCorners, dotGrid } from "../iso/iso-plan.ts";
import { haloOf, slabOf } from "../iso/iso-solids.ts";
import { planOutline } from "../iso/iso-strokes.ts";
import { dotsSvg, ledSvg, lineSvg, solidSvg } from "../iso/iso-svg.ts";
import type { Plan, Vec3 } from "../iso/iso-types.ts";
import { rig, type ObjectArt, type Rig } from "./object-rig.ts";

const BASE: Plan = { x: -44, y: -28, w: 88, d: 58, r: 4 };

function bar(x: number, y: number, width: number, fill: string): string {
  return `<rect x="${x}" y="${y}" width="${width}" height="1.6" rx=".8" fill="${fill}"/>`;
}

function prompt(): string {
  return [
    bar(-35, -51, 9, "var(--accent-tint)"),
    bar(-24, -51, 22, "var(--text-muted)"),
    bar(-35, -46, 30, "var(--text-faint)"),
    bar(-35, -41, 16, "var(--text-faint)"),
    `<rect x="-35" y="-36" width="3" height="3" fill="var(--accent-tint)"/>`,
  ].join("");
}

function lid(R: Rig, awake: boolean): string {
  const { P } = R;
  const fill = awake ? "var(--code-bg)" : "var(--anatomy-shade-0)";

  return [
    solidSvg(slabOf({ x: -44, y: -31, w: 88, d: 3, r: 1.2 }, 3, 58, P, 3, 0.4), { tone: "mid" }),
    `<g transform="${R.face(-28)}"><rect x="-40" y="-57" width="80" height="48" rx="1.5" fill="${fill}"/>${awake ? prompt() : ""}<path class="iso-line" data-tone="lo" d="M-40 -57H40V-9H-40Z"/></g>`,
    solidSvg(slabOf({ x: -28, y: -29, w: 56, d: 4, r: 2 }, 2, 3, P, 4), {
      tone: "lo",
      crease: "none",
    }),
  ].join("");
}

function deck(R: Rig): string {
  const { P } = R;
  const well: Plan = { x: -38, y: -22, w: 76, d: 26, r: 2.5 };
  const keys = dotGrid([well.x + 4, well.y + 4], { columns: 15, rows: 4, gap: 4.9 }, 4, P);

  return [
    solidSvg(slabOf(BASE, 0, 4, P, 6, 0.8), { tone: "mid" }),
    lineSvg(planOutline(well, 4, P, 4), "faint"),
    dotsSvg(keys, { size: 0.55, tone: "lo" }),
    lineSvg(planOutline({ x: -16, y: 8, w: 32, d: 16, r: 2 }, 4, P, 4), "lo"),
  ].join("");
}

/* a laptop; asleep goes dark */
export function machineLaptop(awake: boolean, size: { w: number; h: number }): ObjectArt {
  const corners: Vec3[] = [...boxCorners(BASE, 0, 4), [-44, -30, 62], [44, -27, 62]];
  const R = rig(corners, size.w, size.h, 58, 12);
  const light = awake ? "var(--tone-green)" : "var(--anatomy-lo)";
  const body = [
    `<path class="iso-halo" d="${haloOf(BASE, 0, 4, R.P)}"/>`,
    lid(R, awake),
    deck(R),
    ledSvg(R.at([38, 30, 2]), light, 0.8),
  ];

  return { label: `A laptop, ${awake ? "awake" : "asleep"}`, body: body.join("") };
}
