import { fail, readExact, type Reader } from "../contract-reader.ts";

export type AcpAgentCapabilities = { steer: boolean; fork: boolean; model_in_place: boolean };

export type AcpAgentReach = "untried" | "reachable" | "failed";

export type AcpAgentStatus = { reach: AcpAgentReach; version?: string; failure?: string };

/* capabilities and status absent from older servers */
export type AcpAgent = {
  id: string;
  label: string;
  capabilities?: AcpAgentCapabilities;
  status?: AcpAgentStatus;
};

/* mirrors the server's AcpAgentId */
const ACP_AGENT_ID = /^[a-z0-9][a-z0-9-]{0,31}$/;

export function readAcpAgentId(reader: Reader, key: string): string {
  const id = reader.str(key);

  if (!ACP_AGENT_ID.test(id)) {
    fail(`${reader.path}.${key}`, "expected an ACP agent id");
  }

  return id;
}

/* absent unless an ACP chat */
export function readOptionalAcpAgentId(reader: Reader, key: string): { acp_agent?: string } {
  if (reader.raw(key) === undefined) {
    return {};
  }

  return { acp_agent: readAcpAgentId(reader, key) };
}

function readCapabilities(agent: Reader): AcpAgentCapabilities | null {
  if (agent.raw("capabilities") === undefined) {
    return null;
  }

  const caps = readExact(agent.raw("capabilities"), `${agent.path}.capabilities`, [
    "steer",
    "fork",
    "model_in_place",
  ]);

  return {
    steer: caps.bool("steer"),
    fork: caps.bool("fork"),
    model_in_place: caps.bool("model_in_place"),
  };
}

function readStatus(agent: Reader): AcpAgentStatus | null {
  if (agent.raw("status") === undefined) {
    return null;
  }

  const status = readExact(
    agent.raw("status"),
    `${agent.path}.status`,
    ["reach"],
    ["version", "failure"],
  );
  const version = status.raw("version") === undefined ? null : status.str("version");
  const failure = status.raw("failure") === undefined ? null : status.str("failure");

  return {
    reach: status.oneOf("reach", ["untried", "reachable", "failed"]),
    ...(version === null ? {} : { version }),
    ...(failure === null ? {} : { failure }),
  };
}

export function readAcpAgents(items: unknown[], path: string): AcpAgent[] {
  return items.map((item, index) => {
    const agent = readExact(item, `${path}[${index}]`, ["id", "label"], ["capabilities", "status"]);
    const capabilities = readCapabilities(agent);
    const status = readStatus(agent);

    return {
      id: readAcpAgentId(agent, "id"),
      label: agent.str("label"),
      ...(capabilities === null ? {} : { capabilities }),
      ...(status === null ? {} : { status }),
    };
  });
}
