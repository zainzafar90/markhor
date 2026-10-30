import type { KeyPaint } from "./page-probe.ts";

declare global {
  interface Window {
    markhorPopoverMutations?: { count: number; stop(): void };
  }
}

/* runs in the page: select in the newest reply, then time the popover painted */
export async function selectAndMeasure(): Promise<KeyPaint> {
  const bench = window.markhorBench;
  const replies = document.querySelectorAll(".assistant-text");
  const reply = replies[replies.length - 1] ?? null;
  const walker = reply ? document.createTreeWalker(reply, NodeFilter.SHOW_TEXT) : null;
  let text = walker?.nextNode() ?? null;

  while (text && (text.textContent ?? "").trim().length < 20) {
    text = walker?.nextNode() ?? null;
  }

  if (!bench || !text?.parentElement) {
    throw new Error("no bench probe or no text in the newest reply");
  }

  text.parentElement.scrollIntoView({ block: "center" });
  await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));

  const range = document.createRange();

  range.setStart(text, 0);
  range.setEnd(text, Math.min(40, text.textContent?.length ?? 0));

  const selection = window.getSelection();
  const start = performance.now();

  selection?.removeAllRanges();
  selection?.addRange(range);

  for (let frame = 0; frame < 600; frame += 1) {
    const stamp = await bench.paint();

    if (document.querySelector(".reply-popover")) {
      return bench.keyPaint(start, 0, stamp);
    }
  }

  throw new Error("no popover after the selection");
}

export function clearSelection(): void {
  window.getSelection()?.removeAllRanges();
}

/* mean ms of a selectionchange while the caret sits in the composer */
export function selectionChangeCost(events: number): number {
  const box = document.querySelector<HTMLTextAreaElement>(".composer-input");

  if (!box) {
    throw new Error("no .composer-input");
  }

  box.focus();
  box.setSelectionRange(0, 0);

  const started = performance.now();

  for (let index = 0; index < events; index += 1) {
    document.dispatchEvent(new Event("selectionchange"));
  }

  return (performance.now() - started) / events;
}

/* the popover layer's added or removed nodes from now on */
export function watchPopoverMutations(): void {
  const seen = { count: 0, stop: () => observer.disconnect() };
  const observer = new MutationObserver((records) => {
    for (const record of records) {
      const nodes = [...record.addedNodes, ...record.removedNodes];

      if (nodes.some((node) => node instanceof Element && node.matches(".reply-layer"))) {
        seen.count += 1;
      }
    }
  });

  observer.observe(document.body, { childList: true, subtree: true });
  window.markhorPopoverMutations = seen;
}

export function readPopoverMutations(): number {
  const seen = window.markhorPopoverMutations;

  if (!seen) {
    throw new Error("watchPopoverMutations was not called");
  }

  seen.stop();
  return seen.count;
}
