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

/* one line under each machine; only what the status itself tells */
export function machineNote(info: MachineInfo): string {
  switch (planOf(info)) {
    case "scan": {
      if (info.status === "connecting") {
        return "Its lights blink until it answers.";
      }

      return info.current ? "Folders here run here." : "Folders on it run on it.";
    }
    case "asleep": {
      return "Wake it and we'll look again.";
    }
    case "unreachable": {
      return "Zenro can't reach it. Check it is on, then check again.";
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

/* how many peers come before this one, so forms alternate */
export function peerIndex(infos: readonly MachineInfo[], at: number): number {
  return infos.slice(0, at).filter((info) => !info.current).length;
}
