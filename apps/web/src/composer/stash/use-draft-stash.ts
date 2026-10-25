import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";

import { uuidV7 } from "../../api/uuid-v7.ts";
import { failureMessage, type ApiResult } from "../../api/zenro-api.ts";
import { useAppSession } from "../../app/app-context.tsx";
import type { StashList, StashSummary } from "../../contract/draft-stash-contract.ts";
import { envRootKey } from "../../environments/env-query-keys.ts";
import { oldestIfFull, shortPreview, stashRefusal } from "./stash-rules.ts";
import { useStashRestore } from "./use-stash-restore.ts";

export type DraftStash = {
  list: StashList | undefined;
  problem: string | null;
  notice: string | null;
  saving: boolean;
  pendingRestores: StashSummary[];
  refresh(): void;
  /* clear runs only once the save is durable */
  save(text: string, clear: (saved: string) => void): void;
  restore(entry: StashSummary, apply: (text: string) => void): void;
  remove(entry: StashSummary): void;
};

type Failed = Exclude<ApiResult<unknown>, { kind: "ok" }>;

const NOTICE_MS = 6000;

/* another device took it first */
function gone(result: Failed): boolean {
  return result.kind === "rejected" && result.status === 404;
}

/* server-owned and shared; every open refetches */
export function useDraftStash(wanted: boolean, conversationId: string): DraftStash {
  const session = useAppSession();
  const client = useQueryClient();
  const queryKey = [...envRootKey(session.environment.key), "stash"];
  const [notice, setNoticeNow] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);

  useEffect(() => () => clearTimeout(timer.current), []);

  function setNotice(next: string | null): void {
    clearTimeout(timer.current);
    setNoticeNow(next);
    timer.current = setTimeout(() => setNoticeNow(null), NOTICE_MS);
  }

  /* Unknown outcomes retain the approved eviction victim. */
  const pending = useRef<{ text: string; stashId: string; expectedDrop: string | null } | null>(
    null,
  );
  const query = useQuery({
    queryKey,
    queryFn: async (): Promise<StashList> => {
      const result = await session.api.listStash();

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value;
    },
    enabled: wanted,
    staleTime: 0,
    retry: false,
  });
  const refresh = (): void => void client.invalidateQueries({ queryKey, exact: true });
  const why = (result: Failed): string => failureMessage(result, session.reportUnauthorized);
  const restores = useStashRestore(conversationId, refresh, setNotice);

  async function save(text: string, clear: (saved: string) => void): Promise<void> {
    const refusal = stashRefusal(text);

    if (refusal !== null) {
      setNotice(refusal);
      return;
    }

    if (query.data === undefined || query.error !== null) {
      setNotice("Open the stash and review it before saving.");
      refresh();
      return;
    }

    const request =
      pending.current?.text === text
        ? pending.current
        : {
            text,
            stashId: uuidV7(),
            expectedDrop: oldestIfFull(query.data)?.stash_id ?? null,
          };

    pending.current = request;
    setSaving(true);

    const result = await session.api.saveStash(
      { stash_id: request.stashId, text },
      request.expectedDrop,
    );

    setSaving(false);

    if (result.kind !== "ok") {
      if (result.kind === "rejected" && result.status === 409) {
        pending.current = null;
        refresh();
      }

      setNotice(`Not stashed: ${why(result)}. Your draft is still here.`);
      return;
    }

    pending.current = null;
    clear(text);
    refresh();

    const { dropped } = result.value;

    setNotice(
      dropped
        ? `Stashed. The stash was full: dropped "${shortPreview(dropped.preview)}"`
        : "Stashed",
    );
  }

  async function remove(entry: StashSummary): Promise<void> {
    const result = await session.api.removeStash(entry.stash_id);

    if (result.kind === "ok") {
      client.setQueryData(queryKey, result.value);
      return;
    }

    refresh();
    setNotice(gone(result) ? "Already removed on another device" : `Not removed: ${why(result)}`);
  }

  return {
    list: query.data,
    problem: query.error ? query.error.message : null,
    notice: notice ?? restores.recovery.problem,
    saving,
    pendingRestores: restores.recovery.entries,
    refresh,
    save: (text, clear) => void save(text, clear),
    restore: restores.restore,
    remove: (entry) => void remove(entry),
  };
}
