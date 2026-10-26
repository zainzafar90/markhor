import { execFile, spawn } from "node:child_process";
import { connect, type Socket } from "node:net";
import { promisify } from "node:util";

import { call } from "./bench-api.ts";
import { sampleRssKib } from "./bench-server-rss.ts";
import { sleep, timed } from "./bench-stats.ts";
import { serverCpuMs } from "./bench-terminal-cpu.ts";
import type { PreviewSizes } from "./bench-sizes-preview.ts";
import { closeSlot, chatPath, openSlot, signIn, type Slot } from "./scenario-preview-api.ts";
import type { PreviewWorld } from "./scenario-preview-setup.ts";

const run = promisify(execFile);
const EXTRA_PROCESSES = 200;
/* past the server's one-second scan cache */
const SCAN_COOLDOWN_MS = 1_100;
const SLOTS = 10;

export type PreviewHost = {
  scan: { wallMs: number[]; cpuMsEach: number; toolCpuMsEach: number; processes: number };
  idle: { seconds: number; cpuMs: number; sockets: number; children: number };
  memory: { growthKib: number; connections: number };
};

/* sleepers that stand in for a busy machine's process table */
function startSleepers(count: number): () => void {
  const children = Array.from({ length: count }, () =>
    spawn("sleep", ["600"], { stdio: "ignore" }),
  );

  return () => {
    for (const child of children) {
      child.kill("SIGKILL");
    }
  };
}

const TOOL_RUNS = 20;
const REPEAT = 'i=0; while [ "$i" -lt 20 ]; do "$@" >/dev/null 2>&1; i=$((i+1)); done';

/* `time -p` counts in 10 ms steps, so a command is timed over many runs and averaged */
async function toolCpuMs(command: string, args: string[]): Promise<number> {
  const { stderr } = await run("/usr/bin/time", [
    "-p",
    "/bin/sh",
    "-c",
    REPEAT,
    "sh",
    command,
    ...args,
  ]);
  const seconds = (label: string): number => {
    const found = new RegExp(`^${label} ([0-9.]+)$`, "m").exec(stderr);

    return found?.[1] === undefined ? 0 : Number(found[1]) * 1_000;
  };

  return (seconds("user") + seconds("sys")) / TOOL_RUNS;
}

/* the netstat and two ps calls the macOS scan runs; Linux reads /proc inside the server */
async function scanToolCpuMs(world: PreviewWorld): Promise<number> {
  if (process.platform !== "darwin") {
    return 0;
  }

  const listening = `${world.server.pid},${world.dev.pid}`;
  const netstat = await toolCpuMs("/usr/sbin/netstat", ["-anv", "-p", "tcp"]);
  const tree = await toolCpuMs("/bin/ps", ["-axo", "pid=,ppid=,uid="]);
  const detail = await toolCpuMs("/bin/ps", ["-o", "pid=,lstart=,command=", "-p", listening]);

  return netstat + tree + detail;
}

async function scanCosts(world: PreviewWorld, scans: number): Promise<PreviewHost["scan"]> {
  const stop = startSleepers(EXTRA_PROCESSES);

  try {
    await sleep(500);

    const cpuBefore = await serverCpuMs(world.server.pid);
    const wallMs: number[] = [];

    for (let each = 0; each < scans; each += 1) {
      await sleep(SCAN_COOLDOWN_MS);
      wallMs.push(await timed(() => call(world.server, "GET", chatPath(world.chat, "servers"))));
    }

    const cpuMsEach = ((await serverCpuMs(world.server.pid)) - cpuBefore) / scans;

    return {
      wallMs,
      cpuMsEach,
      toolCpuMsEach: await scanToolCpuMs(world),
      processes: EXTRA_PROCESSES,
    };
  } finally {
    stop();
  }
}

/* lines a command prints that start with prefix; one that finds nothing exits 1 and counts none */
async function countOf(command: string, args: string[], prefix = ""): Promise<number> {
  try {
    const { stdout } = await run(command, args);

    return stdout.split("\n").filter((line) => line.trim() !== "" && line.startsWith(prefix))
      .length;
  } catch (error) {
    if (error instanceof Error && "code" in error && error.code === 1) {
      return 0;
    }

    throw error;
  }
}

/* listening sockets and child processes of the server, with no pane open */
async function quiet(world: PreviewWorld, seconds: number): Promise<PreviewHost["idle"]> {
  const pid = String(world.server.pid);

  await sleep(500);

  const before = await serverCpuMs(world.server.pid);

  await sleep(seconds * 1_000);

  const cpuMs = (await serverCpuMs(world.server.pid)) - before;
  const sockets = await countOf(
    "/usr/sbin/lsof",
    ["-nP", "-a", "-p", pid, "-iTCP", "-sTCP:LISTEN", "-Fn"],
    "n",
  );
  const children = await countOf("pgrep", ["-P", pid]);

  return { seconds, cpuMs, sockets, children };
}

function hold(port: number, cookie: string): Promise<Socket> {
  return new Promise((resolve, reject) => {
    const socket = connect(port, "127.0.0.1", () => resolve(socket));

    socket.once("error", reject);
    socket.write(`GET / HTTP/1.1\r\nHost: 127.0.0.1:${port}\r\nCookie: ${cookie}\r\n\r\n`);
  });
}

/* ten slots, each with idle connections, against the server's size before any */
async function gatewayMemory(world: PreviewWorld, perSlot: number): Promise<PreviewHost["memory"]> {
  const before = await sampleRssKib(world.server.pid);
  const chats = await world.moreChats(SLOTS);
  const sockets: Socket[] = [];
  const slots: { chat: string; slot: Slot }[] = [];

  for (const chat of chats) {
    const slot = await openSlot(world.server, chat, world.dev.port, true);
    const cookie = await signIn(world.server, chat, slot);

    slots.push({ chat, slot });

    for (let each = 0; each < perSlot; each += 1) {
      sockets.push(await hold(slot.gatewayPort, cookie));
    }
  }

  await sleep(500);

  const after = await sampleRssKib(world.server.pid);

  for (const socket of sockets) {
    socket.destroy();
  }

  for (const { chat, slot } of slots) {
    await closeSlot(world.server, chat, slot);
  }

  return { growthKib: after - before, connections: sockets.length };
}

export async function measureHost(world: PreviewWorld, sizes: PreviewSizes): Promise<PreviewHost> {
  console.log("bench: S40 preview idle");

  const idle = await quiet(world, sizes.idleSeconds);

  console.log("bench: S40 preview scan with 200 extra processes");

  const scan = await scanCosts(world, sizes.scans);

  console.log("bench: S40 preview gateway memory");

  const memory = await gatewayMemory(world, sizes.connectionsPerSlot);

  return { scan, idle, memory };
}
