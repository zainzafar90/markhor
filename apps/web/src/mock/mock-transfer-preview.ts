import type { ApiResult } from "../api/api-result.ts";
import type { PreviewTransferRequest } from "../contract/transfer/transfer-contract.ts";
import type { TransferPreview } from "../contract/transfer/transfer-preview-contract.ts";
import { sameMachine } from "../contract/transfer/transfer-machine-contract.ts";
import { chatRefusals, folderFacts, moveCounts, type FolderFacts } from "./mock-transfer-facts.ts";
import { journalOf, nameOf, targetOffline, type MockHub } from "./mock-transfer-hub.ts";
import type { MockConversation, MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

/* both ends of a move, found or explained */
export type FoundEnds = {
  kind: "found";
  source: MockJournal;
  target: MockJournal;
  sourceName: string;
  targetName: string;
  chat: MockConversation;
};

type MoveEnds = FoundEnds | { kind: "refused"; result: ApiResult<never> };

export function findMoveEnds(
  hub: MockHub,
  local: MockJournal,
  request: PreviewTransferRequest,
): MoveEnds {
  const source = journalOf(hub, local, request.source);
  const target = journalOf(hub, local, request.target);
  const sourceName = nameOf(hub, request.source);
  const targetName = nameOf(hub, request.target);

  if (source === null || target === null) {
    const name = source === null ? sourceName : targetName;
    const message = `${name} is offline or asleep; nothing was moved`;

    return { kind: "refused", result: rejection(local, "peer_unreachable", message) };
  }

  const chat = source.conversations.get(request.conversation_id);

  if (chat === undefined || chat.archivedAt !== null) {
    return { kind: "refused", result: rejection(local, "not_found", "conversation not found") };
  }

  if (targetOffline(chat.title)) {
    const message = `${targetName} is offline or asleep; nothing was moved`;

    return { kind: "refused", result: rejection(local, "peer_unreachable", message) };
  }

  return { kind: "found", source, target, sourceName, targetName, chat };
}

export function movePlan(
  request: PreviewTransferRequest,
  ends: FoundEnds,
): FolderFacts & { refusals: TransferPreview["refusals"] } {
  const { source, target, chat, targetName } = ends;
  const folder = folderFacts(source, chat, target, targetName);
  const same = sameMachine(request.source, request.target);
  const own = same
    ? [{ reason: "same_machine" as const, message: "The chat is already on this machine" }]
    : [];

  return {
    ...folder,
    refusals: [...own, ...chatRefusals(chat, target, targetName), ...folder.refusals],
  };
}

export function previewMockMove(
  hub: MockHub,
  local: MockJournal,
  request: PreviewTransferRequest,
): ApiResult<TransferPreview> {
  const ends = findMoveEnds(hub, local, request);

  if (ends.kind === "refused") {
    return ends.result;
  }

  const { chat, target } = ends;
  const plan = movePlan(request, ends);

  return ok(200, {
    environment_id: local.environmentId,
    conversation_id: chat.id,
    title: chat.title,
    source_name: ends.sourceName,
    target_name: ends.targetName,
    harness: chat.harness,
    model: chat.defaultModel,
    permission_mode: chat.controls.permission_mode,
    moves: moveCounts(chat),
    folder: plan.folder,
    target_agent: {
      enabled: target.harnesses.includes(chat.harness),
      status: target.harnesses.includes(chat.harness) ? "ready" : null,
    },
    target_accounts: [],
    refusals: plan.refusals,
  });
}
