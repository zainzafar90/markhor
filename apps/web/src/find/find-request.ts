import { fetchMatches, type FindOutcome, type FindSource } from "./find-fetch.ts";

/* typing pause that earns the quick loaded-rows count */
const INTERIM_MS = 16;

export function createFindRequest(
  source: FindSource,
  conversationId: string,
  apply: (outcome: FindOutcome) => void,
): {
  start(text: string, delay: number, interim?: () => void): void;
  /* repeats the live query now; none after cancel */
  restart(): void;
  cancel(): void;
} {
  let controller: AbortController | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let interimTimer: ReturnType<typeof setTimeout> | undefined;
  let live: string | null = null;

  function cancel(): void {
    live = null;
    clearTimeout(timer);
    clearTimeout(interimTimer);
    controller?.abort();
    controller = null;
  }

  function start(text: string, delay: number, interim?: () => void): void {
    cancel();
    live = text;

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
  }

  function restart(): void {
    if (live !== null) {
      start(live, 0);
    }
  }

  return { cancel, start, restart };
}
