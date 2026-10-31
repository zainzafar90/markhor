import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import type { TerminalAnswer } from "../agents/agent-card-model.ts";
import type { AppSession } from "../app/app-session.ts";
import type { AccountView } from "../contract/agent/account-contract.ts";
import type { AccountLimits } from "../contract/agent/usage-limits-contract.ts";
import { useNow } from "../conversations/use-now.ts";
import { usageLimitsQuery } from "../usage/usage-queries.ts";
import { UsageLoadFailed, UsageLoading } from "../usage/usage-query-status.tsx";
import "../styles/accounts.css";
import { AccountAddDialog } from "./account-add-dialog.tsx";
import { AccountCard } from "./account-card.tsx";
import { limitChipLine } from "./account-limits-model.ts";
import { foldersLine, removedLine } from "./accounts-model.ts";
import { accountsQuery, refreshAccounts } from "./accounts-queries.ts";
import { foundAccountForm, type AddForm } from "./accounts-form.ts";

function limitLineOf(
  rows: readonly AccountLimits[] | undefined,
  account: AccountView,
  now: number,
): string | null {
  const row = rows?.find((each) => each.account_id === account.account_id);

  return row === undefined ? null : limitChipLine(row, now);
}

export function AccountsSection(props: {
  session: AppSession;
  permission: TerminalAnswer | null;
  chatId: string | null;
  onShowTerminal(chatId: string): void;
}): ReactElement {
  const { session } = props;
  const client = useQueryClient();
  const query = useQuery(accountsQuery(session));
  const limits = useQuery(usageLimitsQuery(session));
  const now = useNow();
  const [adding, setAdding] = useState<AddForm | null>(null);
  const [refreshing, setRefreshing] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const list = query.data;

  async function refresh(): Promise<void> {
    setRefreshing(true);
    setProblem(null);

    try {
      await refreshAccounts(session, client);
    } catch (error) {
      setProblem(error instanceof Error ? error.message : "Refresh failed.");
    } finally {
      setRefreshing(false);
    }
  }

  function removed(account: AccountView, folder: string): void {
    setNotice(`${account.label}: ${removedLine(folder)}`);
  }

  return (
    <section className="accounts" aria-labelledby="accounts-title" aria-busy={query.isPending}>
      <div className="agents-bar">
        <h2 id="accounts-title" className="view-subtitle">
          Accounts on this server
        </h2>
        <button
          type="button"
          className="button small"
          onClick={() => setAdding({ harness: "claude", label: "", folder: "" })}
        >
          Add account
        </button>
        <button
          type="button"
          className="button small"
          disabled={refreshing || query.isPending}
          onClick={() => void refresh()}
        >
          {refreshing ? "Checking…" : "Refresh"}
        </button>
      </div>
      <p className="form-hint">
        Each extra account is its own config folder. Markhor never reads or copies a login; sign in
        through the agent&apos;s own command.
      </p>
      {problem !== null && (
        <p className="form-error" role="alert">
          {problem}
        </p>
      )}
      {notice !== null && (
        <p className="accounts-notice" role="status">
          {notice}
        </p>
      )}
      <UsageLoading query={query} text="Reading the accounts…" />
      {query.isError && <UsageLoadFailed what="The account list" query={query} />}
      {list !== undefined && list.accounts.length === 0 && (
        <p className="view-note">No extra accounts. Every agent runs as it does today.</p>
      )}
      {list !== undefined && list.accounts.length > 0 && (
        <ul className="agents-list">
          {list.accounts.map((account) => (
            <AccountCard
              key={account.account_id}
              session={session}
              account={account}
              limitLine={limitLineOf(limits.data?.accounts, account, now)}
              permission={props.permission}
              chatId={props.chatId}
              onShowTerminal={props.onShowTerminal}
              onRemoved={removed}
            />
          ))}
        </ul>
      )}
      {list?.found.map((found) => (
        <p key={found.folder} className="accounts-found">
          {foldersLine(found)}
          {foundAccountForm(found) !== null && (
            <button
              type="button"
              className="button small"
              onClick={() => setAdding(foundAccountForm(found))}
            >
              Add this account
            </button>
          )}
        </p>
      ))}
      {adding !== null && (
        <AccountAddDialog
          session={session}
          initial={adding}
          onClose={() => setAdding(null)}
          onAdded={(label) => {
            setAdding(null);
            setNotice(`Added ${label}. Press Sign in on its card.`);
          }}
        />
      )}
    </section>
  );
}
