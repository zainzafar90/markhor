import { extrude } from "../iso/iso-extrude.ts";
import { boxCorners, corners, insetPlan } from "../iso/iso-plan.ts";
import { iso } from "../iso/iso-projection.ts";
import { slabOf } from "../iso/iso-solids.ts";
import { dotsSvg, solidSvg } from "../iso/iso-svg.ts";
import type { Plan, Projection, Vec2 } from "../iso/iso-types.ts";
import { plate, rig, type ObjectArt } from "./object-rig.ts";

const BASE: Plan = { x: -44, y: -44, w: 88, d: 88, r: 12 };

/* the Z outline in letter space, y down */
const LETTER: readonly Vec2[] = [
  [-26, -20],
  [26, -20],
  [26, -12],
  [-11, 12],
  [26, 12],
  [26, 20],
  [-26, 20],
  [-26, 12],
  [11, -12],
  [-26, -12],
];

/* the letter is drawn flat on screen, so map it back onto the floor */
function floorLetter(P: Projection): Vec2[] {
  const [ox, oy] = iso([0, 0, 0], P);
  const [ax, ay] = iso([1, 0, 0], P);
  const [bx, by] = iso([0, 1, 0], P);
  const m = [ax - ox, ay - oy, bx - ox, by - oy] as const;
  const det = m[0] * m[3] - m[2] * m[1];
  const s = 1.25;

  return LETTER.map(([u, v]) => [
    ((m[3] * u - m[2] * v) * s) / det,
    ((-m[1] * u + m[0] * v) * s) / det,
  ]);
}

/* the Zenro Z as a raised plaque on a plinth */
export function welcomePlaque(size: { w: number; h: number }): ObjectArt {
  const R = rig(boxCorners(BASE, -8, 22), size.w, size.h, 30, 14);
  const { P, at } = R;
  const letter = extrude(floorLetter(P), 3, 9, P, { convex: false, bevel: 0.6 });
  const studs = corners(insetPlan(BASE, 8), 6).map(([x, y]) => at([x, y, 3]));
  const body = [
    plate(R, BASE, 6, 3),
    solidSvg(slabOf(insetPlan(BASE, 8), 0, 3, P, 8, 0.6), { tone: "mid" }),
    solidSvg(letter, { tone: "hi", crease: "lo", lit: true }),
    dotsSvg(studs, { size: 0.45 }),
  ];

  return { label: "The Zenro Z as a raised plaque on a plinth", body: body.join("") };
}
