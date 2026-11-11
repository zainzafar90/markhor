import { MOCK } from "./polish-actions.mjs";

const SECTIONS = [
  "general", "appearance", "notifications", "voice", "browser", "shortcuts",
  "desktop", "worktrees", "agents", "schedules", "servers", "about",
];
const nothing = async () => {};

export const PAGE_STEPS = [
  ...SECTIONS.map((id) => ({ name: `settings-${id}`, query: `${MOCK}&view=settings&section=${id}`, run: nothing })),
  { name: "settings-servers-bottom", query: `${MOCK}&view=settings&section=servers`, run: async (page) => { await page.waitForTimeout(800); await page.evaluate(() => document.querySelectorAll("*").forEach((e) => { e.scrollTop = e.scrollHeight; })); } },
  { name: "settings-index", query: `${MOCK}&view=settings`, run: nothing },
  { name: "settings-about-update-available", query: `${MOCK}&view=settings&section=about&update=available`, run: nothing },
  { name: "settings-about-update-failed", query: `${MOCK}&view=settings&section=about&update=failed`, run: nothing },
  { name: "onboarding-mock", query: `${MOCK}&onboarding=1`, run: nothing },
  { name: "connect-to-markhor", query: "", run: nothing },
  { name: "view-usage", query: `${MOCK}&view=usage&env=mock-vps`, run: nothing },
  { name: "view-schedule", query: `${MOCK}&view=schedule&env=mock-vps`, run: nothing },
];
