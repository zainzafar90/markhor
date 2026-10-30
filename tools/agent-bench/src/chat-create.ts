import { SUBAGENTS_OFF } from "./arm-spec.ts";
import { chatId } from "./bench-ids.ts";
import type { RunHandle } from "./run-handle.ts";
import { chatByRole, withChat, type ChatState } from "./run-state.ts";
import { git } from "./shell-run.ts";
import {
  journalHead,
  replyString,
  markhorCall,
  MarkhorApiError,
  type MarkhorServer,
} from "./markhor-client.ts";

export async function openProject(
  server: MarkhorServer,
  projectId: string,
  path: string,
  name: string,
) {
  await markhorCall(server, "POST", "/v1/projects/open", {
    project_id: projectId,
    path,
    name,
    default_harness: null,
  });
}

/* subagents is optional until the server knows it */
async function createWorktreeChat(server: MarkhorServer, chat: ChatState, title: string) {
  const body = {
    conversation_id: chat.conversationId,
    title,
    cwd: null,
    harness: chat.harness,
    project_id: chat.projectId,
    mode: "worktree",
  };

  try {
    const reply = await markhorCall(server, "POST", "/v1/conversations", {
      ...body,
      subagents: SUBAGENTS_OFF,
    });

    return { reply, subagentsAccepted: true };
  } catch (error) {
    if (
      !(
        error instanceof MarkhorApiError &&
        error.status === 400 &&
        error.message.includes("subagents")
      )
    ) {
      throw error;
    }

    console.warn(`agent-bench: server refused subagents=off for ${chat.role}; creating without it`);

    return {
      reply: await markhorCall(server, "POST", "/v1/conversations", body),
      subagentsAccepted: false,
    };
  }
}

export async function ensureChat(
  handle: RunHandle,
  role: string,
  harness: string,
  projectId: string,
): Promise<ChatState> {
  const { server } = handle.context;
  let chat = chatByRole(handle.state, role);

  if (chat === null) {
    const fresh: ChatState = {
      role,
      conversationId: chatId(handle.state.runId, role),
      harness: handle.context.agentOverride ?? harness,
      projectId,
      afterSeq: await journalHead(server),
      owned: true,
      cwd: null,
      worktreeId: null,
      baseCommit: null,
      subagentsAccepted: null,
      turns: [],
    };

    await handle.update((state) => withChat(state, fresh));
    chat = fresh;
  }

  if (chat.cwd !== null) {
    return chat;
  }

  const title = `bench ${handle.state.task} ${handle.state.arm} ${role}`;
  const { reply, subagentsAccepted } = await createWorktreeChat(server, chat, title);
  const cwd = replyString(reply, "cwd", "create chat");
  const worktreeId = replyString(reply, "worktree_id", "create chat");
  const baseCommit = (await git(cwd, ["rev-parse", "HEAD"])).trim();
  const created = { ...chat, cwd, worktreeId, baseCommit, subagentsAccepted };

  await handle.update((state) => withChat(state, created));

  return created;
}
