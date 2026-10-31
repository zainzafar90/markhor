import { readExact, readUuid, type Reader } from "../contract-reader.ts";

/* a script named setup runs on worktree create */
export const SETUP_SCRIPT = "setup";

export const SCRIPT_TRIGGERS = ["setup", "manual"] as const;

export type ScriptTrigger = (typeof SCRIPT_TRIGGERS)[number];

/* unknown: the server stopped mid-run */
export const SCRIPT_RUN_STATUSES = [
  "running",
  "succeeded",
  "failed",
  "timed_out",
  "stopped",
  "unknown",
] as const;

export type ScriptRunStatus = (typeof SCRIPT_RUN_STATUSES)[number];

export type ProjectScript = { name: string; command: string; timeout_secs: number };

export type SetProjectScripts = { scripts: ProjectScript[] };

export type ProjectScripts = {
  environment_id: string;
  project_id: string;
  scripts: ProjectScript[];
};

/* output keeps the tail; truncated says so */
export type ScriptRun = {
  run_id: string;
  conversation_id: string;
  name: string;
  command: string;
  trigger: ScriptTrigger;
  status: ScriptRunStatus;
  exit_code: number | null;
  output: string;
  output_truncated: boolean;
  started_at: string;
  ended_at: string | null;
};

export type ScriptRunList = { environment_id: string; runs: ScriptRun[] };

export type StartScriptRun = { run_id: string; name: string };

export type ScriptRunReply = { environment_id: string; replayed: boolean; run: ScriptRun };

function readScript(value: unknown, path: string): ProjectScript {
  const script = readExact(value, path, ["name", "command", "timeout_secs"]);

  return {
    name: script.str("name"),
    command: script.str("command"),
    timeout_secs: script.uint("timeout_secs"),
  };
}

function readScriptList(reader: Reader): ProjectScript[] {
  return reader
    .list("scripts")
    .map((item, index) => readScript(item, `${reader.path}.scripts[${index}]`));
}

export function readSetProjectScripts(value: unknown): SetProjectScripts {
  return { scripts: readScriptList(readExact(value, "set_scripts", ["scripts"])) };
}

export function readProjectScripts(value: unknown): ProjectScripts {
  const reply = readExact(value, "scripts", ["environment_id", "project_id", "scripts"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    project_id: readUuid(reply, "project_id"),
    scripts: readScriptList(reply),
  };
}

const RUN_KEYS = [
  "run_id",
  "conversation_id",
  "name",
  "command",
  "trigger",
  "status",
  "exit_code",
  "output",
  "output_truncated",
  "started_at",
  "ended_at",
] as const;

function readRun(value: unknown, path: string): ScriptRun {
  const run = readExact(value, path, RUN_KEYS);

  return {
    run_id: readUuid(run, "run_id"),
    conversation_id: readUuid(run, "conversation_id"),
    name: run.str("name"),
    command: run.str("command"),
    trigger: run.oneOf("trigger", SCRIPT_TRIGGERS),
    status: run.oneOf("status", SCRIPT_RUN_STATUSES),
    exit_code: run.nullableUint("exit_code"),
    output: run.str("output"),
    output_truncated: run.bool("output_truncated"),
    started_at: run.str("started_at"),
    ended_at: run.nullableStr("ended_at"),
  };
}

export function readScriptRunList(value: unknown): ScriptRunList {
  const list = readExact(value, "script_runs", ["environment_id", "runs"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    runs: list.list("runs").map((item, index) => readRun(item, `script_runs.runs[${index}]`)),
  };
}

export function readStartScriptRun(value: unknown): StartScriptRun {
  const body = readExact(value, "start_script", ["run_id", "name"]);

  return { run_id: readUuid(body, "run_id"), name: body.str("name") };
}

export function readScriptRunReply(value: unknown): ScriptRunReply {
  const reply = readExact(value, "script_run", ["environment_id", "replayed", "run"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    run: readRun(reply.raw("run"), "script_run.run"),
  };
}
