import { annulusNode, boltDots, discNode, radialTicks, type Disc } from "../hero-parts.ts";
import { dotsNode, lineNode, solidNode, type HeroNode } from "../hero-node.ts";
import { roundedPlan } from "../iso/iso-plan.ts";
import { cameraOf, iso } from "../iso/iso-projection.ts";
import { extrude } from "../iso/iso-extrude.ts";
import { cylinder } from "../iso/iso-solids.ts";
import { knurl, ring, sideArc } from "../iso/iso-strokes.ts";
import type { Plan, Projection, SolidPaths, Vec2 } from "../iso/iso-types.ts";
import { TOP_Z } from "./markhor-plinth.ts";

export const BEZEL_Z = TOP_Z + 5;

const FLOOR_Z = TOP_Z + 1.5;

export const DAIS_TOP = FLOOR_Z + 8;

export const CUP_TOP = DAIS_TOP + 6;

export const CUP_AT = 18;

const BEZEL: Disc = { cx: 0, cy: 0, r: 50, z: BEZEL_Z };

const DAIS: Plan = { x: -33, y: -14, w: 66, d: 28, r: 14 };

/* long axis of the dais runs screen-left to screen-right */
export function daisRing(P: Projection, inset = 0): Vec2[] {
  const { sinA, cosA } = cameraOf(P);
  const turn = Math.atan2(-cosA, sinA);
  const plan = {
    x: DAIS.x + inset,
    y: DAIS.y + inset,
    w: DAIS.w - 2 * inset,
    d: DAIS.d - 2 * inset,
    r: DAIS.r - inset,
  };

  return roundedPlan(plan, 8).map(([x, y]) => [
    x * Math.cos(turn) - y * Math.sin(turn),
    x * Math.sin(turn) + y * Math.cos(turn),
  ]);
}

export function cupCentres(P: Projection): Vec2[] {
  const { sinA, cosA } = cameraOf(P);

  return [-1, 1].map((side) => [side * CUP_AT * sinA, -side * CUP_AT * cosA]);
}

function dish(P: Projection): HeroNode[] {
  const wall: Disc = { ...BEZEL, r: 43 };
  const floor: Disc = { ...wall, z: FLOOR_Z };
  const ticks = radialTicks(floor, { from: 38, to: 40.5, long: 42.2 }, 100, 10, P);

  return [
    discNode(wall, 2, P),
    discNode(floor, 0, P),
    annulusNode(BEZEL, 43, 4, P),
    lineNode(ring({ cx: 0, cy: 0, radius: 50 }, BEZEL_Z, P, 64), "hi"),
    lineNode(ring({ cx: 0, cy: 0, radius: 43 }, BEZEL_Z, P, 64), "mid"),
    lineNode(ring({ cx: 0, cy: 0, radius: 46.5 }, BEZEL_Z, P, 64), "faint"),
    boltDots({ ...BEZEL, r: 46.5 }, 20, P),
    lineNode(ring({ cx: 0, cy: 0, radius: 37 }, FLOOR_Z, P, 64), "lo"),
    lineNode(ring({ cx: 0, cy: 0, radius: 30 }, FLOOR_Z, P, 56), "faint"),
    lineNode(ring({ cx: 0, cy: 0, radius: 28 }, FLOOR_Z, P, 56), "faint"),
    lineNode(ticks.minor, "lo"),
    lineNode(ticks.major, "mid"),
  ];
}

function bezel(P: Projection): { node: HeroNode[]; solid: SolidPaths } {
  const solid = cylinder({ cx: 0, cy: 0, radius: 50 }, TOP_Z, 5, P, 72, 1);

  return {
    solid,
    node: [
      solidNode(solid, { tone: "hi" }),
      lineNode(
        knurl({ cx: 0, cy: 0, radius: 50 }, { z0: TOP_Z + 0.6, z1: BEZEL_Z - 0.6 }, 120, P, 0.4),
        "faint",
      ),
      lineNode(sideArc({ cx: 0, cy: 0, radius: 50 }, TOP_Z + 1, P, 40), "faint"),
    ],
  };
}

function dais(P: Projection): { node: HeroNode[]; solid: SolidPaths } {
  const solid = extrude(daisRing(P), FLOOR_Z, 8, P, { convex: true, bevel: 1 });
  const wash = cylinder({ cx: 0, cy: 0, radius: 23 }, FLOOR_Z, 1.4, P, 48, 0.4);
  const inner = daisRing(P, 3.5).map(([x, y]) => iso([x, y, DAIS_TOP], P));
  const screws = [-1, 1].flatMap((side) =>
    [-1, 1].map((end) => {
      const [cx, cy] = cupCentres(P)[side === -1 ? 0 : 1] ?? [0, 0];
      const { sinA, cosA } = cameraOf(P);
      const across = 7 * end;

      return iso(
        [cx + across * cosA - side * 11 * sinA, cy + across * sinA + side * 11 * cosA, DAIS_TOP],
        P,
      );
    }),
  );

  return {
    solid,
    node: [
      solidNode(wash, { tone: "lo" }),
      solidNode(solid, { tone: "hi", material: "dark" }),
      lineNode(
        inner.map(([x, y], i) => `${i === 0 ? "M" : "L"}${x.toFixed(1)} ${y.toFixed(1)}`).join("") +
          "Z",
        "faint",
      ),
      dotsNode(screws, 0.55, "hi"),
    ],
  };
}

function cups(P: Projection): { nodes: HeroNode[]; solids: SolidPaths[] } {
  const solids: SolidPaths[] = [];
  const nodes = cupCentres(P).flatMap(([cx, cy]) => {
    const at = { cx, cy, radius: 12.2 };
    const cup = cylinder(at, DAIS_TOP, 6, P, 32, 0.8);
    const collar = cylinder({ ...at, radius: 11.6 }, CUP_TOP, 2.6, P, 32, 0.5);

    solids.push(cup, collar);

    return [
      solidNode(cup, { tone: "hi" }),
      lineNode(knurl(at, { z0: DAIS_TOP + 0.6, z1: CUP_TOP - 0.6 }, 28, P, 0.3), "faint"),
      solidNode(collar, { tone: "hi" }),
      lineNode(ring({ cx, cy, radius: 8.8 }, CUP_TOP + 2.6, P, 24), "faint"),
    ];
  });

  return { nodes, solids };
}

export function medallion(P: Projection): { nodes: HeroNode[]; solids: SolidPaths[] } {
  const b = bezel(P);
  const d = dais(P);
  const c = cups(P);

  return {
    nodes: [...b.node, ...dish(P), ...d.node, ...c.nodes],
    solids: [b.solid, d.solid, ...c.solids],
  };
}
