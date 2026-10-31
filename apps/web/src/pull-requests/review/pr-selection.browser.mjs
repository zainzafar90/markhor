export async function selectionBrowserTest(page) {
  await page.evaluate(async () => {
    const { holdHandlers } = globalThis.reviewFixture;

    document.body.innerHTML = `<style>.diff-line { display:flex; height:40px; font:16px monospace } .diff-no { width:50px; user-select:none } .diff-text { white-space:pre }</style><div id="patch"></div>`;

    for (let index = 0; index < 3; index += 1) {
      const row = document.createElement("div");

      row.className = "diff-line";
      row.innerHTML = `<span class="diff-no">${index + 1}</span><span class="diff-text">const line${index} = true;</span>`;

      const handlers = holdHandlers(
        () => (document.body.dataset.head = String(index)),
        () => (document.body.dataset.anchor = String(index)),
      );

      for (const [name, handler] of Object.entries(handlers)) {
        row.addEventListener(name.slice(2).toLowerCase(), handler);
      }

      document.querySelector("#patch").append(row);
    }
  });

  const first = await page.locator(".diff-text").first().boundingBox();

  await page.mouse.move(first.x + 2, first.y + 8);
  await page.mouse.down();
  await page.mouse.move(first.x + 160, first.y + 8, { steps: 10 });
  await page.mouse.up();

  const native = await page.evaluate(() => ({
    text: getSelection().toString(),
    anchor: document.body.dataset.anchor,
  }));

  if (!native.text.includes("const") || native.anchor !== undefined) {
    throw new Error(`native text selection failed: ${JSON.stringify(native)}`);
  }

  await page.locator(".diff-text").first().click();

  if (await page.evaluate(() => document.body.dataset.anchor !== undefined)) {
    throw new Error("clicking code started a review");
  }

  const start = await page.locator(".diff-no").first().boundingBox();
  const end = await page.locator(".diff-no").last().boundingBox();

  await page.mouse.move(start.x + 10, start.y + 10);
  await page.mouse.down();
  await page.mouse.move(end.x + 10, end.y + 10, { steps: 10 });
  await page.mouse.up();

  const review = await page.evaluate(() => [
    document.body.dataset.anchor,
    document.body.dataset.head,
  ]);

  if (review.join(",") !== "0,2") {
    throw new Error(`gutter range selection failed: ${review}`);
  }

  return { native, review };
}
