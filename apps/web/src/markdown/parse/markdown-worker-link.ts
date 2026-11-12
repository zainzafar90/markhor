import {
  createWatchedWorker,
  type WatchedHandlers,
  type WatchedPort,
} from "../../workers/watched-worker-link.ts";
import type { Freeze, ParseHint, TailBase } from "../incremental/markdown-tail-types.ts";
import type { ParseInput, ParseRequest, ParseResponse } from "./markdown-protocol.ts";
import type { MdDocument } from "./markdown-tree.ts";

export type WorkerPort = WatchedPort<ParseRequest>;

export type WorkerHandlers = WatchedHandlers<ParseResponse>;

type SpawnWorker = (handlers: WorkerHandlers) => WorkerPort;

export type ParseOutcome =
  | { kind: "parsed"; doc: MdDocument; bytes: number; freeze?: Freeze }
  | { kind: "failed"; message: string };

export type WorkerLink = {
  parse(input: ParseInput, done: (outcome: ParseOutcome) => void, hint?: ParseHint): void;
  restarts(): number;
  forget?(key: string): void;
};

export type WorkerLinkOptions = {
  spawn: SpawnWorker;
  timeoutMs: number;
  maxAttempts: number;
  onIssue(message: string): void;
};

type Pending = {
  input: ParseInput;
  base: TailBase | undefined;
  attempts: number;
  done(outcome: ParseOutcome): void;
};

function requestOf(id: number, entry: Pending): ParseRequest {
  return entry.base === undefined
    ? { id, ...entry.input }
    : { id, ...entry.input, base: entry.base };
}

/* one worker; a crash or hang restarts it */
export function createWorkerLink(options: WorkerLinkOptions): WorkerLink {
  let restarts = 0;
  const worker = createWatchedWorker<ParseRequest, ParseResponse, Pending>({
    spawn: options.spawn,
    timeoutMs: options.timeoutMs,
    stallReason: "worker timed out",
    onAnswer(request, response) {
      if (response.kind === "parsed") {
        request.done({
          kind: "parsed",
          doc: response.doc,
          bytes: response.bytes,
          ...(response.freeze !== undefined && { freeze: response.freeze }),
        });
        return;
      }

      options.onIssue(
        `markdown parse failed (${request.input.text.length} chars): ${response.message}`,
      );
      request.done({ kind: "failed", message: response.message });
    },
    onLost(lost, reason) {
      restarts += 1;
      options.onIssue(`markdown worker restarted: ${reason}`);

      for (const { id, entry } of lost) {
        entry.attempts += 1;

        if (entry.attempts <= options.maxAttempts) {
          worker.resubmit(id, entry, requestOf(id, entry));
        } else {
          entry.done({ kind: "failed", message: `markdown worker gave up: ${reason}` });
        }
      }
    },
  });

  return {
    parse(input, done, hint) {
      const entry: Pending = { input, base: hint?.base, attempts: 1, done };

      worker.submit(entry, (id) => requestOf(id, entry));
    },
    restarts: () => restarts,
  };
}
