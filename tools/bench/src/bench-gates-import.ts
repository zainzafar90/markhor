import { atMost, KIB, ms, noLongTasks, once, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { max, percentile } from "./bench-stats.ts";
import type { SessionsResult } from "./scenario-sessions.ts";
import type { TodoResult } from "./scenario-todos.ts";

export type ImportResults = { sessions: SessionsResult; todos: TodoResult };

const LIST_MS = 300;
const IMPORT_MS = 1_500;
const IMPORT_RSS_MIB = 64;
const SNAPSHOT_MS = 8;

function listGate(agent: string, samples: number[], rows: number): Gate {
  const worst = max(samples);

  return once(
    "S15",
    `First page, ${agent} (${rows} rows)`,
    `≤ ${LIST_MS} ms, every run`,
    `${ms(worst)} worst of ${samples.length}`,
    worst,
    atMost(worst, LIST_MS) && rows > 0,
  );
}

function sessionGates({ sessions }: ImportResults): Gate[] {
  const growthMib = (sessions.rss_peak_kib - sessions.rss_before_kib) / KIB;

  return [
    listGate(
      `Claude, ${sessions.sessions} + one ${sessions.big_mb} MB`,
      sessions.claude_ms,
      sessions.claude_rows,
    ),
    listGate(`Codex, ${sessions.sessions} rollouts`, sessions.codex_ms, sessions.codex_rows),
    once(
      "S15",
      `Import the ${sessions.big_mb} MB session`,
      `≤ ${IMPORT_MS} ms`,
      ms(sessions.import_ms),
      sessions.import_ms,
      sessions.import_ms <= IMPORT_MS,
    ),
    once(
      "S15",
      "Server RSS growth during that import",
      `≤ ${IMPORT_RSS_MIB} MiB`,
      `${growthMib.toFixed(1)} MiB`,
      growthMib,
      atMost(growthMib, IMPORT_RSS_MIB),
    ),
  ];
}

/* one heavy task per snapshot; the 50 heaviest stand in */
function todoGates({ todos }: ImportResults): Gate[] {
  const heaviest = todos.tasks.heaviestMs.slice(0, todos.snapshots);
  const p95 = percentile(heaviest, 0.95);

  return [
    {
      scenario: "S16",
      name: `Snapshot applied, ${todos.rows} rows open (p95 of the ${heaviest.length} heaviest tasks)`,
      target: `≤ ${SNAPSHOT_MS} ms`,
      measured: `${ms(p95)}, worst ${ms(max(heaviest))}`,
      value: p95,
      kind: "trace-gaps",
      pass: atMost(p95, SNAPSHOT_MS),
    },
    noLongTasks("S16", "Long tasks > 50 ms while 50 snapshots land", todos.longTasks),
  ];
}

export function importGates(results: ImportResults): Gate[] {
  return [...sessionGates(results), ...todoGates(results)];
}

export function importNotes({ sessions, todos }: ImportResults): Note[] {
  const noMatch = max(sessions.codex_no_match_ms);

  return [
    {
      scenario: "S15",
      name: `Codex, a project with none of ${sessions.sessions} rollouts (reads every head)`,
      value: `${ms(noMatch)} worst`,
    },
    {
      scenario: "S15",
      name: "Fixture: Claude in the project folder, 1 in 10 Codex rollouts",
      value: `seeded in ${sessions.seed_ms} ms; files sit in the page cache`,
    },
    {
      scenario: "S16",
      name: "Counter changes painted for 50 snapshots",
      value: String(todos.painted),
    },
  ];
}
