import { MOCK, CALM, pickChat, openPanel, newChatWith, sendText, waitIdle } from "./polish-actions.mjs";

const IDLE = "Model picker polish";
const BUSY = "Connections, part 2";

const onIdle = (name, run) => ({ name, query: MOCK, run: async (page) => { await pickChat(page, IDLE); await run(page); } });
const panelStep = (tab) => ({
  name: `chat-panel-${tab.toLowerCase()}`,
  query: MOCK,
  run: async (page) => { await pickChat(page, BUSY); await openPanel(page, tab); },
});
/* CALM hovers a row; park clear */
const PARK = [1400, 330];
const parked = (step) => ({
  ...step,
  keepMouse: true,
  run: async (page) => { await step.run(page); await page.mouse.move(...PARK); },
});
const flagged = (name, text) => ({ name, query: MOCK, run: (page) => newChatWith(page, text) });
const finished = (name, text, after = async () => {}) => ({
  name,
  query: MOCK,
  run: async (page) => { await newChatWith(page, text); await waitIdle(page); await after(page); },
});

export const CHAT_STEPS = [
  onIdle("chat", async () => {}),
  onIdle("chat-quick-edit", async (page) => {
    await page.getByRole("button", { name: "Edit your usual replies" }).click();
    await page.waitForTimeout(300);
  }),
  {
    ...onIdle("chat-quick-edit-hover", async (page) => {
      await page.getByRole("button", { name: "Edit your usual replies" }).click();
      await page.getByRole("menuitem", { name: /^Pin continue/ }).hover();
      await page.waitForTimeout(500);
    }),
    keepMouse: true,
  },
  {
    ...onIdle("chat-more-menu", async (page) => {
      await page.getByLabel("More chat actions").click();
      await page.locator(".header-action-list button").first().hover();
      await page.waitForTimeout(900);
    }),
    keepMouse: true,
  },
  {
    name: "chat-queue-paused",
    query: MOCK,
    run: async (page) => {
      const narrow = Number(process.env.POLISH_WIDTH ?? 1440) < 700;
      if (narrow) await page.setViewportSize({ width: 1440, height: 900 });
      await pickChat(page, "Retry and backoff");
      for (const text of ["Add jitter to the backoff", "Cap retries at five", "Log each attempt", "Then run the suite again"]) {
        await sendText(page, text);
        await page.waitForTimeout(400);
      }
      if (narrow) await page.setViewportSize({ width: 390, height: 844 });
      await page.waitForTimeout(600);
    },
  },
  { name: "chat-working", query: MOCK, run: (page) => pickChat(page, BUSY) },
  {
    name: "chat-working-phone",
    query: MOCK,
    run: async (page) => {
      await page.setViewportSize({ width: 390, height: 844 });
      await page.waitForTimeout(500);
      await page.getByRole("button", { name: "Open conversations" }).first().click();
      await page.waitForTimeout(400);
      await pickChat(page, BUSY);
    },
  },
  ...["Details", "Terminal", "Diff", "Preview", "Files"].map(panelStep),
  {
    name: "chat-panel-preview-loaded",
    query: MOCK,
    run: async (page) => {
      await pickChat(page, BUSY);
      await openPanel(page, "Preview");
      await page.getByRole("button", { name: /vite/ }).first().click();
      await page.waitForTimeout(2500);
    },
  },
  {
    name: "sidebar-peek",
    query: MOCK,
    run: async (page) => {
      await pickChat(page, IDLE);
      await page.evaluate(() => document.activeElement?.blur());
      await page.getByRole("button", { name: /^Retry and backoff/ }).hover();
      await page.waitForTimeout(1200);
    },
    keepMouse: true,
  },
  { name: "shelf", query: MOCK, run: (page) => page.getByRole("button", { name: /^Shelf/ }).click() },
  { name: "new-chat", query: MOCK, run: (page) => page.getByRole("button", { name: "New chat", exact: true }).first().click() },
  {
    name: "new-chat-typed",
    query: MOCK,
    run: async (page) => {
      await page.getByRole("button", { name: "New chat", exact: true }).first().click();
      await page.getByRole("combobox").last().fill("Fix the flaky test");
      await page.waitForTimeout(400);
    },
  },
  {
    name: "new-chat-phone",
    query: MOCK,
    run: async (page) => {
      await page.getByRole("button", { name: "New chat", exact: true }).first().click();
      await page.setViewportSize({ width: 390, height: 844 });
      await page.waitForTimeout(600);
    },
  },
  {
    name: "new-chat-typed-phone",
    query: MOCK,
    run: async (page) => {
      await page.getByRole("button", { name: "New chat", exact: true }).first().click();
      await page.getByRole("combobox").last().fill("Fix the flaky test");
      await page.setViewportSize({ width: 390, height: 844 });
      await page.waitForTimeout(600);
    },
  },
  {
    /* photo-sorter has no chats */
    name: "empty-state",
    query: MOCK,
    run: async (page) => {
      await page.getByRole("button", { name: "Filter by project" }).click();
      await page.locator('[role^="menuitem"]').filter({ hasText: "photo-sorter" }).click();
      await page.waitForTimeout(600);
    },
  },
  flagged("chat-approval", "/approve"),
  flagged("chat-plan-approval", "/plan-approve"),
  {
    /* thought row sits in top fade */
    ...flagged("chat-question-choices", "/question"),
    run: async (page) => {
      await newChatWith(page, "/question");
      await page.locator(".transcript").evaluate((node) => { node.scrollTop -= 14; });
      await page.waitForTimeout(300);
    },
  },
  flagged("chat-question-text", "/question-text"),
  finished("chat-todo", "/todo-done"),
  parked(finished("chat-tools-turn", "/tool /mix", async (page) => {
    await page.locator(".turn-fold").first().scrollIntoViewIfNeeded();
    await page.waitForTimeout(800);
  })),
  parked(finished("chat-tools-group", "/tool /mix", async (page) => {
    await page.getByRole("button", { name: /^Worked for/ }).first().click();
    await page.waitForTimeout(800);
  })),
  parked(finished("chat-tools", "/tool /mix", async (page) => {
    await page.getByRole("button", { name: /^Worked for/ }).first().click();
    await page.locator(".tool-group-head").first().click();
    await page.waitForTimeout(800);
  })),
  parked(finished("chat-subagent-row", "/tool /mix", async (page) => {
    await page.getByRole("button", { name: /^Worked for/ }).first().click();
    await page.locator(".tool-group-head").first().click();
    await page.waitForTimeout(800);
  })),
  flagged("chat-work", "/work"),
  flagged("chat-failed", "/fail"),
  flagged("chat-usage-limit", "/usage-limit"),
  finished("chat-long-reply", "/long"),
  { name: "chat-composer-filled", query: MOCK, run: async (page) => { await pickChat(page, IDLE); await sendText(page, ""); await page.getByRole("combobox").last().fill("Draft a reply about the picker spacing"); } },
];

export { CALM };
