import type { ApiResult } from "../api/zenro-api.ts";
import type { AgentsApi } from "../agents/agents-api.ts";
import type {
  AgentCliView,
  AgentUpdateReply,
  AgentUpdateView,
} from "../contract/agent-cli-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

type AgentsState = {
  agents: AgentCliView[];
  updates: Map<Harness, AgentUpdateView>;
};

const STATES = new WeakMap<MockJournal, AgentsState>();
const STEP_MS = 350;
const UPDATER_LINES = ["Checking for updates", "Downloading 41 MB", "Installing", "Done"];

const base = {
  enabled: true,
  off_path_at: null,
  providers: [],
  fix: null,
  install_command: null,
  checked_at: "2026-10-26T09:00:00.000Z",
  update: null,
} satisfies Partial<AgentCliView>;

function seed(): AgentCliView[] {
  return [
    {
      ...base,
      harness: "claude",
      status: "ready",
      binary_path: "/Users/demo/.local/bin/claude",
      version: "2.1.310",
      minimum_version: "2.1.0",
      sign_in: "signed_in",
      account: "demo@example.com",
      update_command: "claude update",
      login_command: "claude auth login",
    },
    {
      ...base,
      harness: "codex",
      status: "too_old",
      binary_path: "/usr/local/bin/codex",
      version: "0.120.3",
      minimum_version: "0.146.0",
      sign_in: "unknown",
      account: null,
      fix: "Codex 0.120.3 is too old for Zenro. Update to 0.146.0 or newer (codex update).",
      update_command: "codex update",
      login_command: "codex login --device-auth",
    },
    {
      ...base,
      harness: "opencode",
      status: "signed_out",
      enabled: false,
      binary_path: "/opt/homebrew/bin/opencode",
      version: "2.1.4",
      minimum_version: "2.0.0",
      sign_in: "signed_out",
      account: null,
      fix: "Sign in with opencode auth login.",
      update_command: "opencode upgrade",
      login_command: "opencode auth login",
    },
    {
      ...base,
      harness: "pi",
      status: "not_installed",
      enabled: false,
      binary_path: null,
      off_path_at: "/Users/demo/.bun/bin/pi",
      version: null,
      minimum_version: "0.99.0",
      sign_in: "unknown",
      account: null,
      fix: "Found at /Users/demo/.bun/bin/pi, but not on the server's PATH. Add its folder to PATH or set ZENRO_PI_BIN.",
      update_command: "pi update --self",
      login_command: "pi",
      install_command: "npm install -g @earendil-works/pi-coding-agent",
    },
  ];
}

function state(journal: MockJournal): AgentsState {
  const found = STATES.get(journal) ?? { agents: seed(), updates: new Map() };

  STATES.set(journal, found);
  return found;
}

function withUpdates(current: AgentsState): AgentCliView[] {
  return current.agents.map((agent) => ({
    ...agent,
    update: current.updates.get(agent.harness) ?? null,
  }));
}

function finishUpdate(current: AgentsState, harness: Harness, from: string | null): void {
  const index = current.agents.findIndex((agent) => agent.harness === harness);
  const agent = current.agents[index];
  const running = current.updates.get(harness);

  if (agent === undefined || running === undefined) {
    return;
  }

  const to = harness === "codex" ? "0.164.0" : (agent.version ?? "2.1.310");

  current.agents[index] = {
    ...agent,
    status: agent.sign_in === "signed_out" ? "signed_out" : "ready",
    version: to,
    fix: agent.sign_in === "signed_out" ? agent.fix : null,
  };
  current.updates.set(harness, {
    ...running,
    outcome: from === to ? "already_latest" : "updated",
    to_version: to,
    exit_code: 0,
    ended_at: new Date().toISOString(),
  });
}

function runMockUpdate(current: AgentsState, harness: Harness, from: string | null): void {
  UPDATER_LINES.forEach((line, index) => {
    setTimeout(
      () => {
        const running = current.updates.get(harness);

        if (running === undefined) {
          return;
        }

        current.updates.set(harness, { ...running, output: `${running.output}${line}\n` });
      },
      (index + 1) * STEP_MS,
    );
  });
  setTimeout(() => finishUpdate(current, harness, from), (UPDATER_LINES.length + 1) * STEP_MS);
}

export function mockAgentsApi(journal: MockJournal, read: Run, write: Run): AgentsApi {
  const env = journal.environmentId;

  return {
    listAgents: () =>
      read(() => ok(200, { environment_id: env, agents: withUpdates(state(journal)) })),
    getAgentUpdate: (harness) =>
      read(() => {
        const update = state(journal).updates.get(harness);

        return update === undefined
          ? rejection(journal, "not_found", "no update has run since the server started")
          : ok(200, update);
      }),
    startAgentUpdate: (harness) =>
      write(() => {
        const current = state(journal);
        const agent = current.agents.find((each) => each.harness === harness);
        const running = current.updates.get(harness);

        if (agent === undefined || agent.binary_path === null) {
          return rejection(journal, "not_found", `${harness} is not installed on this machine.`);
        }

        if (running?.outcome === "running") {
          return ok<AgentUpdateReply>(200, {
            environment_id: env,
            replayed: true,
            update: running,
          });
        }

        const started: AgentUpdateView = {
          outcome: "running",
          from_version: agent.version,
          to_version: null,
          exit_code: null,
          last_line: null,
          output: "",
          started_at: new Date().toISOString(),
          ended_at: null,
        };

        current.updates.set(harness, started);
        runMockUpdate(current, harness, agent.version);

        return ok<AgentUpdateReply>(202, { environment_id: env, replayed: false, update: started });
      }),
  };
}
