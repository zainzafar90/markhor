import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import { failureMessage } from "../../api/markhor-api.ts";
import { createBlockIndex } from "./transcript-blocks.ts";
import { applyTranscriptEvent, canFold } from "./transcript-event-apply.ts";
import { createRunTracker } from "../run/transcript-active-run.ts";
import {
  browserFrames,
  createDeltaCoalescer,
  isDelta,
} from "../stream/transcript-delta-coalescer.ts";
import { changesQueueSkip } from "../queue-skip/transcript-queue-skip.ts";
import { createSteerRefusals } from "../steer-refusal/transcript-steer-refusal.ts";
import { createSignal } from "./transcript-signal.ts";
import { readTranscriptPage } from "./transcript-page-read.ts";
import { blockAtOrdinal } from "./transcript-ordinal.ts";
import { JUMP_AFTER, type JumpTarget, type LoadAroundResult } from "../run/transcript-phase.ts";
import type { OlderState, TranscriptPhase, TranscriptWindow } from "../run/transcript-phase.ts";
import type { TranscriptSource, TranscriptStore } from "./transcript-store-types.ts";

export type { TranscriptStore } from "./transcript-store-types.ts";

export function createTranscriptStore(
  conversationId: string,
  source: TranscriptSource,
): TranscriptStore {
  const blocks = createBlockIndex();
  const [phaseSignal, missedSignal] = [createSignal(), createSignal()];
  const runs = createRunTracker();
  const steerRefusals = createSteerRefusals();
  const deltas = createDeltaCoalescer(
    (due) => blocks.batch(() => due.forEach((event) => applyTranscriptEvent(event, blocks, runs))),
    source.frames === undefined ? browserFrames() : source.frames,
  );
  let phase: TranscriptPhase = { kind: "loading" };
  let focus: string | null = null;
  let view: TranscriptWindow = "latest";
  let wanted: TranscriptWindow = "latest";
  let buffer: MarkhorEvent[] = [];
  let seq = 0;
  let generation: number | null = null;
  let environmentId: string | null = null;
  let nextBefore: number | null = null;
  let epoch = 0;
  let skipLoads = 0;

  function setPhase(next: TranscriptPhase): void {
    phase = next;
    phaseSignal.emit();
  }

  function readyPhase(older: OlderState): TranscriptPhase {
    return { kind: "ready", hasOlder: nextBefore !== null, older, window: view };
  }

  function fold(event: MarkhorEvent): void {
    if (event.seq <= seq) {
      return;
    }

    seq = event.seq;

    if (isDelta(event)) {
      deltas.push(event);
      return;
    }

    deltas.flush();
    applyTranscriptEvent(event, blocks, runs);
    steerRefusals.note(event);

    if (changesQueueSkip(event)) {
      void refreshQueueSkip();
    }
  }

  /* admission changed: only the server knows */
  async function refreshQueueSkip(): Promise<void> {
    const [mine, started] = [(skipLoads += 1), epoch];
    const result = await source.getBlocks(conversationId, null);

    if (mine !== skipLoads || started !== epoch) {
      return;
    }

    if (result.kind !== "ok") {
      console.warn("markhor: queue wait reason not refreshed", { conversationId });

      return;
    }

    runs.setQueueSkip(result.value.queue_skip ?? null);
    phaseSignal.emit();
  }

  async function loadPage(
    before: number | null,
    focusBlockId: string | null,
    target: number | null = null,
  ): Promise<LoadAroundResult> {
    epoch += 1;
    /* a late flush would double-apply */
    deltas.flush();

    const started = epoch;
    const isCurrent = (): boolean => started === epoch;

    buffer = [];
    wanted = before === null ? "latest" : "history";
    setPhase(phase.kind === "syncing" && wanted === "latest" ? phase : { kind: "loading" });

    const request = readTranscriptPage(source, conversationId, before, target, isCurrent);

    const snapshot = wanted === "latest" && blocks.order().length === 0 ? showSnapshot() : null;
    const result = await request;

    if (result.kind === "superseded" || started !== epoch) {
      return "superseded";
    }

    if (result.kind !== "ok") {
      /* offline fails faster than the cache read */
      await snapshot;

      if (started !== epoch) {
        return "superseded";
      }

      setPhase({ kind: "error", message: failureMessage(result, source.onUnauthorized) });
      return "failed";
    }

    const page = result.value;
    const pending = buffer;

    buffer = [];
    seq = page.seq;
    generation = page.journal_generation;
    environmentId = page.environment_id;
    nextBefore = page.next_before;
    view = wanted;
    focus = focusBlockId;
    runs.clear();
    runs.trackPage(page);
    blocks.replaceAll(page.blocks);

    /* folding needs the newest window's ordinals */
    if (view === "latest") {
      pending.forEach(fold);
      source.onNewestPage?.(conversationId, page);
      void source.snapshots?.save(conversationId, page);
    }

    setPhase(readyPhase({ kind: "idle" }));

    return target !== null && blockAtOrdinal(blocks, target) === null ? "missing" : "applied";
  }

  /* only while nothing else has filled the transcript */
  async function showSnapshot(): Promise<void> {
    const cached = await source.snapshots?.read(conversationId);

    if (!cached || phase.kind !== "loading" || wanted !== "latest" || blocks.order().length > 0) {
      return;
    }

    blocks.replaceAll(cached.blocks);
    environmentId = cached.environment_id;
    setPhase({ kind: "syncing" });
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
      setPhase(
        readyPhase({ kind: "failed", message: failureMessage(result, source.onUnauthorized) }),
      );
      return;
    }

    /* stale cursor: the journal was restored meanwhile */
    if (result.value.journal_generation !== generation) {
      await loadPage(null, null);
      return;
    }

    nextBefore = result.value.next_before;
    runs.trackBlocks(result.value.blocks);
    blocks.prepend(result.value.blocks);
    setPhase(readyPhase({ kind: "idle" }));
  }

  async function jumpTo(target: JumpTarget): Promise<void> {
    if (phase.kind === "ready" && blocks.get(target.blockId) !== undefined) {
      focus = target.blockId;
      setPhase(phase);
      return;
    }

    await loadPage(target.ordinal + JUMP_AFTER, target.blockId, target.ordinal);
  }

  return {
    conversationId,
    blocks,
    phase: () => phase,
    subscribePhase: phaseSignal.subscribe,
    focus: () => focus,
    clearFocus() {
      focus = null;
      setPhase(phase);
    },
    activeRunId: () => runs.activeRunId(blocks),
    queueSkip: runs.queueSkip,
    runClock: runs.clock,
    steerRefusals,
    appliedSeq: () => seq,
    environmentId: () => environmentId,
    applyEvent(event) {
      if (phase.kind === "loading" || phase.kind === "syncing") {
        buffer.push(event);
        return;
      }

      /* an errored transcript reloads before folding */
      if (canFold(phase, view, event)) {
        fold(event);
      } else if (phase.kind === "ready") {
        missedSignal.emit();
      }
    },
    subscribeMissed: missedSignal.subscribe,
    load: () => loadPage(null, null).then(() => undefined),
    loadAround: (ordinal) => loadPage(ordinal + JUMP_AFTER, null, ordinal),
    loadOlder,
    jumpTo,
    listenerCount: () => phaseSignal.size() + blocks.listenerCount(),
    dispose() {
      deltas.dispose();
      epoch += 1;
      buffer = [];
      runs.clear();
      phaseSignal.clear();
      missedSignal.clear();
      steerRefusals.clear();
      blocks.dispose();
    },
  };
}
