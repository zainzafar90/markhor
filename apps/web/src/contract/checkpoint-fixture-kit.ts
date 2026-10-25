import {
  readRestoreDone,
  readRestorePreview,
  readRestorePreviewRequest,
  readRestoreRequest,
} from "./checkpoint-contract.ts";
import { readTurnDiffReply, readTurnList } from "./turn-diff-contract.ts";
import { readTurnPatchReply } from "./turn-patch-contract.ts";

export const CHECKPOINT_READERS: Record<string, (value: unknown) => unknown> = {
  "checkpoint-restore-preview-request.json": readRestorePreviewRequest,
  "checkpoint-restore-request.json": readRestoreRequest,
  "reply-checkpoint-restore-preview.json": readRestorePreview,
  "reply-checkpoint-restore-done.json": readRestoreDone,
  "reply-turn-list.json": readTurnList,
  "reply-turn-diff.json": readTurnDiffReply,
  "reply-turn-diff-now.json": readTurnDiffReply,
  "reply-turn-diff-range.json": readTurnDiffReply,
  "reply-turn-patch.json": readTurnPatchReply,
  "reply-turn-patch-too-large.json": readTurnPatchReply,
};
