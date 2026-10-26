import { call, journalHead, uuidV7 } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import type { MoveSizes } from "./bench-sizes-move.ts";
import { sampleRssEvery, sampleRssKib } from "./bench-server-rss.ts";
import { seedHistory, startZenro, type Artifacts, type ZenroServer } from "./bench-server.ts";
import { sleep, timed, waitUntil } from "./bench-stats.ts";
import { field } from "./scenario-rewind-read.ts";
import { pairPeer, readView, sendFiles } from "./scenario-move-rig.ts";

const MOVE_TIMEOUT_MS = 120_000;
const RSS_EVERY_MS = 10;
const POLL_MS = 5;

export type MoveResult = {
  turns: number;
  previewMs: number[];
  moveMs: number;
  moved: boolean;
  /* the hub relays between two peers; its RSS before and the most it reached */
  hubRssBeforeKib: number;
  hubRssMaxKib: number;
  /* a target killed mid copy: the source journal head before and after the cancel */
  headBefore: number;
  headAfter: number;
  sourceUnlocked: boolean;
};

type Machines = { hub: ZenroServer; source: ZenroServer; target: ZenroServer };

const machine = (name: string) => ({ kind: "peer", peer_id: name });

async function startMove(hub: ZenroServer, chat: string): Promise<string> {
  const transfer = uuidV7();

  await call(hub, "POST", "/v1/transfers", {
    transfer_id: transfer,
    conversation_id: chat,
    source: machine("source"),
    target: machine("target"),
  });

  return transfer;
}

async function previews(hub: ZenroServer, chat: string, sizes: MoveSizes): Promise<number[]> {
  const body = { conversation_id: chat, source: machine("source"), target: machine("target") };
  const samples: number[] = [];

  for (let sample = 0; sample < sizes.previewSamples; sample += 1) {
    samples.push(await timed(() => call(hub, "POST", "/v1/transfers/preview", body)));
  }

  return samples;
}

/* nudge: ask the machines again while the move waits on one */
async function settled(
  hub: ZenroServer,
  transfer: string,
  states: readonly string[],
  nudge = false,
) {
  await waitUntil(
    async () => {
      const view = await readView(hub, transfer);

      if (nudge && view.state === "unknown") {
        await call(hub, "POST", `/v1/transfers/${transfer}/resolve`, {});
      }

      return states.includes(view.state);
    },
    MOVE_TIMEOUT_MS,
    `the move to reach ${states.join(" or ")}`,
  );

  return readView(hub, transfer);
}

async function relayed(machines: Machines, chat: string) {
  const before = await sampleRssKib(machines.hub.pid);
  const sampler = sampleRssEvery(machines.hub.pid, RSS_EVERY_MS);
  const moveMs = await timed(async () => {
    const transfer = await startMove(machines.hub, chat);
    const done = await settled(machines.hub, transfer, ["committed", "failed"]);

    if (done.state !== "committed") {
      throw new Error(`the move ended ${done.state}: ${done.reason}`);
    }

    await call(machines.target, "GET", `/v1/conversations/${done.target}/blocks`);
  });

  return { moveMs, before, max: Math.max(before, ...sampler.stop()) };
}

/* polled tightly: the copy of the files is the window to kill the target in */
async function stagedOn(target: ZenroServer, transfer: string): Promise<void> {
  const deadline = Date.now() + MOVE_TIMEOUT_MS;

  for (;;) {
    const status = await call(target, "GET", `/v1/transfers/${transfer}/target/status`);

    if (field(status, "state") === "staged") {
      return;
    }

    if (Date.now() > deadline) {
      throw new Error("the target never held a staged copy");
    }

    await sleep(POLL_MS);
  }
}

/* the target dies once it holds a staged copy; cancel and resolve once it is back */
async function killedMidCopy(
  artifacts: Artifacts,
  dirs: { hub: string; target: string },
  machines: Machines,
  chat: string,
) {
  const headBefore = await journalHead(machines.source);
  const transfer = await startMove(machines.hub, chat);

  await stagedOn(machines.target, transfer);
  process.kill(machines.target.pid, "SIGKILL");
  await sleep(POLL_MS);

  const back = await startZenro(artifacts, dirs.target);

  try {
    await pairPeer(artifacts, dirs.hub, "target", dirs.target, back);
    await call(machines.hub, "POST", `/v1/transfers/${transfer}/cancel`, {});

    const done = await settled(machines.hub, transfer, ["failed", "committed"], true);
    const headAfter = await journalHead(machines.source);

    return { headBefore, headAfter, sourceUnlocked: done.state === "failed" };
  } finally {
    await back.stop();
  }
}

/* a hub with two peers: the chat moves between them, never held by the hub */
export async function runMove(artifacts: Artifacts, sizes: MoveSizes): Promise<MoveResult> {
  return withDataDir((hubDir) =>
    withDataDir((sourceDir) =>
      withDataDir(async (targetDir) => {
        const [chat = "", spare = ""] = await seedHistory(artifacts, sourceDir, sizes.turns * 2, 2);
        const machines = {
          hub: await startZenro(artifacts, hubDir),
          source: await startZenro(artifacts, sourceDir),
          target: await startZenro(artifacts, targetDir),
        };

        try {
          await pairPeer(artifacts, hubDir, "source", sourceDir, machines.source);
          await pairPeer(artifacts, hubDir, "target", targetDir, machines.target);
          await sendFiles(machines.source, chat, sizes);
          await sendFiles(machines.source, spare, sizes);

          const previewMs = await previews(machines.hub, chat, sizes);
          const relay = await relayed(machines, chat);
          const killed = await killedMidCopy(
            artifacts,
            { hub: hubDir, target: targetDir },
            machines,
            spare,
          );

          return {
            turns: sizes.turns,
            previewMs,
            moveMs: relay.moveMs,
            moved: true,
            hubRssBeforeKib: relay.before,
            hubRssMaxKib: relay.max,
            ...killed,
          };
        } finally {
          await Promise.all(Object.values(machines).map((each) => each.stop()));
        }
      }),
    ),
  );
}
