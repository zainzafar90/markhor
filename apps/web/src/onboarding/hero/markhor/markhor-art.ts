import type { HeroArt } from "../hero-figure.tsx";
import { tubeChunks, type Chunk } from "../hero-tube.ts";
import { rigOf } from "../hero-parts.ts";
import { silhouetteOf } from "../hero-node.ts";
import { boxCorners } from "../iso/iso-plan.ts";
import { cameraOf } from "../iso/iso-projection.ts";
import type { Vec3 } from "../iso/iso-types.ts";
import { hornSpec } from "./markhor-horn.ts";
import { CUP_TOP, medallion, cupCentres } from "./markhor-medallion.ts";
import { PLINTH, plinth } from "./markhor-plinth.ts";

export const MARKHOR_VIEW = { w: 300, h: 340 };

const AZIMUTH = 45;

function reach(): Vec3[] {
  return [
    ...boxCorners(PLINTH, -5, 12),
    [-80, 0, CUP_TOP + 132],
    [80, 0, CUP_TOP + 132],
    [0, 0, CUP_TOP + 136],
  ];
}

export function markhorArt(): HeroArt {
  const { P } = rigOf(reach(), MARKHOR_VIEW, AZIMUTH, 14);
  const { sinA, cosA } = cameraOf(P);
  const frame = {
    right: [sinA, -cosA, 0] as const,
    forward: [cosA, sinA, 0] as const,
  };
  const centres = cupCentres(P);
  const horns: Chunk[] = ([-1, 1] as const).flatMap((side) => {
    const [cx, cy] = centres[side === -1 ? 0 : 1] ?? [0, 0];
    const base: Vec3 = [cx, cy, CUP_TOP + 2.6];

    return tubeChunks(hornSpec({ ...frame, base }, side), P);
  });
  const base = plinth(P);
  const middle = medallion(P);
  const ordered = horns.toSorted((a, b) => a.depth - b.depth);

  return {
    label: "A machined desk plaque with a pair of corkscrew markhor horns",
    view: MARKHOR_VIEW,
    body: [...base.nodes, ...middle.nodes, ...ordered.map((chunk) => chunk.node)],
    silhouette: [
      ...silhouetteOf([...base.solids, ...middle.solids]),
      ...ordered.map((c) => c.hull),
    ],
  };
}
