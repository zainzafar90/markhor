type OpenChat = { conversationId: string; click: boolean; timeoutMs?: number };

export async function openChatInPage(args: OpenChat): Promise<number> {
  const selector = `.transcript[data-conversation-id="${args.conversationId}"][data-phase="ready"]`;
  const ready = (): boolean => document.querySelector(`${selector} .transcript-row`) !== null;
  let started = 0;

  if (args.click) {
    const find = (): HTMLButtonElement | null =>
      document.querySelector<HTMLButtonElement>(
        `:is(.conversation-row, .deck-card-open)[data-conversation-id="${args.conversationId}"]`,
      );
    let row = find();

    /* chat may be on the other pill */
    if (!row) {
      const other = document.querySelector<HTMLButtonElement>(
        ".deck-pills button:not([aria-pressed='true'])",
      );

      other?.click();
      await new Promise((resolve) => requestAnimationFrame(resolve));
      await new Promise((resolve) => requestAnimationFrame(resolve));
      row = find();
    }

    if (!row) {
      throw new Error(`no sidebar row for ${args.conversationId}`);
    }

    started = performance.now();
    row.click();
  }

  if (!ready()) {
    await new Promise<void>((resolve, reject) => {
      const timer = setTimeout(() => {
        observer.disconnect();
        reject(new Error(`transcript ${args.conversationId} not ready`));
      }, args.timeoutMs ?? 30_000);
      const observer = new MutationObserver(() => {
        if (ready()) {
          observer.disconnect();
          clearTimeout(timer);
          resolve();
        }
      });

      observer.observe(document.body, {
        subtree: true,
        childList: true,
        characterData: true,
        attributes: true,
      });
    });
  }

  await new Promise<void>((resolve) => {
    requestAnimationFrame(() => {
      const channel = new MessageChannel();

      channel.port1.addEventListener("message", () => resolve(), { once: true });
      channel.port1.start();
      channel.port2.postMessage(null);
    });
  });

  return performance.now() - started;
}

export async function loadOlderInPage(timeoutMs: number): Promise<number> {
  const transcript = document.querySelector<HTMLElement>(".transcript");

  if (!transcript) {
    throw new Error("no .transcript element");
  }

  const loaded = (): number => Number(transcript.dataset["loadedBlocks"] ?? 0);
  const before = loaded();
  const deadline = performance.now() + timeoutMs;

  transcript.scrollTop = 0;
  transcript.dispatchEvent(new Event("scroll"));

  while (loaded() === before && performance.now() < deadline) {
    await new Promise((resolve) => setTimeout(resolve, 50));
  }

  return loaded();
}

type ScrollRun = {
  frames: number;
  startedAt: number;
  endedAt: number;
  distancePx: number;
  firstIndex: number;
  lastIndex: number;
};

export async function scrollUpInPage(args: {
  seconds: number;
  stopPx: number;
}): Promise<ScrollRun> {
  const transcript = document.querySelector<HTMLElement>(".transcript");

  if (!transcript) {
    throw new Error("no .transcript element");
  }

  const topIndex = (): number => {
    const top = transcript.getBoundingClientRect().top;
    const rows = [...transcript.querySelectorAll<HTMLElement>(".transcript-row")];
    const visible = rows.filter((row) => row.getBoundingClientRect().bottom > top);

    return Math.min(...visible.map((row) => Number(row.dataset["index"] ?? Infinity)));
  };

  transcript.scrollTop = transcript.scrollHeight;
  await new Promise((resolve) => setTimeout(resolve, 500));

  const firstIndex = topIndex();
  const startTop = transcript.scrollTop;
  const startedAt = performance.now();
  const budget = args.seconds * 1000;
  let last = startedAt;
  let frames = 0;

  await new Promise<void>((resolve) => {
    const step = (now: number): void => {
      const remaining = transcript.scrollTop - args.stopPx;
      const timeLeft = budget - (now - startedAt);

      frames += 1;

      if (timeLeft <= 0 || remaining <= 0) {
        resolve();
        return;
      }

      transcript.scrollTop -= remaining * Math.min(1, (now - last) / timeLeft);
      last = now;
      requestAnimationFrame(step);
    };

    requestAnimationFrame(step);
  });

  return {
    frames,
    startedAt,
    endedAt: performance.now(),
    distancePx: startTop - transcript.scrollTop,
    firstIndex,
    lastIndex: topIndex(),
  };
}
