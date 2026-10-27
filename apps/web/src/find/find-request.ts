import { fetchMatches, type FindOutcome, type FindSource } from "./find-fetch.ts";

/* typing pause that earns the quick loaded-rows count */
const INTERIM_MS = 16;

export function createFindRequest(
  source: FindSource,
  conversationId: string,
  apply: (outcome: FindOutcome) => void,
): {
  start(text: string, delay: number, interim?: () => void): void;
  cancel(): void;
} {
  let controller: AbortController | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let interimTimer: ReturnType<typeof setTimeout> | undefined;

  function cancel(): void {
    clearTimeout(timer);
    clearTimeout(interimTimer);
    controller?.abort();
    controller = null;
  }

  return {
    cancel,
    start(text, delay, interim) {
      cancel();

      const active = new AbortController();

      controller = active;

      if (interim) {
        interimTimer = setTimeout(interim, Math.min(INTERIM_MS, delay));
      }

      timer = setTimeout(async () => {
        const outcome = await fetchMatches(source, conversationId, text, active.signal);

        if (!active.signal.aborted && outcome !== null) {
          clearTimeout(interimTimer);
          apply(outcome);
        }
      }, delay);
    },
  };
}
