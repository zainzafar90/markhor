import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import type { SwitchKind } from "../contract/transfer/handoff-contract.ts";
import type { HandoffFacts } from "../contract/transfer/handoff-event-contract.ts";
import { agentName } from "./handoff-agent-label.ts";
import { formatTokens } from "./handoff-format.ts";

export type DividerText = {
  title: string;
  brief: { label: string; blobId: string | null } | null;
  note: string | null;
};

const LEAD: Record<SwitchKind, string> = {
  switched: "Switched to",
  fresh: "Fresh session",
  started_fresh: "Started fresh",
  moved: "Moved from",
};

function titleOf(facts: HandoffFacts, acpAgents: readonly AcpAgent[]): string {
  const agent = agentName(
    {
      harness: facts.agent,
      ...(facts.acp_agent === undefined ? {} : { acp_agent: facts.acp_agent }),
    },
    acpAgents,
  );
  const lead = LEAD[facts.switch_kind];
  const named = facts.account === undefined ? agent : `${agent} · ${facts.account}`;

  if (facts.switch_kind === "moved") {
    return `${lead} ${facts.moved_from ?? "another machine"} · native session not carried`;
  }

  return facts.switch_kind === "switched"
    ? `${lead} ${named} · ${facts.model}`
    : `${lead} · ${named} · ${facts.model}`;
}

export function dividerText(facts: HandoffFacts, acpAgents: readonly AcpAgent[]): DividerText {
  return {
    title: titleOf(facts, acpAgents),
    brief:
      facts.brief_tokens === null
        ? null
        : {
            label: `brief ${formatTokens(facts.brief_tokens)} tokens`,
            blobId: facts.brief_blob_id,
          },
    note: facts.mode_note ?? null,
  };
}
