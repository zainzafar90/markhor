export type DeferredStop = { defer(stop: () => void): void; cancel(): void };

/* runs after this frame's resize observers have reported */
export function createDeferredStop(): DeferredStop {
  let timer: ReturnType<typeof setTimeout> | null = null;

  const cancel = (): void => {
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
  };

  const defer = (stop: () => void): void => {
    cancel();
    timer = setTimeout(() => {
      timer = null;
      stop();
    }, 0);
  };

  return { defer, cancel };
}
