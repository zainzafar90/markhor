import assert from "node:assert/strict";

import type { Page } from "playwright";

import type { Check } from "./check-harness.ts";

const ROWS = ".worktree-list > li";
const DRY_RUN = /Dry run\. This will remove (\d+) worktrees?/;

async function openWorktrees(page: Page): Promise<void> {
  await page.keyboard.press("ControlOrMeta+k");
  await page.getByRole("dialog").waitFor();
  await page.keyboard.type("Worktrees");
  await page.keyboard.press("Enter");
  await page.locator(ROWS).first().waitFor();
}

/* a dry run removes nothing */
export const cleanupDryRun: Check = {
  name: "worktree cleanup dry run removes nothing",
  async run(page) {
    await openWorktrees(page);

    const before = await page.locator(ROWS).count();

    await page.getByRole("button", { name: "Clean up…" }).click();

    const dialog = page.getByRole("dialog", { name: "Clean up worktrees" });
    const summary = await dialog.getByText(DRY_RUN).innerText();
    const planned = Number(DRY_RUN.exec(summary)?.[1]);

    assert.ok(planned > 0, `dry run planned ${planned} removals`);
    assert.ok(await dialog.getByRole("button", { name: `Remove ${planned}` }).isEnabled());

    await dialog.getByRole("button", { name: "Cancel" }).click();
    await dialog.waitFor({ state: "detached" });

    assert.equal(await page.locator(ROWS).count(), before, "the dry run changed the list");
  },
};
