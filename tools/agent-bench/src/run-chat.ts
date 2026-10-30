import { existsSync } from "node:fs";
import { join } from "node:path";

import { commandId } from "./bench-ids.ts";
import { driveTurn } from "./chat-turn.ts";
import type { RunHandle } from "./run-handle.ts";
import { chatByRole, withChat, type ChatState, type TurnState } from "./run-state.ts";
import { saveEvents, writeAtomic } from "./run-store.ts";
import { git } from "./shell-run.ts";
import { runSetup } from "./task-grade.ts";
import { diffAgainst, patchFileCount } from "./task-repo.ts";
import { markhorCall, type MarkhorServer } from "./markhor-client.ts";

function turnFor(handle: RunHandle, role: string, index: number, text: string): TurnState {
  return {
    commandId: commandId(handle.state.runId, role, index, "send"),
    text,
    sentAtMs: Date.now(),
    runId: null,
    interruptId: null,
    end: null,
    capped: false,
  };
}

/* idempotent: a finished turn replays its events */
export async function runTurn(
  handle: RunHandle,
  role: string,
  index: number,
  text: string,
  setup: boolean,
): Promise<{ text: string; turn: TurnState }> {
  const known = chatByRole(handle.state, role);

  if (known === null || known.cwd === null) {
    throw new Error(`chat ${role} is not created`);
  }

  if (setup && known.turns.length === 0) {
    await runSetup(
      handle.context.roots,
      handle.task,
      known.cwd,
      "agent",
      join(handle.dir, `setup-${role}.log`),
    );
  }

  if (known.turns[index] === undefined) {
    const turns = [...known.turns, turnFor(handle, role, index, text)];

    await handle.update((state) => withChat(state, { ...known, turns }));
  }

  const save = async (turn: TurnState) => {
    await handle.update((state) => {
      const chat = chatByRole(state, role);

      if (chat === null) {
        return state;
      }

      return withChat(state, {
        ...chat,
        turns: chat.turns.map((old, at) => (at === index ? turn : old)),
      });
    });
  };
  const chat = chatByRole(handle.state, role);

  if (chat === null) {
    throw new Error(`chat ${role} vanished from the run state`);
  }

  if (index > 0 && chat.turns[index - 1]?.end !== "completed") {
    /* a failed or interrupted run pauses the queue */
    await markhorCall(
      handle.context.server,
      "POST",
      `/v1/conversations/${chat.conversationId}/queue/resume`,
      {},
    );
  }

  const capMs = handle.context.plan.capMinutes * 60_000;
  const result = await driveTurn(
    { server: handle.context.server, runId: handle.state.runId, capMs, save },
    chat,
    index,
  );

  await saveEvents(handle.dir, role, result.events);

  return { text: result.text, turn: result.turn };
}

export async function savePatch(handle: RunHandle, role: string): Promise<string> {
  const chat = chatByRole(handle.state, role);

  if (chat === null || chat.cwd === null || chat.baseCommit === null) {
    throw new Error(`chat ${role} has no worktree to diff`);
  }

  const patch = await diffAgainst(chat.cwd, chat.baseCommit, join(handle.dir, "scratch"));

  await writeAtomic(join(handle.dir, "final.patch"), patch);
  await handle.update((state) => ({ ...state, patchFiles: patchFileCount(patch) }));

  return patch;
}

/* resets to base so removal sees nothing unsaved */
export async function cleanupChat(server: MarkhorServer, chat: ChatState): Promise<boolean> {
  if (!chat.owned || chat.worktreeId === null) {
    return true;
  }

  if (chat.cwd !== null && chat.baseCommit !== null && existsSync(chat.cwd)) {
    await git(chat.cwd, ["reset", "--hard", "--quiet", chat.baseCommit]);
    await git(chat.cwd, ["clean", "-ffdxq"]);
  }

  const reply = await markhorCall(
    server,
    "POST",
    `/v1/conversations/${chat.conversationId}/archive`,
    {
      remove_worktree: true,
    },
  );
  const worktree = reply["worktree"];
  const outcome =
    typeof worktree === "object" && worktree !== null && "outcome" in worktree
      ? worktree.outcome
      : null;

  if (outcome !== "removed" && outcome !== null) {
    console.warn(
      `agent-bench: worktree of ${chat.conversationId} kept: ${JSON.stringify(worktree)}`,
    );
    return false;
  }

  return true;
}
