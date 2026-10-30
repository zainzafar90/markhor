import type { WatchedHandlers, WatchedPort } from "./watched-worker-link.ts";

/* the page side of a module worker: replies, errors and unreadable messages */
export function watchedPort<Req, Res>(
  worker: Worker,
  handlers: WatchedHandlers<Res>,
  label: string,
): WatchedPort<Req> {
  worker.addEventListener("message", (event: MessageEvent<Res>) => {
    handlers.onResponse(event.data);
  });
  worker.addEventListener("error", (event) => {
    event.preventDefault();
    console.warn(`markhor: ${label} crashed`, event.message);
    handlers.onCrash(event.message || `${label} error`);
  });
  worker.addEventListener("messageerror", () => {
    handlers.onCrash(`unreadable ${label} message`);
  });

  return {
    send: (request) => worker.postMessage(request, { transfer: [] }),
    terminate: () => worker.terminate(),
  };
}
