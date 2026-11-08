import type { Block } from "../../contract/run/block-contract.ts";
import { activityItems, remembered, type ActivityItem } from "./activity-items.ts";
import type { ActivityBlock } from "./activity-wording.ts";
import { activityLabel } from "./activity-label.ts";
import { thoughtTail } from "./activity-text.ts";

type Tool = Extract<Block, { kind: "tool" }>;

const THOUGHT_LINES = 6;

export type ActivityView = {
  label: string;
  items: readonly ActivityItem[];
  thought: readonly string[];
};

type ActivityIndex = {
  remember(block: Block): void;
  read(runId: string | null): ActivityView;
  clear(): void;
};

type Tracked = {
  runId: string | null;
  maxOrdinal: number;
  running: Map<string, Tool>;
  recent: readonly ActivityBlock[];
  newest: Block | null;
};

const IDLE: ActivityView = { label: "Working", items: [], thought: [] };

function fresh(runId: string | null): Tracked {
  return { runId, maxOrdinal: 0, running: new Map(), recent: [], newest: null };
}

type Reply = Extract<Block, { kind: "assistant_text" }>;

function isActivity(block: Block): block is ActivityBlock | Reply {
  return block.kind === "tool" || block.kind === "reasoning" || block.kind === "assistant_text";
}

type ThoughtMemo = { read(newest: Block | null): readonly string[]; reset(): void };

/* thought only grows; id and length key it */
function createThoughtMemo(): ThoughtMemo {
  let last: { id: string; length: number; lines: readonly string[] } | null = null;

  return {
    read(newest) {
      if (newest?.kind !== "reasoning") {
        return [];
      }

      if (last?.id !== newest.block_id || last.length !== newest.text.length) {
        last = {
          id: newest.block_id,
          length: newest.text.length,
          lines: thoughtTail(newest.text, THOUGHT_LINES),
        };
      }

      return last.lines;
    },
    reset() {
      last = null;
    },
  };
}

function build(tracked: Tracked, thoughtOf: ThoughtMemo): ActivityView {
  const running = [...tracked.running.values()].toSorted((a, b) => a.ordinal - b.ordinal);
  const { newest } = tracked;

  return {
    label: activityLabel(running, newest),
    items: activityItems(tracked.recent, newest),
    thought: thoughtOf.read(newest),
  };
}

/* tracks newest run only; reads stay constant-cost */
export function createActivityIndex(): ActivityIndex {
  const thoughtOf = createThoughtMemo();
  let tracked = fresh(null);
  let version = 0;
  let cached: { version: number; view: ActivityView } | null = null;

  function track(block: ActivityBlock | Reply, runId: string): void {
    if (runId !== tracked.runId) {
      if (block.ordinal < tracked.maxOrdinal) {
        return;
      }

      tracked = fresh(runId);
    }

    tracked.maxOrdinal = Math.max(tracked.maxOrdinal, block.ordinal);

    if (block.kind === "tool") {
      if (block.is_error === null) {
        tracked.running.set(block.block_id, block);
      } else {
        tracked.running.delete(block.block_id);
      }
    }

    if (block.kind !== "assistant_text") {
      tracked.recent = remembered(tracked.recent, block);
    }

    if (tracked.newest === null || block.ordinal >= tracked.newest.ordinal) {
      tracked.newest = block;
    }

    version += 1;
  }

  return {
    remember(block) {
      if (isActivity(block) && block.run_id !== null) {
        track(block, block.run_id);
      }
    },
    read(runId) {
      if (runId === null || runId !== tracked.runId) {
        return IDLE;
      }

      if (cached?.version !== version) {
        cached = { version, view: build(tracked, thoughtOf) };
      }

      return cached.view;
    },
    clear() {
      tracked = fresh(null);
      thoughtOf.reset();
      version += 1;
    },
  };
}
