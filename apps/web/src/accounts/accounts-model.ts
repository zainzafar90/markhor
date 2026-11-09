import {
  loginLine,
  type LinePlan,
  type Tone,
  type TerminalAnswer,
} from "../agents/agent-card-model.ts";
import type { SignInState } from "../contract/agent/agent-cli-contract.ts";
import type { AccountView, FoundFolder } from "../contract/agent/account-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { foundAccountForm, type AddForm } from "./accounts-form.ts";

export function signInLabel(account: AccountView): string {
  switch (account.sign_in) {
    case "signed_in": {
      return account.signed_in_as === null ? "Signed in" : `Signed in as ${account.signed_in_as}`;
    }
    case "signed_out": {
      return "Signed out";
    }
    case "unknown": {
      return "Unknown";
    }
  }
}

const TONE: Record<SignInState, Tone> = { signed_in: "ok", signed_out: "warn", unknown: "muted" };

export function signInTone(state: SignInState): Tone {
  return TONE[state];
}

export function chatsLine(count: number): string {
  if (count === 0) {
    return "No chats";
  }

  return count === 1 ? "1 chat" : `${count} chats`;
}

export function accountsOf(list: readonly AccountView[], harness: Harness): AccountView[] {
  return list.filter((account) => account.harness === harness);
}

/* a signed-in account needs no login */
export function accountSignInPlan(
  account: AccountView,
  permission: TerminalAnswer | null,
): LinePlan {
  if (account.sign_in === "signed_in") {
    return { kind: "none" };
  }

  return loginLine(account.login_command, permission);
}

export function foldersLine(found: FoundFolder): string {
  return `Found, not added: ${found.folder}`;
}

/* null form: agent holds no accounts */
export type FoundRow = { folder: string; line: string; form: AddForm | null };

export function foundRows(found: readonly FoundFolder[]): FoundRow[] {
  return found.map((each) => ({
    folder: each.folder,
    line: foldersLine(each),
    form: foundAccountForm(each),
  }));
}

export function removedLine(folder: string): string {
  return `Removed. Its folder stays at ${folder}.`;
}

/* removed accounts are never labelled Default */
export function accountLabel(id: string, accounts: readonly AccountView[]): string {
  return accounts.find((each) => each.account_id === id)?.label ?? "removed account";
}
