import type { MarkhorApi } from "../api/markhor-api.ts";
import type { UploadWait } from "../attachments/attachment-staging-restore.ts";
import { decideSendReply, type RefreshTarget } from "./send-decision.ts";
import { stateAfter, type OutboxEntry, type PendingSend } from "./send-entry.ts";
import type { StorageLike } from "./send-record.ts";

export type OutboxClock = {
  now(): number;
  setTimeout(run: () => void, ms: number): unknown;
  clearTimeout(handle: unknown): void;
};

export type OutboxOptions = {
  api: Pick<MarkhorApi, "submitCommand">;
  storage: StorageLike;
  clock: OutboxClock;
  onUnauthorized(): void;
  onRefresh(target: RefreshTarget, conversationId: string): void;
  /* a send with files waits for their uploads */
  uploads?: { wait(ids: readonly string[]): Promise<UploadWait> };
};

export type AttemptDeps = OutboxOptions & {
  entries: ReadonlyMap<string, OutboxEntry>;
  timers: Map<string, unknown>;
  put(entry: OutboxEntry, key: string): void;
};

/* false: files lost, or the entry moved on */
async function uploaded(deps: AttemptDeps, entry: PendingSend): Promise<boolean> {
  const ids = entry.command.attachments ?? [];
  const key = entry.command.command_id;

  if (ids.length === 0 || !deps.uploads) {
    return true;
  }

  deps.put({ ...entry, state: { kind: "uploading" } }, key);

  const wait = await deps.uploads.wait(ids);
  const after = deps.entries.get(key);

  if (after?.kind !== "pending" || after.state.kind !== "uploading") {
    return false;
  }

  if (wait.kind === "lost") {
    deps.put({ ...after, state: { kind: "upload_lost", ids: wait.ids } }, key);
  }

  return wait.kind === "ready";
}

/* one POST, then the contract reply table decides */
export async function attemptSend(
  deps: AttemptDeps,
  commandId: string,
  attemptIndex: number,
): Promise<void> {
  const first = deps.entries.get(commandId);

  if (first?.kind !== "pending" || (attemptIndex === 0 && !(await uploaded(deps, first)))) {
    return;
  }

  const entry = deps.entries.get(commandId);

  if (entry?.kind !== "pending") {
    return;
  }

  deps.put({ ...entry, state: { kind: "sending", attempt: attemptIndex } }, commandId);

  const result = await deps.api.submitCommand(entry.conversationId, entry.command);
  const current = deps.entries.get(commandId);

  /* settled by its event or discarded meanwhile */
  if (current?.kind !== "pending" || current.state.kind !== "sending") {
    return;
  }

  const decision = decideSendReply(result, attemptIndex, commandId);
  const finished = decision.kind === "accepted" || decision.kind === "rejected";

  if (finished && current.storageKey !== null) {
    deps.storage.removeItem(current.storageKey);
  }

  deps.put({ ...current, state: stateAfter(decision, attemptIndex, deps.clock.now()) }, commandId);

  if (decision.kind === "retry") {
    const retry = (): void => {
      deps.timers.delete(commandId);
      void attemptSend(deps, commandId, attemptIndex + 1);
    };

    deps.timers.set(commandId, deps.clock.setTimeout(retry, decision.delayMs));
  }

  if (decision.kind === "rejected") {
    deps.onRefresh(decision.refresh, current.conversationId);
  }

  if (decision.kind === "blocked" && decision.code === "unauthorized") {
    deps.onUnauthorized();
  }
}
