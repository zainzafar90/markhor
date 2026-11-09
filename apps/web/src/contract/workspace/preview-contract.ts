import { readExact, readUuid } from "../contract-reader.ts";

export const MAX_SLOTS = 10;

const GATEWAY_STATES = ["ready", "public_bind"] as const;

type GatewayState = (typeof GATEWAY_STATES)[number];

const SLOT_STATES = ["running", "stopped"] as const;

type SlotState = (typeof SLOT_STATES)[number];

export type PreviewServer = { port: number; label: string };

export type PreviewServers = {
  environment_id: string;
  gateway: GatewayState;
  servers: PreviewServer[];
};

/* true only when a person typed the port */
export type OpenPreview = { port: number; confirmed: boolean };

export type PreviewSlot = {
  slot: number;
  conversation_id: string;
  upstream_port: number;
  gateway_port: number;
  label: string;
  state: SlotState;
};

export type PreviewSlotReply = { environment_id: string; replayed: boolean; slot: PreviewSlot };

export type PreviewSlots = { environment_id: string; slots: PreviewSlot[] };

export type PreviewTicketRequest = { path: string };

/* relative to the slot origin; works once */
export type PreviewTicket = {
  environment_id: string;
  gateway_port: number;
  enter_path: string;
  expires_in_secs: number;
};

function readServer(value: unknown, path: string): PreviewServer {
  const server = readExact(value, path, ["port", "label"]);

  return { port: server.uint("port"), label: server.str("label") };
}

export function readPreviewServers(value: unknown): PreviewServers {
  const reply = readExact(value, "preview_servers", ["environment_id", "gateway", "servers"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    gateway: reply.oneOf("gateway", GATEWAY_STATES),
    servers: reply
      .list("servers")
      .map((item, index) => readServer(item, `preview_servers.servers[${index}]`)),
  };
}

const SLOT_KEYS = [
  "slot",
  "conversation_id",
  "upstream_port",
  "gateway_port",
  "label",
  "state",
] as const;

function readSlot(value: unknown, path: string): PreviewSlot {
  const slot = readExact(value, path, SLOT_KEYS);

  return {
    slot: slot.uint("slot"),
    conversation_id: readUuid(slot, "conversation_id"),
    upstream_port: slot.uint("upstream_port"),
    gateway_port: slot.uint("gateway_port"),
    label: slot.str("label"),
    state: slot.oneOf("state", SLOT_STATES),
  };
}

export function readPreviewSlotReply(value: unknown): PreviewSlotReply {
  const reply = readExact(value, "preview_slot", ["environment_id", "replayed", "slot"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    slot: readSlot(reply.raw("slot"), "preview_slot.slot"),
  };
}

export function readPreviewSlots(value: unknown): PreviewSlots {
  const reply = readExact(value, "preview_slots", ["environment_id", "slots"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    slots: reply
      .list("slots")
      .map((item, index) => readSlot(item, `preview_slots.slots[${index}]`)),
  };
}

export function readPreviewTicket(value: unknown): PreviewTicket {
  const reply = readExact(value, "preview_ticket", [
    "environment_id",
    "gateway_port",
    "enter_path",
    "expires_in_secs",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    gateway_port: reply.uint("gateway_port"),
    enter_path: reply.str("enter_path"),
    expires_in_secs: reply.uint("expires_in_secs"),
  };
}

export type PreviewLocation = {
  environment_id: string;
  slot: number;
  /* null: the frame has loaded nothing yet */
  path: string | null;
};

export function readPreviewLocation(value: unknown): PreviewLocation {
  const reply = readExact(value, "preview_location", ["environment_id", "slot", "path"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    slot: reply.uint("slot"),
    path: reply.nullableStr("path"),
  };
}
