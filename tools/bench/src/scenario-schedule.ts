import { call } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import type { Artifacts, ZenroServer } from "./bench-server.ts";
import { withServer } from "./bench-server.ts";
import type { ScheduleSizes } from "./bench-sizes-schedule.ts";
import { repeat, sleep, timed, waitUntil } from "./bench-stats.ts";
import {
  createTask,
  minuteOf,
  newChat,
  newestState,
  runNow,
  type TaskSpec,
} from "./scenario-schedule-api.ts";

const LOG = { RUST_LOG: "warn,zenro_server::schedule::timer=debug" };
const WOKE = "schedule loop woke";
const BOOT = "schedule boot pass done";
const DUE_TASKS = 5;
const TASKS = 50;
const ENABLED = 20;
const LIST_READS = 30;
const POLL_MS = 25;
const DUE_TIMEOUT_MS = 15_000;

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

const EVERY_15 = { kind: "every", minutes: 15 };

async function idleWakes(lines: string[], seconds: number): Promise<number> {
  const from = wakes(lines);

  await sleep(seconds * 1_000);

  return wakes(lines) - from;
}

async function watchWakes(server: ZenroServer, lines: string[], seconds: number): Promise<number> {
  const chat = await newChat(server, "watched");
  const task = await createTask(server, {
    name: "watched",
    schedule: EVERY_15,
    chat,
    enabled: true,
  });
  const from = wakes(lines);

  await sleep(seconds * 1_000);

  const count = wakes(lines) - from;

  await call(server, "POST", `/v1/schedule/tasks/${task}/delete`, {});

  return count;
}

/* once tasks share the next minute; each is judged from that minute's start */
async function dueToQueued(server: ZenroServer): Promise<number[]> {
  while (new Date().getUTCSeconds() >= 50) {
    await sleep(500);
  }

  const boundary = Math.floor(Date.now() / 60_000) * 60_000 + 60_000;
  const schedule = { kind: "once", at: minuteOf(boundary) };
  const tasks: string[] = [];

  for (let index = 0; index < DUE_TASKS; index += 1) {
    const chat = await newChat(server, `due ${index}`);

    tasks.push(await createTask(server, { name: `due ${index}`, schedule, chat, enabled: true }));
  }

  await sleep(Math.max(0, boundary - Date.now()));

  const seen = new Map<string, number>();
  const deadline = boundary + DUE_TIMEOUT_MS;

  while (seen.size < tasks.length) {
    for (const task of tasks) {
      if (!seen.has(task) && (await newestState(server, task)) !== null) {
        seen.set(task, Date.now() - boundary);
      }
    }

    if (Date.now() > deadline) {
      throw new Error(`only ${seen.size} of ${tasks.length} scheduled runs appeared`);
    }

    await sleep(POLL_MS);
  }

  for (const task of tasks) {
    await call(server, "POST", `/v1/schedule/tasks/${task}/delete`, {});
  }

  return [...seen.values()];
}

async function fiftyTasks(server: ZenroServer): Promise<string[]> {
  const tasks: string[] = [];

  for (let index = 0; index < TASKS; index += 1) {
    const spec: TaskSpec = {
      name: `task ${index}`,
      schedule: EVERY_15,
      chat: await newChat(server, `task ${index}`),
      enabled: index < ENABLED,
    };

    tasks.push(await createTask(server, spec));
  }

  return tasks;
}

async function listAfterRuns(
  server: ZenroServer,
  rounds: number,
): Promise<{ listMs: number[]; runs: number }> {
  const tasks = await fiftyTasks(server);

  for (let round = 0; round < rounds; round += 1) {
    await Promise.all(tasks.map((task) => runNow(server, task)));
    await sleep(1_100);
  }

  await waitUntil(
    async () => (await newestState(server, tasks[0] ?? "")) === "done",
    10_000,
    "the last run to finish",
  );

  const listMs = await repeat(LIST_READS, () =>
    timed(() => call(server, "GET", "/v1/schedule/tasks")),
  );

  return { listMs, runs: tasks.length * rounds };
}

async function bootMs(artifacts: Artifacts, dir: string): Promise<number> {
  const lines: string[] = [];

  return withServer(
    artifacts,
    async () => {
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

      return Number(found[1]);
    },
    dir,
    LOG,
    lines,
  );
}

/* S42: the server's timer, judged from its own debug lines and the API */
export function runSchedule(artifacts: Artifacts, sizes: ScheduleSizes): Promise<ScheduleResult> {
  return withDataDir(async (dir) => {
    const lines: string[] = [];
    const first = await withServer(
      artifacts,
      async (server) => {
        const idle = await idleWakes(lines, sizes.idleSeconds);
        const watch = await watchWakes(server, lines, sizes.watchSeconds);
        const due = await dueToQueued(server);
        const listed = await listAfterRuns(server, sizes.rounds);

        return { idle, watch, due, ...listed };
      },
      dir,
      LOG,
      lines,
    );

    return {
      idleWakes: first.idle,
      idleSeconds: sizes.idleSeconds,
      watchWakes: first.watch,
      watchSeconds: sizes.watchSeconds,
      dueToQueuedMs: first.due,
      listMs: first.listMs,
      tasks: TASKS,
      runs: first.runs,
      bootMs: await bootMs(artifacts, dir),
    };
  });
}
