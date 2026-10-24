import type { Block, BlockPage } from "../contract/block-contract.ts";
import type { ZenroEvent } from "../contract/event-contract.ts";
import { describeFailure, type ApiResult } from "../api/zenro-api.ts";
import { createBlockIndex, type BlockIndex } from "./transcript-blocks.ts";
import { foldEvent } from "./transcript-fold.ts";
import { findActiveRunId } from "./transcript-active-run.ts";
import { patchUserTexts } from "./transcript-text-patch.ts";
import type { OlderState, TranscriptPhase } from "./transcript-phase.ts";

export type TranscriptSource = {
  getBlocks(conversationId: string, before: number | null): Promise<ApiResult<BlockPage>>;
  textFor(commandId: string): string | null;
  onUnauthorized(): void;
};

export type TranscriptStore = {
  conversationId: string;
  blocks: BlockIndex;
  phase(): TranscriptPhase;
  subscribePhase(listener: () => void): () => void;
  activeRunId(): string | null;
  appliedSeq(): number;
  applyEvent(event: ZenroEvent): void;
  load(): Promise<void>;
  loadOlder(): Promise<void>;
};

export function createTranscriptStore(
  conversationId: string,
  source: TranscriptSource,
): TranscriptStore {
  const blocks = createBlockIndex();
  const phaseListeners = new Set<() => void>();
  const runs = new Map<string, string>();
  const missingText = new Set<string>();
  let phase: TranscriptPhase = { kind: "loading" };
  let buffer: ZenroEvent[] = [];
  let seq = 0;
  let generation: number | null = null;
  let nextBefore: number | null = null;
  let epoch = 0;

  function setPhase(next: TranscriptPhase): void {
    phase = next;
    phaseListeners.forEach((listener) => listener());
  }

  function track(changed: readonly Block[]): void {
    for (const block of changed) {
      if (block.command_id !== null && block.run_id !== null) {
        runs.set(block.command_id, block.run_id);
      }
    }
  }

  function readyPhase(older: OlderState): TranscriptPhase {
    return { kind: "ready", hasOlder: nextBefore !== null, older };
  }

  function fold(event: ZenroEvent): void {
    if (event.seq <= seq) {
      return;
    }

    seq = event.seq;

    if (event.type === "run.started" && event.command_id && event.run_id) {
      runs.set(event.command_id, event.run_id);
    }

    const result = foldEvent(event, {
      get: blocks.get,
      nextOrdinal: blocks.nextOrdinal,
      textFor: source.textFor,
    });

    track(result.blocks);
    blocks.upsert(result.blocks);

    if (result.missingText) {
      missingText.add(result.missingText);
      void patchMissingText();
    }
  }

  async function patchMissingText(): Promise<void> {
    const started = epoch;
    const result = await source.getBlocks(conversationId, null);

    if (started !== epoch || result.kind !== "ok") {
      return;
    }

    const patched = patchUserTexts(result.value.blocks, missingText, blocks.get);

    blocks.upsert(patched);
  }

  function failure(result: Exclude<ApiResult<BlockPage>, { kind: "ok" }>): string {
    if (result.kind === "rejected" && result.status === 401) {
      source.onUnauthorized();
    }

    return describeFailure(result);
  }

  async function load(): Promise<void> {
    epoch += 1;

    const started = epoch;

    buffer = [];
    setPhase({ kind: "loading" });

    const result = await source.getBlocks(conversationId, null);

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
    runs.clear();
    missingText.clear();
    track(page.blocks);
    blocks.replaceAll(page.blocks);
    pending.forEach(fold);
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
      await load();
      return;
    }

    nextBefore = result.value.next_before;
    track(result.value.blocks);
    blocks.prepend(result.value.blocks);
    setPhase(readyPhase({ kind: "idle" }));
  }

  return {
    conversationId,
    blocks,
    phase: () => phase,
    subscribePhase(listener) {
      phaseListeners.add(listener);
      return () => phaseListeners.delete(listener);
    },
    activeRunId: () => findActiveRunId(blocks, runs),
    appliedSeq: () => seq,
    applyEvent(event) {
      if (phase.kind === "loading") {
        buffer.push(event);
        return;
      }

      /* an errored transcript reloads before folding */
      if (phase.kind === "ready") {
        fold(event);
      }
    },
    load,
    loadOlder,
  };
}
