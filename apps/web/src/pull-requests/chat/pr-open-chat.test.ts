import assert from "node:assert/strict";
import { test } from "node:test";

import { createMockApi } from "../../mock/mock-api.ts";
import { seedProject } from "../../mock/workspace/mock-workspace-seed.ts";
import { OPEN_CHAT_NOTE, openPrChat } from "./pr-open-chat.ts";

const CHAT = "01920000-0000-7000-8000-00000000c001";
const NUMBER = 12;
const NO_WAIT = (): Promise<void> => Promise.resolve();

function rig(): { api: ReturnType<typeof createMockApi>; project: string } {
  const api = createMockApi({ stepDelayMs: 0 });
  const project = seedProject(api, { folder: "site", isGitRepo: true, remote: true, daysAgo: 1 });

  return { api, project };
}

async function headOf(api: ReturnType<typeof createMockApi>, project: string): Promise<string> {
  const detail = await api.getPrDetail(project, NUMBER, false);

  assert.ok(detail.kind === "ok");

  return detail.value.header.head_sha;
}

test("a pull request opens a worktree chat in its project", async () => {
  const { api, project } = rig();
  const head = await headOf(api, project);
  const outcome = await openPrChat(
    api,
    { projectId: project, number: NUMBER, head, conversationId: CHAT },
    { envLabel: "the Mac" },
    NO_WAIT,
  );

  assert.ok(outcome.kind === "opened");
  assert.equal(outcome.reply.conversation_id, CHAT);
  assert.equal(outcome.reply.project_id, project);
  assert.match(outcome.reply.title, /^PR #12 /);
});

test("a head that moved fails with the reason and opens nothing", async () => {
  const { api, project } = rig();
  const outcome = await openPrChat(
    api,
    { projectId: project, number: NUMBER, head: "f".repeat(40), conversationId: CHAT },
    { envLabel: "the Mac" },
    NO_WAIT,
  );

  assert.ok(outcome.kind === "failed");
  assert.match(outcome.message, /new commits/);
});

test("the note says a new checkout runs setup and a reused one does not", () => {
  assert.match(OPEN_CHAT_NOTE, /runs the project's setup/);
  assert.match(OPEN_CHAT_NOTE, /reused checkout/);
  assert.doesNotMatch(OPEN_CHAT_NOTE, /set up/);
});
