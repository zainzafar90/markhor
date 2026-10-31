import type { DiffFile } from "../../contract/git/git-contract.ts";
import type { Harness } from "../../contract/agent/harness-contract.ts";
import { uuidV7 } from "../../api/uuid-v7.ts";
import type { MockApi } from "../mock-api.ts";
import type { MockConversation } from "../mock-journal.ts";
import { insertMockProject } from "./mock-projects.ts";
import type { MockTurnDiff } from "./mock-turn-diff.ts";
import { addMockDir, type MockWorktree } from "./mock-workspace-state.ts";

const DAY_MS = 24 * 60 * 60 * 1000;

export type SeedProject = {
  folder: string;
  isGitRepo: boolean;
  remote: boolean;
  harness?: Harness;
  daysAgo: number;
};

export function daysAgoIso(days: number): string {
  return new Date(Date.now() - days * DAY_MS).toISOString();
}

/* writes a project straight into the mock */
export function seedProject(api: MockApi, seed: SeedProject): string {
  const { workspace } = api.server.journal;
  const projectId = uuidV7();
  const name = seed.folder.split("/").at(-1) ?? seed.folder;

  addMockDir(workspace, seed.folder, seed.isGitRepo);

  const result = insertMockProject(api.server.journal, {
    project_id: projectId,
    name,
    path: `${workspace.home}/${seed.folder}`,
    default_harness: seed.harness ?? null,
    isGitRepo: seed.isGitRepo,
    remoteUrl: seed.remote ? `https://github.com/zain/${name}` : null,
  });
  const project = workspace.projects.get(projectId);

  if (result.kind !== "ok" || !project) {
    throw new Error(`mock seed: project ${seed.folder} was not created`);
  }

  project.last_active_at = daysAgoIso(seed.daysAgo);
  project.created_at = daysAgoIso(seed.daysAgo + 30);
  return projectId;
}

export function seedDirs(api: MockApi, folders: readonly string[], gitFolders: readonly string[]) {
  const { workspace } = api.server.journal;

  folders.forEach((folder) => addMockDir(workspace, folder, false));
  gitFolders.forEach((folder) => addMockDir(workspace, folder, true));
}

export function worktreeOf(api: MockApi, conversationId: string): MockWorktree {
  const worktree = [...api.server.journal.workspace.worktrees.values()].find(
    (each) => each.conversation_id === conversationId,
  );

  if (!worktree) {
    throw new Error("mock seed: chat has no worktree");
  }

  return worktree;
}

export function seedDiff(api: MockApi, conversationId: string, files: DiffFile[]): void {
  api.server.journal.workspace.diffs.set(conversationId, files);
}

/* one entry per seeded turn, in order */
export function seedTurnDiffs(api: MockApi, conversationId: string, turns: MockTurnDiff[]): void {
  api.server.journal.workspace.turnDiffs.set(conversationId, turns);
}

export function textFile(path: string, lines: { add: string[]; remove: string[] }): DiffFile {
  const header = `@@ -1,${lines.remove.length + 2} +1,${lines.add.length + 2} @@`;
  const body = [
    header,
    " import { Section } from './section';",
    ...lines.remove.map((line) => `-${line}`),
    ...lines.add.map((line) => `+${line}`),
    " export default Hero;",
  ];

  return {
    path,
    old_path: null,
    status: lines.remove.length === 0 ? "added" : "modified",
    additions: lines.add.length,
    deletions: lines.remove.length,
    patch: { kind: "text", text: `${body.join("\n")}\n` },
  };
}

/* backdates a seed so the sidebar shows ages */
export function backdateChat(api: MockApi, conversationId: string, days: number): MockConversation {
  const conversation = api.server.journal.conversations.get(conversationId);

  if (!conversation) {
    throw new Error("mock seed: conversation to backdate is missing");
  }

  conversation.lastActivityAt = daysAgoIso(days);
  return conversation;
}
