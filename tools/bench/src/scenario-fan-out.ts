import { join } from "node:path";

import { call } from "./bench-api.ts";
import { openChat } from "./bench-project-api.ts";
import { pngFile, uploadFile } from "./bench-attachment-api.ts";
import type { Artifacts } from "./bench-server.ts";
import { repeat, sleep, timed } from "./bench-stats.ts";
import {
  groupBody,
  storedBytes,
  withFanOutWorld,
  type GroupSpec,
} from "./scenario-fan-out-world.ts";

const GROUP_RUNS = 10;
const WORKTREE_RUNS = 5;
const IMAGE_BYTES = 1024 * 1024;
const TARGETS = 4;
/* earlier sends' fake agents must end first */
const SETTLE_MS = 2_000;

export type FanOutResult = {
  queuedMs: number[];
  listedMs: number[];
  worktreeMs: number[];
  imageBytes: number;
  sentBytes: number;
  storedBytes: number;
  chatsAdded: number;
};

function listedCount(reply: unknown): number {
  if (typeof reply === "object" && reply !== null && "conversations" in reply) {
    return Array.isArray(reply.conversations) ? reply.conversations.length : 0;
  }

  throw new Error(`conversation list has no list: ${JSON.stringify(reply)}`);
}

export function runFanOut(artifacts: Artifacts): Promise<FanOutResult> {
  return withFanOutWorld(artifacts, async ({ server, project, dataDir }) => {
    const send = (spec: GroupSpec) =>
      call(server, "POST", "/v1/chat-groups", groupBody(project, spec));
    const folder: GroupSpec = { placement: "in_folder", count: TARGETS };
    const queuedMs = await repeat(GROUP_RUNS, async () => {
      await sleep(SETTLE_MS);

      return timed(() => send(folder));
    });
    const listedMs = await repeat(GROUP_RUNS, async () => {
      await sleep(SETTLE_MS);

      return timed(async () => {
        await send(folder);
        await call(server, "GET", "/v1/chat-groups");
      });
    });
    const before = listedCount(await call(server, "GET", "/v1/conversations"));

    await send(folder);

    const chatsAdded = listedCount(await call(server, "GET", "/v1/conversations")) - before;
    const worktreeMs = await repeat(WORKTREE_RUNS, () =>
      timed(() => send({ placement: "worktree", count: TARGETS })),
    );
    const origin = await openChat(server, project);
    const image = await uploadFile(server, origin, pngFile("shot.png", IMAGE_BYTES));
    const shared = groupBody(project, { ...folder, origin, attachments: [image] });

    await call(server, "POST", "/v1/chat-groups", shared);

    return {
      queuedMs,
      listedMs,
      worktreeMs,
      imageBytes: IMAGE_BYTES,
      sentBytes: IMAGE_BYTES + JSON.stringify(shared).length,
      storedBytes: await storedBytes(join(dataDir, "attachments")),
      chatsAdded,
    };
  });
}
