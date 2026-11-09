import { formatClock } from "../schedule/schedule-describe.ts";
import type { AccountView } from "../contract/agent/account-contract.ts";
import type { AgentCliList, SignInState } from "../contract/agent/agent-cli-contract.ts";
import type { EndReason } from "../contract/run/run-end-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type {
  AccountLimits,
  LimitWindow,
  LimitsReply,
  UsageLimits,
} from "../contract/agent/usage-limits-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { accountLabel } from "./accounts-model.ts";

type LimitEndOption = { account?: string; text: string };

type LimitEndView = { head: string; options: LimitEndOption[] };

/* the window nearest its cap blocks */
function tightest(limits: UsageLimits | null): LimitWindow | null {
  const reported = (limits?.windows ?? []).filter((window) => window.used_fraction !== null);

  return reported.reduce<LimitWindow | null>((worst, window) => {
    const worstUsed = worst?.used_fraction ?? -1;

    return (window.used_fraction ?? -1) > worstUsed ? window : worst;
  }, null);
}

/* past resets are stale readings: left out */
function resetText(window: LimitWindow | null, now: number, timeZone?: string): string {
  const at = window?.resets_at ?? null;

  if (at === null || !(Date.parse(at) > now)) {
    return "";
  }

  return ` · resets ${formatClock(at, timeZone)}`;
}

function percentText(window: LimitWindow | null): string {
  return window?.used_fraction == null
    ? "not reported"
    : `${Math.round(window.used_fraction * 100)}%`;
}

export function limitChipLine(account: AccountLimits, now: number, timeZone?: string): string {
  const window = tightest(account.latest);
  const head = `${HARNESS_LABEL[account.harness]} · ${account.label}: ${percentText(window)}`;

  return window === null ? head : `${head}${resetText(window, now, timeZone)}`;
}

export function limitChipLines(reply: LimitsReply, now: number, timeZone?: string): string[] {
  return reply.accounts.map((account) => limitChipLine(account, now, timeZone));
}

const LIMIT_REASONS: readonly EndReason[] = ["usage_limit", "rate_limit"];

function limitsOf(
  reply: LimitsReply | undefined,
  harness: Harness,
  account: string | undefined,
): UsageLimits | null {
  if (reply === undefined) {
    return null;
  }

  if (account === undefined) {
    return reply.agents.find((agent) => agent.harness === harness)?.latest ?? null;
  }

  return reply.accounts.find((each) => each.account_id === account)?.latest ?? null;
}

/* cached list only: reading it never probes agents */
export function cachedSignIn(
  list: AgentCliList | undefined,
  harness: Harness,
): SignInState | undefined {
  return list?.agents.find((agent) => agent.harness === harness)?.sign_in;
}

export function limitEndView(input: {
  reason: EndReason | undefined;
  chat: { harness: Harness; account?: string };
  accounts: readonly AccountView[];
  limits: LimitsReply | undefined;
  nativeSignIn?: SignInState;
  timeZone?: string;
  now?: number;
}): LimitEndView | null {
  const { chat, reason } = input;
  const siblings = input.accounts.filter((account) => account.harness === chat.harness);

  if (reason === undefined || !LIMIT_REASONS.includes(reason) || siblings.length === 0) {
    return null;
  }

  const name = chat.account === undefined ? "Default" : accountLabel(chat.account, input.accounts);
  const window = tightest(limitsOf(input.limits, chat.harness, chat.account));
  const reset =
    reason === "usage_limit" ? "" : resetText(window, input.now ?? Date.now(), input.timeZone);

  const named: LimitEndOption[] = siblings
    .filter((account) => account.account_id !== chat.account && account.sign_in === "signed_in")
    .map((account) => ({
      account: account.account_id,
      text: `Switch to ${account.label}`,
    }));
  const toDefault = chat.account !== undefined && input.nativeSignIn === "signed_in";

  return {
    head: `Limit reached on ${name}${reset}`,
    options: toDefault ? [...named, { text: "Switch to Default" }] : named,
  };
}
