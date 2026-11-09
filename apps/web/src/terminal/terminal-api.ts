import { chatPath, json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import type { StopStream } from "../api/stream-state.ts";
import { readOkReply, type OkReply } from "../contract/conversation/reply-contract.ts";
import {
  readTerminalAccess,
  readTerminalInputReply,
  readTerminalList,
  readTerminalReply,
  readTerminalSettings,
  type OpenSignInTerminal,
  type OpenTerminal,
  type ResizeTerminal,
  type SetDeviceTerminal,
  type SetTerminalSettings,
  type TerminalAccess,
  type TerminalInput,
  type TerminalInputReply,
  type TerminalList,
  type TerminalReply,
  type TerminalSettings,
} from "../contract/workspace/terminal-contract.ts";
import { openTerminalStream, type TerminalStreamHandlers } from "./terminal-stream.ts";

export type TerminalApi = {
  getTerminalAccess(): Promise<ApiResult<TerminalAccess>>;
  setDeviceTerminal(deviceId: string, body: SetDeviceTerminal): Promise<ApiResult<TerminalAccess>>;
  getTerminalSettings(): Promise<ApiResult<TerminalSettings>>;
  setTerminalSettings(body: SetTerminalSettings): Promise<ApiResult<TerminalSettings>>;
  listTerminals(conversationId: string): Promise<ApiResult<TerminalList>>;
  openTerminal(conversationId: string, body: OpenTerminal): Promise<ApiResult<TerminalReply>>;
  /* a chat-free shell for CLI sign-in */
  openLoginTerminal(body: OpenTerminal): Promise<ApiResult<TerminalReply>>;
  /* the agent's own login terminal */
  openSignInTerminal(agentId: string, body: OpenSignInTerminal): Promise<ApiResult<TerminalReply>>;
  resizeTerminal(terminalId: string, body: ResizeTerminal): Promise<ApiResult<OkReply>>;
  closeTerminal(terminalId: string): Promise<ApiResult<TerminalReply>>;
  sendTerminalInput(
    terminalId: string,
    body: TerminalInput,
  ): Promise<ApiResult<TerminalInputReply>>;
  streamTerminal(terminalId: string, handlers: TerminalStreamHandlers): StopStream;
};

export type TerminalConnection = {
  baseUrl: string;
  token: () => string | null;
  fetch: typeof fetch;
};

function terminalPath(terminalId: string, tail: string): string {
  return `/v1/terminals/${encodeURIComponent(terminalId)}/${tail}`;
}

export function createHttpTerminalApi(call: HttpCall, connection: TerminalConnection): TerminalApi {
  return {
    getTerminalAccess: () => call("GET", "/v1/terminals/access", json(readTerminalAccess)),
    setDeviceTerminal: (deviceId, body) =>
      call(
        "POST",
        `/v1/terminals/devices/${encodeURIComponent(deviceId)}`,
        json(readTerminalAccess),
        body,
      ),
    getTerminalSettings: () => call("GET", "/v1/terminals/settings", json(readTerminalSettings)),
    setTerminalSettings: (body) =>
      call("POST", "/v1/terminals/settings", json(readTerminalSettings), body),
    listTerminals: (conversationId) =>
      call("GET", chatPath(conversationId, "terminals"), json(readTerminalList)),
    openTerminal: (conversationId, body) =>
      call("POST", chatPath(conversationId, "terminals"), json(readTerminalReply), body),
    openLoginTerminal: (body) => call("POST", "/v1/terminals/login", json(readTerminalReply), body),
    openSignInTerminal: (agentId, body) =>
      call(
        "POST",
        `/v1/terminals/sign-in/${encodeURIComponent(agentId)}`,
        json(readTerminalReply),
        body,
      ),
    resizeTerminal: (terminalId, body) =>
      call("POST", terminalPath(terminalId, "resize"), json(readOkReply), body),
    closeTerminal: (terminalId) =>
      call("POST", terminalPath(terminalId, "close"), json(readTerminalReply), {}),
    sendTerminalInput: (terminalId, body) =>
      call("POST", terminalPath(terminalId, "input"), json(readTerminalInputReply), body),
    streamTerminal: (terminalId, handlers) =>
      openTerminalStream({ ...connection, terminalId, handlers }),
  };
}
