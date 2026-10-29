import type { HeroArt } from "../hero-figure.tsx";
import { silhouetteOf } from "../hero-node.ts";
import { rigOf } from "../hero-parts.ts";
import { chassis, dockPoints, SOCKET_X } from "./dock-chassis.ts";
import { DOCK_AGENTS, lampLabel, type LampState } from "./dock-lamp.ts";
import { socket } from "./dock-socket.ts";
import { HARNESS_LABEL } from "../../../harness/harness-choice.ts";

export const DOCK_VIEW = { w: 400, h: 190 };

const AZIMUTH = 58;

export function dockArt(lamps: readonly LampState[]): HeroArt {
  const { P } = rigOf(dockPoints(), DOCK_VIEW, AZIMUTH, 14);
  const base = chassis(P);
  const parts = DOCK_AGENTS.map((agent, i) =>
    socket(agent, SOCKET_X[i] ?? 0, lamps[i] ?? "off", P),
  );
  const status = DOCK_AGENTS.map((agent, i) => lampLabel(HARNESS_LABEL[agent], lamps[i] ?? "off"));

  return {
    label: `Agent dock. ${status.join(". ")}.`,
    view: DOCK_VIEW,
    body: [...base.nodes, ...parts.flatMap((part) => part.nodes)],
    over: parts.flatMap((part) => part.over),
    silhouette: silhouetteOf([...base.solids, ...parts.flatMap((part) => part.solids)]),
  };
}
