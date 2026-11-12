import type { BlockPage, QueueSkipReason } from "../../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { ApiResult } from "../../api/api-result.ts";
import type { BlockIndex } from "./transcript-blocks.ts";
import type { JumpTarget, LoadAroundResult, TranscriptPhase } from "../run/transcript-phase.ts";
import type { FrameScheduler } from "../stream/transcript-delta-coalescer.ts";
import type { RunClock } from "../run/transcript-run-clock.ts";
import type { SteerRefusals } from "../steer-refusal/transcript-steer-refusal.ts";

/* last newest pages, kept across reloads */
export type TranscriptSnapshots = {
  read(conversationId: string): Promise<BlockPage | null>;
  save(conversationId: string, page: BlockPage): Promise<void>;
};

export type TranscriptSource = {
  getBlocks(conversationId: string, before: number | null): Promise<ApiResult<BlockPage>>;
  onUnauthorized(): void;
  snapshots?: TranscriptSnapshots;
  /* runs before the phase turns ready */
  onNewestPage?(conversationId: string, page: BlockPage): void;
  /* default: animation frames; none outside a browser */
  frames?: FrameScheduler | null;
};

export type TranscriptStore = {
  conversationId: string;
  blocks: BlockIndex;
  phase(): TranscriptPhase;
  subscribePhase(listener: () => void): () => void;
  focus(): string | null;
  clearFocus(): void;
  activeRunId(): string | null;
  queueSkip(): QueueSkipReason | null;
  runClock: RunClock;
  steerRefusals: SteerRefusals;
  appliedSeq(): number;
  /* from the last page or snapshot */
  environmentId(): string | null;
  applyEvent(event: MarkhorEvent): void;
  /* an event the older window dropped */
  subscribeMissed(listener: () => void): () => void;
  load(): Promise<void>;
  loadOlder(): Promise<void>;
  jumpTo(target: JumpTarget): Promise<void>;
  /* loads the page around ordinal; no focus */
  loadAround(ordinal: number): Promise<LoadAroundResult>;
  listenerCount(): number;
  dispose(): void;
};
