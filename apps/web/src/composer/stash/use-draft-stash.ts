import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";

import { uuidV7 } from "../../api/uuid-v7.ts";
import { failureMessage, type ApiResult } from "../../api/zenro-api.ts";
import { useAppSession } from "../../app/app-context.tsx";
import type { StashList, StashSummary } from "../../contract/draft-stash-contract.ts";
import { envRootKey } from "../../environments/env-query-keys.ts";
import { shortPreview, stashRefusal } from "./stash-rules.ts";

export type DraftStash = {
  list: StashList | undefined;
  problem: string | null;
  notice: string | null;
  saving: boolean;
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
export function useDraftStash(wanted: boolean): DraftStash {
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
  /* an unknown outcome retries with the same id */
  const pending = useRef<{ text: string; stashId: string } | null>(null);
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

  async function save(text: string, clear: (saved: string) => void): Promise<void> {
    const refusal = stashRefusal(text);

    if (refusal !== null) {
      setNotice(refusal);
      return;
    }

    const stashId = pending.current?.text === text ? pending.current.stashId : uuidV7();

    pending.current = { text, stashId };
    setSaving(true);

    const result = await session.api.saveStash({ stash_id: stashId, text });

    setSaving(false);

    if (result.kind !== "ok") {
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

  async function restore(entry: StashSummary, apply: (text: string) => void): Promise<void> {
    const result = await session.api.takeStash(entry.stash_id);

    refresh();

    if (result.kind === "ok") {
      apply(result.value.text);
      setNotice(null);
    } else {
      setNotice(
        gone(result) ? "Already restored on another device" : `Not restored: ${why(result)}`,
      );
    }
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
    notice,
    saving,
    refresh,
    save: (text, clear) => void save(text, clear),
    restore: (entry, apply) => void restore(entry, apply),
    remove: (entry) => void remove(entry),
  };
}
