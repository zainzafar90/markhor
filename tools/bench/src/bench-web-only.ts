import { spawn, type ChildProcess } from "node:child_process";
import { createServer } from "node:net";
import { join } from "node:path";
import { createInterface } from "node:readline";
import type { Browser, Page } from "playwright";

import type { EngineBrowser } from "./bench-engine.ts";
import { REPO_ROOT } from "./bench-entry.ts";
import type { Sizes } from "./bench-options.ts";
import { PROBE_SCRIPT } from "./page-probe.ts";

/* what a web-only group is given */
export type WebGroupContext = {
  lanes: readonly EngineBrowser[];
  sizes: Sizes;
  quick: boolean;
  webDir: string;
};

const START_TIMEOUT_MS = 30_000;
const STOP_TIMEOUT_MS = 10_000;
const READY = /http:\/\/127\.0\.0\.1:\d+\//;
const VIEWPORT = { width: 1280, height: 800 };
const MOCK_PAGE = "?mock=1&projects=2";

export function freePort(): Promise<number> {
  return new Promise((resolve, reject) => {
    const probe = createServer();

    probe.once("error", reject);
    probe.listen(0, "127.0.0.1", () => {
      const address = probe.address();

      probe.close(() => {
        if (address === null || typeof address === "string") {
          reject(new Error("no port was given"));
          return;
        }

        resolve(address.port);
      });
    });
  });
}

export function waitForReady(child: ChildProcess): Promise<void> {
  return new Promise((resolve, reject) => {
    const timer = setTimeout(
      () => reject(new Error(`vite was not ready in ${START_TIMEOUT_MS} ms`)),
      START_TIMEOUT_MS,
    );
    const lines = child.stdout ? createInterface({ input: child.stdout }) : null;

    lines?.on("line", (line) => {
      if (READY.test(line)) {
        clearTimeout(timer);
        resolve();
      }
    });
    child.once("exit", (code) => {
      clearTimeout(timer);
      reject(new Error(`vite exited with ${code} before it was ready`));
    });
  });
}

export function stopped(child: ChildProcess): Promise<void> {
  if (child.exitCode !== null || child.signalCode !== null) {
    return Promise.resolve();
  }

  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      child.kill("SIGKILL");
      reject(new Error(`vite did not stop in ${STOP_TIMEOUT_MS} ms`));
    }, STOP_TIMEOUT_MS);

    child.once("exit", () => {
      clearTimeout(timer);
      resolve();
    });
    child.kill("SIGTERM");
  });
}

/* mock exists only in dev builds */
export async function withMockApp<T>(use: (origin: string) => Promise<T>): Promise<T> {
  const webDir = join(REPO_ROOT, "apps/web");
  const port = await freePort();
  const child = spawn(
    join(webDir, "node_modules/.bin/vite"),
    ["--host", "127.0.0.1", "--port", String(port), "--strictPort"],
    { cwd: webDir, stdio: ["ignore", "pipe", "inherit"] },
  );

  try {
    await waitForReady(child);

    return await use(`http://127.0.0.1:${port}`);
  } finally {
    await stopped(child);
  }
}

export async function withMockPage<T>(
  browser: Browser,
  origin: string,
  use: (page: Page) => Promise<T>,
): Promise<T> {
  const context = await browser.newContext({ viewport: VIEWPORT });

  try {
    await context.addInitScript({ content: PROBE_SCRIPT });

    const page = await context.newPage();

    await page.goto(`${origin}/${MOCK_PAGE}`);
    await page.locator('[data-connection="connected"]').waitFor();

    return await use(page);
  } finally {
    await context.close();
  }
}
