import type { SyncConnection } from "../sync/sync-session.ts";

/* offline is a state, not an error */
export type EnvStatus = "online" | "connecting" | "offline" | "unauthorized";

export function environmentStatus(connection: SyncConnection, unauthorized: boolean): EnvStatus {
  if (unauthorized) {
    return "unauthorized";
  }

  switch (connection) {
    case "connected": {
      return "online";
    }
    case "connecting": {
      return "connecting";
    }
    case "reconnecting":
    case "offline": {
      return "offline";
    }
  }
}

export const ENV_STATUS_LABEL: Record<EnvStatus, string> = {
  online: "Online",
  connecting: "Connecting",
  offline: "Offline",
  unauthorized: "Needs pairing again",
};
