import { solidNode, type HeroNode } from "../hero-node.ts";
import { haloNode } from "../hero-parts.ts";
import { corners, insetPlan } from "../iso/iso-plan.ts";
import { depthOf } from "../iso/iso-projection.ts";
import { cylinder, haloOf, slabOf } from "../iso/iso-solids.ts";
import type { Plan, Projection, SolidPaths, Vec2 } from "../iso/iso-types.ts";

export const PLINTH: Plan = { x: -64, y: -64, w: 128, d: 128, r: 10 };

export const TOP_Z = 11;

const UPPER = insetPlan(PLINTH, 13);

export type Built = { nodes: HeroNode[]; solids: SolidPaths[] };

function byDepth(points: readonly Vec2[], P: Projection): Vec2[] {
  return points.toSorted((a, b) => depthOf([a[0], a[1], 0], P) - depthOf([b[0], b[1], 0], P));
}

function feet(P: Projection): Built {
  const solids: SolidPaths[] = [];
  const nodes = byDepth(corners(PLINTH, 12), P).flatMap(([cx, cy]) => {
    const foot = cylinder({ cx, cy, radius: 6 }, -5, 5, P, 24, 0.6);

    solids.push(foot);

    return [solidNode(foot, { tone: "lo", material: "dark" })];
  });

  return { nodes, solids };
}

export function plinth(P: Projection): Built {
  const base = slabOf(PLINTH, 0, 7, P, 6, 1.1);
  const upper = slabOf(UPPER, 7, 4, P, 6, 0.8);
  const foot = feet(P);
  const halo = { ...PLINTH, x: PLINTH.x - 4, y: PLINTH.y - 4, w: PLINTH.w + 8, d: PLINTH.d + 8 };

  return {
    solids: [base, upper, ...foot.solids],
    nodes: [
      haloNode(haloOf(halo, -8, 1, P)),
      ...foot.nodes,
      solidNode(base, { tone: "mid" }),
      solidNode(upper, { tone: "mid" }),
    ],
  };
}
