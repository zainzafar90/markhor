import type { Browser, Page } from "playwright";

import { createConversation, sendText } from "./bench-api.ts";
import { withClient } from "./bench-browser.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { traceMainThread, type MainThreadTasks } from "./bench-trace.ts";
import type { LongTask } from "./page-probe.ts";

const DIRECTIVE = "[fake:todos]";
const SNAPSHOTS = 50;
const RUN_TIMEOUT_MS = 30_000;

export type TodoResult = {
  snapshots: number;
  painted: number;
  tasks: MainThreadTasks;
  longTasks: LongTask[];
  /* rendered rows while snapshots landed */
  rows: number;
};

type TodoCounter = { changes: number; last: string; minRows: number };

declare global {
  interface Window {
    markhorTodos?: TodoCounter;
  }
}

/* in page: counts each painted counter change */
function armCounter(): void {
  const count = document.querySelector(".todo-count");
  const state: TodoCounter = {
    changes: 0,
    last: count?.textContent ?? "",
    minRows: document.querySelectorAll(".todo-item").length,
  };

  window.markhorTodos = state;
  new MutationObserver(() => {
    const now = document.querySelector(".todo-count")?.textContent ?? "";

    if (now !== state.last) {
      state.changes += 1;
      state.last = now;
      state.minRows = Math.min(state.minRows, document.querySelectorAll(".todo-item").length);
    }
  }).observe(document.body, { subtree: true, childList: true, characterData: true });
}

export function counterText(): TodoCounter {
  const state = window.markhorTodos;

  if (state === undefined) {
    throw new Error("armCounter did not run");
  }

  if (state.minRows !== 100) {
    throw new Error(`S16 expected 100 open rows throughout, saw ${state.minRows}`);
  }

  return state;
}

export function lastTodoSnapshot(): boolean {
  return document.querySelector(".todo-count")?.textContent === "98 of 100";
}

async function finishedRun(page: Page): Promise<void> {
  await page.waitForFunction(lastTodoSnapshot, null, { timeout: RUN_TIMEOUT_MS });
}

/* every snapshot must render all rows */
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

/* 50 snapshots with all 100 rows open */
export async function runTodos(browser: Browser, server: MarkhorServer): Promise<TodoResult> {
  const chat = await createConversation(server, "Long plan");

  return withClient(browser, server, chat, async (client) => {
    const { page } = client;

    await sendText(server, chat, `warm up ${DIRECTIVE}`);
    await finishedRun(page);
    await openEveryRow(page);

    await sendText(server, chat, `unfold ${DIRECTIVE}`);
    await page.locator(".todo-fold").waitFor({ timeout: RUN_TIMEOUT_MS });

    const rows = await openEveryRow(page);

    await finishedRun(page);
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
