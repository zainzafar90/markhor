import { uuidV7 } from "../api/uuid-v7.ts";
import { handoffBlockId } from "../contract/run/block-ids.ts";
import type { HandoffFacts } from "../contract/transfer/handoff-event-contract.ts";
import { mockAccountLabel, runKey } from "./mock-handoff-account.ts";
import { mockBriefFor } from "./mock-handoff-preview.ts";
import { emit, type MockCommand, type MockConversation, type MockJournal } from "./mock-journal.ts";

function seenThrough(chat: MockConversation, commandId: string): number {
  return Math.max(
    0,
    ...chat.blocks.filter((block) => block.command_id !== commandId).map((block) => block.ordinal),
  );
}

function factsOf(chat: MockConversation, journal: MockJournal): HandoffFacts {
  const pending = chat.pendingSwitch;
  const brief = mockBriefFor(chat);
  const blobId = brief.kind === "brief" ? uuidV7() : null;

  if (brief.kind === "brief" && blobId !== null) {
    journal.blobs.set(blobId, brief.text);
  }

  const account = mockAccountLabel(journal, chat.account);

  return {
    agent: chat.harness,
    model: chat.defaultModel,
    ...(account === undefined ? {} : { account }),
    switch_kind: pending?.kind ?? "switched",
    brief_tokens: brief.kind === "brief" ? brief.tokens : null,
    brief_blob_id: blobId,
    ...(pending?.mode_note === undefined ? {} : { mode_note: pending.mode_note }),
    ...(pending?.moved_from === undefined ? {} : { moved_from: pending.moved_from }),
  };
}

export function writeMockHandoff(
  journal: MockJournal,
  chat: MockConversation,
  command: MockCommand,
): void {
  const pending = chat.pendingSwitch;

  if (!pending) {
    return;
  }

  const commandId = command.receipt.command_id;
  const facts = factsOf(chat, journal);

  chat.agentRuns = { ...chat.agentRuns, [runKey(pending.from)]: seenThrough(chat, commandId) };
  delete chat.pendingSwitch;
  emit(
    journal,
    chat,
    { runId: command.runId, commandId },
    { type: "run.handoff", data: { block_id: handoffBlockId(commandId), ...facts } },
  );
}
