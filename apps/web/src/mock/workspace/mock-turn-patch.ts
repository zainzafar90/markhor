import type { ApiResult } from "../../api/markhor-api.ts";
import type { TurnPatchRequest } from "../../api/workspace-api.ts";
import type { TurnUntil } from "../../contract/git/turn-diff-contract.ts";
import type { TurnPatchReply } from "../../contract/git/turn-patch-contract.ts";
import type { MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";
import { mockSpan } from "./mock-turn-span.ts";
import { treeOf } from "./mock-turn-files.ts";

/* one file of the span; a now scope must name the tree its list had */
export function mockTurnPatch(
  journal: MockJournal,
  conversationId: string,
  runId: string,
  until: TurnUntil,
  request: TurnPatchRequest,
): ApiResult<TurnPatchReply> {
  const span = mockSpan(journal, conversationId, runId, until);

  if (span.kind !== "ok") {
    return span;
  }

  const file = span.value.files.find((found) => found.path === request.path);

  if (request.tree !== null && request.tree !== treeOf(span.value.files)) {
    return rejection(journal, "not_found", "that snapshot is gone; reload the file list");
  }

  if (file === undefined) {
    return rejection(journal, "not_found", "that file is not in this diff");
  }

  return ok(200, {
    environment_id: journal.environmentId,
    conversation_id: conversationId,
    path: file.path,
    patch: file.patch,
  });
}
