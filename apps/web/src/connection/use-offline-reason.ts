import { useSyncSnapshot } from "../app/app-context.tsx";

/* why nothing can be sent right now, or null */
export function useOfflineReason(): string | null {
  const { connection } = useSyncSnapshot();

  return connection === "connected" ? null : "Not connected";
}
