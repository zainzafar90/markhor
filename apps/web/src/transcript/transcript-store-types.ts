import type { BlockPage } from "../contract/block-contract.ts";
import type { ZenroEvent } from "../contract/event-contract.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import type { BlockIndex } from "./transcript-blocks.ts";
import type { JumpTarget, TranscriptPhase } from "./transcript-phase.ts";

/* last newest pages, kept across reloads */
export type TranscriptSnapshots = {
  read(conversationId: string): Promise<BlockPage | null>;
  save(conversationId: string, page: BlockPage): Promise<void>;
};

export type TranscriptSource = {
  getBlocks(conversationId: string, before: number | null): Promise<ApiResult<BlockPage>>;
  onUnauthorized(): void;
  snapshots?: TranscriptSnapshots;
};

export type TranscriptStore = {
  conversationId: string;
  blocks: BlockIndex;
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
  listenerCount(): number;
  dispose(): void;
};
