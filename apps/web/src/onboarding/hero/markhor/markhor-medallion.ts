import { annulusNode, discNode, type Disc } from "../hero-parts.ts";
import { lineNode, solidNode, type HeroNode } from "../hero-node.ts";
import { roundedPlan } from "../iso/iso-plan.ts";
import { cameraOf } from "../iso/iso-projection.ts";
import { extrude } from "../iso/iso-extrude.ts";
import { cylinder } from "../iso/iso-solids.ts";
import { ring } from "../iso/iso-strokes.ts";
import type { Plan, Projection, SolidPaths, Vec2 } from "../iso/iso-types.ts";
import { TOP_Z } from "./markhor-plinth.ts";

export const BEZEL_Z = TOP_Z + 5;

const FLOOR_Z = TOP_Z + 1.5;

export const DAIS_TOP = FLOOR_Z + 8;

export const CUP_TOP = DAIS_TOP + 6;

export const CUP_AT = 21;

const BEZEL: Disc = { cx: 0, cy: 0, r: 52, z: BEZEL_Z };

const DAIS: Plan = { x: -38, y: -17, w: 76, d: 34, r: 17 };

type Built = { nodes: HeroNode[]; solids: SolidPaths[] };

/* long axis of the dais runs screen-left to screen-right */
export function daisRing(P: Projection): Vec2[] {
  const { sinA, cosA } = cameraOf(P);
  const turn = Math.atan2(-cosA, sinA);

  return roundedPlan(DAIS, 8).map(([x, y]) => [
    x * Math.cos(turn) - y * Math.sin(turn),
    x * Math.sin(turn) + y * Math.cos(turn),
  ]);
}

export function cupCentres(P: Projection): Vec2[] {
  const { sinA, cosA } = cameraOf(P);

  return [-1, 1].map((side) => [side * CUP_AT * sinA, -side * CUP_AT * cosA]);
}

function dish(P: Projection): Built {
  const wall: Disc = { ...BEZEL, r: 45 };
  const solid = cylinder({ cx: 0, cy: 0, radius: 52 }, TOP_Z, 5, P, 72, 1);

  return {
    solids: [solid],
    nodes: [
      solidNode(solid, { tone: "mid" }),
      discNode(wall, 2, P),
      discNode({ ...wall, z: FLOOR_Z }, 0, P),
      annulusNode(BEZEL, 45, 4, P),
      lineNode(ring({ cx: 0, cy: 0, radius: 45 }, BEZEL_Z, P, 64), "mid"),
    ],
  };
}

function dais(P: Projection): Built {
  const solid = extrude(daisRing(P), FLOOR_Z, 8, P, { convex: true, bevel: 1 });
  const wash = cylinder({ cx: 0, cy: 0, radius: 26 }, FLOOR_Z, 1.4, P, 48, 0.4);

  return {
    solids: [solid],
    nodes: [solidNode(wash, { tone: "lo" }), solidNode(solid, { tone: "mid", material: "dark" })],
  };
}

function cups(P: Projection): Built {
  const solids: SolidPaths[] = [];
  const nodes = cupCentres(P).flatMap(([cx, cy]) => {
    const at = { cx, cy, radius: 14.6 };
    const cup = cylinder(at, DAIS_TOP, 6, P, 32, 0.8);
    const collar = cylinder({ ...at, radius: 14 }, CUP_TOP, 2.6, P, 32, 0.5);

    solids.push(cup, collar);

    return [solidNode(cup, { tone: "mid" }), solidNode(collar, { tone: "mid" })];
  });

  return { nodes, solids };
}

export function medallion(P: Projection): Built {
  const parts = [dish(P), dais(P), cups(P)];

  return {
    nodes: parts.flatMap((part) => part.nodes),
    solids: parts.flatMap((part) => part.solids),
  };
}
