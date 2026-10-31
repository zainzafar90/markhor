import { useEffect, useRef, useState } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import type { StashSummary } from "../../contract/conversation/draft-stash-contract.ts";
import { pendingRestores } from "./stash-restore-storage.ts";
import { restoreStashedDraft } from "./stash-restore.ts";

type Recovery = { entries: StashSummary[]; problem: string | null };

export function useStashRestore(
  conversationId: string,
  refresh: () => void,
  notice: (text: string | null) => void,
): { recovery: Recovery; restore(entry: StashSummary, apply: (text: string) => void): void } {
  const session = useAppSession();
  const active = useRef(new Set<string>());
  const mounted = useRef(true);

  useEffect(() => {
    mounted.current = true;

    return () => {
      mounted.current = false;
    };
  }, []);

  function read(): Recovery {
    try {
      return {
        entries: pendingRestores(localStorage, session.environment.key, conversationId),
        problem: null,
      };
    } catch (error) {
      return {
        entries: [],
        problem: error instanceof Error ? error.message : "Recovery unavailable",
      };
    }
  }

  const [recovery, setRecovery] = useState(read);

  async function restore(entry: StashSummary, apply: (text: string) => void): Promise<void> {
    if (active.current.has(entry.stash_id)) {
      return;
    }

    active.current.add(entry.stash_id);

    try {
      await restoreStashedDraft({
        api: session.api,
        storage: localStorage,
        environmentKey: session.environment.key,
        conversationId,
        entry,
        canReceive: () => mounted.current,
        reportUnauthorized: session.reportUnauthorized,
        apply,
      });
      notice(null);
    } catch (error) {
      notice(`Restore pending: ${error instanceof Error ? error.message : "Please retry"}`);
    } finally {
      active.current.delete(entry.stash_id);
      setRecovery(read());
      refresh();
    }
  }

  return { recovery, restore: (entry, apply) => void restore(entry, apply) };
}
