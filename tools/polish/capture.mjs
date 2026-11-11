#!/usr/bin/env node
/* usage: node tools/polish/capture.mjs <outDir> */
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";

import { launch, themedContext, openPage, THEMES } from "./polish-browser.mjs";
import { CALM } from "./polish-actions.mjs";
import { startServer, stopServer } from "./polish-server.mjs";
import { CHAT_STEPS } from "./polish-steps-chat.mjs";
import { MENU_STEPS } from "./polish-steps-menus.mjs";
import { PAGE_STEPS } from "./polish-steps-pages.mjs";

/* POLISH_ONLY=regex limits steps; POLISH_THEMES=dark limits themes */
const ONLY = new RegExp(process.env.POLISH_ONLY ?? ".");
const STEPS = [...CHAT_STEPS, ...MENU_STEPS, ...PAGE_STEPS].filter((step) => ONLY.test(step.name));
const STEP_LIMIT_MS = 40_000;

async function capture(browser, step, theme, out) {
  /* fresh context per step, no leaked state */
  const context = await themedContext(browser, theme, step.saved?.[theme]);
  if (step.init) await context.addInitScript(step.init.fn, step.init.arg);
  const page = await openPage(context, step.query);

  try {
    await Promise.race([
      step.run(page),
      new Promise((_, reject) => setTimeout(() => reject(new Error("step timed out")), STEP_LIMIT_MS)),
    ]);
    if (!step.keepMouse) await page.mouse.move(...CALM);
    await page.waitForTimeout(500);
    await page.screenshot({ path: `${out}/${step.name}--${theme}.png` });
  } finally {
    await context.close();
  }
}

async function main() {
  const outArg = process.argv[2];

  if (outArg === undefined) throw new Error("usage: node tools/polish/capture.mjs <outDir>");
  const out = resolve(outArg);

  mkdirSync(out, { recursive: true });
  const server = await startServer();
  const done = [];
  const failed = [];

  try {
    const browser = await launch();

    try {
      for (const theme of (process.env.POLISH_THEMES ?? "dark,light").split(",")) {
        for (const step of STEPS) {
          const label = `${step.name}--${theme}`;

          try {
            await capture(browser, step, theme, out);
            done.push(label);
          } catch (error) {
            failed.push(`${label}: ${String(error.message).split("\n")[0]}`);
          }
        }
      }
    } finally {
      await browser.close();
    }
  } finally {
    stopServer(server);
  }

  console.log(`captured ${done.length}:\n${done.join("\n")}`);
  console.log(`failed ${failed.length}:\n${failed.join("\n")}`);
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
