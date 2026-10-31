import { useSyncSnapshot } from "../app/app-context.tsx";

export function useOfflineReason(): string | null {
  const { connection } = useSyncSnapshot();

  return connection === "connected" ? null : "Not connected";
}
