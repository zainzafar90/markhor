import { reasoningBlockId } from "../contract/run/block-ids.ts";
import type { EventBody } from "../contract/run/event-contract.ts";
import type { ToolFacts } from "../contract/run/tool-facts-contract.ts";

const THOUGHTS = [
  "**Planning the change**\n\nI will read the layout first. Then edit the config.\n\n",
  "**Writing out full SVG path commands**\n\nThe icon needs every path spelled out. ",
  "Short forms would break the export.\n\n",
  "**Checking the tests**\n\nThe suite should pass before I summarize the result.\n\n",
];

const WAIT_STEPS = 60;

function thought(runId: string, index: number, text: string): EventBody {
  return { type: "run.reasoning", data: { block_id: reasoningBlockId(runId, index), text } };
}

function call(tool: string, name: string, input: string, facts: ToolFacts): EventBody {
  return {
    type: "run.tool_call",
    data: { tool_id: tool, name, input_preview: input, input_blob_id: null, facts },
  };
}

function done(tool: string): EventBody {
  return {
    type: "run.tool_result",
    data: { tool_id: tool, is_error: false, output_preview: "ok", blob_id: null },
  };
}

/* thinking keeps streaming while the tool runs */
function whileRunning(runId: string, index: number, text: string): EventBody[] {
  const size = Math.ceil(text.length / WAIT_STEPS);
  const pieces = Array.from({ length: WAIT_STEPS }, (_, at) =>
    text.slice(at * size, (at + 1) * size),
  );

  return pieces.filter((piece) => piece.length > 0).map((piece) => thought(runId, index, piece));
}

export function workSteps(runId: string): EventBody[] {
  const [plan = "", svg = "", more = "", tests = ""] = THOUGHTS;
  const first = whileRunning(runId, 2, svg + more);
  const second = whileRunning(runId, 3, tests);

  return [
    thought(runId, 1, plan),
    call("w1", "Bash", '{"command":"pnpm test --filter web"}', {
      kind: "command",
      target: "pnpm test --filter web",
      added: null,
      removed: null,
    }),
    ...first,
    done("w1"),
    call("w2", "Edit", '{"file_path":"/Users/me/project/apps/web/src/app.tsx"}', {
      kind: "edit",
      target: "/Users/me/project/apps/web/src/app.tsx",
      added: 12,
      removed: 3,
    }),
    ...second,
    done("w2"),
  ];
}
