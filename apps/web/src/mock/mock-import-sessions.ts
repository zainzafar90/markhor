import type { Harness } from "../contract/agent/harness-contract.ts";
import type { ImportedRole, SessionRow } from "../contract/transfer/session-import-contract.ts";

export type DemoSession = { row: SessionRow; total: number };

const MINUTE = 60_000;

const CLAUDE: [string, string, number, number][] = [
  ["Flaky login test", "Fix the flaky login test, it fails on CI about one run in five", 0.5, 340],
  ["Queue drain refactor", "Split the queue drain loop so retries don't block new sends", 95, 64],
  ["Explain the sync layer", "How does the snapshot cache decide what to keep?", 60 * 26, 12],
  ["Dark mode tokens", "Move the remaining raw colors into theme tokens", 60 * 24 * 6, 41],
];

const CODEX: [string, string, number, number][] = [
  ["Rename the config loader", "Rename the config loader to load_settings everywhere", 12, 8],
  ["Bench the import path", "Time listing 5,000 sessions and report the slowest step", 60 * 30, 22],
];

const SOURCES: Partial<Record<Harness, [string, string, number, number][]>> = {
  claude: CLAUDE,
  codex: CODEX,
};

function id(harness: Harness, index: number): string {
  const tail = (harness === "claude" ? 0xc1a0 : 0xc0de) + index;

  return `0195d1c6-3b3a-7c12-9f00-${tail.toString(16).padStart(12, "0")}`;
}

/* a few realistic rows per agent, plus one bad file */
export function demoSessions(harness: Harness, now: number): DemoSession[] {
  const source = SOURCES[harness] ?? [];
  const rows = source.map(([title, preview, minutes, total], index): DemoSession => {
    const modified = now - minutes * MINUTE;

    return {
      total,
      row: {
        native_session_id: id(harness, index),
        title,
        preview,
        modified_ms: modified,
        size_bytes: total * 6_400,
        maybe_open: now - modified < 2 * MINUTE,
        readiness: { state: "ready" },
        conversation_id: null,
      },
    };
  });
  const broken: DemoSession = {
    total: 0,
    row: {
      native_session_id: id(harness, 99),
      title: "Imported session",
      preview: null,
      modified_ms: now - 60 * 24 * 40 * MINUTE,
      size_bytes: 2_100,
      maybe_open: false,
      readiness: { state: "unreadable", reason: "unknown format" },
      conversation_id: null,
    },
  };

  return source.length === 0 ? [] : [...rows, broken];
}

type DemoMessage = { role: ImportedRole; text: string };

function demoMessage(title: string, index: number): DemoMessage {
  if (index === 0) {
    return { role: "user", text: title };
  }

  if (index % 2 === 0) {
    return { role: "user", text: `Follow-up ${index / 2}: keep going on ${title.toLowerCase()}.` };
  }

  return { role: "assistant", text: `Done with step ${(index + 1) / 2}. The tests pass.` };
}

/* the last 200 plus the first, as the server keeps them */
export function demoMessages(title: string, total: number): DemoMessage[] {
  const all = Array.from({ length: total }, (_, index) => demoMessage(title, index));

  return total > 200 ? [demoMessage(title, 0), ...all.slice(-200)] : all;
}
