import type { AgentCliStatus } from "../contract/agent/agent-cli-contract.ts";
import type { TransferPreview } from "../contract/transfer/transfer-preview-contract.ts";
import { MODE_LABEL } from "../controls/agent-controls.ts";
import { formatBytes } from "../attachments/attachment-limits.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";

function count(n: number, one: string, many: string): string {
  return `${n} ${n === 1 ? one : many}`;
}

/* Full access must be visible before landing elsewhere */
function modeText(preview: TransferPreview): string {
  const label = MODE_LABEL[preview.permission_mode];

  return preview.permission_mode === "full_access"
    ? `${label}, so nothing asks on ${preview.target_name}`
    : label;
}

/* what travels; the rest stays on the source */
export function movesLines(preview: TransferPreview): string[] {
  const { moves } = preview;
  const files =
    moves.attachments === 0
      ? "No attachments"
      : `${count(moves.attachments, "attachment", "attachments")}, ${formatBytes(moves.attachment_bytes)} in all`;

  return [
    `${count(moves.blocks, "message or reply", "messages and replies")} in ${count(moves.turns, "turn", "turns")}`,
    `Title, model (${preview.model}), effort, permission mode (${modeText(preview)}) and sub-agent setting`,
    `${count(moves.bookmarks, "bookmark", "bookmarks")}, pins and snooze`,
    "The to-do snapshot",
    files,
    moves.queued === 0
      ? "No queued messages"
      : `${count(moves.queued, "queued message", "queued messages")}, paused on arrival`,
  ];
}

export function staysLines(preview: TransferPreview): string[] {
  const source = preview.source_name;

  return [
    "The agent's native session; the new chat starts a fresh one with a brief",
    "Checkpoints: rewind with files only works for turns after the move",
    `The folder on ${source} and its worktree`,
    "Terminals and script runs",
  ];
}

type FolderLine = { text: string; addProject: boolean };

export function folderLine(preview: TransferPreview): FolderLine {
  const { folder } = preview;

  if (folder.state === "none") {
    return { text: `No folder: files stay on ${preview.source_name}`, addProject: false };
  }

  if (folder.state === "missing") {
    return { text: `Not on ${preview.target_name} yet`, addProject: true };
  }

  const carried =
    folder.uncommitted_files === 0
      ? "no uncommitted files"
      : `${count(folder.uncommitted_files, "uncommitted file", "uncommitted files")} as a patch (${formatBytes(folder.patch_bytes)})`;

  return {
    text: `New worktree in ${folder.project_name}; ${carried}`,
    addProject: false,
  };
}

/* null: no folder moves, no branch to check */
export function branchLine(preview: TransferPreview): string | null {
  const { folder } = preview;

  if (folder.state !== "matched") {
    return null;
  }

  const reasons = preview.refusals.map((refusal) => refusal.reason);

  if (reasons.includes("branch_not_on_remote")) {
    return `Branch ${folder.branch} is not on the remote yet`;
  }

  return reasons.includes("branch_not_pushed")
    ? `Branch ${folder.branch} has commits that are not pushed`
    : `Branch ${folder.branch} is on the remote`;
}

const STATUS_TEXT: Record<AgentCliStatus, string> = {
  ready: "ready",
  not_installed: "not installed",
  too_old: "too old",
  signed_out: "signed out",
  unknown: "status unknown",
};

export function agentLine(preview: TransferPreview): string {
  const name = HARNESS_LABEL[preview.harness];
  const { enabled, status } = preview.target_agent;

  if (!enabled) {
    return `${name} is off on ${preview.target_name}`;
  }

  return `${name} on ${preview.target_name}: ${status === null ? "ready" : STATUS_TEXT[status]}`;
}

export function withMachineLabels(
  preview: TransferPreview,
  sourceLabel: string,
  targetLabel: string,
): TransferPreview {
  return { ...preview, source_name: sourceLabel, target_name: targetLabel };
}

/* messages carry the server's names; show the labels */
export function refusalLines(
  preview: TransferPreview,
  sourceLabel: string,
  targetLabel: string,
): string[] {
  return preview.refusals.map((refusal) =>
    refusal.message
      .replaceAll(preview.target_name, targetLabel)
      .replaceAll(preview.source_name, sourceLabel),
  );
}
