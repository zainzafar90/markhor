import { readOptionalAcpAgentId } from "../agent/acp-agent-contract.ts";
import { HARNESSES, type Harness } from "../agent/harness-contract.ts";
import { readExact, type Reader } from "../contract-reader.ts";

export type RanBy = { harness: Harness; acp_agent?: string; model?: string };

/* absent until a run started the message */
export function readRanBy(block: Reader): { ran_by?: RanBy } {
  const value = block.raw("ran_by");

  if (value === undefined) {
    return {};
  }

  const ran = readExact(value, `${block.path}.ran_by`, ["harness"], ["acp_agent", "model"]);

  return {
    ran_by: {
      harness: ran.oneOf("harness", HARNESSES),
      ...readOptionalAcpAgentId(ran, "acp_agent"),
      ...(ran.raw("model") === undefined ? {} : { model: ran.str("model") }),
    },
  };
}
