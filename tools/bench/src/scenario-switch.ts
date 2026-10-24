import type { BenchClient } from "./bench-browser.ts";
import { growthPercent } from "./bench-stats.ts";
import { openChatInPage } from "./page-actions.ts";

const DROP_TIMEOUT_MS = 10_000;

export type SwitchResult = {
  cyclesPlanned: number;
  cyclesDone: number;
  warmupCycles: number;
  switchMs: number[];
  reconnectMs: number[];
  heapAfterWarmup: number;
  heapAtEnd: number;
  growthPercent: number;
};

async function reconnect(client: BenchClient): Promise<number> {
  const started = Date.now();

  await client.goOffline();
  await client.page
    .locator('[data-connection]:not([data-connection="connected"])')
    .waitFor({ timeout: DROP_TIMEOUT_MS });
  await client.goOnline();
  await client.waitConnected();

  return Date.now() - started;
}

/* S4: switch chat, drop and restore the stream, repeat */
export async function runSwitchCycles(
  client: BenchClient,
  ids: readonly string[],
  cycles: number,
  deadline: number,
): Promise<SwitchResult> {
  const warmupCycles = Math.max(1, Math.round(cycles / 10));
  const switchMs: number[] = [];
  const reconnectMs: number[] = [];
  let heapAfterWarmup = Number.NaN;
  let cyclesDone = 0;

  for (let cycle = 0; cycle < cycles && Date.now() < deadline; cycle += 1) {
    const conversationId = ids[(cycle + 1) % ids.length] ?? "";

    switchMs.push(await client.page.evaluate(openChatInPage, { conversationId, click: true }));
    reconnectMs.push(await reconnect(client));
    cyclesDone += 1;

    if (cyclesDone === warmupCycles) {
      heapAfterWarmup = await client.heapUsedBytes();
    }
  }

  const heapAtEnd = await client.heapUsedBytes();

  return {
    cyclesPlanned: cycles,
    cyclesDone,
    warmupCycles,
    switchMs,
    reconnectMs,
    heapAfterWarmup,
    heapAtEnd,
    growthPercent: growthPercent(heapAfterWarmup, heapAtEnd),
  };
}
