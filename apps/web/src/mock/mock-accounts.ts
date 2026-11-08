import { uuidV7 } from "../api/uuid-v7.ts";
import type { AccountsApi } from "../accounts/accounts-api.ts";
import { labelProblem } from "../accounts/accounts-form.ts";
import {
  ACCOUNT_HARNESSES,
  type AccountReply,
  type AccountView,
} from "../contract/agent/account-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { AccountLimits } from "../contract/agent/usage-limits-contract.ts";
import { accountView, seedAccountWindows, seedAccounts } from "./mock-accounts-seed.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection, type Run } from "./mock-reply.ts";

const STATES = new WeakMap<MockJournal, AccountView[]>();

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

/* none reported yet reads null */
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

function taken(journal: MockJournal, harness: Harness, label: string, except?: string): boolean {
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
  return accountView({
    id: uuidV7(),
    harness,
    label,
    folder,
    createdAt: new Date().toISOString(),
    signedInAs: null,
    checkedAt: null,
  });
}

function findAccount(
  journal: MockJournal,
  id: string,
): { index: number; account: AccountView } | null {
  const index = accountsOf(journal).findIndex((each) => each.account_id === id);
  const account = accountsOf(journal)[index];

  return account === undefined ? null : { index, account };
}

function usesLine(count: number, label: string): string {
  return count === 1
    ? `1 chat uses ${label}; archive it first`
    : `${count} chats use ${label}; archive them first`;
}

export function mockAccountsApi(journal: MockJournal, read: Run, write: Run): AccountsApi {
  const env = journal.environmentId;
  const listed = () =>
    ok(200, { environment_id: env, accounts: mockAccountViews(journal), found: [] });

  return {
    listAccounts: () => read(() => listed()),
    settleAccounts: () => read(() => listed()),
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

        if (taken(journal, body.harness, label)) {
          return rejection(journal, "account_exists", clashLine(label));
        }

        const account = create(body.harness, label, body.folder);

        accountsOf(journal).push(account);

        return ok<AccountReply>(201, { environment_id: env, account });
      }),
    renameAccount: (accountId, body) =>
      write(() => {
        const found = findAccount(journal, accountId);
        const label = body.label.trim();

        if (found === null) {
          return rejection(journal, "not_found", "no such account");
        }

        const problem = labelProblem(label);

        if (problem !== null) {
          return rejection(journal, "invalid", problem);
        }

        if (taken(journal, found.account.harness, label, accountId)) {
          return rejection(journal, "account_exists", clashLine(label));
        }

        const renamed = { ...found.account, label, chats: chatsUsing(journal, accountId) };

        accountsOf(journal)[found.index] = renamed;

        return ok<AccountReply>(200, { environment_id: env, account: renamed });
      }),
    removeAccount: (accountId) =>
      write(() => {
        const found = findAccount(journal, accountId);

        if (found === null) {
          return rejection(journal, "not_found", "no such account");
        }

        const count = chatsUsing(journal, accountId);

        if (count > 0) {
          return rejection(journal, "account_in_use", usesLine(count, found.account.label));
        }

        accountsOf(journal).splice(found.index, 1);

        return ok(200, {
          environment_id: env,
          account_id: accountId,
          folder: found.account.folder,
        });
      }),
  };
}
