import type { Browser, Page } from "playwright";

import { createConversation, sendText } from "./bench-api.ts";
import { withClient } from "./bench-browser.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { traceMainThread, type MainThreadTasks } from "./bench-trace.ts";
import type { LongTask } from "./page-probe.ts";

const DIRECTIVE = "[fake:todos]";
const SNAPSHOTS = 50;
const LAST_COUNT = "98/100";
const RUN_TIMEOUT_MS = 30_000;

export type TodoResult = {
  snapshots: number;
  painted: number;
  tasks: MainThreadTasks;
  longTasks: LongTask[];
  /* rendered rows while snapshots landed */
  rows: number;
};

type TodoCounter = { changes: number; last: string };

declare global {
  interface Window {
    markhorTodos?: TodoCounter;
  }
}

/* in page: counts each painted counter change */
function armCounter(): void {
  const count = document.querySelector(".todo-count");
  const state: TodoCounter = { changes: 0, last: count?.textContent ?? "" };

  window.markhorTodos = state;
  new MutationObserver(() => {
    const now = document.querySelector(".todo-count")?.textContent ?? "";

    if (now !== state.last) {
      state.changes += 1;
      state.last = now;
    }
  }).observe(document.body, { subtree: true, childList: true, characterData: true });
}

function counterText(): TodoCounter {
  const state = window.markhorTodos;

  if (state === undefined) {
    throw new Error("armCounter did not run");
  }

  return state;
}

async function finishedRun(page: Page): Promise<void> {
  await page.waitForFunction(
    (last) => document.querySelector(".todo-count")?.textContent === last,
    LAST_COUNT,
    { timeout: RUN_TIMEOUT_MS },
  );
}

/* every row on screen: the worst case for a snapshot */
async function openEveryRow(page: Page): Promise<number> {
  const toggle = page.locator(".todo-toggle");

  if ((await toggle.getAttribute("aria-expanded")) === "false") {
    await toggle.click();
  }

  for (const fold of await page.locator(".todo-fold").all()) {
    await fold.click();
  }

  return page.locator(".todo-item").count();
}

/* S16: 50 snapshots of 100 items into an open panel */
export async function runTodos(browser: Browser, server: MarkhorServer): Promise<TodoResult> {
  const chat = await createConversation(server, "Long plan");

  return withClient(browser, server, chat, async (client) => {
    const { page } = client;

    await sendText(server, chat, `warm up ${DIRECTIVE}`);
    await finishedRun(page);

    const rows = await openEveryRow(page);

    await page.evaluate(armCounter);
    await page.evaluate(() => window.markhorBench?.reset());

    const traced = await traceMainThread(browser, page, async () => {
      await sendText(server, chat, `measure ${DIRECTIVE}`);
      await page.waitForFunction(() => (window.markhorTodos?.changes ?? 0) > 1, null, {
        timeout: RUN_TIMEOUT_MS,
      });
      await finishedRun(page);
    });
    const painted = await page.evaluate(counterText);
    const longTasks = await page.evaluate(() => window.markhorBench?.longTasks ?? []);

    return { snapshots: SNAPSHOTS, painted: painted.changes, tasks: traced.tasks, longTasks, rows };
  });
}
