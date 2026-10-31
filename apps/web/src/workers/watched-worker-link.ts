export type WatchedPort<Req> = { send(request: Req): void; terminate(): void };

export type WatchedHandlers<Res> = {
  onResponse(response: Res): void;
  onCrash(reason: string): void;
};

export type LostEntry<Entry> = { id: number; entry: Entry };

export type WatchedOptions<Req, Res, Entry> = {
  spawn(handlers: WatchedHandlers<Res>): WatchedPort<Req>;
  timeoutMs: number;
  stallReason: string;
  onAnswer(entry: Entry, response: Res): void;
  /* oldest first; worker is already terminated */
  onLost(lost: readonly LostEntry<Entry>[], reason: string, cause: "crashed" | "stalled"): void;
};

export type WatchedWorker<Req, Entry> = {
  /* throws if worker cannot take it; nothing registered */
  submit(entry: Entry, build: (id: number) => Req): void;
  resubmit(id: number, entry: Entry, request: Req): void;
};

/* answered in order; oldest request owns the deadline */
export function createWatchedWorker<Req, Res extends { id: number }, Entry>(
  options: WatchedOptions<Req, Res, Entry>,
): WatchedWorker<Req, Entry> {
  const waiting = new Map<number, Entry>();
  let port: WatchedPort<Req> | null = null;
  let watchdog: ReturnType<typeof setTimeout> | null = null;
  let nextId = 1;

  function disarm(): void {
    if (watchdog !== null) {
      clearTimeout(watchdog);
      watchdog = null;
    }
  }

  function arm(): void {
    disarm();

    if (waiting.size > 0) {
      watchdog = setTimeout(() => lose(options.stallReason, "stalled"), options.timeoutMs);
    }
  }

  function lose(reason: string, cause: "crashed" | "stalled"): void {
    disarm();
    port?.terminate();
    port = null;

    const lost = [...waiting].map(([id, entry]) => ({ id, entry }));

    waiting.clear();
    options.onLost(lost, reason, cause);
    arm();
  }

  function answer(response: Res): void {
    const entry = waiting.get(response.id);

    if (entry === undefined) {
      return;
    }

    waiting.delete(response.id);
    arm();
    options.onAnswer(entry, response);
  }

  /* late messages from a replaced worker are ignored */
  function connect(): WatchedPort<Req> {
    const spawned: WatchedPort<Req> = options.spawn({
      onResponse: (response) => {
        if (spawned === port) {
          answer(response);
        }
      },
      onCrash: (reason) => {
        if (spawned === port) {
          lose(reason, "crashed");
        }
      },
    });

    port = spawned;

    return spawned;
  }

  function place(id: number, entry: Entry, request: Req): void {
    waiting.set(id, entry);

    try {
      (port ?? connect()).send(request);
    } catch (error) {
      waiting.delete(id);
      throw error;
    }

    if (watchdog === null) {
      arm();
    }
  }

  return {
    submit(entry, build) {
      const id = nextId;

      nextId += 1;
      place(id, entry, build(id));
    },
    resubmit: place,
  };
}
