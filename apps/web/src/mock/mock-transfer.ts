import type { ApiResult } from "../api/markhor-api.ts";
import type { TransferView } from "../contract/transfer/transfer-contract.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection, type Run } from "./mock-reply.ts";
import { commitMockMove } from "./mock-transfer-commit.ts";
import { journalOf, type MockHub, type MockTransfer } from "./mock-transfer-hub.ts";
import { findMoveEnds, previewMockMove } from "./mock-transfer-preview.ts";
import { settle, startMockMove } from "./mock-transfer-run.ts";
import type { TransferApi } from "../transfer/transfer-api.ts";

function find(hub: MockHub, local: MockJournal, id: string): ApiResult<MockTransfer> {
  const transfer = hub.transfers.get(id);

  return transfer === undefined ? rejection(local, "not_found", "no such move") : ok(200, transfer);
}

function endsOf(hub: MockHub, local: MockJournal, transfer: MockTransfer) {
  return findMoveEnds(hub, local, {
    conversation_id: transfer.view.conversation_id,
    source: transfer.view.source,
    target: transfer.view.target,
  });
}

/* a quiet target answered: finish or keep waiting */
function resolve(hub: MockHub, local: MockJournal, transfer: MockTransfer): TransferView {
  if (transfer.view.state !== "unknown" || transfer.outcome !== "unknown_then_commit") {
    return transfer.view;
  }

  const ends = endsOf(hub, local, transfer);

  if (ends.kind === "found") {
    const result = commitMockMove(ends, transfer);

    if (result.kind === "failed") {
      delete ends.chat.chatMove;
    }

    settle(
      transfer,
      result.kind === "committed" ? "committed" : "failed",
      result.kind === "committed" ? null : result.reason,
    );
  }

  return transfer.view;
}

/* cancel unlocks the source; a settled move stays as it is */
function cancel(hub: MockHub, local: MockJournal, transfer: MockTransfer): TransferView {
  if (transfer.view.state === "committed" || transfer.view.state === "failed") {
    return transfer.view;
  }

  transfer.timers.forEach((timer) => clearTimeout(timer));
  transfer.timers.clear();

  const source = journalOf(hub, local, transfer.view.source);

  if (source !== null) {
    delete source.conversations.get(transfer.view.conversation_id)?.chatMove;
  }

  settle(transfer, "failed", `cancelled; nothing was moved to ${transfer.targetName}`);

  return transfer.view;
}

export function mockTransferApi(
  hub: MockHub,
  local: MockJournal,
  read: Run,
  write: Run,
): TransferApi {
  const withMove =
    (id: string, act: (transfer: MockTransfer) => TransferView) => (): ApiResult<TransferView> => {
      const found = find(hub, local, id);

      return found.kind === "ok" ? ok(200, act(found.value)) : found;
    };

  return {
    previewMove: (body) => read(() => previewMockMove(hub, local, body)),
    startMove: (body) => write(() => startMockMove(hub, local, body)),
    getMove: (id) => read(withMove(id, (transfer) => transfer.view)),
    resolveMove: (id) => write(withMove(id, (transfer) => resolve(hub, local, transfer))),
    cancelMove: (id) => write(withMove(id, (transfer) => cancel(hub, local, transfer))),
  };
}
