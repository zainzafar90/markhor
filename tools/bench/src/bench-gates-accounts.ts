import { ms, once, onceWithin, type Gate } from "./bench-gate-builders.ts";
import { NO_BROWSER, type Note } from "./bench-notes.ts";
import { max, percentile } from "./bench-stats.ts";
import type { AccountsResult } from "./scenario-accounts.ts";

const LIST_MS = 50;
const COLD_MS = 3_000;

function callGate(name: string, calls: number, detail: string): Gate {
  return once("S52", name, "0 CLI calls", `${calls} CLI calls ${detail}`, calls, calls === 0);
}

export function accountsGates(result: AccountsResult): Gate[] {
  return [
    onceWithin(
      "S52",
      `Account list read, ${result.accounts} accounts, probes cached`,
      result.cachedMs,
      LIST_MS,
      "reads",
    ),
    onceWithin(
      "S52",
      `Account list refresh, ${result.accounts} accounts probed`,
      result.coldMs,
      COLD_MS,
      "refreshes",
    ),
    callGate(
      "CLI calls by cached account reads",
      result.cachedCalls,
      `in ${result.cachedMs.length} reads`,
    ),
    callGate("CLI calls while idle", result.idle.calls, `in ${result.idle.seconds} s`),
  ];
}

export function accountsNotes(result: AccountsResult): Note[] {
  return [
    {
      scenario: "S52",
      name: "CLI calls per refresh",
      value: `${result.callsPerRefresh} (version is not asked; sign-in once per account, pi checks five providers)`,
    },
    {
      scenario: "S52",
      name: "Refresh p50 / max",
      value: `${ms(percentile(result.coldMs, 0.5))} / ${ms(max(result.coldMs))}`,
    },
    {
      scenario: "S52",
      name: "Spawn overhead of an account",
      value:
        "one env var and one indexed row read per turn; its p95 is gated in-process by the server test an_accounts_folder_lookup_at_claim_costs_under_a_millisecond",
    },
    {
      scenario: "S52",
      name: "Page paint",
      value: NO_BROWSER,
    },
  ];
}
