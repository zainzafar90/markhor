import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";

export const PORT = Number(process.env.POLISH_PORT ?? 5187);
export const ORIGIN = `http://localhost:${PORT}`;
const WEB = fileURLToPath(new URL("../../apps/web", import.meta.url));
const WAIT_MS = 60_000;

async function reachable() {
  try {
    return (await fetch(ORIGIN)).ok;
  } catch {
    return false;
  }
}

export async function startServer() {
  const child = spawn("pnpm", ["dev", "--port", String(PORT), "--strictPort"], {
    cwd: WEB,
    stdio: "ignore",
    detached: true,
  });
  const failed = new Promise((_, reject) => child.once("exit", (code) => reject(new Error(`vite exited with ${code}`))));
  const ready = (async () => {
    const until = Date.now() + WAIT_MS;
    while (Date.now() < until) {
      if (await reachable()) return;
      await new Promise((resolve) => setTimeout(resolve, 300));
    }
    throw new Error("vite did not answer in time");
  })();

  await Promise.race([ready, failed]);
  return child;
}

/* detached group: pnpm spawns vite below it */
export function stopServer(child) {
  try {
    process.kill(-child.pid, "SIGTERM");
  } catch (error) {
    console.error("could not stop vite", error);
  }
}
