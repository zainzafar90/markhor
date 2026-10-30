import { spawn } from "node:child_process";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { REPO_ROOT } from "./bench-entry.ts";
import { freePort, stopped, waitForReady } from "./bench-web-only.ts";

const BUILD_TIMEOUT_MS = 120_000;

function built(webDir: string, outDir: string): Promise<void> {
  return new Promise((resolve, reject) => {
    const child = spawn(
      join(webDir, "node_modules/.bin/vite"),
      ["build", "--mode", "development", "--outDir", outDir, "--emptyOutDir"],
      { cwd: webDir, env: { ...process.env, NODE_ENV: "development" }, stdio: "ignore" },
    );
    const timer = setTimeout(() => {
      child.kill("SIGKILL");
      reject(new Error(`the mock build took over ${BUILD_TIMEOUT_MS} ms`));
    }, BUILD_TIMEOUT_MS);

    child.once("exit", (code) => {
      clearTimeout(timer);

      if (code === 0) {
        resolve();
      } else {
        reject(new Error(`the mock build exited with ${code}`));
      }
    });
  });
}

/* a bundled app with the mock compiled in: lazy chunks arrive as one file, as in a release */
export async function withMockBuild<T>(use: (origin: string) => Promise<T>): Promise<T> {
  const webDir = join(REPO_ROOT, "apps/web");
  const outDir = await mkdtemp(join(tmpdir(), "markhor-mock-build-"));

  try {
    await built(webDir, outDir);

    const port = await freePort();
    const server = spawn(
      join(webDir, "node_modules/.bin/vite"),
      [
        "preview",
        "--host",
        "127.0.0.1",
        "--port",
        String(port),
        "--strictPort",
        "--outDir",
        outDir,
      ],
      { cwd: webDir, stdio: ["ignore", "pipe", "inherit"] },
    );

    try {
      await waitForReady(server);

      return await use(`http://127.0.0.1:${port}`);
    } finally {
      await stopped(server);
    }
  } finally {
    await rm(outDir, { recursive: true, force: true });
  }
}
