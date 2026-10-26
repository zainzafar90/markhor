import type { Page } from "playwright";

import { armEditorPaint, editorPaintResult, type EditorArm } from "./page-file-editor.ts";
import type { KeyPaint } from "./page-probe.ts";

export const EDIT = "button.button:text-is('Edit')";
export const SAVE = "button.button.primary:has-text('Save')";

export async function openRow(page: Page, path: string): Promise<void> {
  const row = `[role=treeitem]:has([title="${path}"])`;
  const folders = path.split("/").slice(0, -1);

  for (let at = 0; at < folders.length; at += 1) {
    const title = folders.slice(0, at + 1).join("/");
    const folderRow = `[role=treeitem]:has([title="${title}"])`;

    await page.locator(folderRow).first().waitFor();

    if ((await page.locator(row).count()) === 0) {
      await page.click(folderRow);
    }
  }

  await page.locator(row).first().waitFor();
  await page.click(row);
  await page.locator(".file-viewer-code").waitFor();
}

export async function sample(
  page: Page,
  arm: EditorArm,
  act: () => Promise<void>,
): Promise<KeyPaint> {
  await page.evaluate(armEditorPaint, arm);
  await act();

  return page.evaluate(editorPaintResult);
}

export async function closeEditor(page: Page): Promise<void> {
  await page.getByRole("button", { name: /^(Done|Close editor)$/ }).click();

  const discard = page.getByRole("button", { name: "Discard", exact: true });

  if (await discard.isVisible()) {
    await discard.click();
  }

  await page.locator(".fe-input").waitFor({ state: "detached" });
}
