import { MOCK, pickChat, headerMore, viaPalette } from "./polish-actions.mjs";

const IDLE = "Model picker polish";

/* one thing per step, idle chat */
const click = (name, role, label, extra = async () => {}) => ({
  name,
  query: MOCK,
  run: async (page) => {
    await pickChat(page, IDLE);
    await page.getByRole(role, label).first().click();
    await extra(page);
  },
});
const menuItem = (name, text) => ({
  name,
  query: MOCK,
  run: async (page) => {
    await pickChat(page, IDLE);
    await headerMore(page).click();
    await page.getByRole("button", { name: text }).first().click();
    await page.waitForTimeout(700);
  },
});

export const MENU_STEPS = [
  click("filter-menu", "button", { name: "Filter by project" }),
  { name: "search-palette", query: MOCK, run: (page) => page.getByRole("button", { name: "Search", exact: true }).click() },
  {
    name: "search-palette-typed",
    query: MOCK,
    run: async (page) => {
      await page.getByRole("button", { name: "Search", exact: true }).click();
      await page.getByRole("dialog").getByRole("combobox").first().fill("new");
      await page.waitForTimeout(500);
    },
  },
  click("model-picker", "button", { name: /Change model/ }),
  click("permissions-menu", "button", { name: /Change permissions/ }),
  click("composer-more-menu", "button", { name: "More composer options" }),
  {
    /* the paperclip opens the OS file chooser; show a staged file */
    name: "attach-chip",
    query: MOCK,
    run: async (page) => {
      await pickChat(page, IDLE);
      await page.getByTestId("attachment-input").setInputFiles({ name: "notes.txt", mimeType: "text/plain", buffer: Buffer.from("notes") });
      await page.waitForTimeout(600);
    },
  },
  click("branch-menu", "button", { name: /Branch actions/ }),
  click("project-settings", "button", { name: /Project settings for/ }),
  click("usage-popover", "button", { name: /^Usage:/ }, (page) => page.waitForTimeout(600)),
  {
    name: "settings-button-hover",
    query: MOCK,
    keepMouse: true,
    run: async (page) => { await pickChat(page, IDLE); await page.getByRole("button", { name: "Settings", exact: true }).last().hover(); await page.waitForTimeout(700); },
  },
  {
    name: "header-more-menu",
    query: MOCK,
    run: async (page) => { await pickChat(page, IDLE); await headerMore(page).click(); },
  },
  menuItem("dialog-share", /Share/),
  menuItem("dialog-move-to", /Move to/),
  {
    name: "dialog-rename",
    query: MOCK,
    run: async (page) => { await pickChat(page, IDLE); await page.locator("header").getByText(IDLE).first().dblclick(); },
  },
  click("dialog-commit", "button", { name: /^Commit \d/ }, (page) => page.waitForTimeout(500)),
  {
    name: "machines-popover",
    query: MOCK,
    keepMouse: true,
    run: async (page) => { await pickChat(page, IDLE); await page.getByLabel(/^Machines:/).hover(); await page.waitForTimeout(600); },
  },
  {
    name: "servers-popover",
    query: MOCK,
    keepMouse: true,
    run: async (page) => { await pickChat(page, IDLE); await page.getByLabel(/^Machines:/).locator(".deck-machine-stack .deck-machine").last().hover(); await page.waitForTimeout(600); },
  },
  {
    name: "card-actions-menu",
    query: MOCK,
    run: async (page) => { await page.getByRole("button", { name: /^Actions for Model picker/ }).click(); },
  },
  ...["Pull requests", "Archived chats", "Usage and limits", "Scheduled tasks", "Agent CLIs", "Servers and devices", "Worktrees"].map((label) => ({
    name: `view-${label.toLowerCase().replaceAll(" ", "-")}`,
    query: MOCK,
    run: async (page) => { await pickChat(page, IDLE); await viaPalette(page, label); },
  })),
  {
    name: "theme-picker-palette",
    query: MOCK,
    run: async (page) => {
      await page.getByRole("button", { name: "Search", exact: true }).click();
      await page.getByRole("dialog").getByRole("combobox").first().fill("Change theme");
      await page.getByRole("option", { name: /Change theme/ }).first().click();
      await page.waitForTimeout(800);
    },
  },
  {
    name: "theme-picker-dialog",
    query: `${MOCK}&view=settings&section=appearance`,
    run: async (page) => {
      await page.getByRole("button", { name: /^All \d+/ }).click();
      await page.waitForTimeout(900);
    },
  },
];
