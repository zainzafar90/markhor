import { readExact, readUuid } from "../contract-reader.ts";
import { readHarness, type Harness } from "./harness-contract.ts";

export const AGENT_CLI_STATUSES = [
  "ready",
  "not_installed",
  "too_old",
  "signed_out",
  "unknown",
] as const;

export type AgentCliStatus = (typeof AGENT_CLI_STATUSES)[number];

export const SIGN_IN_STATES = ["signed_in", "signed_out", "unknown"] as const;

export type SignInState = (typeof SIGN_IN_STATES)[number];

const UPDATE_OUTCOMES = ["running", "updated", "already_latest", "failed", "unknown"] as const;

type UpdateOutcome = (typeof UPDATE_OUTCOMES)[number];

type ProviderSignIn = { provider: string; state: SignInState };

export type AgentUpdateView = {
  outcome: UpdateOutcome;
  from_version: string | null;
  to_version: string | null;
  exit_code: number | null;
  last_line: string | null;
  output: string;
  started_at: string;
  ended_at: string | null;
};

export type AgentCliView = {
  harness: Harness;
  status: AgentCliStatus;
  enabled: boolean;
  binary_path: string | null;
  off_path_at: string | null;
  version: string | null;
  minimum_version: string;
  sign_in: SignInState;
  account: string | null;
  providers: ProviderSignIn[];
  fix: string | null;
  update_command: string;
  login_command: string;
  install_command: string | null;
  checked_at: string;
  update: AgentUpdateView | null;
  /* newest release found; null: not looked up */
  latest_version: string | null;
  /* null: not looked up */
  update_available: boolean | null;
};

export type AgentCliList = { environment_id: string; agents: AgentCliView[] };

export type AgentUpdateReply = {
  environment_id: string;
  replayed: boolean;
  update: AgentUpdateView;
};

const UPDATE_KEYS = [
  "outcome",
  "from_version",
  "to_version",
  "exit_code",
  "last_line",
  "output",
  "started_at",
  "ended_at",
] as const;

const VIEW_KEYS = [
  "harness",
  "status",
  "enabled",
  "binary_path",
  "off_path_at",
  "version",
  "minimum_version",
  "sign_in",
  "account",
  "providers",
  "fix",
  "update_command",
  "login_command",
  "install_command",
  "checked_at",
  "update",
] as const;

function readUpdate(value: unknown, path: string): AgentUpdateView {
  const update = readExact(value, path, UPDATE_KEYS);

  return {
    outcome: update.oneOf("outcome", UPDATE_OUTCOMES),
    from_version: update.nullableStr("from_version"),
    to_version: update.nullableStr("to_version"),
    exit_code: update.nullableNumber("exit_code"),
    last_line: update.nullableStr("last_line"),
    output: update.str("output"),
    started_at: update.str("started_at"),
    ended_at: update.nullableStr("ended_at"),
  };
}

function readProvider(value: unknown, path: string): ProviderSignIn {
  const provider = readExact(value, path, ["provider", "state"]);

  return { provider: provider.str("provider"), state: provider.oneOf("state", SIGN_IN_STATES) };
}

function readView(value: unknown, path: string): AgentCliView {
  const view = readExact(value, path, VIEW_KEYS, ["latest_version", "update_available"]);
  const update = view.raw("update");

  return {
    harness: readHarness(view.raw("harness"), `${path}.harness`),
    status: view.oneOf("status", AGENT_CLI_STATUSES),
    enabled: view.bool("enabled"),
    binary_path: view.nullableStr("binary_path"),
    off_path_at: view.nullableStr("off_path_at"),
    version: view.nullableStr("version"),
    minimum_version: view.str("minimum_version"),
    sign_in: view.oneOf("sign_in", SIGN_IN_STATES),
    account: view.nullableStr("account"),
    providers: view
      .list("providers")
      .map((item, index) => readProvider(item, `${path}.providers[${index}]`)),
    fix: view.nullableStr("fix"),
    update_command: view.str("update_command"),
    login_command: view.str("login_command"),
    install_command: view.nullableStr("install_command"),
    checked_at: view.str("checked_at"),
    update: update === null ? null : readUpdate(update, `${path}.update`),
    latest_version: view.nullableStr("latest_version"),
    update_available: view.nullableBool("update_available"),
  };
}

export function readAgentUpdate(value: unknown): AgentUpdateView {
  return readUpdate(value, "agent_update");
}

export function readAgentCliList(value: unknown): AgentCliList {
  const list = readExact(value, "agent_cli_list", ["environment_id", "agents"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    agents: list.list("agents").map((item, index) => readView(item, `agents[${index}]`)),
  };
}

export function readAgentUpdateReply(value: unknown): AgentUpdateReply {
  const reply = readExact(value, "agent_update_reply", ["environment_id", "replayed", "update"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    update: readUpdate(reply.raw("update"), "agent_update_reply.update"),
  };
}
