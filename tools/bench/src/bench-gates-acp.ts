import { KIB, atMost, once, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { percentile } from "./bench-stats.ts";
import type { AcpResult } from "./scenario-acp.ts";

const EXTRA_FIRST_DELTA_MS = 30;
const LIVE_CHAT_MIB = 2;

/* S53 from the wave 6 ACP spec; server side, engine-free */
export function acpGates(result: AcpResult): Gate[] {
  const extraMs = percentile(result.acpMs, 0.5) - percentile(result.fakeMs, 0.5);
  const perChatMib = (result.rssLiveKib - result.rssBeforeKib) / KIB / result.liveChats;

  return [
    once(
      "S53",
      "Turn start to first reply text, ACP stub over the fake adapter (p50)",
      `+≤ ${EXTRA_FIRST_DELTA_MS} ms`,
      `${extraMs >= 0 ? "+" : ""}${extraMs.toFixed(1)} ms (${result.acpMs.length} runs each)`,
      extraMs,
      atMost(extraMs, EXTRA_FIRST_DELTA_MS),
    ),
    once(
      "S53",
      "Server memory per live ACP chat, agent excluded",
      `≤ ${LIVE_CHAT_MIB} MiB`,
      `${perChatMib.toFixed(2)} MiB (${result.liveChats} chats)`,
      perChatMib,
      atMost(perChatMib, LIVE_CHAT_MIB),
    ),
  ];
}

export function acpNotes(result: AcpResult): Note[] {
  return [
    {
      scenario: "S53",
      name: "First reply text, p50 and p95",
      value: `fake ${percentile(result.fakeMs, 0.5).toFixed(1)} / ${percentile(result.fakeMs, 0.95).toFixed(1)} ms, ACP ${percentile(result.acpMs, 0.5).toFixed(1)} / ${percentile(result.acpMs, 0.95).toFixed(1)} ms`,
    },
    {
      scenario: "S53",
      name: "Per update mapping and idle",
      value:
        "cargo: 10,000 chunks p95 under 50 µs (acp_update tests); no acp-agents.json means no acp harness and no process (acp-startup tests)",
    },
    {
      scenario: "S53",
      name: "Method",
      value: "a compiled stub (examples/acp-stub) speaks ACP over stdio to the real release server",
    },
  ];
}
