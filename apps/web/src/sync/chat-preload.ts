export const PRELOAD_DELAY_MS = 120;
export const PRELOAD_CONCURRENCY = 2;

export type PreloadClock = {
  setTimeout(run: () => void, ms: number): unknown;
  clearTimeout(handle: unknown): void;
};

export type ChatPreloader = {
  hover(conversationId: string): void;
  leave(conversationId: string): void;
  dispose(): void;
};

export type PreloaderOptions = {
  load(conversationId: string): Promise<void>;
  clock: PreloadClock;
  delayMs?: number;
  concurrency?: number;
};

/* hover or focus a row a moment to start its load */
export function createChatPreloader(options: PreloaderOptions): ChatPreloader {
  const { clock } = options;
  const delayMs = options.delayMs ?? PRELOAD_DELAY_MS;
  const concurrency = options.concurrency ?? PRELOAD_CONCURRENCY;
  const timers = new Map<string, unknown>();
  const queued: string[] = [];
  const running = new Set<string>();

  function pump(): void {
    while (running.size < concurrency) {
      const next = queued.shift();

      if (next === undefined) {
        return;
      }

      running.add(next);
      options
        .load(next)
        .catch((error: unknown) => console.warn("markhor: preload failed", error))
        .finally(() => {
          running.delete(next);
          pump();
        });
    }
  }

  return {
    hover(conversationId) {
      if (timers.has(conversationId) || running.has(conversationId)) {
        return;
      }

      if (queued.includes(conversationId)) {
        return;
      }

      const timer = clock.setTimeout(() => {
        timers.delete(conversationId);
        queued.push(conversationId);
        pump();
      }, delayMs);

      timers.set(conversationId, timer);
    },
    leave(conversationId) {
      const timer = timers.get(conversationId);
      const index = queued.indexOf(conversationId);

      if (timer !== undefined) {
        clock.clearTimeout(timer);
        timers.delete(conversationId);
      }

      if (index !== -1) {
        queued.splice(index, 1);
      }
    },
    dispose() {
      timers.forEach((timer) => clock.clearTimeout(timer));
      timers.clear();
      queued.length = 0;
    },
  };
}
