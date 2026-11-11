export const MOCK = "?mock=1";
export const CALM = [720, 420];
/* over the empty top bar, off every list */
export const PARK = [1000, 20];

export async function pickChat(page, title) {
  const card = page.getByRole("button", { name: new RegExp(`^${title}`) }).first();

  if ((await card.count()) === 0) {
    await page.getByRole("button", { name: /^Shelf/ }).click();
  }

  await page.getByRole("button", { name: new RegExp(`^${title}`) }).first().click();
  await page.mouse.move(...CALM);
  await page.waitForTimeout(600);
}

export async function openPanel(page, tab) {
  const target = page.getByRole("tab", { name: tab });

  /* open state persists in storage across steps */
  if (!(await target.isVisible())) {
    await page.getByRole("button", { name: "Session panel", exact: true }).click();
  }

  await target.click();
  await page.waitForTimeout(600);
}

export async function sendText(page, text) {
  await page.getByRole("combobox").last().fill(text);
  await page.keyboard.press("Enter");
}

export async function viaPalette(page, label) {
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await page.getByRole("dialog").getByRole("combobox").first().fill(label);
  await page.waitForTimeout(300);
  await page.keyboard.press("Enter");
  await page.waitForTimeout(800);
}

export async function newChatWith(page, text) {
  await page.getByRole("button", { name: "New chat", exact: true }).first().click();
  await sendText(page, text);
  await page.waitForTimeout(2500);
}

/* the header overflow is a details/summary */
export const headerMore = (page) => page.locator('summary[aria-label="More chat actions"]');

/* run ends when the stop button leaves */
export async function waitIdle(page) {
  await page.getByRole("button", { name: /^Stop/ }).waitFor({ state: "detached", timeout: 30_000 });
  await page.waitForTimeout(800);
}
