import { useSyncExternalStore } from "react";

export const LIVE_MAX_LINES = 200;
export const LIVE_MAX_CHARS = 64 * 1024;
export const LIVE_SHOWN_LINES = 6;
export const FINISHED_TOOL_LIMIT = 500;
const FINISHED_RUN_LIMIT = 50;

export type LiveOutputFrame = {
  run_id: string;
  tool_id: string;
  text: string;
  /* a joining viewer's catch-up, not an addition */
  replace: boolean;
};

export type LiveOutputs = ReadonlyMap<string, string>;

const NONE: LiveOutputs = new Map();

function keyOf(runId: string, toolId: string): string {
  return `${runId}|${toolId}`;
}

/* last lines within both limits */
export function capLiveText(text: string): string {
  const lines = text.split("\n");
  const kept = lines.length > LIVE_MAX_LINES + 1 ? lines.slice(-(LIVE_MAX_LINES + 1)) : lines;
  const joined = kept.join("\n");

  if (joined.length <= LIVE_MAX_CHARS) {
    return joined;
  }

  const cut = joined.slice(-LIVE_MAX_CHARS);

  if (joined[joined.length - LIVE_MAX_CHARS - 1] === "\n") {
    return cut;
  }

  /* half a line may hide its key */
  const lineEnd = cut.indexOf("\n");

  return lineEnd === -1 ? "" : cut.slice(lineEnd + 1);
}

/* start of the last line */
function lineStart(text: string): number {
  let at = text.length - 1;

  while (at > 0 && text[at - 1] !== "\n" && text[at - 1] !== "\r") {
    at -= 1;
  }

  return at;
}

/* \r lines yield to the next line */
export function foldProgress(base: string, add: string): string {
  let text = base;

  for (const part of add.match(/[^\r\n]*(?:\r|\n)|[^\r\n]+$/g) ?? []) {
    if (text.endsWith("\r")) {
      if (part === "\n") {
        text = `${text.slice(0, -1)}\n`;
        continue;
      }

      text = text.slice(0, lineStart(text));
    }

    text += part;
  }

  return text;
}

function remember(seen: Set<string>, value: string, limit: number): void {
  seen.delete(value);
  seen.add(value);

  const oldest = seen.values().next().value;

  if (seen.size > limit && oldest !== undefined) {
    seen.delete(oldest);
  }
}

/* lines the row shows */
export function shownLines(text: string): string {
  const lines = text.replace(/[\r\n]$/, "").split("\n");

  return lines.slice(-LIVE_SHOWN_LINES).join("\n");
}

export function withLiveOutput(outputs: LiveOutputs, frame: LiveOutputFrame): LiveOutputs {
  const key = keyOf(frame.run_id, frame.tool_id);
  const before = frame.replace ? "" : (outputs.get(key) ?? "");

  return new Map(outputs).set(key, capLiveText(foldProgress(before, frame.text)));
}

export function withoutLiveTool(outputs: LiveOutputs, runId: string, toolId: string): LiveOutputs {
  const key = keyOf(runId, toolId);

  if (!outputs.has(key)) {
    return outputs;
  }

  const next = new Map(outputs);

  next.delete(key);
  return next;
}

export function withoutLiveRun(outputs: LiveOutputs, runId: string): LiveOutputs {
  const prefix = `${runId}|`;
  const kept = [...outputs].filter(([key]) => !key.startsWith(prefix));

  return kept.length === outputs.size ? outputs : new Map(kept);
}

export type LiveOutputStore = {
  apply(frame: LiveOutputFrame): void;
  clearTool(runId: string, toolId: string): void;
  clearRun(runId: string): void;
  reset(): void;
  tail(runId: string, toolId: string): string | undefined;
  subscribe(listener: () => void): () => void;
};

export function createLiveOutputStore(): LiveOutputStore {
  let outputs = NONE;
  const doneTools = new Set<string>();
  const doneRuns = new Set<string>();
  const listeners = new Set<() => void>();

  function set(next: LiveOutputs): void {
    if (next !== outputs) {
      outputs = next;
      listeners.forEach((listener) => listener());
    }
  }

  return {
    apply(frame) {
      if (!doneRuns.has(frame.run_id) && !doneTools.has(keyOf(frame.run_id, frame.tool_id))) {
        set(withLiveOutput(outputs, frame));
      }
    },
    clearTool(runId, toolId) {
      remember(doneTools, keyOf(runId, toolId), FINISHED_TOOL_LIMIT);
      set(withoutLiveTool(outputs, runId, toolId));
    },
    clearRun(runId) {
      remember(doneRuns, runId, FINISHED_RUN_LIMIT);
      set(withoutLiveRun(outputs, runId));
    },
    reset() {
      doneTools.clear();
      doneRuns.clear();
      set(outputs.size === 0 ? outputs : NONE);
    },
    tail: (runId, toolId) => outputs.get(keyOf(runId, toolId)),
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}

/* one per page; never persisted */
export const liveOutput = createLiveOutputStore();

export function useLiveTail(runId: string | null, toolId: string | null): string | undefined {
  return useSyncExternalStore(liveOutput.subscribe, () =>
    runId === null || toolId === null ? undefined : liveOutput.tail(runId, toolId),
  );
}
