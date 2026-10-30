import { uuidV7 } from "../api/uuid-v7.ts";
import type { MockApi } from "./mock-api.ts";
import type { VpsProjects } from "./mock-demo-workspace.ts";
import { seedConversation, type SeedPlacement } from "./mock-seed.ts";
import { backdateChat, daysAgoIso, worktreeOf } from "./workspace/mock-workspace-seed.ts";

const MB = 1024 * 1024;

const SIZES_MB: Record<string, number> = {
  "Encrypted backups to R2": 1420,
  "Spike: SSE over HTTP/3": 880,
  "Rename queue events": 310,
  "Landing page hero": 540,
  "Connections, part 2": 960,
};

function sizeKnown(api: MockApi): void {
  const { worktrees } = api.server.journal.workspace;

  for (const worktree of worktrees.values()) {
    const title = api.server.journal.conversations.get(worktree.conversation_id)?.title ?? "";
    const megabytes = SIZES_MB[title];

    if (megabytes !== undefined) {
      worktree.sizeBytes = megabytes * MB;
    }
  }
}

/* a clean, archived worktree the new-chat sheet can continue in */
function seedReusable(api: MockApi, place: SeedPlacement): void {
  const chat = seedConversation(api, "Login rate limiting", [], null, place);
  const worktree = worktreeOf(api, chat);

  backdateChat(api, chat, 6).archivedAt = daysAgoIso(6);
  Object.assign(worktree, {
    state: "abandoned",
    branch: "markhor/login-rate-limit",
    created_at: daysAgoIso(7),
    sizeBytes: 640 * MB,
  });
}

/* clean and untouched for a month: the idle rule's catch */
function seedStale(api: MockApi, place: SeedPlacement): void {
  const chat = seedConversation(api, "Old refactor of the parser", [], null, place);

  backdateChat(api, chat, 34).archivedAt = daysAgoIso(33);
  Object.assign(worktreeOf(api, chat), {
    state: "abandoned",
    branch: "markhor/parser-refactor",
    created_at: daysAgoIso(36),
    sizeBytes: 2300 * MB,
  });
}

function seedSetupRunning(api: MockApi, chatTitle: string): void {
  const { journal } = api.server;
  const chat = [...journal.conversations.values()].find((each) => each.title === chatTitle);

  if (!chat) {
    return;
  }

  journal.workspace.setups.set(chat.id, {
    environment_id: journal.environmentId,
    conversation_id: chat.id,
    steps: [
      { stage: "copy_files", status: "succeeded", detail: "2 files copied" },
      { stage: "script", status: "running", detail: "pnpm install" },
    ],
    run_id: uuidV7(),
  });
}

export function seedWorktreeDemo(api: MockApi, projects: VpsProjects): void {
  const place: SeedPlacement = { projectId: projects.markhor, mode: "worktree" };
  const { worktreeSettings } = api.server.journal.workspace;

  seedReusable(api, place);
  seedStale(api, place);
  sizeKnown(api);
  seedSetupRunning(api, "Landing page hero");
  Object.assign(worktreeSettings, {
    idle_days: 21,
    previous_roots: ["/home/zain/old-worktrees"],
  });
}
