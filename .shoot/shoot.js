async (page) => {
  const cfg = {"width":1440,"height":900,"scheme":"dark","reduced":false};
  const dir = "/Users/zainzafar/projects/fun/markhor/.claude/worktrees/agent-aa493faaf74f68448/docs/evidence/2026-11-14-waiting-indicator";
  const tag = `${cfg.width}-${cfg.scheme}${cfg.reduced ? "-reduced" : ""}`;
  const log = [];
  await page.setViewportSize({ width: cfg.width, height: cfg.height });
  await page.emulateMedia({ colorScheme: cfg.scheme, reducedMotion: cfg.reduced ? "reduce" : "no-preference" });
  await page.goto("http://127.0.0.1:5793/?mock=1&delay=6000&latency=2500");
  await page.waitForTimeout(8000);
  const open = async (name) => {
    await page.getByText(name, { exact: true }).first().click();
    await page.waitForTimeout(6000);
  };
  const shot = async (name) => page.screenshot({ path: `${dir}/${tag}-${name}.png` });
  const line = () => page.locator(".activity-line").first();
  const until = async (fn, ms = 20000) => {
    const t = Date.now();
    while (Date.now() - t < ms) {
      if (await page.evaluate(fn)) return true;
      await page.waitForTimeout(100);
    }
    return false;
  };
  await open("Model picker polish");
  const box = page.getByPlaceholder("Message Claude Code…");
  await box.click();
  await box.fill("hello there");
  await page.evaluate(() => {
    window.__s = [];
    const y = (e) => { const t = document.querySelector(".transcript"); return e.getBoundingClientRect().top - t.getBoundingClientRect().top + t.scrollTop; };
    setInterval(() => {
      const rows = document.querySelectorAll(".transcript-row"); const l = document.querySelector(".activity-line");
      window.__t0 = window.__t0 || Date.now(); const tx = l ? l.innerText.replace(/\n/g," | ") : "-"; if (tx !== window.__lt) { window.__lt = tx; (window.__txt = window.__txt || []).push([Date.now() - window.__t0, tx]); }
      window.__s.push([rows.length, l ? Math.round(y(l)) : null, rows.length ? Math.round(y(rows[rows.length - 1])) : null, document.querySelector(".transcript").scrollTop]);
    }, 40);
  });
  await box.press("Enter");
  await page.waitForTimeout(300);
  log.push(["queued-visible", await page.locator(".activity-line .status-muted", { hasText: "Queued" }).count()]);
  await shot("1-queued");
  const ok2 = await page.waitForFunction(() => /thinking/.test(document.querySelector(".activity-line")?.innerText || ""), null, { timeout: 20000 }).then(() => true).catch(() => false);
  log.push(["thinking", ok2, await line().innerText()]);
  await shot("4-thinking");
  const ok3 = await page.waitForFunction(() => /thought for/.test(document.querySelector(".activity-line")?.innerText || ""), null, { timeout: 20000 }).then(() => true).catch(() => false);
  log.push(["thought", ok3, await line().innerText()]);
  await shot("5-thought");
  await until(() => document.querySelector(".activity-line .status-word"), 30000);
  await page.waitForTimeout(500);
  const rows0 = await page.locator(".transcript-row").count();
  const y0 = await line().evaluate((e) => e.getBoundingClientRect().top + scrollY);
  const sc0 = await page.evaluate(() => document.querySelector(".transcript").scrollTop);
  log.push(["word1", await page.locator(".status-word").innerText(), "lineTop", y0, "rows", rows0]);
  await shot("2-word-a");
  const w1 = await page.locator(".status-word").innerText();
  await page.waitForFunction((w) => document.querySelector(".status-word") && document.querySelector(".status-word").innerText !== w, w1, { timeout: 8000 }).catch(() => {});
  log.push(["word2", await page.locator(".status-word").innerText().catch(() => "-")]);
  await shot("3-word-b");
  await page.waitForFunction(() => /You said/.test(document.querySelector(".transcript")?.innerText || ""), null, { timeout: 25000 }).catch(() => {});
  await shot("6-after-first-text");
  const seq = await page.evaluate(() => window.__s);
  const hand = [];
  for (let i = 1; i < seq.length; i++) {
    if (seq[i][0] > seq[i - 1][0] && seq[i - 1][1] !== null) hand.push({ before: seq[i - 1], after: seq[i] });
  }
  log.push(["texts", JSON.stringify(await page.evaluate(() => window.__txt))]);
  log.push(["handover(rows,lineY,lastRowY,scroll)", JSON.stringify(hand)]);
  return log;
}
