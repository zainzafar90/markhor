import { uuidV7 } from "../api/uuid-v7.ts";
import {
  SETUP_SCRIPT,
  type ProjectScript,
  type ScriptRun,
  type ScriptRunReply,
} from "../contract/workspace/project-script-contract.ts";
import type { ScriptsApi } from "../scripts/scripts-api.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection, type Run } from "./mock-reply.ts";

type ScriptState = { scripts: Map<string, ProjectScript[]>; runs: Map<string, ScriptRun[]> };

const STATES = new WeakMap<MockJournal, ScriptState>();
const RUN_MS = 1_800;

const DEFAULT_SCRIPTS: ProjectScript[] = [
  { name: "setup", command: "pnpm install --frozen-lockfile", timeout_secs: 600 },
  { name: "dev", command: "pnpm dev", timeout_secs: 3_600 },
  { name: "test", command: "pnpm test", timeout_secs: 900 },
];

const OUTPUT: Record<string, string> = {
  setup: "Lockfile is up to date\nPackages: +412\nDone in 6.2s\n",
  test: "✔ 214 tests passed\n",
  dev: "VITE v8.3.5  ready in 412 ms\n➜  Local:   http://127.0.0.1:5173/\n",
};

function state(journal: MockJournal): ScriptState {
  const found = STATES.get(journal) ?? { scripts: new Map(), runs: new Map() };

  STATES.set(journal, found);
  return found;
}

function scriptsOf(journal: MockJournal, projectId: string): ProjectScript[] {
  const scripts = state(journal).scripts;

  if (!scripts.has(projectId)) {
    scripts.set(projectId, DEFAULT_SCRIPTS);
  }

  return scripts.get(projectId) ?? [];
}

function newRun(chatId: string, script: ProjectScript, runId: string): ScriptRun {
  return {
    run_id: runId,
    conversation_id: chatId,
    name: script.name,
    command: script.command,
    trigger: script.name === SETUP_SCRIPT ? "setup" : "manual",
    status: "running",
    exit_code: null,
    output: "",
    output_truncated: false,
    started_at: new Date().toISOString(),
    ended_at: null,
  };
}

function finish(run: ScriptRun, status: ScriptRun["status"], exit: number | null): void {
  run.status = status;
  run.exit_code = exit;
  run.output = OUTPUT[run.name] ?? `$ ${run.command}\n`;
  run.ended_at = new Date().toISOString();
}

/* worktree chats show a finished setup */
function runsOf(journal: MockJournal, chatId: string): ScriptRun[] {
  const runs = state(journal).runs;
  const chat = journal.conversations.get(chatId);

  if (!runs.has(chatId) && chat?.worktreeId && chat.projectId) {
    const setup = scriptsOf(journal, chat.projectId).find((each) => each.name === SETUP_SCRIPT);
    const run = setup ? newRun(chatId, setup, uuidV7()) : null;

    if (run) {
      finish(run, "succeeded", 0);
      run.started_at = new Date(Date.now() - 6_200).toISOString();
    }

    runs.set(chatId, run ? [run] : []);
  }

  return runs.get(chatId) ?? [];
}

function latest(runs: readonly ScriptRun[]): ScriptRun[] {
  const byName = new Map(runs.map((run) => [run.name, run]));

  return [...byName.values()];
}

function reply(journal: MockJournal, run: ScriptRun, replayed: boolean): ScriptRunReply {
  return { environment_id: journal.environmentId, replayed, run: { ...run } };
}

function start(journal: MockJournal, chatId: string, runId: string, name: string) {
  const chat = journal.conversations.get(chatId);
  const script = chat?.projectId
    ? scriptsOf(journal, chat.projectId).find((each) => each.name === name)
    : undefined;
  const runs = runsOf(journal, chatId);
  const earlier = runs.find((run) => run.run_id === runId);

  if (earlier) {
    return ok(200, reply(journal, earlier, true));
  }

  if (!script) {
    return rejection(journal, "not_found", `the project has no script ${name}`);
  }

  if (runs.some((run) => run.name === name && run.status === "running")) {
    return rejection(journal, "run_active", `${name} is already running in this chat`);
  }

  const run = newRun(chatId, script, runId);

  runs.push(run);

  if (name !== "dev") {
    setTimeout(() => finish(run, "succeeded", 0), RUN_MS);
  } else {
    run.output = OUTPUT["dev"] ?? "";
  }

  return ok(201, reply(journal, run, false));
}

function stop(journal: MockJournal, runId: string) {
  const run = [...state(journal).runs.values()].flat().find((each) => each.run_id === runId);

  if (!run) {
    return rejection(journal, "not_found", "script run not found");
  }

  if (run.status === "running") {
    finish(run, "stopped", null);
  }

  return ok(200, reply(journal, run, false));
}

export function mockScriptsApi(journal: MockJournal, read: Run, write: Run): ScriptsApi {
  const env = journal.environmentId;

  return {
    getProjectScripts: (projectId) =>
      read(() =>
        ok(200, {
          environment_id: env,
          project_id: projectId,
          scripts: scriptsOf(journal, projectId),
        }),
      ),
    getProjectFile: (projectId) =>
      read(() =>
        ok(200, {
          environment_id: env,
          project_id: projectId,
          found: false,
          scripts: [],
          ignored: [],
          problem: null,
        }),
      ),
    setProjectScripts: (projectId, body) =>
      write(() => {
        state(journal).scripts.set(projectId, body.scripts);

        return ok(200, { environment_id: env, project_id: projectId, scripts: body.scripts });
      }),
    listScriptRuns: (chatId) =>
      read(() =>
        ok(200, {
          environment_id: env,
          runs: latest(runsOf(journal, chatId)).map((run) => ({ ...run })),
        }),
      ),
    startScriptRun: (chatId, body) => write(() => start(journal, chatId, body.run_id, body.name)),
    stopScriptRun: (runId) => write(() => stop(journal, runId)),
  };
}
