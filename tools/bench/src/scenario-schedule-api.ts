import { call, createConversation, uuidV7 } from "./bench-api.ts";
import type { ZenroServer } from "./bench-server.ts";

export type TaskSpec = {
  name: string;
  schedule: Record<string, unknown>;
  chat: string;
  enabled: boolean;
};

export async function createTask(server: ZenroServer, spec: TaskSpec): Promise<string> {
  const id = uuidV7();

  await call(server, "POST", "/v1/schedule/tasks", {
    task_id: id,
    name: spec.name,
    prompt: "check the build",
    schedule: spec.schedule,
    time_zone: "UTC",
    target: { kind: "chat", conversation_id: spec.chat },
    enabled: spec.enabled,
  });

  return id;
}

export async function newChat(server: ZenroServer, title: string): Promise<string> {
  return createConversation(server, title);
}

/* the newest run's state, or null before any run */
export async function newestState(server: ZenroServer, task: string): Promise<string | null> {
  const reply = await call(server, "GET", `/v1/schedule/tasks/${task}/runs?limit=1`);
  const runs = typeof reply === "object" && reply !== null && "runs" in reply ? reply.runs : null;

  if (!Array.isArray(runs)) {
    throw new Error(`runs reply has no list: ${JSON.stringify(reply)}`);
  }

  const first: unknown = runs[0];

  if (first === undefined) {
    return null;
  }

  if (typeof first === "object" && first !== null && "state" in first) {
    if (typeof first.state === "string") {
      return first.state;
    }
  }

  throw new Error(`run has no state: ${JSON.stringify(first)}`);
}

export async function runNow(server: ZenroServer, task: string): Promise<void> {
  await call(server, "POST", `/v1/schedule/tasks/${task}/run-now`, {});
}

/* local YYYY-MM-DDTHH:MM of a UTC instant */
export function minuteOf(epochMs: number): string {
  return new Date(epochMs).toISOString().slice(0, 16);
}
