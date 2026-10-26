import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { call } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { withServer, type Artifacts, type ZenroServer } from "./bench-server.ts";
import type { AgentsSizes } from "./bench-sizes-agents.ts";
import { repeat, sleep, timed } from "./bench-stats.ts";
import { writeFakeClis } from "./scenario-agents-fakes.ts";

/* the page's own poll while an update runs; apps/web agents-queries UPDATE_POLL_MS */
const PAGE_POLL_MS = 300;
const TICK = /^tick (\d+) (\d+)$/;

export type AgentsResult = {
  coldMs: number[];
  cachedMs: number[];
  cachedCalls: number;
  idle: { seconds: number; calls: number };
  updateLagMs: number[];
  updateOutcome: string;
  callsPerRound: number;
};

function field(value: unknown, key: string): unknown {
  if (typeof value !== "object" || value === null) {
    return undefined;
  }

  return Object.getOwnPropertyDescriptor(value, key)?.value;
}

/* a forced open, which must read all four fake CLIs as ready */
async function openPage(server: ZenroServer, refresh: boolean): Promise<void> {
  const reply = await call(server, "GET", `/v1/agents?refresh=${refresh}`);
  const agents = field(reply, "agents");
  const statuses = Array.isArray(agents) ? agents.map((agent) => field(agent, "status")) : [];

  if (statuses.length !== 4 || statuses.some((status) => status !== "ready")) {
    throw new Error(`the fake CLIs did not read as ready: ${JSON.stringify(statuses)}`);
  }
}

async function logged(log: string): Promise<number> {
  const text = await readFile(log, "utf8");

  return text === "" ? 0 : text.trimEnd().split("\n").length;
}

/* each tick's age when a poll at the page's rate first showed it */
async function updateLags(server: ZenroServer, ticks: number): Promise<[number[], string]> {
  const started = await call(server, "POST", "/v1/agents/claude/update", {});

  if (field(field(started, "update"), "outcome") !== "running") {
    throw new Error(`the update did not start: ${JSON.stringify(started)}`);
  }

  const seen = new Map<number, number>();
  let outcome = "running";

  while (outcome === "running") {
    await sleep(PAGE_POLL_MS);

    const update = await call(server, "GET", "/v1/agents/claude/update");
    const at = Date.now();
    const output = field(update, "output");

    for (const line of typeof output === "string" ? output.split("\n") : []) {
      const found = TICK.exec(line);

      if (found?.[1] !== undefined && found[2] !== undefined && !seen.has(Number(found[1]))) {
        seen.set(Number(found[1]), at - Number(found[2]));
      }
    }

    outcome = String(field(update, "outcome"));
  }

  if (seen.size !== ticks) {
    throw new Error(`saw ${seen.size} of ${ticks} output lines`);
  }

  return [[...seen.values()], outcome];
}

export function runAgents(artifacts: Artifacts, sizes: AgentsSizes): Promise<AgentsResult> {
  return withDataDir(async (root) => {
    const log = join(root, "calls.log");
    const bin = join(root, "fake-bin");
    const data = join(root, "data");

    await mkdir(data);
    await writeFile(log, "");
    await writeFakeClis(bin, log, sizes.updateTicks);

    return withServer(
      artifacts,
      async (server) => {
        /* the first run of a new binary is slow on macOS; not the page */
        await openPage(server, true);

        const beforeCold = await logged(log);
        const coldMs = await repeat(sizes.coldOpens, () => timed(() => openPage(server, true)));
        const callsPerRound = ((await logged(log)) - beforeCold) / sizes.coldOpens;
        const beforeCached = await logged(log);
        const cachedMs = await repeat(sizes.cachedReads, () =>
          timed(() => openPage(server, false)),
        );
        const cachedCalls = (await logged(log)) - beforeCached;
        const beforeIdle = await logged(log);

        await sleep(sizes.idleSeconds * 1_000);

        const idleCalls = (await logged(log)) - beforeIdle;
        const [updateLagMs, updateOutcome] = await updateLags(server, sizes.updateTicks);

        return {
          coldMs,
          cachedMs,
          cachedCalls,
          idle: { seconds: sizes.idleSeconds, calls: idleCalls },
          updateLagMs,
          updateOutcome,
          callsPerRound,
        };
      },
      data,
      { PATH: `${bin}:/usr/bin:/bin` },
    );
  });
}
