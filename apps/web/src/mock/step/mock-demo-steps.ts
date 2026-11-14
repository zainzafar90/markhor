import type { MockApi } from "../mock-api.ts";
import { seedConversation, type SeedTool, type SeedTurn } from "../mock-seed.ts";
import { addBurstSteps } from "./mock-demo-burst.ts";
import { keepStepImage } from "./mock-demo-step-image.ts";

type Placement = { projectId: string; mode: "in_folder" };

const CHECKS: SeedTool = {
  name: "Bash",
  input: '{"command":"pnpm test","description":"Run the web tests"}',
  output: "ok",
  facts: {
    kind: "command",
    target: "pnpm test",
    added: null,
    removed: null,
    description: "Merged the web fixes into main and re-ran the checks",
  },
};

const READ: SeedTool = {
  name: "Read",
  input: '{"file_path":"/tmp/gate-try/features-alternating.png"}',
  output: "image",
  facts: {
    kind: "read",
    target: "/tmp/gate-try/features-alternating.png",
    added: null,
    removed: null,
  },
};

const SHOT: SeedTool = {
  name: "Read",
  input: '{"file_path":"/tmp/shot.png"}',
  output: "",
  facts: { kind: "read", target: "/tmp/shot.png", added: null, removed: null },
};

const BAD: SeedTool = {
  name: "Bash",
  input: '{"command":"pnpm build"}',
  output: "exit 1",
  failed: true,
  facts: { kind: "command", target: "pnpm build", added: null, removed: null },
};

const TURNS: readonly SeedTurn[] = [
  { prompt: "One step", tools: [CHECKS], reply: "Checks pass." },
  {
    prompt: "A run of steps",
    reasoning: "Check the files, then run the tests.",
    tools: [
      CHECKS,
      CHECKS,
      READ,
      READ,
      READ,
      READ,
      READ,
      { name: "mcp__x__lookup", input: "{}", output: "ok" },
    ],
    reply: "All five files read.",
  },
  { prompt: "A failure", tools: [READ, BAD], reply: "The build failed." },
  { prompt: "Look at the screenshot", tools: [SHOT], reply: "The header wraps at 390." },
  {
    prompt: "Thinking alone",
    reasoning: "Weigh the two options before answering.",
    reply: "Option two.",
  },
];

const PARKED_LINES = [
  "Used Bash: ls -la",
  "Used Read: /repo/README.md",
  "Used Edit: src/app.ts",
  "Used Grep: queue",
  "Used a tool somewhere",
];

/* wake lines a parked agent records */
function addParkedLines(api: MockApi, conversationId: string): void {
  const conversation = api.server.journal.conversations.get(conversationId);

  if (!conversation) {
    throw new Error("mock seed: step chat was not created");
  }

  const first = (conversation.blocks.at(-1)?.ordinal ?? 0) + 1;

  PARKED_LINES.forEach((text, index) => {
    const block_id = `wake:${conversationId}:${100 + index}`;

    conversation.positions.set(block_id, conversation.blocks.length);
    conversation.blocks.push({
      block_id,
      ordinal: first + index,
      command_id: null,
      run_id: null,
      kind: "notice",
      text,
    });
  });
}

/* one of each step row */
export function seedStepRowsDemo(api: MockApi, placement: Placement): string {
  const id = seedConversation(api, "Step rows", TURNS, null, placement);

  addParkedLines(api, id);
  keepStepImage(api, id, SHOT.input);
  addBurstSteps(api, id);

  return id;
}
