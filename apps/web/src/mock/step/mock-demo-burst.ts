import { uuidV7 } from "../../api/uuid-v7.ts";
import type { Block } from "../../contract/run/block-contract.ts";
import type { MockApi } from "../mock-api.ts";
import { keepStepImage } from "./mock-demo-step-image.ts";

type BurstTool = {
  name: string;
  input: string;
  output: string;
  kind: "command" | "read";
  target: string;
  failed?: boolean;
};

const SHOT_PATH = "/tmp/burst/after-build.png";

export const BURST_SHOT = `{"file_path":"${SHOT_PATH}"}`;

const LOG: BurstTool = {
  name: "Bash",
  input: '{"command":"cat build.log"}',
  output: "built in 41s",
  kind: "command",
  target: "cat build.log",
};

const SHOT: BurstTool = {
  name: "Read",
  input: BURST_SHOT,
  output: "",
  kind: "read",
  target: SHOT_PATH,
};

const TESTS: BurstTool = {
  name: "Bash",
  input: '{"command":"pnpm test"}',
  output: "1 failed",
  kind: "command",
  target: "pnpm test",
  failed: true,
};

const BURSTS: readonly (readonly BurstTool[])[] = [[LOG, SHOT], [TESTS]];

function toolBlock(runId: string, tool: BurstTool, index: number, ordinal: number): Block {
  return {
    block_id: `tool:${runId}:burst-${index}`,
    ordinal,
    command_id: null,
    run_id: runId,
    kind: "tool",
    tool_id: `burst-${index}`,
    name: tool.name,
    input_preview: tool.input,
    input_blob_id: null,
    is_error: tool.failed === true,
    output_preview: tool.output,
    blob_id: null,
    facts: { kind: tool.kind, target: tool.target, added: null, removed: null },
  };
}

function reply(conversationId: string, ordinal: number, text: string): Block {
  return {
    block_id: `wake:${conversationId}:${200 + ordinal}`,
    ordinal,
    command_id: null,
    run_id: null,
    kind: "assistant_text",
    text,
  };
}

/* self-started work: steps with no command */
export function addBurstSteps(api: MockApi, conversationId: string): void {
  const conversation = api.server.journal.conversations.get(conversationId);

  if (!conversation) {
    throw new Error("mock seed: step chat was not created");
  }

  let ordinal = (conversation.blocks.at(-1)?.ordinal ?? 0) + 1;
  const push = (block: Block): void => {
    conversation.positions.set(block.block_id, conversation.blocks.length);
    conversation.blocks.push(block);
    ordinal += 1;
  };

  BURSTS.forEach((tools, burst) => {
    const runId = uuidV7();

    push(reply(conversationId, ordinal, `The background job ended; checking (${burst + 1}).`));
    tools.forEach((tool, index) => push(toolBlock(runId, tool, index, ordinal)));
  });

  keepStepImage(api, conversationId, BURST_SHOT);
}
