import type { BlockPage } from "../contract/block-contract.ts";
import type { ZenroEvent } from "../contract/event-contract.ts";
import { describeFailure, type ApiResult } from "../api/zenro-api.ts";
import { createBlockIndex, type BlockIndex } from "./transcript-blocks.ts";
import { foldEvent } from "./transcript-fold.ts";
import { findActiveRunId, trackEventRuns, trackRuns } from "./transcript-active-run.ts";
import { createRecoveryIndex, type RecoveryIndex } from "./transcript-recovery.ts";
import {
  JUMP_AFTER,
  type JumpTarget,
  type OlderState,
  type TranscriptPhase,
  type TranscriptWindow,
} from "./transcript-phase.ts";

export type TranscriptSource = {
  getBlocks(conversationId: string, before: number | null): Promise<ApiResult<BlockPage>>;
  onUnauthorized(): void;
};

export type TranscriptStore = {
  conversationId: string;
  blocks: BlockIndex;
  recovery: RecoveryIndex;
  phase(): TranscriptPhase;
  subscribePhase(listener: () => void): () => void;
  focus(): string | null;
  clearFocus(): void;
  activeRunId(): string | null;
  appliedSeq(): number;
  applyEvent(event: ZenroEvent): void;
  load(): Promise<void>;
  loadOlder(): Promise<void>;
  jumpTo(target: JumpTarget): Promise<void>;
};

export function createTranscriptStore(
  conversationId: string,
  source: TranscriptSource,
): TranscriptStore {
  const blocks = createBlockIndex();
  const recovery = createRecoveryIndex();
  const phaseListeners = new Set<() => void>();
  const runs = new Map<string, string>();
  let phase: TranscriptPhase = { kind: "loading" };
  let focus: string | null = null;
  let view: TranscriptWindow = "latest";
  let buffer: ZenroEvent[] = [];
  let seq = 0;
  let generation: number | null = null;
  let nextBefore: number | null = null;
  let epoch = 0;

  function setPhase(next: TranscriptPhase): void {
    phase = next;
    phaseListeners.forEach((listener) => listener());
  }

  function readyPhase(older: OlderState): TranscriptPhase {
    return { kind: "ready", hasOlder: nextBefore !== null, older, window: view };
  }

  function fold(event: ZenroEvent): void {
    if (event.seq <= seq) {
      return;
    }

    seq = event.seq;

    const changed = foldEvent(event, { get: blocks.get, nextOrdinal: blocks.nextOrdinal });

    trackEventRuns(runs, event, changed);
    recovery.apply(event, changed);
    blocks.upsert(changed);
  }

  function failure(result: Exclude<ApiResult<BlockPage>, { kind: "ok" }>): string {
    if (result.kind === "rejected" && result.status === 401) {
      source.onUnauthorized();
    }

    return describeFailure(result);
  }

  async function loadPage(before: number | null, focusBlockId: string | null): Promise<void> {
    epoch += 1;

    const started = epoch;

    buffer = [];
    setPhase({ kind: "loading" });

    const result = await source.getBlocks(conversationId, before);

    if (started !== epoch) {
      return;
    }

    if (result.kind !== "ok") {
      setPhase({ kind: "error", message: failure(result) });
      return;
    }

    const page = result.value;
    const pending = buffer;

    buffer = [];
    seq = page.seq;
    generation = page.journal_generation;
    nextBefore = page.next_before;
    view = before === null ? "latest" : "history";
    focus = focusBlockId;
    runs.clear();
    trackRuns(runs, page.blocks);
    blocks.replaceAll(page.blocks);

    /* folding needs the newest window's ordinals */
    if (view === "latest") {
      pending.forEach(fold);
    }

    setPhase(readyPhase({ kind: "idle" }));
  }

  async function loadOlder(): Promise<void> {
    if (phase.kind !== "ready" || phase.older.kind === "loading" || nextBefore === null) {
      return;
    }

    const started = epoch;

    setPhase(readyPhase({ kind: "loading" }));

    const result = await source.getBlocks(conversationId, nextBefore);

    if (started !== epoch) {
      return;
    }

    if (result.kind !== "ok") {
      setPhase(readyPhase({ kind: "failed", message: failure(result) }));
      return;
    }

    /* stale cursor: the journal was restored meanwhile */
    if (result.value.journal_generation !== generation) {
      await loadPage(null, null);
      return;
    }

    nextBefore = result.value.next_before;
    trackRuns(runs, result.value.blocks);
    blocks.prepend(result.value.blocks);
    setPhase(readyPhase({ kind: "idle" }));
  }

  async function jumpTo(target: JumpTarget): Promise<void> {
    if (phase.kind === "ready" && blocks.get(target.blockId) !== undefined) {
      focus = target.blockId;
      setPhase(phase);
      return;
    }

    await loadPage(target.ordinal + JUMP_AFTER, target.blockId);
  }

  return {
    conversationId,
    blocks,
    recovery,
    phase: () => phase,
    subscribePhase(listener) {
      phaseListeners.add(listener);
      return () => phaseListeners.delete(listener);
    },
    focus: () => focus,
    clearFocus() {
      focus = null;
      setPhase(phase);
    },
    activeRunId: () => findActiveRunId(blocks, runs),
    appliedSeq: () => seq,
    applyEvent(event) {
      if (phase.kind === "loading") {
        buffer.push(event);
        return;
      }

      /* an errored transcript reloads before folding */
      if (phase.kind === "ready" && view === "latest") {
        fold(event);
      }
    },
    load: () => loadPage(null, null),
    loadOlder,
    jumpTo,
  };
}
