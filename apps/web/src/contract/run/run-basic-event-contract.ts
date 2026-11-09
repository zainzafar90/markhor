import { readOptionalAcpAgentId } from "../agent/acp-agent-contract.ts";
import { HARNESSES, type Harness } from "../agent/harness-contract.ts";
import { readExact } from "../contract-reader.ts";
import { RESOLVE_ACTIONS, type ResolveAction } from "../conversation/reply-contract.ts";

/* agent fields absent on older events */
export type RunStarted = {
  native_session_id: string;
  model: string;
  harness?: Harness;
  acp_agent?: string;
};

/* events whose data is a few plain fields */
export type RunBasicEventBody =
  | { type: "command.resolved"; data: { action: ResolveAction } }
  | { type: "queue.paused" | "queue.resumed" | "run.dispatch_unknown"; data: { reason: string } }
  | { type: "run.started"; data: RunStarted }
  | { type: "run.text" | "run.reasoning"; data: { block_id: string; text: string } };

export function readRunBasicEvent(
  type: RunBasicEventBody["type"],
  value: unknown,
  path: string,
): RunBasicEventBody {
  switch (type) {
    case "command.resolved": {
      return {
        type,
        data: { action: readExact(value, path, ["action"]).oneOf("action", RESOLVE_ACTIONS) },
      };
    }
    case "queue.paused":
    case "queue.resumed":
    case "run.dispatch_unknown": {
      return { type, data: { reason: readExact(value, path, ["reason"]).str("reason") } };
    }
    case "run.started": {
      const data = readExact(value, path, ["native_session_id", "model"], ["harness", "acp_agent"]);

      return {
        type,
        data: {
          native_session_id: data.str("native_session_id"),
          model: data.str("model"),
          ...(data.raw("harness") === undefined
            ? {}
            : { harness: data.oneOf("harness", HARNESSES) }),
          ...readOptionalAcpAgentId(data, "acp_agent"),
        },
      };
    }
    case "run.text":
    case "run.reasoning": {
      const data = readExact(value, path, ["block_id", "text"]);

      return { type, data: { block_id: data.str("block_id"), text: data.str("text") } };
    }
  }
}
