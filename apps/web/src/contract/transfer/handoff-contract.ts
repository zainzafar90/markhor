import { readOptionalAccountId } from "../agent/account-contract.ts";
import { readOptionalAcpAgentId } from "../agent/acp-agent-contract.ts";
import {
  CONTROL_KEYS,
  readControls,
  type AgentControls,
} from "../agent/agent-controls-contract.ts";
import { readExact, readUuid, type Reader } from "../contract-reader.ts";
import { HARNESSES, type Harness } from "../agent/harness-contract.ts";

/* account absent: the Default account */
export type AgentRef = { harness: Harness; acp_agent?: string; model: string; account?: string };

export const SWITCH_KINDS = ["switched", "fresh", "started_fresh", "moved"] as const;

export type SwitchKind = (typeof SWITCH_KINDS)[number];

export type PendingSwitch = {
  from: AgentRef;
  from_controls: AgentControls;
  kind: SwitchKind;
  resumes: boolean;
  mode_note?: string;
  /* the machine a moved chat came from */
  moved_from?: string;
};

export type AgentSwitched = {
  agent: AgentRef;
  controls: AgentControls;
  session: { native_session_id: string; resume_session_id: string | null };
  pending: PendingSwitch | null;
};

export type SwitchAgentRequest = {
  harness: Harness;
  acp_agent?: string;
  account?: string;
  model?: string;
  effort?: string;
  fresh: boolean;
  last_ordinal: number;
  expected_agent?: AgentRef;
};

export type SwitchAgentReply = {
  environment_id: string;
  changed: boolean;
  switched: AgentSwitched;
};

function readAgentRef(value: unknown, path: string): AgentRef {
  const ref = readExact(value, path, ["harness", "model"], ["acp_agent", "account"]);

  return {
    harness: ref.oneOf("harness", HARNESSES),
    ...readOptionalAcpAgentId(ref, "acp_agent"),
    model: ref.str("model"),
    ...readOptionalAccountId(ref, "account"),
  };
}

function readControlSet(value: unknown, path: string): AgentControls {
  return readControls(readExact(value, path, CONTROL_KEYS));
}

export function readModeNote(reader: Reader): { mode_note?: string } {
  return reader.raw("mode_note") === undefined ? {} : { mode_note: reader.str("mode_note") };
}

export function readMovedFrom(reader: Reader): { moved_from?: string } {
  return reader.raw("moved_from") === undefined ? {} : { moved_from: reader.str("moved_from") };
}

export function readPendingSwitch(value: unknown, path: string): PendingSwitch {
  const pending = readExact(
    value,
    path,
    ["from", "from_controls", "kind", "resumes"],
    ["mode_note", "moved_from"],
  );

  return {
    from: readAgentRef(pending.raw("from"), `${path}.from`),
    from_controls: readControlSet(pending.raw("from_controls"), `${path}.from_controls`),
    kind: pending.oneOf("kind", SWITCH_KINDS),
    resumes: pending.bool("resumes"),
    ...readModeNote(pending),
    ...readMovedFrom(pending),
  };
}

export function readAgentSwitched(value: unknown, path: string): AgentSwitched {
  const switched = readExact(value, path, ["agent", "controls", "session", "pending"]);
  const session = readExact(switched.raw("session"), `${path}.session`, [
    "native_session_id",
    "resume_session_id",
  ]);
  const pending = switched.raw("pending");

  return {
    agent: readAgentRef(switched.raw("agent"), `${path}.agent`),
    controls: readControlSet(switched.raw("controls"), `${path}.controls`),
    session: {
      native_session_id: session.str("native_session_id"),
      resume_session_id: session.nullableStr("resume_session_id"),
    },
    pending: pending === null ? null : readPendingSwitch(pending, `${path}.pending`),
  };
}

export function readSwitchAgentRequest(value: unknown): SwitchAgentRequest {
  const request = readExact(
    value,
    "switch_agent_request",
    ["harness", "fresh", "last_ordinal"],
    ["acp_agent", "account", "model", "effort", "expected_agent"],
  );

  return {
    harness: request.oneOf("harness", HARNESSES),
    ...readOptionalAcpAgentId(request, "acp_agent"),
    ...readOptionalAccountId(request, "account"),
    ...(request.raw("model") === undefined ? {} : { model: request.str("model") }),
    ...(request.raw("effort") === undefined ? {} : { effort: request.str("effort") }),
    fresh: request.bool("fresh"),
    last_ordinal: request.uint("last_ordinal"),
    ...(request.raw("expected_agent") === undefined
      ? {}
      : {
          expected_agent: readAgentRef(
            request.raw("expected_agent"),
            "switch_agent_request.expected_agent",
          ),
        }),
  };
}

export function readSwitchAgentReply(value: unknown): SwitchAgentReply {
  const reply = readExact(value, "switch_agent", ["environment_id", "changed", "switched"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    changed: reply.bool("changed"),
    switched: readAgentSwitched(reply.raw("switched"), "switch_agent.switched"),
  };
}
