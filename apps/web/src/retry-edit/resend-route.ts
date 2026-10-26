import type { Block } from "../contract/block-contract.ts";
import type { RewindPreview } from "../contract/rewind-contract.ts";
import { canRewindTo } from "../rewind/rewind-choices.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

export type ResendKind = "retry" | "edit";

export type ResendGate = { kind: "hidden" } | { kind: "on" } | { kind: "off"; reason: string };

export type ResendRoute =
  | { kind: "direct" }
  | { kind: "confirm" }
  | { kind: "blocked"; reason: string };

const OFFERED = new Set<UserBlock["status"]>(["completed", "failed", "interrupted"]);

/* retry and edit sit on finished turns; other states keep their own actions */
export function resendGate(block: UserBlock, kind: ResendKind): ResendGate {
  if (!canRewindTo(block)) {
    return { kind: "hidden" };
  }

  if (block.status === "dispatch_unknown") {
    return { kind: "off", reason: "Resolve this turn's unknown outcome first" };
  }

  if (!OFFERED.has(block.status)) {
    return { kind: "hidden" };
  }

  if ((block.attachments ?? []).length > 0) {
    return {
      kind: "off",
      reason: "This message has files. Use Rewind to here, then add them again",
    };
  }

  if (kind === "edit" && block.text === "") {
    return { kind: "off", reason: "The message text is still loading" };
  }

  return { kind: "on" };
}

/* one click only when nothing but this turn changes and no file is at stake */
export function resendRoute(preview: RewindPreview): ResendRoute {
  if (preview.chat.state === "unavailable") {
    return { kind: "blocked", reason: preview.chat.reason };
  }

  if (preview.turns > 1 || preview.files.state === "unavailable") {
    return { kind: "confirm" };
  }

  const { files, skipped } = preview.files;

  return files.length === 0 && skipped.length === 0 ? { kind: "direct" } : { kind: "confirm" };
}
