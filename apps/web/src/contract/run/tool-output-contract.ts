import { readExact, readUuid } from "../contract-reader.ts";

export type ToolOutputFrame = {
  run_id: string;
  tool_id: string;
  text: string;
};

export function readToolOutputFrame(value: unknown): ToolOutputFrame {
  const frame = readExact(value, "tool.output", ["run_id", "tool_id", "text"]);

  return {
    run_id: readUuid(frame, "run_id"),
    tool_id: frame.str("tool_id"),
    text: frame.str("text"),
  };
}
