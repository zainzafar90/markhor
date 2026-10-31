import type {
  RefusalReason,
  TransferPreview,
} from "../contract/transfer/transfer-preview-contract.ts";
import type { PreviewState } from "./use-move-preview.ts";

export type RefusalAction = "push" | "add-project";

const ACTIONS: Partial<Record<RefusalReason, RefusalAction>> = {
  branch_not_pushed: "push",
  branch_not_on_remote: "push",
  project_missing: "add-project",
};

/* every refusal blocks the move; some can be fixed from the sheet */
export function refusalAction(reason: RefusalReason): RefusalAction | null {
  return ACTIONS[reason] ?? null;
}

export function needsAction(preview: TransferPreview, action: RefusalAction): boolean {
  return preview.refusals.some((refusal) => refusalAction(refusal.reason) === action);
}

export type MoveButton = { enabled: true } | { enabled: false; reason: string };

/* a disabled Move says why, from the first refusal */
export function previewButton(preview: TransferPreview): MoveButton {
  const [first, ...rest] = preview.refusals;

  if (first === undefined) {
    return { enabled: true };
  }

  const more = rest.length === 0 ? "" : ` (and ${rest.length} more)`;

  return { enabled: false, reason: `${first.message}${more}` };
}

/* a ready preview lists its refusals, so the reason is not repeated */
export function whyIsRepeated(state: PreviewState): boolean {
  return state.kind === "ready";
}

/* no dry run, no Move */
export function moveButton(state: PreviewState): MoveButton {
  switch (state.kind) {
    case "idle":
    case "loading": {
      return { enabled: false, reason: "Checking what moves…" };
    }
    case "failed": {
      return { enabled: false, reason: "The dry run failed, so nothing can move yet." };
    }
    case "ready": {
      return previewButton(state.preview);
    }
  }
}
