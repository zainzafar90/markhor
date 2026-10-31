import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import type { EditCommand, MoveCommand, SteerQueued } from "../contract/run/queue-edit-contract.ts";
import { readOkReply, type OkReply } from "../contract/conversation/reply-contract.ts";

export type QueueApi = {
  editCommand(commandId: string, body: EditCommand): Promise<ApiResult<OkReply>>;
  moveCommand(commandId: string, body: MoveCommand): Promise<ApiResult<OkReply>>;
  /* atomic: the queued row becomes a steer */
  steerQueued(commandId: string, body: SteerQueued): Promise<ApiResult<OkReply>>;
};

function path(commandId: string, action: string): string {
  return `/v1/commands/${encodeURIComponent(commandId)}/${action}`;
}

export function createHttpQueueApi(call: HttpCall): QueueApi {
  return {
    editCommand: (commandId, body) =>
      call("POST", path(commandId, "edit"), json(readOkReply), body),
    moveCommand: (commandId, body) =>
      call("POST", path(commandId, "move"), json(readOkReply), body),
    steerQueued: (commandId, body) =>
      call("POST", path(commandId, "steer"), json(readOkReply), body),
  };
}
