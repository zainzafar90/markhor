import type { Block, BlockBody } from "../contract/run/block-contract.ts";
import {
  reasoningBlockId,
  runStatusBlockId,
  textBlockId,
  toolBlockId,
  userBlockId,
} from "../contract/run/block-ids.ts";
import type { ConversationMode } from "../contract/conversation/conversation-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { ToolFacts } from "../contract/run/tool-facts-contract.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import type { MockApi } from "./mock-api.ts";

export type SeedPlacement = { projectId: string; mode: ConversationMode };

export type SeedTool = {
  name: string;
  input: string;
  output: string;
  failed?: boolean;
  facts?: ToolFacts;
};

export type SeedTurn = {
  prompt: string;
  reply: string;
  reasoning?: string;
  tool?: boolean;
  tools?: readonly SeedTool[];
};

/* history spread back from now for real times */
const SEED_TURN_GAP_MS = 7 * 60_000;

const GLOB: SeedTool = {
  name: "Glob",
  input: '{"pattern":"src/*.ts"}',
  output: "src/app.ts\nsrc/queue.ts\nsrc/transcript.ts",
};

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

function turnBlocks(turn: SeedTurn, firstOrdinal: number, sentAt: string): Block[] {
  const commandId = uuidV7();
  const runId = uuidV7();
  const bodies: Array<[string, string | null, BlockBody]> = [
    [
      userBlockId(commandId),
      null,
      {
        kind: "user_text",
        text: turn.prompt,
        status: "completed",
        recovery: null,
        sent_at: sentAt,
      },
    ],
  ];

  if (turn.reasoning) {
    bodies.push([reasoningBlockId(runId, 0), runId, { kind: "reasoning", text: turn.reasoning }]);
  }

  const tools = turn.tools ?? (turn.tool ? [GLOB] : []);

  tools.forEach((spec, index) => {
    const toolId = `t${index + 1}`;
    const tool: BlockBody = {
      kind: "tool",
      tool_id: toolId,
      name: spec.name,
      input_preview: spec.input,
      input_blob_id: null,
      is_error: spec.failed === true,
      output_preview: spec.output,
      blob_id: null,
      ...(spec.facts === undefined ? {} : { facts: spec.facts }),
    };

    bodies.push([toolBlockId(runId, toolId), runId, tool]);
  });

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

  const seededAt = Date.now();

  for (const [index, turn] of turns.entries()) {
    const sentAt = new Date(seededAt - (turns.length - index) * SEED_TURN_GAP_MS).toISOString();

    for (const block of turnBlocks(turn, (conversation.blocks.at(-1)?.ordinal ?? 0) + 1, sentAt)) {
      conversation.positions.set(block.block_id, conversation.blocks.length);
      conversation.blocks.push(block);
    }
  }

  return conversationId;
}
