import type { ApiResult } from "../../api/api-result.ts";
import { json, type HttpCall } from "../../api/http-call.ts";
import { readExact } from "../../contract/contract-reader.ts";

export type SubagentStopApi = {
  /* one sub-agent; the turn goes on */
  stopSubagent(runId: string, taskId: string): Promise<ApiResult<null>>;
};

function readStopReply(value: unknown): null {
  readExact(value, "subagent stop", []);

  return null;
}

export function createHttpSubagentStopApi(call: HttpCall): SubagentStopApi {
  return {
    stopSubagent: (runId, taskId) =>
      call(
        "POST",
        `/v1/runs/${encodeURIComponent(runId)}/subagents/${encodeURIComponent(taskId)}/stop`,
        json(readStopReply),
        {},
      ),
  };
}
