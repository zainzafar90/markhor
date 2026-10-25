import {
  readRestoreDone,
  readRestorePreview,
  readRestorePreviewRequest,
  readRestoreRequest,
} from "./checkpoint-contract.ts";

export const CHECKPOINT_READERS: Record<string, (value: unknown) => unknown> = {
  "checkpoint-restore-preview-request.json": readRestorePreviewRequest,
  "checkpoint-restore-request.json": readRestoreRequest,
  "reply-checkpoint-restore-preview.json": readRestorePreview,
  "reply-checkpoint-restore-done.json": readRestoreDone,
};
