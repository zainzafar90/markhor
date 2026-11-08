import { readExact } from "../contract-reader.ts";
import { readExitCode, readToolFacts, type ToolFacts } from "./tool-facts-contract.ts";

export type ToolEventBody =
  | {
      type: "run.tool_call";
      data: {
        tool_id: string;
        name: string;
        input_preview: string;
        input_blob_id: string | null;
        /* absent for old events */
        facts?: ToolFacts;
      };
    }
  | {
      type: "run.tool_result";
      data: {
        tool_id: string;
        is_error: boolean;
        output_preview: string;
        blob_id: string | null;
        /* absent unless the agent reported one */
        exit_code?: number;
      };
    };

export function readToolEvent(
  type: ToolEventBody["type"],
  value: unknown,
  path: string,
): ToolEventBody {
  if (type === "run.tool_call") {
    const data = readExact(
      value,
      path,
      ["tool_id", "name", "input_preview", "input_blob_id"],
      ["facts"],
    );
    const facts = readToolFacts(data);

    return {
      type,
      data: {
        tool_id: data.str("tool_id"),
        name: data.str("name"),
        input_preview: data.str("input_preview"),
        input_blob_id: data.nullableStr("input_blob_id"),
        ...(facts !== undefined && { facts }),
      },
    };
  }

  const data = readExact(
    value,
    path,
    ["tool_id", "is_error", "output_preview", "blob_id"],
    ["exit_code"],
  );
  const exit = readExitCode(data);

  return {
    type,
    data: {
      tool_id: data.str("tool_id"),
      is_error: data.bool("is_error"),
      output_preview: data.str("output_preview"),
      blob_id: data.nullableStr("blob_id"),
      ...(exit !== undefined && { exit_code: exit }),
    },
  };
}
