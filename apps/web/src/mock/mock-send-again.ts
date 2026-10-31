import type { ApiResult } from "../api/markhor-api.ts";
import type { SubmitCommand } from "../contract/run/command-contract.ts";
import type {
  AcceptedReply,
  OkReply,
  SendAgainReply,
} from "../contract/conversation/reply-contract.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

type Steps = {
  cancel(commandId: string): ApiResult<OkReply>;
  submit(conversationId: string, body: SubmitCommand): Promise<ApiResult<AcceptedReply>>;
};

/* original id to its one new id */
const REPLACEMENTS = new WeakMap<MockJournal, Map<string, string>>();

export async function mockSendAgain(
  journal: MockJournal,
  commandId: string,
  steps: Steps,
): Promise<ApiResult<SendAgainReply>> {
  const replacements = REPLACEMENTS.get(journal) ?? new Map<string, string>();
  const existing = replacements.get(commandId);
  const command = journal.commands.get(commandId);

  REPLACEMENTS.set(journal, replacements);

  if (existing !== undefined) {
    return ok(200, { command_id: existing, environment_id: journal.environmentId });
  }

  if (!command) {
    return rejection(journal, "not_found", "unknown command");
  }

  if (command.status !== "dispatch_unknown" && command.status !== "failed") {
    return rejection(journal, "invalid", `cannot send again a ${command.status} command`);
  }

  const cancelled = command.status === "dispatch_unknown" ? steps.cancel(commandId) : null;

  if (cancelled && cancelled.kind !== "ok") {
    return cancelled;
  }

  const fresh = uuidV7();
  const submitted = await steps.submit(command.receipt.conversation_id, {
    command_id: fresh,
    kind: "queue_next",
    text: command.text,
    settings: { model: null },
    expected_run_id: null,
    expected_environment_id: journal.environmentId,
  });

  if (submitted.kind !== "ok") {
    return submitted;
  }

  replacements.set(commandId, fresh);

  return ok(200, { command_id: fresh, environment_id: journal.environmentId });
}
