import { readMcpToolCall, type McpToolCall } from "../agent/agent-tools-contract.ts";
import { readFileSaved, type FileSaved } from "../workspace/file-write-contract.ts";
import { readPrUpdated, type PrUpdated } from "./pull-request-facts-contract.ts";

/* pr.updated has a null conversation_id */
export type WaveFourEventBody =
  | { type: "pr.updated"; data: PrUpdated }
  | { type: "file.saved"; data: FileSaved }
  | { type: "mcp.tool_called"; data: McpToolCall };

const WAVE_FOUR_EVENT_TYPES = [
  "pr.updated",
  "file.saved",
  "mcp.tool_called",
] as const satisfies readonly WaveFourEventBody["type"][];

export function waveFourEventType(type: string): WaveFourEventBody["type"] | undefined {
  return WAVE_FOUR_EVENT_TYPES.find((candidate) => candidate === type);
}

export function readWaveFourEvent(
  type: WaveFourEventBody["type"],
  value: unknown,
  path: string,
): WaveFourEventBody {
  switch (type) {
    case "pr.updated": {
      return { type, data: readPrUpdated(value, path) };
    }
    case "file.saved": {
      return { type, data: readFileSaved(value, path) };
    }
    case "mcp.tool_called": {
      return { type, data: readMcpToolCall(value, path) };
    }
  }
}
