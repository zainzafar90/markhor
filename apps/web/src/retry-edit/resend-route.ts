import type { Block } from "../contract/run/block-contract.ts";
import type { RewindPreview } from "../contract/transfer/rewind-contract.ts";
import { canRewindTo } from "../rewind/rewind-choices.ts";
import { failedRunOf } from "./resend-failed-plan.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

export type ResendKind = "retry" | "edit";

type ResendGate = { kind: "hidden" } | { kind: "on" } | { kind: "off"; reason: string };

type ResendRoute = { kind: "direct" } | { kind: "confirm" } | { kind: "blocked"; reason: string };

const OFFERED = new Set<UserBlock["status"]>(["completed", "failed", "interrupted"]);

export function resendGate(
  block: UserBlock,
  kind: ResendKind,
  preview?: RewindPreview,
): ResendGate {
  if (!canRewindTo(block)) {
    return { kind: "hidden" };
  }

  if (block.status === "dispatch_unknown") {
    return { kind: "off", reason: "Resolve this turn's unknown outcome first" };
  }

  if (!OFFERED.has(block.status)) {
    return { kind: "hidden" };
  }

  if ((block.attachments ?? []).length > 0 && !(kind === "retry" && failedRunOf(block) !== null)) {
    return {
      kind: "off",
      reason: "This message has files. Use Rewind to here, then add them again",
    };
  }

  if (kind === "edit" && block.text === "") {
    return { kind: "off", reason: "The message text is still loading" };
  }

  if (preview?.chat.state === "unavailable") {
    return { kind: "off", reason: preview.chat.reason };
  }

  return { kind: "on" };
}

export function resendRoute(preview: RewindPreview): ResendRoute {
  if (preview.chat.state === "unavailable") {
    return { kind: "blocked", reason: preview.chat.reason };
  }

  if (preview.turns > 1) {
    return { kind: "confirm" };
  }

  if (preview.files.state === "unavailable") {
    return preview.files.not_applicable ? { kind: "direct" } : { kind: "confirm" };
  }

  const { files, skipped } = preview.files;

  return files.length === 0 && skipped.length === 0 ? { kind: "direct" } : { kind: "confirm" };
}
