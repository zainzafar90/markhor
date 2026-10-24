/* in page, self-contained: click at a frame's start; ms until the chat paints */
export async function switchInFrameInPage(conversationId: string): Promise<number> {
  const selector =
    `.transcript[data-conversation-id="${conversationId}"][data-phase="ready"] ` +
    ".transcript-row";
  const row = document.querySelector<HTMLButtonElement>(
    `.conversation-row[data-conversation-id="${conversationId}"]`,
  );
  const channel = new MessageChannel();
  const painted: Array<() => void> = [];

  channel.port1.addEventListener("message", () => painted.shift()?.());
  channel.port1.start();

  if (!row) {
    throw new Error(`no sidebar row for ${conversationId}`);
  }

  /* Chrome delivers input at a frame's start */
  await new Promise((resolve) => requestAnimationFrame(resolve));

  const started = performance.now();

  row.click();

  /* a task posted now runs after this frame's paint */
  await new Promise<void>((resolve) => {
    painted.push(resolve);
    channel.port2.postMessage(null);
  });

  if (document.querySelector(selector) === null) {
    await new Promise<void>((resolve) => {
      const observer = new MutationObserver(() => {
        if (document.querySelector(selector) !== null) {
          observer.disconnect();
          resolve();
        }
      });

      observer.observe(document.body, { subtree: true, childList: true, attributes: true });
    });
    await new Promise((resolve) => requestAnimationFrame(resolve));
    await new Promise<void>((resolve) => {
      painted.push(resolve);
      channel.port2.postMessage(null);
    });
  }

  channel.port1.close();

  return performance.now() - started;
}
