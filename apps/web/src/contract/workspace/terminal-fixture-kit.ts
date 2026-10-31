import { readExact, readUuid } from "../contract-reader.ts";
import {
  readOutputChunk,
  readOutputSnapshot,
  readTerminalAccess,
  readTerminalEnd,
  readTerminalInputReply,
  readTerminalList,
  readTerminalReply,
  type OpenTerminal,
  type ResizeTerminal,
  type SetDeviceTerminal,
  type TerminalInput,
} from "./terminal-contract.ts";

/* a client only sends these; tests read the fixtures */
export function readOpenTerminal(value: unknown): OpenTerminal {
  const body = readExact(value, "open_terminal", ["terminal_id", "cols", "rows"]);

  return {
    terminal_id: readUuid(body, "terminal_id"),
    cols: body.uint("cols"),
    rows: body.uint("rows"),
  };
}

export function readTerminalInput(value: unknown): TerminalInput {
  const body = readExact(value, "terminal_input", ["client_id", "seq", "data"]);

  return { client_id: body.str("client_id"), seq: body.uint("seq"), data: body.str("data") };
}

export function readResizeTerminal(value: unknown): ResizeTerminal {
  const body = readExact(value, "resize_terminal", ["cols", "rows"]);

  return { cols: body.uint("cols"), rows: body.uint("rows") };
}

export function readSetDeviceTerminal(value: unknown): SetDeviceTerminal {
  return { enabled: readExact(value, "set_device_terminal", ["enabled"]).bool("enabled") };
}

export const TERMINAL_READERS: Record<string, (value: unknown) => unknown> = {
  "terminal-open.json": readOpenTerminal,
  "reply-terminal.json": readTerminalReply,
  "reply-terminal-list.json": readTerminalList,
  "terminal-input.json": readTerminalInput,
  "reply-terminal-input.json": readTerminalInputReply,
  "terminal-resize.json": readResizeTerminal,
  "reply-terminal-access.json": readTerminalAccess,
  "terminal-device-set.json": readSetDeviceTerminal,
  "terminal-stream-output.json": readOutputChunk,
  "terminal-stream-snapshot.json": readOutputSnapshot,
  "terminal-stream-ended.json": readTerminalEnd,
};
