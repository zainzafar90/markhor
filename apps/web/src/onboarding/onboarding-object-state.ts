import type { AgentCliView } from "../contract/agent-cli-contract.ts";
import type { MachineScan } from "./onboarding-agents-model.ts";
import type { MachineInfo } from "./onboarding-machines-model.ts";
import { DOCK_AGENTS, type DockAgent } from "./objects/agent-marks.ts";
import type { MachineLook } from "./objects/machine-look.ts";

export type SocketSeat = "empty" | "seated";

export type SocketView = { agent: DockAgent; seat: SocketSeat; lit: boolean };

export function machineLook(info: MachineInfo): MachineLook {
  switch (info.status) {
    case "online": {
      return "awake";
    }
    case "connecting": {
      return "checking";
    }
    case "offline":
    case "unauthorized": {
      return "dark";
    }
  }
}

function foundOn(view: AgentCliView | undefined): view is AgentCliView {
  return view !== undefined && view.binary_path !== null && view.status !== "not_installed";
}

function socketOf(agent: DockAgent, scan: MachineScan): SocketView {
  if (scan.kind !== "found") {
    return { agent, seat: "empty", lit: false };
  }

  const view = scan.agents.find((each) => each.harness === agent);

  if (!foundOn(view)) {
    return { agent, seat: "empty", lit: false };
  }

  return { agent, seat: "seated", lit: view.sign_in === "signed_in" };
}

/* token seats only when check found it */
export function dockSockets(scan: MachineScan): SocketView[] {
  return DOCK_AGENTS.map((agent) => socketOf(agent, scan));
}

export function firstSeated(sockets: readonly SocketView[]): DockAgent | null {
  return sockets.find((socket) => socket.seat === "seated")?.agent ?? null;
}
