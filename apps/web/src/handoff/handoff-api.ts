import { chatPath, json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import {
  readSwitchAgentReply,
  type SwitchAgentReply,
  type SwitchAgentRequest,
} from "../contract/transfer/handoff-contract.ts";
import {
  readHandoffPreview,
  type HandoffPreview,
} from "../contract/transfer/handoff-preview-contract.ts";

export type HandoffApi = {
  switchAgent(
    conversationId: string,
    body: SwitchAgentRequest,
  ): Promise<ApiResult<SwitchAgentReply>>;
  getHandoff(conversationId: string): Promise<ApiResult<HandoffPreview>>;
};

export function createHttpHandoffApi(call: HttpCall): HandoffApi {
  return {
    switchAgent: (conversationId, body) =>
      call("POST", chatPath(conversationId, "agent"), json(readSwitchAgentReply), body),
    getHandoff: (conversationId) =>
      call("GET", chatPath(conversationId, "handoff"), json(readHandoffPreview)),
  };
}
