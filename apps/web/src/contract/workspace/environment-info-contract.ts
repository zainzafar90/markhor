import { readAcpAgents, type AcpAgent } from "../agent/acp-agent-contract.ts";
import { fail, readExact, readOptionalStr, readUuid } from "../contract-reader.ts";
import { readHarness, type Harness } from "../agent/harness-contract.ts";

export type EnvironmentInfo = {
  environment_id: string;
  journal_generation: number;
  seq: number;
  harnesses: Harness[];
  /* harnesses whose agent can steer a live turn */
  steer_harnesses: Harness[];
  /* keep references read-only; absent from older servers */
  reference_harnesses?: Harness[];
  /* configured ACP agents; empty when there are none */
  acp_agents: AcpAgent[];
  /* the machine's display name; absent from older servers */
  machine_name?: string;
  /* the server home folder; absent from older servers */
  home_dir?: string;
};

/* the first harness is the default */
function readHarnesses(items: unknown[]): Harness[] {
  if (items.length === 0) {
    return fail("environment.harnesses", "expected at least one harness");
  }

  return items.map((item, index) => readHarness(item, `environment.harnesses[${index}]`));
}

export function readEnvironmentInfo(value: unknown): EnvironmentInfo {
  const info = readExact(
    value,
    "environment",
    ["environment_id", "journal_generation", "seq", "harnesses"],
    ["steer_harnesses", "reference_harnesses", "acp_agents", "machine_name", "home_dir"],
  );
  const machine = readOptionalStr(info, "machine_name");
  const home = readOptionalStr(info, "home_dir");
  const steer = info.raw("steer_harnesses") === undefined ? [] : info.list("steer_harnesses");
  const references =
    info.raw("reference_harnesses") === undefined ? null : info.list("reference_harnesses");
  const acp = info.raw("acp_agents") === undefined ? [] : info.list("acp_agents");

  return {
    environment_id: readUuid(info, "environment_id"),
    journal_generation: info.uint("journal_generation"),
    seq: info.uint("seq"),
    harnesses: readHarnesses(info.list("harnesses")),
    steer_harnesses: steer.map((item, index) =>
      readHarness(item, `environment.steer_harnesses[${index}]`),
    ),
    ...(references === null
      ? {}
      : {
          reference_harnesses: references.map((item, index) =>
            readHarness(item, `environment.reference_harnesses[${index}]`),
          ),
        }),
    acp_agents: readAcpAgents(acp, "environment.acp_agents"),
    ...(machine === null ? {} : { machine_name: machine }),
    ...(home === null ? {} : { home_dir: home }),
  };
}
