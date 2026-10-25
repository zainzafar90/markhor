import type { ParseInput, ParseRequest, ParseResponse } from "./markdown-protocol.ts";
import type { MdDocument } from "./markdown-tree.ts";

export type WorkerPort = { post(request: ParseRequest): void; terminate(): void };

export type WorkerHandlers = {
  onResponse(response: ParseResponse): void;
  onCrash(reason: string): void;
};

export type SpawnWorker = (handlers: WorkerHandlers) => WorkerPort;

export type ParseOutcome =
  | { kind: "parsed"; doc: MdDocument; bytes: number }
  | { kind: "failed"; message: string };

export type WorkerLink = {
  parse(input: ParseInput, done: (outcome: ParseOutcome) => void): void;
  restarts(): number;
};

export type WorkerLinkOptions = {
  spawn: SpawnWorker;
  timeoutMs: number;
  maxAttempts: number;
  onIssue(message: string): void;
};

type Pending = { input: ParseInput; attempts: number; done(outcome: ParseOutcome): void };

/* one worker; a crash or hang restarts it */
export function createWorkerLink(options: WorkerLinkOptions): WorkerLink {
  const pending = new Map<number, Pending>();
  let port: WorkerPort | null = null;
  let watchdog: ReturnType<typeof setTimeout> | null = null;
  let nextId = 1;
  let restarts = 0;

  function armWatchdog(): void {
    if (watchdog !== null) {
      clearTimeout(watchdog);
      watchdog = null;
    }

    if (pending.size > 0) {
      watchdog = setTimeout(() => crash(port, "worker timed out"), options.timeoutMs);
    }
  }

  function connect(): WorkerPort {
    const spawned: WorkerPort = options.spawn({
      onResponse: (response) => {
        if (spawned === port) {
          answer(response);
        }
      },
      onCrash: (reason) => crash(spawned, reason),
    });

    port = spawned;

    return spawned;
  }

  function answer(response: ParseResponse): void {
    const request = pending.get(response.id);

    if (!request) {
      return;
    }

    pending.delete(response.id);
    armWatchdog();

    if (response.kind === "parsed") {
      request.done({ kind: "parsed", doc: response.doc, bytes: response.bytes });
      return;
    }

    options.onIssue(
      `markdown parse failed (${request.input.text.length} chars): ${response.message}`,
    );
    request.done({ kind: "failed", message: response.message });
  }

  function crash(crashed: WorkerPort | null, reason: string): void {
    if (crashed === null || crashed !== port) {
      return;
    }

    crashed.terminate();
    port = null;
    restarts += 1;
    options.onIssue(`markdown worker restarted: ${reason}`);

    const retry = [...pending].filter(([id, request]) => {
      request.attempts += 1;

      if (request.attempts <= options.maxAttempts) {
        return true;
      }

      pending.delete(id);
      request.done({ kind: "failed", message: `markdown worker gave up: ${reason}` });

      return false;
    });

    if (retry.length > 0) {
      const fresh = connect();

      retry.forEach(([id, request]) => fresh.post({ id, ...request.input }));
    }

    armWatchdog();
  }

  return {
    parse(input, done) {
      const id = nextId;

      nextId += 1;
      pending.set(id, { input, attempts: 1, done });
      (port ?? connect()).post({ id, ...input });

      if (pending.size === 1) {
        armWatchdog();
      }
    },
    restarts: () => restarts,
  };
}
