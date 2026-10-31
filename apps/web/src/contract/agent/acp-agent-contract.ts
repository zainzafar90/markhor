import { fail, readExact, type Reader } from "../contract-reader.ts";

export type AcpAgent = { id: string; label: string };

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

export function readAcpAgents(items: unknown[], path: string): AcpAgent[] {
  return items.map((item, index) => {
    const agent = readExact(item, `${path}[${index}]`, ["id", "label"]);

    return { id: readAcpAgentId(agent, "id"), label: agent.str("label") };
  });
}
