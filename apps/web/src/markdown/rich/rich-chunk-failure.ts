type Listener = () => void;

const listeners = new Set<Listener>();
let failed = false;

/* failed chunks stay failed until reload */
export const chunkFailure = {
  failed: (): boolean => failed,
  subscribe(listener: Listener): () => void {
    listeners.add(listener);

    return () => void listeners.delete(listener);
  },
};

export function reportingLoad<T>(load: () => Promise<T>): () => Promise<T> {
  return () =>
    load().catch((error: unknown) => {
      console.warn("markhor: a rich view could not load; showing the plain content", error);
      failed = true;
      listeners.forEach((listener) => listener());

      throw error;
    });
}
