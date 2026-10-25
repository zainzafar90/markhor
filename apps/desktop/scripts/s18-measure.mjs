/* S18 gate: size, launch, hidden cost, wake */
import { execFile } from "node:child_process";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

import { decide, newChat, send, startSleepProxy, watchEvent } from "./s18-network.mjs";
import * as proc from "./s18-process.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const appPath = join(root, "apps/desktop/src-tauri/target/release/bundle/macos/Zenro.app");
const binary = join(appPath, "Contents/MacOS/zenro-desktop");
const QUICK = process.argv.includes("--quick");
const LAUNCHES = QUICK ? 1 : Number(process.env.S18_LAUNCHES ?? 5);
const IDLE_MS = QUICK ? 5_000 : 60_000;
const at = (app, ms) => proc.sleep(Math.max(0, app.startedAt + ms - Date.now()));
const value = (line) => Number(/=([\d.]+)/.exec(line)?.[1]);

async function seed(dataDir) {
  const seedBin = join(root, "target/release/examples/seed-history");
  const args = ["--data-dir", dataDir, "--messages", "400", "--conversations", "1"];
  const { stdout } = await promisify(execFile)(seedBin, args);

  return stdout.trim().split(": ").at(-1);
}

/* start to painted rows, with a breakdown */
async function launches(env) {
  const times = [];

  for (let run = 0; run < LAUNCHES; run += 1) {
    const app = proc.startApp(binary, env);
    const line = await app.out.waitFor(/^first_rows_epoch_ms=/, 20_000);
    const setup = await app.out.waitFor(/^setup_epoch_ms=/, 1_000);
    const navigation = value(line.split(" ")[1]);

    times.push(value(line) - app.startedAt);
    console.error(
      `launch ${run}: setup ${value(setup) - app.startedAt} ms, navigation ${Math.round(navigation - app.startedAt)} ms, rows ${Math.round(value(line) - app.startedAt)} ms`,
    );
    await proc.stopApp(app);
    await proc.sleep(1_000);
  }

  return times;
}

async function menuBar(app, server) {
  const chat = await newChat(server, "S18 approval");
  const seen = watchEvent(server, "run.approval_requested");
  const from = app.out.lines.length;

  await send(server, chat, "[fake:approval]");

  const requested = await seen;
  const shown = await app.out.waitFor(/^menu_bar=NeedsYou/, 10_000, from);
  const clearFrom = app.out.lines.length;
  const decidedAt = Date.now();

  await decide(server, requested.event.data.approval_id);

  const cleared = await app.out.waitFor(/^menu_bar=Plain/, 10_000, clearFrom);

  return { onMs: value(shown.split(" ")[1]) - requested.at, offMs: value(cleared.split(" ")[1]) - decidedAt };
}

/* frozen sockets mimic sleep; wake must reconnect */
async function wake(app, server, proxy, chat) {
  await at(app, 95_000);
  proxy.sleep();
  await send(server, chat, "message while asleep");

  const line = await app.out.waitFor(/^probe_action=wake/, 15_000);
  const wokeAt = value(line.split(" ")[1]);

  await proc.sleep(8_000);

  const opened = server.log.lines
    .filter((text) => text.includes("event stream opened"))
    .map((text) => ({ at: Date.parse(/\d{4}-\d\d-\d\dT[\d:.]+Z/.exec(text)?.[0] ?? ""), text }))
    .filter((item) => item.at >= wokeAt);

  if (opened.length === 0) {
    console.error(app.out.lines.slice(-8).join("\n"));
    console.error(server.log.lines.filter((text) => text.includes("event stream")).slice(-4).join("\n"));
  }

  return { reopenMs: opened.map((item) => item.at - wokeAt), streams: opened.length };
}

async function main() {
  const work = await mkdtemp(join(tmpdir(), "zenro-s18-"));
  const chat = await seed(join(work, "data"));
  const server = await proc.startServer(join(root, "target/release/zenro"), join(root, "apps/web/dist"), join(work, "data"));
  const settings = join(work, "desktop-settings.json");
  const proxy = await startSleepProxy(Number(new URL(server.origin).port));

  try {
    await writeFile(settings, JSON.stringify({ servers: [], use_launchd_agent: false }));

    const env = (origin) => ({
      ZENRO_DESKTOP_SETTINGS: settings,
      ZENRO_DESKTOP_PROBE: "1",
      ZENRO_DESKTOP_PAIR: `${origin}/?c=${chat}#token=${server.token}`,
    });
    const sizeMiB = await proc.appSizeMiB(appPath);
    const launchMs = await launches(env(server.origin));

    if (process.argv.includes("--launch")) {
      console.log(JSON.stringify({ sizeMiB, launchMs, median: proc.median(launchMs) }));
      return;
    }

    const before = await proc.webkitPids();
    const app = proc.startApp(binary, {
      ...env(proxy.origin),
      ZENRO_DESKTOP_PROBE_ACTIONS: "close@3000,open@90000,wake@100000",
    });

    await app.out.waitFor(/^first_rows_epoch_ms=/, 20_000);
    await at(app, 8_000);

    const helpers = [...(await proc.webkitPids())].filter((pid) => !before.has(pid));
    const pids = [app.child.pid, ...helpers];
    const cpuStart = await proc.cpuTimes(pids);

    await proc.sleep(IDLE_MS);

    const cpuPct = proc.cpuPercent(cpuStart, await proc.cpuTimes(pids), IDLE_MS / 1000);
    const hidden = await proc.footprintMiB(pids);
    const menu = await menuBar(app, server);
    const woke = await wake(app, server, proxy, chat);

    await proc.stopApp(app);

    const report = {
      sizeMiB: +sizeMiB.toFixed(1),
      launchMs: { runs: launchMs.map(Math.round), median: Math.round(proc.median(launchMs)) },
      hiddenIdle: { footprintMiB: +hidden.mib.toFixed(1), processes: hidden.processes, cpuPct: +cpuPct.toFixed(2) },
      menuBarMs: menu,
      wake: woke,
    };

    console.log(JSON.stringify(report, null, 2));
  } finally {
    proxy.close();
    server.child.kill("SIGTERM");
    await proc.sleep(1_000);
    await rm(work, { recursive: true, force: true });
  }
}

await main();
