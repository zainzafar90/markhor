import type { HeroArt } from "../hero-figure.tsx";
import { silhouetteOf } from "../hero-node.ts";
import { rigOf } from "../hero-parts.ts";
import { chassis, chassisPlan, dockPoints, socketX } from "./dock-chassis.ts";
import { lampLabel, withEmptySockets, type DockEntry } from "./dock-lamp.ts";
import { socket } from "./dock-socket.ts";

const AZIMUTH = 90;

const PAD = 14;

/* viewBox units per world unit: keeps key size equal at any count */
const UNIT = 1.576;

const HEIGHT = 140;

export function dockView(count: number): { w: number; h: number } {
  return { w: Math.round(chassisPlan(count).w * UNIT + PAD * 2), h: HEIGHT };
}

export function dockArt(entries: readonly DockEntry[]): HeroArt {
  const sockets = withEmptySockets(entries);
  const count = sockets.length;
  const view = dockView(count);
  const { P } = rigOf(dockPoints(count), view, AZIMUTH, PAD);
  const base = chassis(count, P);
  const parts = sockets.map((entry, i) => socket(entry, socketX(i, count), P));
  const status = entries.map((entry) => lampLabel(entry.label, entry.lamp));

  return {
    label: `Agent dock. ${status.join(". ")}.`,
    view,
    body: [...base.nodes, ...parts.flatMap((part) => part.nodes)],
    over: parts.flatMap((part) => part.over),
    silhouette: silhouetteOf([...base.solids, ...parts.flatMap((part) => part.solids)]),
  };
}
