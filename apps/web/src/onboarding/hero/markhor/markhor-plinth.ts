import { dotsNode, lineNode, solidNode, type HeroNode } from "../hero-node.ts";
import { haloNode, screwNodes } from "../hero-parts.ts";
import { corners, insetPlan, roundedPlan } from "../iso/iso-plan.ts";
import { depthOf, iso, pathOf } from "../iso/iso-projection.ts";
import { cylinder, haloOf, slabOf } from "../iso/iso-solids.ts";
import { lineOnTop, planOutline, ring, sideSeam } from "../iso/iso-strokes.ts";
import type { Plan, Projection, SolidPaths, Vec2 } from "../iso/iso-types.ts";

export const PLINTH: Plan = { x: -68, y: -68, w: 136, d: 136, r: 10 };

export const TOP_Z = 11;

const UPPER = insetPlan(PLINTH, 13);

const LABEL: Plan = { x: -26, y: 56.5, w: 52, d: 8, r: 1.6 };

export type Built = { nodes: HeroNode[]; solids: SolidPaths[] };

function byDepth(points: readonly Vec2[], P: Projection): Vec2[] {
  return points.toSorted((a, b) => depthOf([a[0], a[1], 0], P) - depthOf([b[0], b[1], 0], P));
}

function feet(P: Projection): { nodes: HeroNode[]; solids: SolidPaths[] } {
  const solids: SolidPaths[] = [];
  const nodes = byDepth(corners(PLINTH, 12), P).flatMap(([cx, cy]) => {
    const foot = cylinder({ cx, cy, radius: 6 }, -5, 5, P, 24, 0.6);
    const pad = cylinder({ cx, cy, radius: 4.4 }, -5, 1.4, P, 20);

    solids.push(foot);

    return [solidNode(foot, { tone: "lo" }), solidNode(pad, { tone: "faint", material: "dark" })];
  });

  return { nodes, solids };
}

function ledgeTicks(P: Projection): HeroNode[] {
  const minor: string[] = [];
  const major: string[] = [];
  const edge = UPPER.x + UPPER.w;

  for (let i = -13; i <= 13; i++) {
    const at = i * 3.6;
    const big = i % 5 === 0;
    const path = lineOnTop([edge, at], [edge + (big ? 4.4 : 2.4), at], TOP_Z - 4, P);

    (big ? major : minor).push(path);
  }

  return [lineNode(minor.join(""), "lo"), lineNode(major.join(""), "mid")];
}

function labelPlate(P: Projection): HeroNode[] {
  const rules = [0.28, 0.5, 0.72].map((k, i) =>
    lineOnTop(
      [LABEL.x + 5, LABEL.y + LABEL.d * k],
      [LABEL.x + LABEL.w - 5 - i * 9, LABEL.y + LABEL.d * k],
      TOP_Z - 3.4,
      P,
    ),
  );

  return [
    solidNode(slabOf(LABEL, TOP_Z - 4, 0.8, P, 4), { tone: "lo", material: "dark" }),
    lineNode(
      planOutline(
        { ...LABEL, x: LABEL.x + 1.5, y: LABEL.y + 1.5, w: LABEL.w - 3, d: LABEL.d - 3, r: 1 },
        TOP_Z - 3.2,
        P,
        3,
      ),
      "faint",
    ),
    lineNode(rules.join(""), "mid"),
  ];
}

/* registration marks at the middle of each top edge */
function registration(P: Projection): HeroNode[] {
  const edge = UPPER.x + UPPER.w - 5;
  const marks = [
    [
      [edge, -3],
      [edge, 3],
    ],
    [
      [-3, edge],
      [3, edge],
    ],
    [
      [-edge, -3],
      [-edge, 3],
    ],
    [
      [-3, -edge],
      [3, -edge],
    ],
  ] as const;
  const crosses = marks.map(([a, b]) => lineOnTop(a, b, TOP_Z, P));
  const grid = [-1, 1].flatMap((sx) =>
    [0, 1, 2].flatMap((row) =>
      [0, 1, 2].map((col) =>
        iso([sx * (UPPER.w / 2 - 9 - col * 3.6), -(UPPER.d / 2 - 9 - row * 3.6) * sx, TOP_Z], P),
      ),
    ),
  );

  return [lineNode(crosses.join(""), "mid"), dotsNode(grid, 0.45, "mid")];
}

function studs(P: Projection): { nodes: HeroNode[]; solids: SolidPaths[] } {
  const solids: SolidPaths[] = [];
  const nodes = byDepth(corners(PLINTH, 6.5), P).flatMap(([cx, cy]) => {
    const collar = cylinder({ cx, cy, radius: 4.6 }, TOP_Z - 4, 1.2, P, 24, 0.3);
    const stud = cylinder({ cx, cy, radius: 3.4 }, TOP_Z - 2.8, 3.2, P, 24, 0.5);

    solids.push(collar);

    return [
      solidNode(collar, { tone: "mid" }),
      solidNode(stud, { tone: "hi" }),
      ...screwNodes(iso([cx, cy, TOP_Z + 0.4], P), TOP_Z + 0.4, 0.6, P).slice(0, 0),
      lineNode(ring({ cx, cy, radius: 2.1 }, TOP_Z + 0.4, P, 16), "faint"),
      lineNode(lineOnTop([cx - 1.6, cy], [cx + 1.6, cy], TOP_Z + 0.4, P), "hi"),
    ];
  });

  return { nodes, solids };
}

export function plinth(P: Projection): Built {
  const base = slabOf(PLINTH, 0, 7, P, 6, 1.1);
  const upper = slabOf(UPPER, 7, 4, P, 6, 0.8);
  const underRing = roundedPlan(insetPlan(PLINTH, 3), 5);
  const foot = feet(P);
  const stud = studs(P);
  const screws = corners(UPPER, 5).map(([x, y]) => iso([x, y, TOP_Z], P));

  return {
    solids: [base, upper, ...foot.solids, ...stud.solids],
    nodes: [
      haloNode(
        haloOf(
          { ...PLINTH, x: PLINTH.x - 4, y: PLINTH.y - 4, w: PLINTH.w + 8, d: PLINTH.d + 8 },
          -8,
          1,
          P,
        ),
      ),
      ...foot.nodes,
      solidNode(base, { tone: "mid" }),
      lineNode(sideSeam(PLINTH, 3.5, P, 6), "faint"),
      lineNode(onRingPath(underRing, 7, P), "faint"),
      solidNode(upper, { tone: "hi" }),
      lineNode(sideSeam(UPPER, 9, P, 6), "faint"),
      lineNode(planOutline(insetPlan(UPPER, 3), TOP_Z, P, 5), "faint"),
      dotsNode(screws, 0.5, "hi"),
      ...registration(P),
      ...ledgeTicks(P),
      ...labelPlate(P),
      ...stud.nodes,
    ],
  };
}

function onRingPath(points: readonly Vec2[], z: number, P: Projection): string {
  return pathOf(
    points.map(([x, y]) => iso([x, y, z], P)),
    true,
  );
}
