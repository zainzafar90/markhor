export async function quoteBrowserTest(page) {
  return page.evaluate(async () => {
    const { quoteFromRange } = globalThis.reviewFixture;
    const { temml } = globalThis.reviewFixture;
    const formula = document.createElement("span");

    formula.dataset.replySource = "x^2 + y^2";
    document.body.replaceChildren(formula);
    temml.render(formula.dataset.replySource, formula);

    const walker = document.createTreeWalker(formula, NodeFilter.SHOW_TEXT);
    const first = walker.nextNode();
    const range = document.createRange();

    range.setStart(first, 0);
    range.setEnd(first, first.length);

    const actual = quoteFromRange(range);

    if (actual !== "x^2 + y^2") {
      throw new Error(`inner formula quoted ${JSON.stringify(actual)}`);
    }

    return actual;
  });
}
