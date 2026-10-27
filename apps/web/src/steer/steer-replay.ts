import type { StorageLike } from "../send/send-record.ts";
import { findSteerRecord, saveSteerRecord, type SteerRecord } from "./steer-record.ts";
import { steerCommand, submitSteer, type SteerDeps, type SteerOutcome } from "./steer-submit.ts";

export type ComposerSteerResult =
  | { kind: "none" }
  /* text: what was stored, maybe an earlier steer */
  | { kind: "stored"; text: string }
  | Exclude<SteerOutcome, { kind: "stored" }>
  | { kind: "broken"; key: string; message: string }
  | { kind: "unsaved"; message: string };

export type ComposerSteerDeps = SteerDeps & {
  storage: StorageLike;
  /* puts an earlier steer's text back in the box */
  restore(text: string): void;
};

type Ended = Extract<SteerOutcome, { kind: "mismatch" | "refused" }>;

type Picked =
  | { kind: "send"; key: string; record: SteerRecord }
  | Extract<ComposerSteerResult, { kind: "none" | "broken" | "unsaved" }>;

function reason(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/* a saved steer goes first, same id */
function pick(
  storage: StorageLike,
  environmentId: string,
  conversationId: string,
  fresh: SteerRecord | null,
): Picked {
  const found = findSteerRecord(storage, environmentId, conversationId);

  if (found?.kind === "broken") {
    const message = `A saved steer could not be read (${found.reason}). Discard it to steer again.`;

    return { kind: "broken", key: found.key, message };
  }

  if (found?.kind === "valid") {
    return { kind: "send", key: found.key, record: found.record };
  }

  if (fresh === null) {
    return { kind: "none" };
  }

  return { kind: "send", key: saveSteerRecord(storage, environmentId, fresh), record: fresh };
}

/* the box holds newer text, so the earlier steer goes back in it */
function putBack(
  deps: ComposerSteerDeps,
  key: string,
  record: SteerRecord,
  outcome: Ended,
): ComposerSteerResult {
  try {
    deps.restore(record.text);
    deps.storage.removeItem(key);
  } catch (error) {
    const message = `Your earlier steer was not sent and may not be back in the box (${reason(error)}). Its text: ${record.text}`;

    return { kind: "unsaved", message };
  }

  return { ...outcome, message: `Your earlier steer is back in the box. ${outcome.message}` };
}

/* fresh null: only replay a saved steer */
export async function steerFromComposer(
  deps: ComposerSteerDeps,
  environmentId: string,
  conversationId: string,
  fresh: SteerRecord | null,
): Promise<ComposerSteerResult> {
  let picked: Picked;

  try {
    picked = pick(deps.storage, environmentId, conversationId, fresh);
  } catch (error) {
    const message = `Browser storage failed, so the steer was not sent (${reason(error)}). Your text is still here.`;

    return { kind: "unsaved", message };
  }

  if (picked.kind !== "send") {
    return picked;
  }

  const { record, key } = picked;
  const command = steerCommand({
    commandId: record.command_id,
    text: record.text,
    model: record.model,
    runId: record.expected_run_id,
    environmentId,
  });
  const outcome = await submitSteer(deps, record.conversation_id, command);

  const older = fresh?.command_id !== record.command_id;

  if (older && (outcome.kind === "mismatch" || outcome.kind === "refused")) {
    return putBack(deps, key, record, outcome);
  }

  if (outcome.kind !== "unconfirmed") {
    deps.storage.removeItem(key);
  }

  return outcome.kind === "stored" ? { kind: "stored", text: record.text } : outcome;
}
