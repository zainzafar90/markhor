import { atMost, once, onceWithin, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import type { McpResult } from "./scenario-mcp.ts";

const LIST_MS = 20;
const CREATE_MS = 150;
const LIST_CAP = 100;
/* one wakeup of the runtime is not polling; a poll loop costs far more */
const WAIT_CPU_MS = 50;

export function mcpGates(result: McpResult): Gate[] {
  return [
    onceWithin("S46", `list_chats, ${result.chats} chats`, result.listMs, LIST_MS, "calls"),
    once(
      "S46",
      "list_chats rows returned",
      `${LIST_CAP} (the cap)`,
      `${result.listed}`,
      result.listed,
      result.listed === LIST_CAP,
    ),
    onceWithin("S46", "create_chat, no worktree", result.createMs, CREATE_MS, "calls"),
    once(
      "S46",
      "Server cpu while a call waits on a child",
      `≤ ${WAIT_CPU_MS} ms in ${result.waitSeconds} s (no polling)`,
      `${result.waitCpuMs.toFixed(0)} ms in ${result.waitSeconds} s`,
      result.waitCpuMs,
      atMost(result.waitCpuMs, WAIT_CPU_MS),
    ),
  ];
}

export function mcpNotes(): Note[] {
  return [
    {
      scenario: "S46",
      name: "Per-turn setup (2 ms) and feature-off spawn bytes",
      value: "cargo tests: minting a token, the config file, spawn args and env",
    },
    {
      scenario: "S46",
      name: "Method",
      value:
        "fake agent leaves its token in a file; calls go to the real release server over loopback",
    },
  ];
}
