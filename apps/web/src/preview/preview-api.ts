import { chatPath, json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import {
  readPreviewLocation,
  readPreviewServers,
  readPreviewSlotReply,
  readPreviewSlots,
  readPreviewTicket,
  type OpenPreview,
  type PreviewLocation,
  type PreviewServers,
  type PreviewSlotReply,
  type PreviewSlots,
  type PreviewTicket,
  type PreviewTicketRequest,
} from "../contract/workspace/preview-contract.ts";
import { readOkReply, type OkReply } from "../contract/conversation/reply-contract.ts";

export type PreviewApi = {
  listPreviewServers(conversationId: string): Promise<ApiResult<PreviewServers>>;
  listPreviewSlots(conversationId: string): Promise<ApiResult<PreviewSlots>>;
  openPreview(conversationId: string, body: OpenPreview): Promise<ApiResult<PreviewSlotReply>>;
  closePreview(conversationId: string, slot: number): Promise<ApiResult<OkReply>>;
  previewTicket(
    conversationId: string,
    slot: number,
    body: PreviewTicketRequest,
  ): Promise<ApiResult<PreviewTicket>>;
  /* the page the frame last loaded */
  previewLocation(conversationId: string, slot: number): Promise<ApiResult<PreviewLocation>>;
};

function slotPath(conversationId: string, slot: number, tail: string): string {
  return chatPath(conversationId, `preview/slots/${slot}/${tail}`);
}

export function createHttpPreviewApi(call: HttpCall): PreviewApi {
  return {
    listPreviewServers: (conversationId) =>
      call("GET", chatPath(conversationId, "preview/servers"), json(readPreviewServers)),
    listPreviewSlots: (conversationId) =>
      call("GET", chatPath(conversationId, "preview/slots"), json(readPreviewSlots)),
    openPreview: (conversationId, body) =>
      call("POST", chatPath(conversationId, "preview/slots"), json(readPreviewSlotReply), body),
    closePreview: (conversationId, slot) =>
      call("POST", slotPath(conversationId, slot, "close"), json(readOkReply), {}),
    previewTicket: (conversationId, slot, body) =>
      call("POST", slotPath(conversationId, slot, "ticket"), json(readPreviewTicket), body),
    previewLocation: (conversationId, slot) =>
      call("GET", slotPath(conversationId, slot, "location"), json(readPreviewLocation)),
  };
}
