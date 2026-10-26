import { uuidV7 } from "../api/uuid-v7.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import type { AccountsApi } from "../accounts/accounts-api.ts";
import { labelProblem } from "../accounts/accounts-form.ts";
import {
  ACCOUNT_HARNESSES,
  type AccountReply,
  type AccountView,
} from "../contract/account-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import type { AccountLimits } from "../contract/usage-limits-contract.ts";
import { loginCommand, seedAccountWindows, seedAccounts } from "./mock-accounts-seed.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

const STATES = new WeakMap<MockJournal, AccountView[]>();

const VARIABLE: Partial<Record<Harness, [string, string]>> = {
  claude: ["CLAUDE_CONFIG_DIR", "claude auth login"],
  codex: ["CODEX_HOME", "codex login --device-auth"],
  pi: ["PI_CODING_AGENT_DIR", "pi"],
};

function accountsOf(journal: MockJournal): AccountView[] {
  const found = STATES.get(journal) ?? seedAccounts();

  STATES.set(journal, found);
  return found;
}

function chatsUsing(journal: MockJournal, id: string): number {
  return [...journal.conversations.values()].filter(
    (chat) => chat.account === id && chat.archivedAt === null,
  ).length;
}

/* the list with live chat counts */
export function mockAccountViews(journal: MockJournal): AccountView[] {
  return accountsOf(journal).map((account) => ({
    ...account,
    chats: chatsUsing(journal, account.account_id),
  }));
}

/* a row per account; none reported yet reads null */
export function mockAccountLimits(journal: MockJournal): AccountLimits[] {
  return accountsOf(journal).map((account) => {
    const windows = seedAccountWindows(account.account_id);

    return {
      account_id: account.account_id,
      harness: account.harness,
      label: account.label,
      latest:
        windows.length === 0
          ? null
          : {
              harness: account.harness,
              account_id: account.account_id,
              windows,
              plan: null,
              observed_at: new Date().toISOString(),
            },
    };
  });
}

function taken(journal: MockJournal, harness: Harness, label: string, except: string): boolean {
  return accountsOf(journal).some(
    (each) =>
      each.harness === harness &&
      each.account_id !== except &&
      each.label.toLowerCase() === label.toLowerCase(),
  );
}

function clashLine(label: string): string {
  return `An account named ${label} already exists`;
}

function create(harness: Harness, label: string, folder: string | undefined): AccountView {
  const id = uuidV7();
  const [variable, command] = VARIABLE[harness] ?? ["", ""];
  const where = folder ?? `/Users/demo/.zenro/accounts/${harness}/${id}`;

  return {
    account_id: id,
    harness,
    label,
    folder: where,
    created_at: new Date().toISOString(),
    sign_in: "signed_out",
    signed_in_as: null,
    checked_at: null,
    login_command: loginCommand(variable, where, command),
    chats: 0,
  };
}

function usesLine(count: number, label: string): string {
  return count === 1
    ? `1 chat uses ${label}; archive it first`
    : `${count} chats use ${label}; archive them first`;
}

export function mockAccountsApi(journal: MockJournal, read: Run, write: Run): AccountsApi {
  const env = journal.environmentId;

  return {
    listAccounts: () =>
      read(() => ok(200, { environment_id: env, accounts: mockAccountViews(journal), found: [] })),
    addAccount: (body) =>
      write(() => {
        const label = body.label.trim();
        const problem = labelProblem(label);

        if (!ACCOUNT_HARNESSES.some((each) => each === body.harness)) {
          return rejection(journal, "unsupported", `${body.harness} has no accounts yet`);
        }

        if (problem !== null) {
          return rejection(journal, "invalid", problem);
        }

        if (taken(journal, body.harness, label, "")) {
          return rejection(journal, "account_exists", clashLine(label));
        }

        const account = create(body.harness, label, body.folder);

        accountsOf(journal).push(account);

        return ok<AccountReply>(201, { environment_id: env, account });
      }),
    renameAccount: (accountId, body) =>
      write(() => {
        const list = accountsOf(journal);
        const index = list.findIndex((each) => each.account_id === accountId);
        const found = list[index];
        const label = body.label.trim();

        if (found === undefined) {
          return rejection(journal, "not_found", "no such account");
        }

        const problem = labelProblem(label);

        if (problem !== null) {
          return rejection(journal, "invalid", problem);
        }

        if (taken(journal, found.harness, label, accountId)) {
          return rejection(journal, "account_exists", clashLine(label));
        }

        const renamed = { ...found, label, chats: chatsUsing(journal, accountId) };

        list[index] = renamed;

        return ok<AccountReply>(200, { environment_id: env, account: renamed });
      }),
    removeAccount: (accountId) =>
      write(() => {
        const list = accountsOf(journal);
        const index = list.findIndex((each) => each.account_id === accountId);
        const found = list[index];

        if (found === undefined) {
          return rejection(journal, "not_found", "no such account");
        }

        const count = chatsUsing(journal, accountId);

        if (count > 0) {
          return rejection(journal, "account_in_use", usesLine(count, found.label));
        }

        list.splice(index, 1);

        return ok(200, { environment_id: env, account_id: accountId, folder: found.folder });
      }),
  };
}
