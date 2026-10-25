import type { ApiResult } from "../api/zenro-api.ts";
import type { StashApi } from "../composer/stash/stash-api.ts";
import type { StashSummary } from "../contract/draft-stash-contract.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

type Stored = StashSummary & { text: string };

const LIMIT = 20;
const MAX_BYTES = 1024 * 1024;

function summary(entry: Stored): StashSummary {
  return {
    stash_id: entry.stash_id,
    preview: entry.preview,
    bytes: entry.bytes,
    saved_at: entry.saved_at,
  };
}

/* per server, like the real table; newest first */
export function mockStashApi(journal: MockJournal, read: Run, write: Run): StashApi {
  let entries: Stored[] = [];
  const restores = new Map<string, { requestId: string; text: string | null }>();
  const env = journal.environmentId;
  const list = () => ok(200, { environment_id: env, entries: entries.map(summary), limit: LIMIT });

  return {
    listStash: () => read(list),
    saveStash: (body, expectedDrop = null) =>
      write(() => {
        const bytes = new TextEncoder().encode(body.text).length;
        const known = entries.find((entry) => entry.stash_id === body.stash_id);

        if (body.text.trim() === "" || bytes > MAX_BYTES) {
          return rejection(journal, "invalid", "this draft cannot be stashed");
        }

        if (known) {
          return ok(200, { environment_id: env, entry: summary(known), dropped: null });
        }

        const dropping = entries.length >= LIMIT ? (entries.at(-1)?.stash_id ?? null) : null;

        if (dropping !== expectedDrop) {
          return rejection(
            journal,
            "settings_conflict",
            "the stash changed; review the draft to drop",
          );
        }

        const entry: Stored = {
          stash_id: body.stash_id,
          preview: [...body.text].slice(0, 200).join(""),
          bytes,
          saved_at: new Date().toISOString(),
          text: body.text,
        };

        entries = [entry, ...entries];

        const dropped = entries.slice(LIMIT)[0] ?? null;

        entries = entries.slice(0, LIMIT);

        return ok(200, {
          environment_id: env,
          entry: summary(entry),
          dropped: dropped && summary(dropped),
        });
      }),
    takeStash: (stashId, requestId) =>
      write(() => {
        const receipt = restores.get(stashId);

        if (receipt?.requestId === requestId && receipt.text !== null) {
          return ok(200, { environment_id: env, stash_id: stashId, text: receipt.text });
        }

        if (receipt) {
          return rejection(journal, "not_found", "that draft was already restored or removed");
        }

        const found = entries.find((entry) => entry.stash_id === stashId);

        if (!found) {
          return rejection(journal, "not_found", "that draft was already restored or removed");
        }

        entries = entries.filter((entry) => entry !== found);
        restores.set(stashId, { requestId, text: found.text });

        return ok(200, { environment_id: env, stash_id: stashId, text: found.text });
      }),
    acknowledgeStash: (stashId, requestId) =>
      write(() => {
        const receipt = restores.get(stashId);

        if (!receipt || receipt.requestId !== requestId) {
          return rejection(journal, "not_found", "unknown restore request");
        }

        receipt.text = null;
        return list();
      }),
    removeStash: (stashId) =>
      write(() => {
        if (!entries.some((entry) => entry.stash_id === stashId)) {
          return rejection(journal, "not_found", "that draft was already restored or removed");
        }

        entries = entries.filter((entry) => entry.stash_id !== stashId);

        return list();
      }),
  };
}
