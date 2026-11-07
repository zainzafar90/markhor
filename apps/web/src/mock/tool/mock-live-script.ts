import type { EventBody } from "../../contract/run/event-contract.ts";

const TOOL_ID = "live1";
const LINES = 30;
const LINE_MS = 100;
const PROGRESS = { from: 8, to: 17 };

/* live only: never journaled, like the server's frames */
export type LiveStep = { live: { tool_id: string; text: string }; waitMs: number };

export function isLiveStep(step: unknown): step is LiveStep {
  return typeof step === "object" && step !== null && "live" in step;
}

function lineAt(index: number): string {
  if (index >= PROGRESS.from && index <= PROGRESS.to) {
    const end = index === PROGRESS.to ? "\n" : "\r";

    return `Downloading ${(index - PROGRESS.from + 1) * 10}%${end}`;
  }

  return `step ${index} ok\n`;
}

/* "/live": streams 30 lines, one progress bar */
export function liveSteps(text: string): Array<EventBody | LiveStep> {
  if (!text.includes("/live")) {
    return [];
  }

  const command = "./build.sh";
  const lines = Array.from({ length: LINES }, (_, index) => ({
    live: { tool_id: TOOL_ID, text: lineAt(index + 1) },
    waitMs: LINE_MS,
  }));

  return [
    {
      type: "run.tool_call",
      data: {
        tool_id: TOOL_ID,
        name: "Bash",
        input_preview: JSON.stringify({ command }),
        input_blob_id: null,
        facts: { kind: "command", target: command, added: null, removed: null },
      },
    },
    ...lines,
    {
      type: "run.tool_result",
      data: { tool_id: TOOL_ID, is_error: false, output_preview: "build ok\n", blob_id: null },
    },
  ];
}
