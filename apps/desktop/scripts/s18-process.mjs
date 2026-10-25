/* S18 helpers: start server and app, sample cost */
import { execFile, spawn } from "node:child_process";
import { createInterface } from "node:readline";
import { promisify } from "node:util";

const run = promisify(execFile);
const SERVER_URL = /^http:\/\/(127\.0\.0\.1:\d+)\/#token=([0-9a-f]+)$/;

export const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

export function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);

  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

/* stdout lines as an async queue */
function lineQueue(stream) {
  const waiters = [];
  const lines = [];

  createInterface({ input: stream }).on("line", (line) => {
    lines.push(line);
    waiters.splice(0).forEach((wake) => wake());
  });

  return {
    lines,
    async waitFor(pattern, timeoutMs, from = 0) {
      const deadline = Date.now() + timeoutMs;

      while (Date.now() < deadline) {
        const hit = lines.slice(from).find((line) => pattern.test(line));

        if (hit) {
          return hit;
        }

        await Promise.race([new Promise((wake) => waiters.push(wake)), sleep(200)]);
      }

      throw new Error(`no line matching ${pattern} in ${timeoutMs} ms`);
    },
  };
}

export async function startServer(zenro, webDir, dataDir) {
  const args = ["serve", "--harness", "fake", "--bind", "127.0.0.1:0", "--data-dir", dataDir];
  const child = spawn(zenro, [...args, "--web-dir", webDir], {
    stdio: ["ignore", "pipe", "pipe"],
    env: { ...process.env, RUST_LOG: "info" },
  });
  const out = lineQueue(child.stdout);
  const log = lineQueue(child.stderr);
  const match = SERVER_URL.exec(await out.waitFor(SERVER_URL, 30_000));

  return { child, origin: `http://${match[1]}`, token: match[2], log };
}

export function startApp(binary, env) {
  const startedAt = Date.now();
  const child = spawn(binary, [], { stdio: ["ignore", "pipe", "ignore"], env: { ...process.env, ...env } });

  return { child, startedAt, out: lineQueue(child.stdout) };
}

export async function stopApp(app) {
  if (app.child.exitCode !== null) {
    return;
  }

  const exited = new Promise((resolve) => app.child.once("exit", resolve));

  app.child.kill("SIGTERM");
  await Promise.race([exited, sleep(5_000)]);
}

export async function webkitPids() {
  const { stdout } = await run("pgrep", ["-f", "com.apple.WebKit"]).catch(() => ({ stdout: "" }));

  return new Set(stdout.split("\n").filter(Boolean).map(Number));
}

async function alive(pids) {
  const checks = await Promise.all(
    pids.map((pid) => run("kill", ["-0", String(pid)]).then(() => pid, () => null)),
  );

  return checks.filter((pid) => pid !== null);
}

/* sum of per-process lines; skips the Summary line */
export async function footprintMiB(pids) {
  const live = await alive(pids);
  const args = live.flatMap((pid) => ["-p", String(pid)]);
  const { stdout } = await run("footprint", ["--noCategories", "-f", "bytes", ...args]);
  const bytes = stdout
    .split("\n")
    .filter((line) => line.includes("Footprint:") && !line.includes("Summary"))
    .map((line) => Number(/Footprint: (\d+) B/.exec(line)?.[1] ?? 0));

  return { mib: bytes.reduce((sum, value) => sum + value, 0) / 1048576, processes: live.length };
}

function cpuSeconds(text) {
  const parts = text.trim().split(":").map(Number);

  return parts.reduce((total, part) => total * 60 + part, 0);
}

/* CPU seconds used so far, per live pid */
export async function cpuTimes(pids) {
  const live = await alive(pids);
  const { stdout } = await run("ps", ["-o", "pid=,time=", "-p", live.join(",")]);
  const pairs = stdout
    .split("\n")
    .filter(Boolean)
    .map((line) => line.trim().split(/\s+/))
    .map(([pid, time]) => [Number(pid), cpuSeconds(time)]);

  return new Map(pairs);
}

/* an exited pid adds nothing after start */
export function cpuPercent(start, end, seconds) {
  let used = 0;

  for (const [pid, before] of start) {
    used += (end.get(pid) ?? before) - before;
  }

  return (used / seconds) * 100;
}

export async function appSizeMiB(appPath) {
  const { stdout } = await run("du", ["-sk", appPath]);

  return Number(stdout.split("\t")[0]) / 1024;
}
