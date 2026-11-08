export type SaveSlot<P> = { inflight: P | null; queued: P | null; error: string | null };

/* resolves to failure text, or null once saved */
export type SendSave<P> = (patch: P) => Promise<string | null>;

export type SaveQueue<P> = {
  read(key: string): SaveSlot<P>;
  failed(): boolean;
  save(key: string, patch: P, send: SendSave<P>): void;
  subscribe(listener: () => void): () => void;
};

const IDLE = { inflight: null, queued: null, error: null } as const;

/* per-key saves run serially; slots outlive screens */
export function createSaveQueue<P>(merge: (older: P, newer: P) => P): SaveQueue<P> {
  const slots = new Map<string, SaveSlot<P>>();
  const listeners = new Set<() => void>();

  function read(key: string): SaveSlot<P> {
    return slots.get(key) ?? IDLE;
  }

  function failed(): boolean {
    return [...slots.values()].some((slot) => slot.error !== null);
  }

  function write(key: string, slot: SaveSlot<P>): void {
    slots.set(key, slot);

    for (const listener of listeners) {
      listener();
    }
  }

  function start(key: string, patch: P, send: SendSave<P>, error: string | null): void {
    write(key, { inflight: patch, queued: null, error });
    void send(patch).then((failure) => {
      const next = read(key).queued;
      const kept = error ?? failure;

      if (next === null) {
        write(key, { inflight: null, queued: null, error: kept });
        return;
      }

      start(key, next, send, kept);
    });
  }

  function save(key: string, patch: P, send: SendSave<P>): void {
    const slot = read(key);

    if (slot.inflight === null) {
      start(key, patch, send, null);
      return;
    }

    const queued = slot.queued === null ? patch : merge(slot.queued, patch);

    write(key, { ...slot, queued });
  }

  function subscribe(listener: () => void): () => void {
    listeners.add(listener);

    return () => listeners.delete(listener);
  }

  return { read, failed, save, subscribe };
}
