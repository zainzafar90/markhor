import { boxCorners, dotGrid } from "../iso/iso-plan.ts";
import { haloOf, slabOf } from "../iso/iso-solids.ts";
import { lineOnTop } from "../iso/iso-strokes.ts";
import { dotsSvg, ledSvg, lineSvg, solidSvg } from "../iso/iso-svg.ts";
import type { Plan } from "../iso/iso-types.ts";
import type { MachineLook } from "./machine-look.ts";
import { rig, type ObjectArt, type Rig } from "./object-rig.ts";

const CASE: Plan = { x: -52, y: -24, w: 104, d: 46, r: 1.5 };

function bays(): string {
  const drives = [0, 1, 2, 3].map(
    (i) =>
      `<rect x="${-40 + i * 17}" y="-15" width="14" height="5" rx="1" fill="var(--anatomy-shade-1)" stroke="var(--anatomy-lo)" stroke-width=".6"/><rect x="${-37 + i * 17}" y="-13.1" width="6" height="1.2" rx=".6" fill="var(--anatomy-faint)"/>`,
  );
  const ports = [0, 1, 2, 3, 4, 5].map(
    (i) =>
      `<rect x="${30 + (i % 3) * 4.6}" y="${-14.6 + Math.floor(i / 3) * 6}" width="3" height="4.2" rx="1.2" fill="none" stroke="var(--anatomy-lo)" stroke-width=".6"/>`,
  );

  return `${drives.join("")}${ports.join("")}<path class="iso-line" data-tone="faint" d="M-52 -7.5H52"/>`;
}

function ears(R: Rig): string {
  const { P } = R;
  const feet = [-46, 40].map((x) =>
    solidSvg(slabOf({ x, y: -30, w: 6, d: 56, r: 1 }, -6, 3, P, 2, 0.4), { tone: "lo" }),
  );
  const brackets = [-58, 52].map((x) =>
    solidSvg(slabOf({ x, y: 20, w: 6, d: 2.5, r: 0.6 }, -3, 21, P, 2), {
      tone: "mid",
      crease: "none",
    }),
  );

  return [...feet, ...brackets].join("");
}

/* the three lights: blink while asking, steady green when online */
function lights(R: Rig, look: MachineLook): string {
  const spots = [-42, -36, -30].map((x) => R.at([x, 22, 4]));

  if (look === "checking") {
    return dotsSvg(spots, { size: 1, tone: "hi", pulse: true, working: true });
  }

  const colour = look === "awake" ? "var(--tone-green)" : "var(--anatomy-faint)";

  return spots.map((spot) => ledSvg(spot, colour, 1)).join("");
}

/* a rack server; its lights blink until the machine answers */
export function machineRack(look: MachineLook, size: { w: number; h: number }): ObjectArt {
  const R = rig(
    boxCorners({ x: -60, y: -30, w: 120, d: 56, r: 2 }, -6, 20),
    size.w,
    size.h,
    58,
    12,
  );
  const { P, at } = R;
  const grille = dotGrid([-36, -18], { columns: 12, rows: 3, gap: 3.6 }, 18, P);
  const screws = [at([-48, -20, 18]), at([48, -20, 18]), at([-48, 18, 18]), at([48, 18, 18])];
  const studs = [at([-55, 22, 13]), at([-55, 22, 3]), at([55, 22, 13]), at([55, 22, 3])];
  const body = [
    `<path class="iso-halo" d="${haloOf(CASE, -6, 4, P)}"/>`,
    ears(R),
    solidSvg(slabOf(CASE, -3, 21, P, 2, 0.6), { tone: "mid" }),
    lineSvg(lineOnTop([CASE.x, -2], [CASE.x + CASE.w, -2], 18, P), "faint"),
    dotsSvg(grille, { size: 0.45, tone: "lo" }),
    dotsSvg(screws, { size: 0.45 }),
    `<g transform="${R.face(22)}">${bays()}</g>`,
    dotsSvg(studs, { size: 0.5, tone: "hi" }),
    lights(R, look),
  ];

  return { label: `A rack server, ${look}`, body: body.join("") };
}
