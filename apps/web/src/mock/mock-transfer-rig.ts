import assert from "node:assert/strict";

import type { ApiResult } from "../api/zenro-api.ts";
import type { TransferState, TransferView } from "../contract/transfer-contract.ts";
import type { Machine } from "../contract/transfer-machine-contract.ts";
import { createMockApi, type MockApi } from "./mock-api.ts";
import { fillerTurns, seedConversation } from "./mock-seed.ts";
import { gitExtra } from "./workspace/mock-git-status.ts";
import { seedProject, worktreeOf } from "./workspace/mock-workspace-seed.ts";

export const LOCAL: Machine = { kind: "local" };

export const MAC: Machine = { kind: "peer", peer_id: "mac" };

export type MoveRig = { vps: MockApi; mac: MockApi; chat: string; projectName: string };

/* two mock servers; the first is the hub and reaches the second as "mac" */
export function startRig(title = "Fix the parser", remote = true, stepMs = 1): MoveRig {
  const vps = createMockApi({ stepDelayMs: 1, harnesses: ["claude", "codex"], moveStepMs: stepMs });
  const mac = createMockApi({ stepDelayMs: 1, harnesses: ["claude"], moveStepMs: 1 });

  vps.hub.peers.set("mac", mac.server.journal);

  const project = seedProject(vps, {
    folder: "projects/zenro",
    isGitRepo: true,
    remote: true,
    daysAgo: 1,
  });

  if (remote) {
    seedProject(mac, { folder: "code/zenro", isGitRepo: true, remote: true, daysAgo: 1 });
  }

  const chat = seedConversation(vps, title, fillerTurns(2), null, {
    projectId: project,
    mode: "worktree",
  });

  gitExtra(vps.server.journal, chat).pushed = true;
  Object.assign(worktreeOf(vps, chat), { uncommitted: 3 });

  return { vps, mac, chat, projectName: "zenro" };
}

export function okValue<T>(result: ApiResult<T>): T {
  assert.ok(result.kind === "ok", JSON.stringify(result));

  return result.value;
}

export function rejectionOf(result: ApiResult<unknown>): string {
  assert.ok(result.kind === "rejected", JSON.stringify(result));

  return result.error.error;
}

export async function start(rig: MoveRig, transferId: string): Promise<TransferView> {
  return okValue(
    await rig.vps.startMove({
      transfer_id: transferId,
      conversation_id: rig.chat,
      source: LOCAL,
      target: MAC,
    }),
  );
}

export async function waitForState(
  api: MockApi,
  transferId: string,
  states: readonly TransferState[],
): Promise<TransferView> {
  const deadline = Date.now() + 3_000;

  for (;;) {
    const view = okValue(await api.getMove(transferId));

    if (states.includes(view.state)) {
      return view;
    }

    assert.ok(Date.now() < deadline, `stuck in ${view.state}, wanted ${states.join(" or ")}`);
    await new Promise((resolve) => setTimeout(resolve, 2));
  }
}
