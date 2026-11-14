import type { ComponentType, ReactNode } from "react";

import { lazyWarm } from "./lazy/lazy-warm.ts";

type PaneOptions = { label?: string; fallback?: ReactNode };

/* failed import: Retry, then Reload */
export function lazyPane<M, P extends object>(
  load: () => Promise<M>,
  pick: (module: M) => ComponentType<P>,
  options: PaneOptions = {},
): ComponentType<P> {
  return lazyWarm<P>(() => load().then(pick), {
    label: options.label ?? "a lazy piece",
    quiet: true,
    fallback: options.fallback,
  }).Pane;
}
