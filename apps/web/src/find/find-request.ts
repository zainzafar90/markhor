import { fetchMatches, type FindOutcome, type FindSource } from "./find-fetch.ts";

export function createFindRequest(
  source: FindSource,
  conversationId: string,
  apply: (outcome: FindOutcome) => void,
): {
  start(text: string, delay: number, onSend?: () => void): void;
  cancel(): void;
} {
  let controller: AbortController | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;

  function cancel(): void {
    clearTimeout(timer);
    controller?.abort();
    controller = null;
  }

  return {
    cancel,
    start(text, delay, onSend) {
      cancel();

      const active = new AbortController();

      controller = active;
      timer = setTimeout(async () => {
        const pending = fetchMatches(source, conversationId, text, active.signal);

        /* after the request leaves: the scan never delays it */
        onSend?.();

        const outcome = await pending;

        if (!active.signal.aborted && outcome !== null) {
          apply(outcome);
        }
      }, delay);
    },
  };
}
