import type { ApiResult } from "../api/zenro-api.ts";
import type { AgentsApi } from "../agents/agents-api.ts";
import type {
  AgentCliView,
  AgentUpdateReply,
  AgentUpdateView,
} from "../contract/agent-cli-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import { seedAgents } from "./mock-agents-seed.ts";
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

function state(journal: MockJournal): AgentsState {
  const found = STATES.get(journal) ?? { agents: seedAgents(), updates: new Map() };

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
    sign_in: agent.sign_in === "unknown" ? "signed_in" : agent.sign_in,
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
