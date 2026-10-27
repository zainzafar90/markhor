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
  /* oldest first; the worker is already terminated and a new one starts on the next submit */
  onLost(lost: readonly LostEntry<Entry>[], reason: string, cause: "crashed" | "stalled"): void;
};

export type WatchedWorker<Req, Entry> = {
  /* throws when the worker cannot start or take the request; nothing stays registered */
  submit(entry: Entry, build: (id: number) => Req): void;
  /* a lost entry sent again under its own id */
  resubmit(id: number, entry: Entry, request: Req): void;
};

/* one worker, answered in order; the oldest request owns the deadline */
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

  /* a late message from a worker already replaced is ignored */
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
