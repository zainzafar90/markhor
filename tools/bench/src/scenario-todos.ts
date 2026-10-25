import type { Browser, Page } from "playwright";

import { createConversation, sendText } from "./bench-api.ts";
import { openClient } from "./bench-browser.ts";
import type { ZenroServer } from "./bench-server.ts";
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

/* in page: counts each painted counter change */
function armCounter(): void {
  const count = document.querySelector(".todo-count");
  const state = { changes: 0, last: count?.textContent ?? "" };

  Reflect.set(window, "zenroTodos", state);
  new MutationObserver(() => {
    const now = document.querySelector(".todo-count")?.textContent ?? "";

    if (now !== state.last) {
      state.changes += 1;
      state.last = now;
    }
  }).observe(document.body, { subtree: true, childList: true, characterData: true });
}

function counterText(): { changes: number; last: string } {
  const state: unknown = Reflect.get(window, "zenroTodos");

  if (typeof state === "object" && state !== null && "changes" in state && "last" in state) {
    return { changes: Number(state.changes), last: String(state.last) };
  }

  return { changes: 0, last: "" };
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
export async function runTodos(browser: Browser, server: ZenroServer): Promise<TodoResult> {
  const chat = await createConversation(server, "Long plan");
  const client = await openClient(browser, server, chat);
  const { page } = client;

  try {
    await sendText(server, chat, `warm up ${DIRECTIVE}`);
    await finishedRun(page);

    const rows = await openEveryRow(page);

    await page.evaluate(armCounter);
    await page.evaluate(() => window.zenroBench?.reset());

    const traced = await traceMainThread(browser, page, async () => {
      await sendText(server, chat, `measure ${DIRECTIVE}`);
      await page.waitForFunction(
        () => {
          const state: unknown = Reflect.get(window, "zenroTodos");

          return (
            typeof state === "object" &&
            state !== null &&
            "changes" in state &&
            Number(state.changes) > 1
          );
        },
        null,
        { timeout: RUN_TIMEOUT_MS },
      );
      await finishedRun(page);
    });
    const painted = await page.evaluate(counterText);
    const longTasks = await page.evaluate(() => window.zenroBench?.longTasks ?? []);

    return { snapshots: SNAPSHOTS, painted: painted.changes, tasks: traced.tasks, longTasks, rows };
  } finally {
    await client.close();
  }
}
