import { useState } from "react";

import type { ForgetResult } from "../environments/forget-server-data.ts";
import { canManage, type ServerRow } from "./server-rows.ts";
import { useRemoveServer, type RemoveOutcome } from "./use-remove-server.ts";

export type RemoveNotice = { text: string; retry: (() => void) | null };

export type RemoveFlow = {
  removing: ServerRow | null;
  pending: boolean;
  notice: RemoveNotice | null;
  ask(row: ServerRow): void;
  cancel(): void;
  confirm(row: ServerRow): Promise<void>;
};

function describe(name: string, outcome: RemoveOutcome | ForgetResult): string {
  switch (outcome.kind) {
    case "kept": {
      return `Couldn't remove ${name}: ${outcome.reason} It is still on this device.`;
    }
    case "forgotten": {
      return `Removed ${name} from this device.`;
    }
    case "partial": {
      return `Removed ${name}, but some of its data stayed (${outcome.reason}).`;
    }
  }
}

function failure(error: unknown): string {
  return error instanceof Error ? error.message : "unknown error";
}

export function useRemoveFlow(): RemoveFlow {
  const remove = useRemoveServer();
  const [removing, setRemoving] = useState<ServerRow | null>(null);
  const [pending, setPending] = useState(false);
  const [notice, setNotice] = useState<RemoveNotice | null>(null);

  async function retryClear(name: string, again: () => Promise<ForgetResult>): Promise<void> {
    try {
      const result = await again();

      setNotice({
        text: describe(name, result),
        retry: result.kind === "partial" ? () => void retryClear(name, again) : null,
      });
    } catch (error) {
      setNotice({
        text: `Couldn't clear ${name}'s data (${failure(error)}).`,
        retry: () => void retryClear(name, again),
      });
    }
  }

  async function confirm(row: ServerRow): Promise<void> {
    if (!canManage(row)) {
      setRemoving(null);
      return;
    }

    setPending(true);

    try {
      const outcome = await remove(row.address);

      setNotice({
        text: describe(row.name, outcome),
        retry: outcome.kind === "partial" ? () => void retryClear(row.name, outcome.retry) : null,
      });
    } catch (error) {
      setNotice({ text: `Couldn't remove ${row.name} (${failure(error)}).`, retry: null });
    }

    setPending(false);
    setRemoving(null);
  }

  return { removing, pending, notice, ask: setRemoving, cancel: () => setRemoving(null), confirm };
}
