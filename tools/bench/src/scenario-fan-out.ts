import { join } from "node:path";

import { call } from "./bench-api.ts";
import { pngFile, uploadFile } from "./bench-attachment-api.ts";
import type { Artifacts } from "./bench-server.ts";
import { repeat, timed } from "./bench-stats.ts";
import {
  groupBody,
  openChat,
  storedBytes,
  withFanOutWorld,
  type GroupSpec,
} from "./scenario-fan-out-world.ts";

const GROUP_RUNS = 10;
const WORKTREE_RUNS = 3;
const IMAGE_BYTES = 1024 * 1024;
const TARGETS = 4;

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
    const queuedMs = await repeat(GROUP_RUNS, () => timed(() => send(folder)));
    const added: number[] = [];
    const listedMs = await repeat(GROUP_RUNS, async () => {
      const before = listedCount(await call(server, "GET", "/v1/conversations"));
      let after = before;
      const elapsed = await timed(async () => {
        await send(folder);
        after = listedCount(await call(server, "GET", "/v1/conversations"));
      });

      added.push(after - before);

      return elapsed;
    });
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
      chatsAdded: Math.min(...added),
    };
  });
}
