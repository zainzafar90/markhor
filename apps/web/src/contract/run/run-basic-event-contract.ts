import { readExact } from "../contract-reader.ts";
import { RESOLVE_ACTIONS, type ResolveAction } from "../conversation/reply-contract.ts";

/* events whose data is a few plain fields */
export type RunBasicEventBody =
  | { type: "command.resolved"; data: { action: ResolveAction } }
  | { type: "queue.paused" | "queue.resumed" | "run.dispatch_unknown"; data: { reason: string } }
  | { type: "run.started"; data: { native_session_id: string; model: string } }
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
      const data = readExact(value, path, ["native_session_id", "model"]);

      return {
        type,
        data: { native_session_id: data.str("native_session_id"), model: data.str("model") },
      };
    }
    case "run.text":
    case "run.reasoning": {
      const data = readExact(value, path, ["block_id", "text"]);

      return { type, data: { block_id: data.str("block_id"), text: data.str("text") } };
    }
  }
}
