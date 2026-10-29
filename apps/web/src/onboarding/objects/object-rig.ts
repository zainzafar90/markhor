import { sideMatrix } from "../iso/iso-matrix.ts";
import { corners, insetPlan } from "../iso/iso-plan.ts";
import { depthOf, fitProjection, iso } from "../iso/iso-projection.ts";
import { cylinder, haloOf, slabOf } from "../iso/iso-solids.ts";
import { planOutline, ring } from "../iso/iso-strokes.ts";
import { dotsSvg, lineSvg, solidSvg } from "../iso/iso-svg.ts";
import type { Plan, Projection, Vec2, Vec3 } from "../iso/iso-types.ts";

export type ObjectArt = { label: string; body: string };

export type Rig = {
  P: Projection;
  at(point: Vec3): Vec2;
  face(y: number): string;
  byDepth(points: readonly Vec2[]): Vec2[];
};

/* one projection per object, fitted to its figure */
export function rig(
  points: readonly Vec3[],
  width: number,
  height: number,
  azimuth = 58,
  pad = 14,
): Rig {
  const P = fitProjection(points, width, height, { pad, azimuth });

  return {
    P,
    at: (point) => iso(point, P),
    face: (y) => sideMatrix([0, y], 0, P, "left"),
    byDepth: (list) =>
      list.toSorted((a, b) => depthOf([a[0], a[1], 0], P) - depthOf([b[0], b[1], 0], P)),
  };
}

/* the feet-and-slab base most objects stand on */
export function plate(R: Rig, plan: Plan, height = 5, foot = 3): string {
  const { P, at, byDepth } = R;
  const out = [`<path class="iso-halo" d="${haloOf(plan, -height - foot, height, P)}"/>`];

  for (const [x, y] of byDepth(corners(plan, 10))) {
    const base = { cx: x, cy: y };

    out.push(
      solidSvg(cylinder({ ...base, radius: 4.2 }, -height - foot, 1.2, P, 20), { tone: "lo" }),
      solidSvg(cylinder({ ...base, radius: 3.2 }, -height - foot + 1.2, foot - 1.2, P, 20), {
        tone: "mid",
      }),
    );
  }

  out.push(solidSvg(slabOf(plan, -height, height, P, 6, 1), { tone: "mid" }));
  out.push(lineSvg(planOutline(insetPlan(plan, 3.5), 0, P), "faint"));

  const screws = corners(plan, 6);
  const rings = screws.map(([x, y]) => ring({ cx: x, cy: y, radius: 1.6 }, 0, P, 14));

  out.push(lineSvg(rings.join(""), "lo"));
  out.push(
    dotsSvg(
      screws.map(([x, y]) => at([x, y, 0])),
      { size: 0.45 },
    ),
  );

  return out.join("");
}
