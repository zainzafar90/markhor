import type { ApiResult } from "../api/api-result.ts";
import type {
  StartTransferRequest,
  TransferState,
  TransferView,
} from "../contract/transfer/transfer-contract.ts";
import { sameMachine } from "../contract/transfer/transfer-machine-contract.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import { nowIso, type MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";
import { commitMockMove } from "./mock-transfer-commit.ts";
import { moveOutcome, type MockHub, type MockTransfer } from "./mock-transfer-hub.ts";
import { findMoveEnds, movePlan, type FoundEnds } from "./mock-transfer-preview.ts";

export function settle(transfer: MockTransfer, state: TransferState, reason: string | null): void {
  transfer.view = { ...transfer.view, state, reason, updated_at: nowIso() };
}

function later(hub: MockHub, transfer: MockTransfer, run: () => void): void {
  const timer = setTimeout(() => {
    transfer.timers.delete(timer);
    run();
  }, hub.stepMs);

  transfer.timers.add(timer);
}

function unlock(ends: FoundEnds): void {
  delete ends.chat.chatMove;
}

function commit(ends: FoundEnds, transfer: MockTransfer): void {
  const result = commitMockMove(ends, transfer);

  if (result.kind === "committed") {
    settle(transfer, "committed", null);
    return;
  }

  unlock(ends);
  settle(transfer, "failed", result.reason);
}

function finish(ends: FoundEnds, transfer: MockTransfer): void {
  switch (transfer.outcome) {
    case "commit": {
      commit(ends, transfer);
      return;
    }
    case "fail": {
      unlock(ends);
      settle(transfer, "failed", `the patch did not apply on ${transfer.targetName}`);
      return;
    }
    case "unknown":
    case "unknown_then_commit": {
      settle(transfer, "unknown", `${transfer.targetName} did not answer in time`);
      return;
    }
  }
}

function lock(ends: FoundEnds, transfer: MockTransfer): void {
  ends.chat.chatMove = {
    transfer_id: transfer.view.transfer_id,
    direction: "to",
    stage: "moving",
    machine: transfer.targetName,
    other_conversation_id: null,
    branch_note: null,
  };
  settle(transfer, "locked", null);
}

function play(hub: MockHub, ends: FoundEnds, transfer: MockTransfer): void {
  later(hub, transfer, () => {
    lock(ends, transfer);
    later(hub, transfer, () => {
      settle(transfer, "copied", null);
      later(hub, transfer, () => finish(ends, transfer));
    });
  });
}

function replay(transfer: MockTransfer, body: StartTransferRequest): TransferView | null {
  const { view } = transfer;
  const same =
    view.conversation_id === body.conversation_id &&
    sameMachine(view.source, body.source) &&
    sameMachine(view.target, body.target) &&
    view.target_account === body.target_account;

  return same ? { ...view, replayed: true } : null;
}

export function startMockMove(
  hub: MockHub,
  local: MockJournal,
  body: StartTransferRequest,
): ApiResult<TransferView> {
  const existing = hub.transfers.get(body.transfer_id);

  if (existing !== undefined) {
    const again = replay(existing, body);

    return again === null
      ? rejection(local, "transfer_id_conflict", "transfer_id was already used for another move")
      : ok(200, again);
  }

  const ends = findMoveEnds(hub, local, body);

  if (ends.kind === "refused") {
    return ends.result;
  }

  const [refusal] = movePlan(body, ends).refusals;

  if (refusal !== undefined) {
    return rejection(local, "move_refused", refusal.message);
  }

  const view: TransferView = {
    environment_id: local.environmentId,
    transfer_id: body.transfer_id,
    conversation_id: body.conversation_id,
    target_conversation_id: uuidV7(),
    source: body.source,
    target: body.target,
    target_account: body.target_account,
    state: "preflight",
    reason: null,
    replayed: false,
    updated_at: nowIso(),
  };
  const transfer: MockTransfer = {
    view,
    sourceName: ends.sourceName,
    targetName: ends.targetName,
    outcome: moveOutcome(ends.chat.title),
    timers: new Set(),
  };

  hub.transfers.set(body.transfer_id, transfer);
  play(hub, ends, transfer);

  return ok(202, view);
}
