import type { Block } from "./block-contract.ts";

export function userBlockId(commandId: string): string {
  return `cmd:${commandId}`;
}

export function textBlockId(runId: string, index: number): string {
  return `txt:${runId}:${index}`;
}

export function recoveredTextBlockId(runId: string): string {
  return `txt:${runId}:recovered`;
}

export function isRecoveredText(block: Block): boolean {
  return (
    block.kind === "assistant_text" &&
    block.run_id !== null &&
    block.block_id === recoveredTextBlockId(block.run_id)
  );
}

export function reasoningBlockId(runId: string, index: number): string {
  return `rsn:${runId}:${index}`;
}

export function toolBlockId(runId: string, toolId: string): string {
  return `tool:${runId}:${toolId}`;
}

export function runStatusBlockId(runId: string): string {
  return `run:${runId}`;
}

export function handoffBlockId(commandId: string): string {
  return `handoff:${commandId}`;
}
