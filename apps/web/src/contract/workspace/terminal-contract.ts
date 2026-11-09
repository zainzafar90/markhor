import { readExact, readUuid } from "../contract-reader.ts";

export const MAX_PER_CHAT = 4;
export const MAX_COLS = 500;
export const MAX_ROWS = 200;

export const END_REASONS = ["exited", "closed", "chat_archived", "idle", "server_stopped"] as const;

export type EndReason = (typeof END_REASONS)[number];

export type TerminalEnd = { reason: EndReason; exit_code: number | null };

export type TerminalInfo = {
  terminal_id: string;
  conversation_id: string;
  cols: number;
  rows: number;
  busy: boolean;
  started_at: string;
  ended: TerminalEnd | null;
  /* clients watching now; 0 from older servers */
  viewers: number;
};

export type OpenTerminal = { terminal_id: string; cols: number; rows: number };

/* no method_id: first terminal method */
export type OpenSignInTerminal = OpenTerminal & { method_id?: string };

export type TerminalReply = { environment_id: string; replayed: boolean; terminal: TerminalInfo };

export type TerminalList = { environment_id: string; terminals: TerminalInfo[] };

export type TerminalInput = { client_id: string; seq: number; data: string };

export type TerminalInputReply = { environment_id: string; applied: boolean; next_seq: number };

export type ResizeTerminal = { cols: number; rows: number };

const TERMINAL_PERMISSIONS = ["allowed", "device_off", "public_bind"] as const;

export type TerminalPermission = (typeof TERMINAL_PERMISSIONS)[number];

type TerminalDevice = { device_id: string; name: string; enabled: boolean };

export type TerminalAccess = {
  environment_id: string;
  permission: TerminalPermission;
  devices: TerminalDevice[];
};

export type SetDeviceTerminal = { enabled: boolean };

export type TerminalSettings = { environment_id: string; idle_hours: number };

export type SetTerminalSettings = { idle_hours: number };

type OutputChunk = { offset: number; data: string };

type OutputSnapshot = { offset: number; dropped: boolean; data: string };

function readEnd(value: unknown, path: string): TerminalEnd {
  const end = readExact(value, path, ["reason", "exit_code"]);

  return { reason: end.oneOf("reason", END_REASONS), exit_code: end.nullableNumber("exit_code") };
}

const INFO_KEYS = [
  "terminal_id",
  "conversation_id",
  "cols",
  "rows",
  "busy",
  "started_at",
  "ended",
] as const;

const INFO_OPTIONAL = ["viewers"] as const;

function readInfo(value: unknown, path: string): TerminalInfo {
  const info = readExact(value, path, INFO_KEYS, INFO_OPTIONAL);
  const ended = info.raw("ended");

  return {
    terminal_id: readUuid(info, "terminal_id"),
    conversation_id: readUuid(info, "conversation_id"),
    cols: info.uint("cols"),
    rows: info.uint("rows"),
    busy: info.bool("busy"),
    started_at: info.str("started_at"),
    ended: ended === null ? null : readEnd(ended, `${path}.ended`),
    viewers: info.raw("viewers") === undefined ? 0 : info.uint("viewers"),
  };
}

export function readTerminalEnd(value: unknown): TerminalEnd {
  return readEnd(value, "terminal_end");
}

export function readTerminalReply(value: unknown): TerminalReply {
  const reply = readExact(value, "terminal", ["environment_id", "replayed", "terminal"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    terminal: readInfo(reply.raw("terminal"), "terminal.terminal"),
  };
}

export function readTerminalList(value: unknown): TerminalList {
  const list = readExact(value, "terminals", ["environment_id", "terminals"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    terminals: list.list("terminals").map((item, index) => readInfo(item, `terminals[${index}]`)),
  };
}

export function readTerminalInputReply(value: unknown): TerminalInputReply {
  const reply = readExact(value, "terminal_input", ["environment_id", "applied", "next_seq"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    applied: reply.bool("applied"),
    next_seq: reply.uint("next_seq"),
  };
}

function readDevice(value: unknown, path: string): TerminalDevice {
  const device = readExact(value, path, ["device_id", "name", "enabled"]);

  return {
    device_id: device.str("device_id"),
    name: device.str("name"),
    enabled: device.bool("enabled"),
  };
}

export function readTerminalAccess(value: unknown): TerminalAccess {
  const access = readExact(value, "terminal_access", ["environment_id", "permission", "devices"]);

  return {
    environment_id: readUuid(access, "environment_id"),
    permission: access.oneOf("permission", TERMINAL_PERMISSIONS),
    devices: access
      .list("devices")
      .map((item, index) => readDevice(item, `terminal_access.devices[${index}]`)),
  };
}

export function readOutputChunk(value: unknown): OutputChunk {
  const chunk = readExact(value, "terminal_output", ["offset", "data"]);

  return { offset: chunk.uint("offset"), data: chunk.str("data") };
}

export function readOutputSnapshot(value: unknown): OutputSnapshot {
  const snapshot = readExact(value, "terminal_snapshot", ["offset", "dropped", "data"]);

  return {
    offset: snapshot.uint("offset"),
    dropped: snapshot.bool("dropped"),
    data: snapshot.str("data"),
  };
}

export function readTerminalSettings(value: unknown): TerminalSettings {
  const settings = readExact(value, "terminal_settings", ["environment_id", "idle_hours"]);

  return {
    environment_id: readUuid(settings, "environment_id"),
    idle_hours: settings.uint("idle_hours"),
  };
}
