import { readExact, readUuid } from "../contract-reader.ts";
import { readMachine, type Machine } from "./transfer-machine-contract.ts";

export type PreviewTransferRequest = {
  conversation_id: string;
  source: Machine;
  target: Machine;
};

/* the transfer id is the request key; a resend returns the first result */
export type StartTransferRequest = PreviewTransferRequest & { transfer_id: string };

export const TRANSFER_STATES = [
  "preflight",
  "locked",
  "copied",
  "committed",
  "failed",
  "unknown",
] as const;

export type TransferState = (typeof TRANSFER_STATES)[number];

export type TransferView = {
  environment_id: string;
  transfer_id: string;
  conversation_id: string;
  /* the chat that appears on the target at committed */
  target_conversation_id: string;
  source: Machine;
  target: Machine;
  state: TransferState;
  /* failed and unknown only */
  reason: string | null;
  replayed: boolean;
  updated_at: string;
};

export function readPreviewTransferRequest(value: unknown): PreviewTransferRequest {
  const request = readExact(value, "transfer_preview_request", [
    "conversation_id",
    "source",
    "target",
  ]);

  return {
    conversation_id: readUuid(request, "conversation_id"),
    source: readMachine(request.raw("source"), "transfer_preview_request.source"),
    target: readMachine(request.raw("target"), "transfer_preview_request.target"),
  };
}

export function readStartTransferRequest(value: unknown): StartTransferRequest {
  const request = readExact(value, "transfer_start_request", [
    "transfer_id",
    "conversation_id",
    "source",
    "target",
  ]);

  return {
    transfer_id: readUuid(request, "transfer_id"),
    conversation_id: readUuid(request, "conversation_id"),
    source: readMachine(request.raw("source"), "transfer_start_request.source"),
    target: readMachine(request.raw("target"), "transfer_start_request.target"),
  };
}

export function readTransferView(value: unknown): TransferView {
  const view = readExact(value, "transfer", [
    "environment_id",
    "transfer_id",
    "conversation_id",
    "target_conversation_id",
    "source",
    "target",
    "state",
    "reason",
    "replayed",
    "updated_at",
  ]);

  return {
    environment_id: readUuid(view, "environment_id"),
    conversation_id: readUuid(view, "conversation_id"),
    transfer_id: readUuid(view, "transfer_id"),
    target_conversation_id: readUuid(view, "target_conversation_id"),
    source: readMachine(view.raw("source"), "transfer.source"),
    target: readMachine(view.raw("target"), "transfer.target"),
    state: view.oneOf("state", TRANSFER_STATES),
    reason: view.nullableStr("reason"),
    replayed: view.bool("replayed"),
    updated_at: view.str("updated_at"),
  };
}
