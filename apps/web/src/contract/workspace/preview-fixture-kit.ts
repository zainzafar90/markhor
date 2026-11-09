import { readExact } from "../contract-reader.ts";
import {
  readPreviewLocation,
  readPreviewServers,
  readPreviewSlotReply,
  readPreviewSlots,
  readPreviewTicket,
  type OpenPreview,
  type PreviewTicketRequest,
} from "./preview-contract.ts";

function readOpenPreview(value: unknown): OpenPreview {
  const body = readExact(value, "open_preview", ["port", "confirmed"]);

  return { port: body.uint("port"), confirmed: body.bool("confirmed") };
}

function readPreviewTicketRequest(value: unknown): PreviewTicketRequest {
  return { path: readExact(value, "preview_ticket_request", ["path"]).str("path") };
}

export const PREVIEW_READERS: Record<string, (value: unknown) => unknown> = {
  "preview-open.json": readOpenPreview,
  "reply-preview-servers.json": readPreviewServers,
  "reply-preview-slot.json": readPreviewSlotReply,
  "reply-preview-slots.json": readPreviewSlots,
  "preview-ticket-request.json": readPreviewTicketRequest,
  "reply-preview-ticket.json": readPreviewTicket,
  "reply-preview-location.json": readPreviewLocation,
};
