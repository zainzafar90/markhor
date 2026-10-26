import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { call } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { withServer, type Artifacts, type ZenroServer } from "./bench-server.ts";
import type { AccountsSizes } from "./bench-sizes-accounts.ts";
import { repeat, sleep, timed } from "./bench-stats.ts";
import { writeFakeClis } from "./scenario-agents-fakes.ts";

export type AccountsResult = {
  accounts: number;
  coldMs: number[];
  cachedMs: number[];
  cachedCalls: number;
  idle: { seconds: number; calls: number };
  callsPerRefresh: number;
};

/* two Claude, two Codex, two pi: each answers through its fake CLI */
const AGENTS = ["claude", "codex", "pi"] as const;

function field(value: unknown, key: string): unknown {
  if (typeof value !== "object" || value === null) {
    return undefined;
  }

  return Object.getOwnPropertyDescriptor(value, key)?.value;
}

async function addAccounts(server: ZenroServer, count: number): Promise<void> {
  for (let index = 0; index < count; index += 1) {
    const harness = AGENTS[index % AGENTS.length];

    await call(server, "POST", "/v1/accounts", { harness, label: `Bench ${index + 1}` });
  }
}

async function openList(server: ZenroServer, refresh: boolean, expected: number): Promise<void> {
  const reply = await call(server, "GET", `/v1/accounts?refresh=${refresh}`);
  const accounts = field(reply, "accounts");

  if (!Array.isArray(accounts) || accounts.length !== expected) {
    throw new Error(`the account list has ${JSON.stringify(accounts)?.slice(0, 200)}`);
  }
}

async function logged(log: string): Promise<number> {
  const text = await readFile(log, "utf8");

  return text === "" ? 0 : text.trimEnd().split("\n").length;
}

export function runAccounts(artifacts: Artifacts, sizes: AccountsSizes): Promise<AccountsResult> {
  return withDataDir(async (root) => {
    const log = join(root, "calls.log");
    const bin = join(root, "fake-bin");
    const data = join(root, "data");

    await mkdir(data);
    await writeFile(log, "");
    await writeFakeClis(bin, log, 1);

    return withServer(
      artifacts,
      async (server) => {
        await addAccounts(server, sizes.accounts);

        const beforeCold = await logged(log);
        const coldMs = await repeat(sizes.coldOpens, () =>
          timed(() => openList(server, true, sizes.accounts)),
        );
        const callsPerRefresh = ((await logged(log)) - beforeCold) / sizes.coldOpens;
        const beforeCached = await logged(log);
        const cachedMs = await repeat(sizes.cachedReads, () =>
          timed(() => openList(server, false, sizes.accounts)),
        );
        const cachedCalls = (await logged(log)) - beforeCached;
        const beforeIdle = await logged(log);

        await sleep(sizes.idleSeconds * 1_000);

        return {
          accounts: sizes.accounts,
          coldMs,
          cachedMs,
          cachedCalls,
          idle: { seconds: sizes.idleSeconds, calls: (await logged(log)) - beforeIdle },
          callsPerRefresh,
        };
      },
      data,
      { PATH: `${bin}:/usr/bin:/bin` },
    );
  });
}
