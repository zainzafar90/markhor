import { MOCK } from "./polish-actions.mjs";
import { FAKE_DESKTOP } from "./polish-fixtures.mjs";

const SECTIONS = [
  "general", "appearance", "notifications", "voice", "browser", "shortcuts",
  "worktrees", "agents", "schedules", "servers", "about",
];
const nothing = async () => {};
const toBottom = async (page) => {
  await page.waitForTimeout(800);
  await page.evaluate(() => document.querySelectorAll("*").forEach((e) => { e.scrollTop = e.scrollHeight; }));
};

const devicesTop = async (page) => {
  await page.waitForTimeout(800);
  await page.getByText(/^Devices paired/).first().evaluate((el) => {
    /* short page: pad so header reaches top */
    let box = el.parentElement;
    while (box && box.scrollHeight <= box.clientHeight) box = box.parentElement;
    const pad = document.createElement("div");
    pad.style.height = "900px";
    (box ?? document.body).appendChild(pad);
    el.scrollIntoView({ block: "start" });
    (box ?? document.body).scrollTop -= 24;
  });
};

export const PAGE_STEPS = [
  ...SECTIONS.map((id) => ({
    name: `settings-${id}`,
    query: `${MOCK}&view=settings&section=${id}`,
    run: nothing,
    /* a named light theme puts a ring on its orb */
    saved: id === "appearance" ? { light: "named:catppuccin-latte" } : undefined,
  })),
  {
    name: "settings-agents-details",
    query: `${MOCK}&view=settings&section=agents`,
    run: async (page) => {
      await page.getByRole("button", { name: "Details", exact: true }).nth(1).click();
      await page.waitForTimeout(300);
    },
  },
  { name: "settings-servers-bottom", query: `${MOCK}&view=settings&section=servers`, run: toBottom },
  { name: "settings-devices-guest", query: `${MOCK}&view=settings&section=servers&devices=guest`, run: devicesTop },
  {
    name: "settings-shortcuts-capture",
    query: `${MOCK}&view=settings&section=shortcuts`,
    run: async (page) => {
      await page.locator(".shortcut-chip").first().click();
      await page.waitForTimeout(300);
    },
  },
  /* fake desktop bridge shows loaded rows */
  { name: "settings-desktop", query: `${MOCK}&view=settings&section=desktop`, init: FAKE_DESKTOP, run: nothing },
  /* bare index exists only at phone width */
  {
    name: "settings-index-phone",
    query: `${MOCK}&view=settings`,
    run: async (page) => { await page.setViewportSize({ width: 390, height: 844 }); await page.waitForTimeout(600); },
  },
  /* update status is a sidebar notice */
  { name: "update-notice-available", query: `${MOCK}&update=available`, run: nothing },
  { name: "update-notice-failed", query: `${MOCK}&update=failed`, run: nothing },
  { name: "settings-about-update-available", query: `${MOCK}&view=settings&section=about&update=available`, run: nothing },
  { name: "onboarding-mock", query: `${MOCK}&onboarding=1`, run: nothing },
  { name: "connect-to-markhor", query: "", run: nothing },
  { name: "view-usage", query: `${MOCK}&view=usage&env=mock-vps`, run: nothing },
  { name: "view-schedule", query: `${MOCK}&view=schedule&env=mock-vps`, run: nothing },
];
