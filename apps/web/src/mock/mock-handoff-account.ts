import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { mockAccountViews } from "./mock-accounts.ts";
import type { MockJournal } from "./mock-journal.ts";

type Agent = { harness: Harness; account?: string | undefined };

/* a native session lives in one account's folder */
export function runKey(agent: Agent): string {
  return agent.account === undefined ? agent.harness : `${agent.harness}#${agent.account}`;
}

export function sameMockAgent(left: Agent, right: Agent): boolean {
  return runKey(left) === runKey(right);
}

export function mockAccountLabel(journal: MockJournal, id: string | undefined): string | undefined {
  return mockAccountViews(journal).find((account) => account.account_id === id)?.label;
}

export function accountProblem(
  journal: MockJournal,
  agent: Agent,
): { code: ErrorCode; message: string } | null {
  if (agent.account === undefined) {
    return null;
  }

  const found = mockAccountViews(journal).find((account) => account.account_id === agent.account);

  if (found === undefined) {
    return { code: "not_found", message: "no such account" };
  }

  return found.harness === agent.harness
    ? null
    : { code: "invalid", message: `${found.label} is not a ${agent.harness} account` };
}
