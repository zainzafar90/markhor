import { useSyncExternalStore } from "react";

export const LIVE_MAX_LINES = 200;
export const LIVE_MAX_CHARS = 64 * 1024;
export const LIVE_SHOWN_LINES = 6;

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

  return joined.length > LIVE_MAX_CHARS ? joined.slice(-LIVE_MAX_CHARS) : joined;
}

/* lines the row shows */
export function shownLines(text: string): string {
  const lines = text.replace(/\n$/, "").split("\n");

  return lines.slice(-LIVE_SHOWN_LINES).join("\n");
}

export function withLiveOutput(outputs: LiveOutputs, frame: LiveOutputFrame): LiveOutputs {
  const key = keyOf(frame.run_id, frame.tool_id);
  const before = frame.replace ? "" : (outputs.get(key) ?? "");

  return new Map(outputs).set(key, capLiveText(before + frame.text));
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
  tail(runId: string, toolId: string): string | undefined;
  subscribe(listener: () => void): () => void;
};

export function createLiveOutputStore(): LiveOutputStore {
  let outputs = NONE;
  const listeners = new Set<() => void>();

  function set(next: LiveOutputs): void {
    if (next !== outputs) {
      outputs = next;
      listeners.forEach((listener) => listener());
    }
  }

  return {
    apply: (frame) => set(withLiveOutput(outputs, frame)),
    clearTool: (runId, toolId) => set(withoutLiveTool(outputs, runId, toolId)),
    clearRun: (runId) => set(withoutLiveRun(outputs, runId)),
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
