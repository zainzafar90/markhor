import { boxCorners, insetPlan } from "../iso/iso-plan.ts";
import { dotsNode, lineNode, solidNode, type HeroNode } from "../hero-node.ts";
import { depthOf, iso, pathOf } from "../iso/iso-projection.ts";
import { cylinder, slabOf } from "../iso/iso-solids.ts";
import type { Plan, Projection, SolidPaths, Vec2, Vec3 } from "../iso/iso-types.ts";

export const DECK_Z = 12;

const PITCH = 56;

const MARGIN = 12;

const DEPTH = 84;

/* the chassis grows by one pitch per key */
export function chassisPlan(count: number): Plan {
  const w = count * PITCH + MARGIN;

  return { x: -w / 2, y: -DEPTH / 2, w, d: DEPTH, r: 8 };
}

/* keys sit evenly, centred on the chassis */
export function socketX(index: number, count: number): number {
  return (index - (count - 1) / 2) * PITCH;
}

export type Chassis = { nodes: HeroNode[]; solids: SolidPaths[] };

export function dockPoints(count: number): Vec3[] {
  return [...boxCorners(chassisPlan(count), -6, DECK_Z + 24), [0, 0, DECK_Z + 40]];
}

function footXs(plan: Plan): number[] {
  const reach = Math.max(plan.w / 2 - 30, 16);

  return plan.w > 150 ? [-reach, 0, reach] : [-reach, reach];
}

function feet(plan: Plan, P: Projection): { nodes: HeroNode[]; solids: SolidPaths[] } {
  const spots: Vec2[] = footXs(plan).flatMap((x) => [[x, -34] as Vec2, [x, 34] as Vec2]);
  const ordered = spots.toSorted(
    (a, b) => depthOf([a[0], a[1], 0], P) - depthOf([b[0], b[1], 0], P),
  );
  const solids: SolidPaths[] = [];
  const nodes = ordered.flatMap(([cx, cy]) => {
    const foot = cylinder({ cx, cy, radius: 6.5 }, -6, 6, P, 24, 0.6);

    solids.push(foot);

    return [
      solidNode(foot, { tone: "lo", material: "dark" }),
      solidNode(cylinder({ cx, cy, radius: 4.6 }, -6, 1.6, P, 20), { tone: "faint" }),
    ];
  });

  return { nodes, solids };
}

function vents(plan: Plan, P: Projection): HeroNode {
  const lines: string[] = [];
  const count = Math.max(1, Math.floor((plan.w - 40) / 22));
  const start = -(count * 22 - 12) / 2;
  const front = plan.y + plan.d;

  for (let i = 0; i < count; i++) {
    const x = start + i * 22;

    for (const z of [2.6, 5.2]) {
      lines.push(pathOf([iso([x, front, z], P), iso([x + 10, front, z], P)]));
    }
  }

  return lineNode(lines.join(""), "lo");
}

function endPort(plan: Plan, P: Projection): HeroNode[] {
  const x = plan.x + plan.w;
  const slot = (z: number, y: number): Vec2 => iso([x, y, z], P);
  const port = pathOf([slot(3, -12), slot(3, 12), slot(8.4, 12), slot(8.4, -12)], true);

  return [
    lineNode(port, "hi"),
    lineNode(pathOf([slot(4.4, -12), slot(4.4, 12)]), "faint"),
    dotsNode([slot(6, -28), slot(6, 28)], 0.6, "hi"),
  ];
}

export function chassis(count: number, P: Projection): Chassis {
  const plan = chassisPlan(count);
  const base = slabOf(plan, 0, DECK_Z - 4, P, 6, 1.2);
  const deck = slabOf(insetPlan(plan, 5), DECK_Z - 4, 4, P, 6, 0.8);
  const foot = feet(plan, P);

  return {
    solids: [base, deck, ...foot.solids],
    nodes: [
      ...foot.nodes,
      solidNode(base, { tone: "mid", material: "dark" }),
      vents(plan, P),
      ...endPort(plan, P),
      solidNode(deck, { tone: "hi", material: "dark" }),
    ],
  };
}
