import { ENV_STATUS_LABEL, type EnvStatus } from "../environments/environment-status.ts";

export type MachineInfo = { key: string; label: string; current: boolean; status: EnvStatus };

export type MachinePlan = "scan" | "asleep" | "unreachable";

/* a hub peer that is offline is asleep; this page's server never is */
export function planOf(info: MachineInfo): MachinePlan {
  if (info.status === "online" || info.status === "connecting") {
    return "scan";
  }

  return info.status === "offline" && !info.current ? "asleep" : "unreachable";
}

export function statusText(info: MachineInfo): string {
  const plan = planOf(info);

  if (plan === "asleep") {
    return "Asleep";
  }

  return info.status === "offline" ? "Can't reach" : ENV_STATUS_LABEL[info.status];
}

export function machineNote(info: MachineInfo): string {
  switch (planOf(info)) {
    case "scan": {
      if (info.status === "connecting") {
        return "Its lights blink until it answers.";
      }

      return info.current ? "Connected. Agents run here." : "Connected. Agents run there.";
    }
    case "asleep": {
      return "Wake it and we'll look again.";
    }
    case "unreachable": {
      return "Markhor can't reach it. Check it is on, then check again.";
    }
  }
}

export type MachineRing = "done" | "working" | "shelved" | "failed";

export function machineRing(info: MachineInfo): MachineRing {
  switch (planOf(info)) {
    case "scan": {
      return info.status === "connecting" ? "working" : "done";
    }
    case "asleep": {
      return "shelved";
    }
    case "unreachable": {
      return "failed";
    }
  }
}
