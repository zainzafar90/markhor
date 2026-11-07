import type { CodeLine } from "../markdown/parse/markdown-tree.ts";
import { watchedPort } from "../workers/watched-worker-port.ts";
import { createWatchedWorker } from "../workers/watched-worker-link.ts";
import type { HighlightRequest, HighlightResponse } from "./highlight-protocol.ts";

const HIGHLIGHT_TIMEOUT_MS = 5_000;

type Waiting = { resolve(lines: CodeLine[]): void; reject(error: Error): void };

const worker = createWatchedWorker<HighlightRequest, HighlightResponse, Waiting>({
  spawn: (handlers) =>
    watchedPort<HighlightRequest, HighlightResponse>(
      new Worker(new URL("../workers/file-highlight.worker.ts", import.meta.url), {
        type: "module",
      }),
      handlers,
      "file highlight worker",
    ),
  timeoutMs: HIGHLIGHT_TIMEOUT_MS,
  stallReason: "file highlighting stalled",
  onAnswer: (waiting, response) => waiting.resolve(response.lines),
  onLost: (lost, reason) => {
    for (const { entry } of lost) {
      entry.reject(new Error(reason));
    }
  },
});

export function highlightInWorker(text: string, language: string | null): Promise<CodeLine[]> {
  return new Promise((resolve, reject) => {
    try {
      worker.submit({ resolve, reject }, (id) => ({ id, text, language }));
    } catch (error) {
      reject(error instanceof Error ? error : new Error("file highlight worker unavailable"));
    }
  });
}
