import { atMost, ms, once, onceWithin, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { max } from "./bench-stats.ts";
import type { ScheduleResult } from "./scenario-schedule.ts";

const DUE_MS = 2_000;
const LIST_MS = 50;
const BOOT_MS = 20;

function wakeGate(name: string, count: number, limit: number, seconds: number): Gate {
  return once(
    "S42",
    name,
    limit === 0 ? "0 wakeups" : `≤ ${limit} wakeups (1 per minute)`,
    `${count} wakeups in ${seconds} s`,
    count,
    atMost(count, limit),
  );
}

/* S42 from the wave 5 scheduled-tasks spec; server side, engine-free */
export function scheduleGates(result: ScheduleResult): Gate[] {
  const watchLimit = Math.max(1, Math.ceil(result.watchSeconds / 60));

  return [
    onceWithin("S42", "Due time to run queued", result.dueToQueuedMs, DUE_MS, "tasks"),
    wakeGate("Timer wakeups, no task enabled", result.idleWakes, 0, result.idleSeconds),
    wakeGate("Timer wakeups, a task enabled", result.watchWakes, watchLimit, result.watchSeconds),
    onceWithin(
      "S42",
      `Task list, ${result.tasks} tasks and ${result.runs} runs`,
      result.listMs,
      LIST_MS,
      "reads",
    ),
    once(
      "S42",
      `Boot pass with ${result.tasks} tasks`,
      `≤ ${BOOT_MS} ms`,
      ms(result.bootMs),
      result.bootMs,
      atMost(result.bootMs, BOOT_MS),
    ),
  ];
}

export function scheduleNotes(result: ScheduleResult): Note[] {
  return [
    {
      scenario: "S42",
      name: "Slowest due-to-queued",
      value: ms(max(result.dueToQueuedMs)),
    },
    {
      scenario: "S42",
      name: "List paint (100 ms target)",
      value: "not measured: this group runs no browser",
    },
  ];
}
