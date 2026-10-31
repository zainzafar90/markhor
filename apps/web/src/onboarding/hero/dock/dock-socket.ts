import {
  circleNode,
  dotsNode,
  group,
  lineNode,
  pathNode,
  solidNode,
  type HeroNode,
} from "../hero-node.ts";
import { annulusNode, discNode, type Disc } from "../hero-parts.ts";
import { sideMatrix, topMatrix } from "../iso/iso-matrix.ts";
import { iso } from "../iso/iso-projection.ts";
import { cylinder, slabOf } from "../iso/iso-solids.ts";
import { ring } from "../iso/iso-strokes.ts";
import type { Plan, Projection, SolidPaths } from "../iso/iso-types.ts";
import { DECK_Z } from "./dock-chassis.ts";
import { lampLook, seated, type DockEntry, type LampState } from "./dock-lamp.ts";
import { markOf } from "./dock-marks.ts";

const CRADLE_Z = DECK_Z;

const CRADLE_H = 8;

const RIM_Z = CRADLE_Z + CRADLE_H;

const FLOOR_Z = RIM_Z - 5;

const TOKEN_TOP = RIM_Z + 1.2;

const LIFT = 4.5;

const HALF = 24;

function cradlePlan(x: number): Plan {
  return { x: x - HALF, y: -HALF, w: HALF * 2, d: HALF * 2, r: 6 };
}

export type Socket = { nodes: HeroNode[]; over: HeroNode[]; solids: SolidPaths[] };

function well(x: number, P: Projection): HeroNode[] {
  const rim: Disc = { cx: x, cy: 0, r: 19, z: RIM_Z };
  const wall: Disc = { ...rim, r: 16.5 };

  return [
    discNode(wall, 1, P),
    discNode({ ...wall, z: FLOOR_Z }, 0, P),
    annulusNode(rim, 16.5, 4, P),
    lineNode(ring({ cx: x, cy: 0, radius: 19 }, RIM_Z, P, 40), "hi"),
    lineNode(ring({ cx: x, cy: 0, radius: 16.5 }, RIM_Z, P, 40), "mid"),
  ];
}

function pins(x: number, P: Projection): HeroNode[] {
  const points = Array.from({ length: 7 }, (_, i) => {
    const a = (i / 7) * Math.PI * 2;

    return iso([x + 9 * Math.cos(a), 9 * Math.sin(a), FLOOR_Z], P);
  });

  return [
    lineNode(ring({ cx: x, cy: 0, radius: 12.5 }, FLOOR_Z, P, 32), "faint"),
    lineNode(ring({ cx: x, cy: 0, radius: 5 }, FLOOR_Z, P, 20), "faint"),
    dotsNode([...points, iso([x, 0, FLOOR_Z], P)], 0.8, "mid"),
  ];
}

function lineAttrs(stroke: string): Record<string, string | number> {
  return { stroke, strokeWidth: 1.6, strokeLinecap: "round", strokeLinejoin: "round" };
}

function markNode(agent: string, x: number, lift: number, P: Projection): HeroNode {
  const mark = markOf(agent);
  const place = `${topMatrix([x, 0], TOKEN_TOP + lift, P)} translate(-10.4 -10.4) scale(1.3)`;
  const line = mark.stroke === undefined ? {} : lineAttrs(mark.stroke);
  const parts = mark.parts.map((part) =>
    pathNode(part.d, "hero-mark", {
      fill: mark.fill,
      fillOpacity: part.opacity ?? 1,
      fillRule: part.evenOdd === true ? "evenodd" : "nonzero",
      ...line,
    }),
  );

  return group({ transform: place, "data-agent": agent }, [
    group({ transform: mark.transform }, parts),
  ]);
}

function token(
  agent: string,
  x: number,
  lift: number,
  P: Projection,
): { nodes: HeroNode[]; solid: SolidPaths } {
  const at = { cx: x, cy: 0, radius: 14.4 };
  const solid = cylinder(at, FLOOR_Z + lift, TOKEN_TOP - FLOOR_Z, P, 40, 0.8);

  return {
    solid,
    nodes: [
      solidNode(solid, { tone: "mid" }),
      lineNode(ring({ cx: x, cy: 0, radius: 12 }, TOKEN_TOP + lift, P, 36), "faint"),
      ...(agent === "" ? [] : [markNode(agent, x, lift, P)]),
    ],
  };
}

function facePlace(x: number, z: number, P: Projection): string {
  return `${sideMatrix([0, HALF], 0, P, "left")} translate(${x} ${-z})`;
}

/* the lamp lives on the cradle's front face, over the highlight */
function lamp(x: number, state: LampState, P: Projection): HeroNode {
  const look = lampLook(state);
  const place = facePlace(x, CRADLE_Z + 4, P);
  const lens = circleNode([0, 0], 2.4, "hero-lamp", { "data-lamp": look });

  return group({ transform: place }, [
    circleNode([0, 0], 7, "hero-lamp-glow", { "data-lamp": look }),
    circleNode([0, 0], 3.7, "hero-lamp-bezel"),
    lens,
    circleNode([-0.7, -0.8], 0.7, "hero-lamp-spark", { "data-lamp": look }),
  ]);
}

function cradle(x: number, P: Projection): { nodes: HeroNode[]; solid: SolidPaths } {
  const solid = slabOf(cradlePlan(x), CRADLE_Z, CRADLE_H, P, 6, 1);

  return { solid, nodes: [solidNode(solid, { tone: "mid" })] };
}

export function socket(entry: DockEntry, x: number, P: Projection): Socket {
  const state = entry.lamp;
  const body = cradle(x, P);
  const seat = seated(state) ? token(entry.key, x, state === "signed-out" ? LIFT : 0, P) : null;

  return {
    solids: seat === null ? [body.solid] : [body.solid, seat.solid],
    nodes: [...body.nodes, ...well(x, P), ...(seat === null ? pins(x, P) : seat.nodes)],
    over: [lamp(x, state, P)],
  };
}
