import { writeFile } from "node:fs/promises";
import { join } from "node:path";

import { createConversation, sendText } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { appSizeMiB, fieldOf, startApp, stopApp, type DesktopApp } from "./bench-desktop-app.ts";
import { cpuPercent, cpuTimes, footprintMiB, webkitPids } from "./bench-desktop-cost.ts";
import {
  allowApproval,
  startSleepProxy,
  waitForEvent,
  type SleepProxy,
} from "./bench-desktop-network.ts";
import { REPO_ROOT, runMain } from "./bench-entry.ts";
import { findArtifacts, seedHistory, startMarkhor, type MarkhorServer } from "./bench-server.ts";
import { percentile, sleep } from "./bench-stats.ts";

const APP = join(REPO_ROOT, "apps/desktop/src-tauri/target/release/bundle/macos/Markhor.app");
const BINARY = join(APP, "Contents/MacOS/markhor-desktop");
const ARGS = process.argv.slice(2);
const QUICK = ARGS.includes("--quick");
const IDLE_MS = QUICK ? 5_000 : 60_000;
const ROWS_TIMEOUT_MS = 20_000;
const MENU_TIMEOUT_MS = 10_000;

function launchCount(): number {
  const runs = QUICK ? 1 : Number(process.env["S18_LAUNCHES"] ?? 5);

  if (!Number.isInteger(runs) || runs < 1 || runs > 50) {
    throw new Error("S18_LAUNCHES must be a whole number from 1 to 50");
  }

  return runs;
}

function at(app: DesktopApp, ms: number): Promise<void> {
  return sleep(Math.max(0, app.startedAt + ms - Date.now()));
}

/* start to painted rows, with a breakdown */
async function launches(env: Record<string, string>): Promise<number[]> {
  const times: number[] = [];

  for (let run = 0; run < launchCount(); run += 1) {
    const app = startApp(BINARY, env);
    const line = await app.out.waitFor(/^first_rows_epoch_ms=/, ROWS_TIMEOUT_MS);
    const setup = fieldOf(await app.out.waitFor(/^setup_epoch_ms=/, 1_000)) - app.startedAt;
    const navigation = Math.round(fieldOf(line, 1) - app.startedAt);
    const rows = fieldOf(line) - app.startedAt;

    times.push(rows);
    console.error(
      `launch ${run}: setup ${setup} ms, navigation ${navigation} ms, rows ${Math.round(rows)} ms`,
    );
    await stopApp(app);
    await sleep(1_000);
  }

  return times;
}

async function menuBar(app: DesktopApp, server: MarkhorServer) {
  const chat = await createConversation(server, "S18 approval");
  const seen = waitForEvent(server, "run.approval_requested");
  const from = app.out.lines.length;

  await sendText(server, chat, "[fake:approval]");

  const requested = await seen;
  const shown = await app.out.waitFor(/^menu_bar=NeedsYou/, MENU_TIMEOUT_MS, from);
  const clearFrom = app.out.lines.length;
  const decidedAt = Date.now();

  await allowApproval(server, String(requested.data["approval_id"]));

  const cleared = await app.out.waitFor(/^menu_bar=Plain/, MENU_TIMEOUT_MS, clearFrom);

  return { onMs: fieldOf(shown, 1) - requested.at, offMs: fieldOf(cleared, 1) - decidedAt };
}

/* frozen sockets mimic sleep; wake must reconnect */
async function wake(
  app: DesktopApp,
  server: MarkhorServer,
  { log, proxy, chat }: { log: string[]; proxy: SleepProxy; chat: string },
) {
  await at(app, 95_000);
  proxy.sleep();
  await sendText(server, chat, "message while asleep");

  const wokeAt = fieldOf(await app.out.waitFor(/^probe_action=wake/, 15_000), 1);

  await sleep(8_000);

  const opened = log
    .filter((text) => text.includes("event stream opened"))
    .map((text) => Date.parse(/\d{4}-\d\d-\d\dT[\d:.]+Z/.exec(text)?.[0] ?? ""))
    .filter((openedAt) => openedAt >= wokeAt);

  if (opened.length === 0) {
    console.error(app.out.lines.slice(-8).join("\n"));
    console.error(
      log
        .filter((text) => text.includes("event stream"))
        .slice(-4)
        .join("\n"),
    );
  }

  return { reopenMs: opened.map((openedAt) => openedAt - wokeAt), streams: opened.length };
}

async function hiddenIdle(app: DesktopApp, before: ReadonlySet<number>) {
  await app.out.waitFor(/^first_rows_epoch_ms=/, ROWS_TIMEOUT_MS);
  await at(app, 8_000);

  const helpers = [...(await webkitPids())].filter((pid) => !before.has(pid));
  const pid = app.child.pid;

  if (pid === undefined) {
    throw new Error("the desktop app did not start");
  }

  const pids = [pid, ...helpers];
  const cpuStart = await cpuTimes(pids);

  await sleep(IDLE_MS);

  const cpuPct = cpuPercent(cpuStart, await cpuTimes(pids), IDLE_MS / 1000);
  const hidden = await footprintMiB(pids);

  return {
    footprintMiB: +hidden.mib.toFixed(1),
    processes: hidden.processes,
    cpuPct: +cpuPct.toFixed(2),
  };
}

/* S18: size, launch, hidden cost, menu bar, wake */
async function measure(dir: string): Promise<number> {
  const artifacts = findArtifacts(REPO_ROOT);
  const data = join(dir, "data");
  const [chat = ""] = await seedHistory(artifacts, data, 400, 1);
  const log: string[] = [];
  const server = await startMarkhor(artifacts, data, log);
  const proxy = await startSleepProxy(server);
  const settings = join(dir, "desktop-settings.json");
  const env = (origin: string): Record<string, string> => ({
    MARKHOR_DESKTOP_SETTINGS: settings,
    MARKHOR_DESKTOP_PROBE: "1",
    MARKHOR_DESKTOP_PAIR: `${origin}/?c=${chat}#token=${server.token}`,
  });

  try {
    await writeFile(settings, JSON.stringify({ servers: [], use_launchd_agent: false }));

    const sizeMiB = await appSizeMiB(APP);
    const launchMs = await launches(env(server.origin));
    const median = percentile(launchMs, 0.5);

    if (ARGS.includes("--launch")) {
      console.log(JSON.stringify({ sizeMiB, launchMs, median }));

      return 0;
    }

    const before = await webkitPids();
    const app = startApp(BINARY, {
      ...env(proxy.origin),
      MARKHOR_DESKTOP_PROBE_ACTIONS: "close@3000,open@90000,wake@100000",
    });
    const idle = await hiddenIdle(app, before);
    const menuBarMs = await menuBar(app, server);
    const woke = await wake(app, server, { log, proxy, chat });

    await stopApp(app);

    const report = {
      sizeMiB: +sizeMiB.toFixed(1),
      launchMs: { runs: launchMs.map(Math.round), median: Math.round(median) },
      hiddenIdle: idle,
      menuBarMs,
      wake: woke,
    };

    console.log(JSON.stringify(report, null, 2));

    return 0;
  } finally {
    proxy.close();
    await server.stop();
  }
}

runMain("bench-desktop", () => withDataDir(measure));
