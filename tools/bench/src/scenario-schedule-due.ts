import { call } from "./bench-api.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";
import { createTask, minuteOf, newChat, newestState } from "./scenario-schedule-api.ts";

const DUE_TASKS = 5;
const POLL_MS = 25;
const DUE_TIMEOUT_MS = 15_000;

/* once tasks share the next minute */
export async function dueToQueued(server: MarkhorServer): Promise<number[]> {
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
