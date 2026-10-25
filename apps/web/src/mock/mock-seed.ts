import type { Block, BlockBody } from "../contract/block-contract.ts";
import {
  reasoningBlockId,
  runStatusBlockId,
  textBlockId,
  toolBlockId,
  userBlockId,
} from "../contract/block-ids.ts";
import type { ConversationMode } from "../contract/conversation-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import type { MockApi } from "./mock-api.ts";

export type SeedPlacement = { projectId: string; mode: ConversationMode };

export type SeedTurn = { prompt: string; reply: string; reasoning?: string; tool?: boolean };

const SENTENCES = [
  "The queue drains only after a completed run, so a failure pauses it until you resume.",
  "Each send keeps its command id across retries, which lets the server spot duplicates.",
  "Events carry a sequence number; applying them twice changes nothing.",
  "Older pages load as you scroll up, and the view keeps your place while they arrive.",
  "Large tool output stays on the server until you ask for it.",
];

/* deterministic filler of varied length */
function filler(index: number): string {
  const count = 1 + (index % 4);

  return Array.from(
    { length: count },
    (_, offset) => SENTENCES[(index + offset) % SENTENCES.length],
  ).join(" ");
}

export function fillerTurns(count: number): SeedTurn[] {
  return Array.from({ length: count }, (_, index) => ({
    prompt: `Question ${index + 1}: ${SENTENCES[index % SENTENCES.length]?.toLowerCase() ?? ""}`,
    reply: filler(index),
    tool: index % 10 === 3,
  }));
}

function turnBlocks(turn: SeedTurn, firstOrdinal: number): Block[] {
  const commandId = uuidV7();
  const runId = uuidV7();
  const bodies: Array<[string, string | null, BlockBody]> = [
    [
      userBlockId(commandId),
      null,
      { kind: "user_text", text: turn.prompt, status: "completed", recovery: null },
    ],
  ];

  if (turn.reasoning) {
    bodies.push([reasoningBlockId(runId, 0), runId, { kind: "reasoning", text: turn.reasoning }]);
  }

  if (turn.tool) {
    const output = "src/app.ts\nsrc/queue.ts\nsrc/transcript.ts";
    const tool: BlockBody = {
      kind: "tool",
      tool_id: "t1",
      name: "Glob",
      input_preview: '{"pattern":"src/*.ts"}',
      input_blob_id: null,
      is_error: false,
      output_preview: output,
      blob_id: null,
    };
    bodies.push([toolBlockId(runId, "t1"), runId, tool]);
  }

  bodies.push([textBlockId(runId, 0), runId, { kind: "assistant_text", text: turn.reply }]);
  bodies.push([
    runStatusBlockId(runId),
    runId,
    { kind: "run_status", status: "completed", error: null },
  ]);

  return bodies.map(([blockId, blockRunId, body], offset) => ({
    block_id: blockId,
    ordinal: firstOrdinal + offset,
    command_id: commandId,
    run_id: blockRunId,
    ...body,
  }));
}

/* writes history straight into the mock, bypassing events */
export function seedConversation(
  api: MockApi,
  title: string,
  turns: readonly SeedTurn[],
  harness: Harness | null = null,
  placement: SeedPlacement | null = null,
): string {
  const conversationId = uuidV7();

  api.server.createConversation({
    conversation_id: conversationId,
    title,
    cwd: null,
    harness,
    project_id: placement?.projectId ?? null,
    mode: placement?.mode ?? null,
  });

  const conversation = api.server.journal.conversations.get(conversationId);

  if (!conversation) {
    throw new Error("mock seed: conversation was not created");
  }

  for (const turn of turns) {
    for (const block of turnBlocks(turn, (conversation.blocks.at(-1)?.ordinal ?? 0) + 1)) {
      conversation.positions.set(block.block_id, conversation.blocks.length);
      conversation.blocks.push(block);
    }
  }

  return conversationId;
}
