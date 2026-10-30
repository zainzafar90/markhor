import { asObject, isObject, readNumber, readString, type Json } from "./spec-read.ts";

export type MarkhorEvent = {
  seq: number;
  conversationId: string | null;
  runId: string | null;
  commandId: string | null;
  at: string;
  type: string;
  data: Json;
};

function nullableString(source: Json, key: string): string | null {
  const value = source[key];

  return typeof value === "string" ? value : null;
}

/* accepts the wire envelope or a stored event */
export function parseMarkhorEvent(value: unknown, where: string): MarkhorEvent {
  const event = asObject(value, where);
  const data = event["data"];

  return {
    seq: readNumber(event, "seq", where),
    conversationId:
      nullableString(event, "conversation_id") ?? nullableString(event, "conversationId"),
    runId: nullableString(event, "run_id") ?? nullableString(event, "runId"),
    commandId: nullableString(event, "command_id") ?? nullableString(event, "commandId"),
    at: readString(event, "at", where),
    type: readString(event, "type", where),
    data: isObject(data) ? data : {},
  };
}

export function eventMs(event: MarkhorEvent): number {
  const ms = Date.parse(event.at);

  if (Number.isNaN(ms)) {
    throw new Error(`event ${event.seq} has a bad timestamp ${event.at}`);
  }

  return ms;
}

export function dataString(event: MarkhorEvent, key: string): string | null {
  const value = event.data[key];

  return typeof value === "string" ? value : null;
}
