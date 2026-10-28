export type Gated<T> = { ran: true; value: T } | { ran: false };

/* one task at a time; a second is refused, not queued */
export function createGate() {
  let running = false;

  return {
    busy: (): boolean => running,
    async run<T>(task: () => Promise<T>): Promise<Gated<T>> {
      if (running) {
        return { ran: false };
      }

      running = true;

      try {
        return { ran: true, value: await task() };
      } finally {
        running = false;
      }
    },
  };
}
