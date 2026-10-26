import { lazy, type ComponentType, type LazyExoticComponent } from "react";

export type ChunkLoader<P> = () => Promise<{ default: ComponentType<P> }>;

/* React keeps a rejected import for good; a new lazy tries again */
export function retryableChunk<P extends object>(
  load: ChunkLoader<P>,
): { component(): LazyExoticComponent<ComponentType<P>>; renew(): void } {
  let current = lazy(load);

  return {
    component: () => current,
    renew() {
      current = lazy(load);
    },
  };
}
