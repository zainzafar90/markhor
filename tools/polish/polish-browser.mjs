import { createRequire } from "node:module";
import { existsSync, readdirSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

import { ORIGIN } from "./polish-server.mjs";

/* the app's own light and dark */
export const THEMES = { dark: "named:markhor", light: "light" };

function npxCandidates() {
  const root = join(homedir(), ".npm", "_npx");

  return existsSync(root) ? readdirSync(root).map((dir) => join(root, dir, "node_modules")) : [];
}

function loadPlaywright() {
  const roots = [process.env.PLAYWRIGHT_DIR, ...npxCandidates(), process.cwd()].filter(Boolean);

  for (const root of roots) {
    try {
      return createRequire(join(root, "noop.js"))("playwright");
    } catch {
      /* try the next root */
    }
  }

  throw new Error("playwright not found: run `npx -y playwright@1.65 --version` or set PLAYWRIGHT_DIR");
}

/* falls back to any installed headless shell */
function shellPath() {
  const cache = join(homedir(), "Library", "Caches", "ms-playwright");
  const dirs = existsSync(cache) ? readdirSync(cache).filter((d) => d.startsWith("chromium_headless_shell")) : [];
  const dir = dirs.sort().pop();

  if (dir === undefined) return undefined;
  const bin = join(cache, dir, "chrome-headless-shell-mac-arm64", "chrome-headless-shell");

  return existsSync(bin) ? bin : undefined;
}

export async function launch() {
  const { chromium } = loadPlaywright();

  try {
    return await chromium.launch();
  } catch (error) {
    const executablePath = shellPath();

    if (executablePath === undefined) throw error;
    return chromium.launch({ executablePath });
  }
}

export async function themedContext(browser, theme, saved) {
  const context = await browser.newContext({
    viewport: { width: Number(process.env.POLISH_WIDTH ?? 1440), height: 900 },
    deviceScaleFactor: 2,
  });

  await context.addInitScript((value) => localStorage.setItem("markhor.theme", value), saved ?? THEMES[theme]);
  return context;
}

export async function openPage(context, query) {
  const page = await context.newPage();

  await page.goto(`${ORIGIN}/${query}`);
  await page.waitForLoadState("networkidle").catch(() => undefined);
  await page.addStyleTag({ content: ".mock-controls{display:none}" });
  await page.waitForTimeout(1500);
  return page;
}
