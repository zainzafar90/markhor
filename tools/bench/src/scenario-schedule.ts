import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";

import { call } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import type { Artifacts, MarkhorServer } from "./bench-server.ts";
import { withServer } from "./bench-server.ts";
import type { ScheduleSizes } from "./bench-sizes-schedule.ts";
import { repeat, sleep, timed, waitUntil } from "./bench-stats.ts";
import { createTask, newChat } from "./scenario-schedule-api.ts";
import { dueToQueued } from "./scenario-schedule-due.ts";

const LOG = { RUST_LOG: "warn,markhor_server::schedule::timer=debug", NO_COLOR: "1" };
const WOKE = "schedule loop woke";
const BOOT = "schedule boot pass done";
const TASKS = 50;
const ENABLED = 20;
const RUNS_PER_TASK = 20;
const LIST_READS = 30;
const EVERY_15 = { kind: "every", minutes: 15 };

export type ScheduleResult = {
  idleWakes: number;
  idleSeconds: number;
  watchWakes: number;
  watchSeconds: number;
  dueToQueuedMs: number[];
  listMs: number[];
  tasks: number;
  runs: number;
  bootMs: number;
};

function wakes(lines: readonly string[]): number {
  return lines.filter((line) => line.includes(WOKE)).length;
}

async function idleWakes(lines: string[], seconds: number): Promise<number> {
  const from = wakes(lines);

  await sleep(seconds * 1_000);

  return wakes(lines) - from;
}

async function watchWakes(server: MarkhorServer, lines: string[], seconds: number): Promise<number> {
  const chat = await newChat(server, "watched");
  const spec = { name: "watched", schedule: EVERY_15, chat, enabled: true };
  const task = await createTask(server, spec);
  const from = wakes(lines);

  await sleep(seconds * 1_000);

  const count = wakes(lines) - from;

  await call(server, "POST", `/v1/schedule/tasks/${task}/delete`, {});

  return count;
}

/* the edge allows 120 writes a minute, so tasks share one chat */
async function fiftyTasks(server: MarkhorServer): Promise<string[]> {
  const chat = await newChat(server, "shared");
  const tasks: string[] = [];

  for (let index = 0; index < TASKS; index += 1) {
    const spec = { name: `task ${index}`, schedule: EVERY_15, chat, enabled: index < ENABLED };

    tasks.push(await createTask(server, spec));
  }

  return tasks;
}

/* the API cannot make a thousand runs within its rate limit */
function seedRuns(dir: string, tasks: readonly string[]): number {
  const db = new DatabaseSync(join(dir, "markhor.sqlite3"));
  const insert = db.prepare(
    `INSERT INTO schedule_runs (run_id, task_id, due_at, state, created_at, ended_at)
     VALUES (?, ?, ?, 'done', ?, ?)`,
  );
  let count = 0;

  db.exec("BEGIN");

  for (const task of tasks) {
    for (let run = 1; run <= RUNS_PER_TASK; run += 1) {
      insert.run(crypto.randomUUID(), task, run, run, run);
      count += 1;
    }
  }

  db.exec("COMMIT");
  db.close();

  return count;
}

async function bootAndList(
  artifacts: Artifacts,
  dir: string,
): Promise<{ bootMs: number; listMs: number[] }> {
  const lines: string[] = [];

  return withServer(
    artifacts,
    async (server) => {
      await waitUntil(
        async () => lines.some((line) => line.includes(BOOT)),
        10_000,
        "the schedule boot pass",
      );

      const line = lines.find((candidate) => candidate.includes(BOOT)) ?? "";
      const found = /elapsed_ms=(\d+)/.exec(line);

      if (found === null || found[1] === undefined) {
        throw new Error(`boot line has no elapsed_ms: ${line}`);
      }

      const listMs = await repeat(LIST_READS, () =>
        timed(() => call(server, "GET", "/v1/schedule/tasks")),
      );

      return { bootMs: Number(found[1]), listMs };
    },
    dir,
    LOG,
    lines,
  );
}

export function runSchedule(artifacts: Artifacts, sizes: ScheduleSizes): Promise<ScheduleResult> {
  return withDataDir(async (dir) => {
    const lines: string[] = [];
    const first = await withServer(
      artifacts,
      async (server) => ({
        idle: await idleWakes(lines, sizes.idleSeconds),
        watch: await watchWakes(server, lines, sizes.watchSeconds),
        due: await dueToQueued(server),
        tasks: await fiftyTasks(server),
      }),
      dir,
      LOG,
      lines,
    );
    const runs = seedRuns(dir, first.tasks);
    const second = await bootAndList(artifacts, dir);

    return {
      idleWakes: first.idle,
      idleSeconds: sizes.idleSeconds,
      watchWakes: first.watch,
      watchSeconds: sizes.watchSeconds,
      dueToQueuedMs: first.due,
      listMs: second.listMs,
      tasks: TASKS,
      runs,
      bootMs: second.bootMs,
    };
  });
}
