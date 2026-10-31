import type { RestoreFile } from "../contract/transfer/checkpoint-contract.ts";
import type { Block } from "../contract/run/block-contract.ts";
import type { RewindPreview } from "../contract/transfer/rewind-contract.ts";
import { isTurnPrompt } from "../steer/steer-status.ts";

export type Choice = { enabled: true } | { enabled: false; reason: string };

export type RewindChoices = {
  chatOnly: Choice;
  chatAndFiles: Choice;
  /* offered only when the agent cannot cut the chat */
  filesOnly: Choice | null;
  /* the paths a files choice would put back */
  ticked: string[];
};

const ON: Choice = { enabled: true };

export function turnCount(turns: number): string {
  return turns === 1 ? "1 turn" : `${turns} turns`;
}

/* a message that began a finished run; steers and queued ones did not */
export function canRewindTo(block: Block): boolean {
  if (!isTurnPrompt(block) || block.rewound !== undefined || block.command_id === null) {
    return false;
  }

  return block.status !== "running" && block.status !== "dispatching";
}

export function canForkFrom(block: Block): boolean {
  return (
    canRewindTo(block) &&
    block.kind === "user_text" &&
    (block.status === "completed" || block.status === "failed" || block.status === "interrupted")
  );
}

/* lost content cannot come back, so it is never ticked */
export function selectable(files: readonly RestoreFile[]): RestoreFile[] {
  return files.filter((file) => file.state !== "unavailable");
}

function filesChoice(preview: RewindPreview, ticked: number): Choice {
  if (preview.files.state === "unavailable") {
    return { enabled: false, reason: preview.files.reason };
  }

  if (preview.files.files.length === 0) {
    return { enabled: false, reason: "No files changed in these turns" };
  }

  return ticked > 0 ? ON : { enabled: false, reason: "No files are ticked" };
}

export function rewindChoices(
  preview: RewindPreview,
  unticked: ReadonlySet<string>,
): RewindChoices {
  const files = preview.files.state === "available" ? selectable(preview.files.files) : [];
  const ticked = files.map((file) => file.path).filter((path) => !unticked.has(path));
  const fileChoice = filesChoice(preview, ticked.length);

  if (preview.chat.state === "unavailable") {
    const off: Choice = { enabled: false, reason: preview.chat.reason };

    return { chatOnly: off, chatAndFiles: off, filesOnly: fileChoice, ticked };
  }

  return { chatOnly: ON, chatAndFiles: fileChoice, filesOnly: null, ticked };
}
