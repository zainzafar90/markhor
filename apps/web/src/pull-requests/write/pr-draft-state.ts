import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import type { PrDraftBody } from "../../contract/git/pull-request-draft-contract.ts";
import { prDraftsKey } from "../../environments/env-query-keys.ts";
import { useLatest } from "../../ui/use-latest.ts";
import { prDraftsQuery, type PrDraftKey, type PrDraftsLoad } from "./pr-draft-queries.ts";
import { draftWrites } from "./pr-draft-writes.ts";
import {
  createSaveTimer,
  DRAFT_SAVE_MS,
  displayedRevision,
  editsAfterSend,
  emptyDraft,
  findRevision,
  findDraft,
  isEmptyDraft,
} from "./pr-draft-model.ts";

export type PrDraftState = {
  draft: PrDraftBody;
  posting: boolean;
  /* the server's copy has been read */
  ready: boolean;
  /* the server holds exactly what is shown */
  saved: boolean;
  /* a save failed; the edit stays here */
  saveError: string | null;
  update(patch: Partial<PrDraftBody>): boolean;
  discard(): Promise<boolean>;
  post(send: (revision: number | null) => Promise<boolean>): Promise<boolean>;
  flush(): void;
};

/* edits show now; the server copy lags */
export function usePrDraft(key: PrDraftKey): PrDraftState {
  const { projectId, number, kind, threadId } = key;
  const session = useAppSession();
  const client = useQueryClient();
  const query = useQuery(prDraftsQuery(session, projectId, number));
  const [local, setLocal] = useState<PrDraftBody | null>(null);
  const [posting, setPosting] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);
  const held = useRef<PrDraftBody | null>(null);
  const edits = useRef(0);
  const builtOn = useRef<number | null>(null);
  const timer = useRef<ReturnType<typeof createSaveTimer> | null>(null);
  const writes = useRef(draftWrites(session.environment.key, key));
  const busy = useRef(false);
  const listKey = prDraftsKey(session.environment.key, projectId, number);
  const load = query.data;
  const server = load?.kind === "ok" ? findDraft(load.list.drafts, kind, threadId) : null;
  const savedRevision = load?.kind === "ok" ? findRevision(load.list.drafts, kind, threadId) : null;

  async function save(): Promise<void> {
    const body = held.current;

    if (body === null) {
      return;
    }

    const result = isEmptyDraft(body)
      ? await session.api.discardPrDraft(projectId, number, { kind, thread_id: threadId })
      : await session.api.putPrDraft(projectId, number, body);

    if (result.kind !== "ok") {
      setSaveError("Couldn't save this draft on the server. It is kept here.");

      return;
    }

    setSaveError(null);
    const fresh: PrDraftsLoad = { kind: "ok", list: result.value };

    client.setQueryData(listKey, fresh);
    builtOn.current = findRevision(result.value.drafts, kind, threadId);

    if (held.current === body) {
      held.current = null;
      setLocal(null);
    }
  }

  const saver = useLatest(() => writes.current.run(save));

  /* the key is fixed for a mount */
  useEffect(() => {
    const own = createSaveTimer(() => void saver.current(), DRAFT_SAVE_MS);

    timer.current = own;

    return () => own.flush();
  }, [saver]);

  return {
    draft: local ?? server ?? emptyDraft(kind, threadId),
    posting,
    ready: load?.kind === "ok",
    saved: local === null && server !== null,
    saveError,
    update(patch) {
      if (busy.current) {
        return false;
      }

      const next = { ...(local ?? server ?? emptyDraft(kind, threadId)), ...patch };

      if (local === null) {
        builtOn.current = savedRevision;
      }

      held.current = next;
      edits.current += 1;
      setLocal(next);
      timer.current?.touch();

      return true;
    },
    discard() {
      if (busy.current) {
        return Promise.resolve(false);
      }

      busy.current = true;
      setPosting(true);
      timer.current?.cancel();
      held.current = null;
      setLocal(null);

      return writes.current
        .run(async () => {
          const result = await session.api.discardPrDraft(projectId, number, {
            kind,
            thread_id: threadId,
          });

          if (result.kind !== "ok") {
            setSaveError("Couldn't discard this draft on the server.");

            return false;
          }

          const fresh: PrDraftsLoad = { kind: "ok", list: result.value };

          client.setQueryData(listKey, fresh);

          return true;
        })
        .finally(() => {
          busy.current = false;
          setPosting(false);
        });
    },
    post(send) {
      if (busy.current) {
        return Promise.resolve(false);
      }

      const mark = edits.current;

      busy.current = true;
      setPosting(true);
      timer.current?.cancel();

      return writes.current
        .run(async () => {
          const latest = client.getQueryData<PrDraftsLoad>(listKey);
          const saved =
            latest?.kind === "ok" ? findRevision(latest.list.drafts, kind, threadId) : null;
          const revision = displayedRevision(local !== null, builtOn.current, saved);

          if (!(await send(revision))) {
            if (held.current !== null) {
              timer.current?.touch();
            }

            return false;
          }

          if (!editsAfterSend(edits.current, mark)) {
            timer.current?.cancel();
            held.current = null;
            setLocal(null);
          }

          await client.invalidateQueries({ queryKey: listKey });

          return true;
        })
        .finally(() => {
          busy.current = false;
          setPosting(false);
        });
    },
    flush: () => timer.current?.flush(),
  };
}
