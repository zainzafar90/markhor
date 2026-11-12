import { loadConditionalChunks } from "./chunks/conditional-chunks.ts";
import { warmAllPanes } from "./pane-chunks.ts";

const IDLE_FALLBACK_MS = 500;

function fetchDeferredChunks(): void {
  Promise.all([
    import("./chunks/palette-scoped.tsx"),
    import("../palette/command-palette.tsx"),
    import("../approvals/approval-card.tsx"),
    import("../questions/question-card.tsx"),
    import("../transcript/run/recovery-note.tsx"),
    import("../deck/peek/deck-peek.tsx"),
    import("../find/find-bar.tsx"),
    import("../deck/wall/deck-wall.tsx"),
    loadConditionalChunks(),
    warmAllPanes(),
  ]).catch((error: unknown) => console.warn("markhor: a deferred chunk failed to load", error));
}

/* off first paint; fetched when page idles */
export function prefetchDeferredChunks(): () => void {
  if (typeof window.requestIdleCallback === "function") {
    const handle = window.requestIdleCallback(fetchDeferredChunks, {
      timeout: IDLE_FALLBACK_MS * 4,
    });

    return () => window.cancelIdleCallback(handle);
  }

  const timer = window.setTimeout(fetchDeferredChunks, IDLE_FALLBACK_MS);

  return () => window.clearTimeout(timer);
}
