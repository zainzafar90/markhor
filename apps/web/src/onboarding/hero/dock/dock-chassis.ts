import { boxCorners, corners, insetPlan, roundedPlan } from "../iso/iso-plan.ts";
import { dotsNode, lineNode, solidNode, type HeroNode } from "../hero-node.ts";
import { haloNode } from "../hero-parts.ts";
import { depthOf, iso, pathOf } from "../iso/iso-projection.ts";
import { cylinder, haloOf, slabOf } from "../iso/iso-solids.ts";
import { lineOnTop, planOutline, sideSeam } from "../iso/iso-strokes.ts";
import type { Plan, Projection, SolidPaths, Vec2, Vec3 } from "../iso/iso-types.ts";

export const CHASSIS: Plan = { x: -118, y: -42, w: 236, d: 84, r: 8 };

export const DECK_Z = 12;

export const SOCKET_X: readonly number[] = [-84, -28, 28, 84];

const DECK = insetPlan(CHASSIS, 5);

const STRIP: Plan = { x: -98, y: 32, w: 196, d: 5, r: 1 };

export type Chassis = { nodes: HeroNode[]; solids: SolidPaths[] };

export function dockPoints(): Vec3[] {
  return [...boxCorners(CHASSIS, -6, DECK_Z + 24), [0, 0, DECK_Z + 40]];
}

function feet(P: Projection): { nodes: HeroNode[]; solids: SolidPaths[] } {
  const spots: Vec2[] = [-88, 0, 88].flatMap((x) => [[x, -34] as Vec2, [x, 34] as Vec2]);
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

function vents(P: Projection): HeroNode {
  const lines: string[] = [];

  for (let i = 0; i < 8; i++) {
    const x = -80 + i * 22;

    lines.push(
      pathOf([
        iso([x, CHASSIS.y + CHASSIS.d, 2.6], P),
        iso([x + 10, CHASSIS.y + CHASSIS.d, 2.6], P),
      ]),
    );
    lines.push(
      pathOf([
        iso([x, CHASSIS.y + CHASSIS.d, 5.2], P),
        iso([x + 10, CHASSIS.y + CHASSIS.d, 5.2], P),
      ]),
    );
  }

  return lineNode(lines.join(""), "lo");
}

function ruler(P: Projection): HeroNode[] {
  const minor: string[] = [];
  const major: string[] = [];

  for (let i = 0; i <= 49; i++) {
    const x = STRIP.x + 4 + i * 3.6;
    const big = i % 7 === 0;

    (big ? major : minor).push(
      lineOnTop([x, STRIP.y + 0.6], [x, STRIP.y + (big ? 4 : 2.6)], DECK_Z + 0.6, P),
    );
  }

  return [
    solidNode(slabOf(STRIP, DECK_Z, 0.6, P, 3), { tone: "lo", crease: "none", material: "dark" }),
    lineNode(minor.join(""), "lo"),
    lineNode(major.join(""), "mid"),
  ];
}

function endPort(P: Projection): HeroNode[] {
  const x = CHASSIS.x + CHASSIS.w;
  const slot = (z: number, y: number): Vec2 => iso([x, y, z], P);
  const port = pathOf([slot(3, -12), slot(3, 12), slot(8.4, 12), slot(8.4, -12)], true);

  return [
    lineNode(port, "hi"),
    lineNode(pathOf([slot(4.4, -8), slot(4.4, 8)]), "faint"),
    dotsNode([slot(6, -28), slot(6, 28)], 0.6, "hi"),
  ];
}

export function chassis(P: Projection): Chassis {
  const base = slabOf(CHASSIS, 0, DECK_Z - 4, P, 6, 1.2);
  const deck = slabOf(DECK, DECK_Z - 4, 4, P, 6, 0.8);
  const foot = feet(P);
  const screws = corners(DECK, 6).map(([x, y]) => iso([x, y, DECK_Z], P));
  const rim = roundedPlan(insetPlan(CHASSIS, 2.5), 5).map(([x, y]) => iso([x, y, 2.4], P));

  return {
    solids: [base, deck, ...foot.solids],
    nodes: [
      haloNode(
        haloOf(
          { ...CHASSIS, x: CHASSIS.x - 4, y: CHASSIS.y - 4, w: CHASSIS.w + 8, d: CHASSIS.d + 8 },
          -10,
          1,
          P,
        ),
      ),
      ...foot.nodes,
      solidNode(base, { tone: "mid", material: "dark" }),
      lineNode(sideSeam(CHASSIS, 4, P, 6), "faint"),
      lineNode(pathOf(rim, true), "faint"),
      vents(P),
      ...endPort(P),
      solidNode(deck, { tone: "hi", material: "dark" }),
      lineNode(planOutline(insetPlan(DECK, 2.5), DECK_Z, P, 5), "faint"),
      dotsNode(screws, 0.55, "hi"),
      ...ruler(P),
    ],
  };
}
