import type { Block } from "../../contract/run/block-contract.ts";
import type { ActivityView } from "../activity/activity-index.ts";

export type Listener = () => void;

/* mutable block index; each block object is immutable */
export type BlockIndex = {
  get(blockId: string): Block | undefined;
  order(): readonly string[];
  nextOrdinal(): number;
  from(ordinal: number): readonly Block[];
  newestUserOrdinal(): number;
  rewoundBy(rewindId: string): readonly Block[];
  rewoundIds(): ReadonlySet<string>;
  subscribeRewound(listener: Listener): () => void;
  notifyRewound(): void;
  newestAwaiting(): string | null;
  oldestAwaiting(): string | null;
  awaitingIds(): readonly string[];
  newestPrompt(): Extract<Block, { kind: "user_text" }> | null;
  activity(runId: string | null): ActivityView;
  upsert(blocks: readonly Block[]): void;
  /* upserts notify once, at outermost batch end */
  batch<T>(apply: () => T): T;
  prepend(blocks: readonly Block[]): void;
  replaceAll(blocks: readonly Block[]): void;
  subscribeBlock(blockId: string, listener: Listener): () => void;
  subscribeOrder(listener: Listener): () => void;
  subscribeAny(listener: Listener): () => void;
  listenerCount(): number;
  dispose(): void;
};

export function isAwaitingUser(block: Block): boolean {
  return (block.kind === "approval" || block.kind === "question") && block.status === "pending";
}
