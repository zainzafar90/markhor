import { MOCK, CALM, pickChat, openPanel, newChatWith, sendText } from "./polish-actions.mjs";

const IDLE = "Model picker polish";
const BUSY = "Connections, part 2";

const onIdle = (name, run) => ({ name, query: MOCK, run: async (page) => { await pickChat(page, IDLE); await run(page); } });
const panelStep = (tab) => ({
  name: `chat-panel-${tab.toLowerCase()}`,
  query: MOCK,
  run: async (page) => { await pickChat(page, BUSY); await openPanel(page, tab); },
});
const flagged = (name, text) => ({ name, query: MOCK, run: (page) => newChatWith(page, text) });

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
  { name: "chat-working", query: MOCK, run: (page) => pickChat(page, BUSY) },
  ...["Details", "Terminal", "Diff", "Preview", "Files"].map(panelStep),
  {
    name: "sidebar-peek",
    query: MOCK,
    run: async (page) => {
      await pickChat(page, IDLE);
      await page.getByRole("button", { name: /^Retry and backoff/ }).hover();
      await page.waitForTimeout(1200);
    },
    keepMouse: true,
  },
  { name: "shelf", query: MOCK, run: (page) => page.getByRole("button", { name: /^Shelf/ }).click() },
  { name: "new-chat", query: MOCK, run: (page) => page.getByRole("button", { name: "New chat", exact: true }).first().click() },
  { name: "empty-state", query: `${MOCK}&seed=0`, run: async () => {} },
  flagged("chat-approval", "/approve"),
  flagged("chat-plan-approval", "/plan-approve"),
  flagged("chat-question-choices", "/question"),
  flagged("chat-question-text", "/question-text"),
  flagged("chat-todo", "/todo"),
  flagged("chat-tools", "/tool /mix"),
  flagged("chat-work", "/work"),
  flagged("chat-failed", "/fail"),
  flagged("chat-usage-limit", "/usage-limit"),
  flagged("chat-long-reply", "/long"),
  { name: "chat-composer-filled", query: MOCK, run: async (page) => { await pickChat(page, IDLE); await sendText(page, ""); await page.getByRole("combobox").last().fill("Draft a reply about the picker spacing"); } },
];

export { CALM };
