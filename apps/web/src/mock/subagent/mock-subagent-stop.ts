import type { SubagentStopApi } from "../../transcript/subagent/subagent-stop-api.ts";
import { ok } from "../mock-reply.ts";

/* mock chats never offer a stop */
export function mockSubagentStopApi(): SubagentStopApi {
  return { stopSubagent: () => Promise.resolve(ok(202, null)) };
}
