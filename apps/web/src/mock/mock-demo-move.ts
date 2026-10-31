import { uuidV7 } from "../api/uuid-v7.ts";
import type { AttachmentRef } from "../contract/workspace/attachment-contract.ts";
import { userBlockId } from "../contract/run/block-ids.ts";
import type { MockApi } from "./mock-api.ts";
import { nowIso } from "./mock-journal.ts";
import { fillerTurns, seedConversation } from "./mock-seed.ts";
import { gitExtra } from "./workspace/mock-git-status.ts";
import { seedProject, worktreeOf } from "./workspace/mock-workspace-seed.ts";

const QUEUED = ["Also run the parser tests", "Then update the changelog"];

const SCREENSHOT: AttachmentRef = {
  attachment_id: uuidV7(),
  name: "parser-error.png",
  mime: "image/png",
  kind: "image",
  size: 84_320,
  width: 1200,
  height: 800,
  thumbnail: false,
};

function markhorProjectId(api: MockApi): string | null {
  const found = [...api.server.journal.workspace.projects.values()].find(
    (project) => project.name === "markhor",
  );

  return found?.project_id ?? null;
}

/* paused, as a failed run leaves it */
function queueMessages(api: MockApi, chatId: string): void {
  const chat = api.server.journal.conversations.get(chatId);

  if (chat === undefined) {
    return;
  }

  chat.pausedReason = "run failed";

  for (const text of QUEUED) {
    const commandId = uuidV7();

    api.server.journal.commands.set(commandId, {
      receipt: {
        command_id: commandId,
        conversation_id: chatId,
        kind: "queue_next",
        fingerprint: commandId,
        queue_position: chat.queue.length + 1,
        seq: 0,
        revision: chat.revision,
        accepted_at: nowIso(),
        settings_snapshot: { harness: chat.harness, model: chat.defaultModel, cwd: chat.cwd },
      },
      text,
      status: "queued",
      runId: null,
    });
    chat.positions.set(userBlockId(commandId), chat.blocks.length);
    chat.blocks.push({
      block_id: userBlockId(commandId),
      ordinal: (chat.blocks.at(-1)?.ordinal ?? 0) + 1,
      command_id: commandId,
      run_id: null,
      kind: "user_text",
      text,
      status: "queued",
      recovery: null,
    });
    chat.queue.push(commandId);
  }
}

function attachScreenshot(api: MockApi, chatId: string): void {
  const first = api.server.journal.conversations
    .get(chatId)
    ?.blocks.find((block) => block.kind === "user_text");

  if (first?.kind === "user_text") {
    first.attachments = [SCREENSHOT];
  }
}

/* a chat ready to move (3 files, 2 queued, 1 attachment) and one that needs a push first */
export function seedMoveDemo(vps: MockApi, mac: MockApi): void {
  seedProject(mac, { folder: "code/markhor", isGitRepo: true, remote: true, daysAgo: 2 });

  const projectId = markhorProjectId(vps);

  if (projectId === null) {
    return;
  }

  const placement = { projectId, mode: "worktree" } as const;
  const ready = seedConversation(vps, "Fix the parser", fillerTurns(3), null, placement);
  const unpushed = seedConversation(vps, "Retry the queue drain", fillerTurns(2), null, placement);

  gitExtra(vps.server.journal, ready).pushed = true;
  gitExtra(vps.server.journal, unpushed).pushed = true;
  Object.assign(worktreeOf(vps, ready), { uncommitted: 3 });
  Object.assign(worktreeOf(vps, unpushed), { unpushed: 2 });
  attachScreenshot(vps, ready);
  queueMessages(vps, ready);
}
