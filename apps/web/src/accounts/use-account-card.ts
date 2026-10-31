import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { AccountView } from "../contract/agent/account-contract.ts";
import { describeServerFailure } from "../api/markhor-api.ts";
import { labelProblem } from "./accounts-form.ts";
import { invalidateAccounts } from "./accounts-queries.ts";

export type AccountCardControl = {
  busy: boolean;
  problem: string | null;
  rename(label: string): Promise<boolean>;
  remove(): Promise<void>;
};

export function useAccountCard(
  session: AppSession,
  account: AccountView,
  onRemoved: (account: AccountView, folder: string) => void,
): AccountCardControl {
  const client = useQueryClient();
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const envKey = session.environment.key;

  async function rename(label: string): Promise<boolean> {
    const invalid = labelProblem(label);

    if (invalid !== null) {
      setProblem(invalid);
      return false;
    }

    setBusy(true);
    setProblem(null);

    const result = await session.api.renameAccount(account.account_id, { label: label.trim() });

    setBusy(false);

    if (result.kind !== "ok") {
      setProblem(describeServerFailure(result));
      return false;
    }

    await invalidateAccounts(client, envKey);
    return true;
  }

  async function remove(): Promise<void> {
    setBusy(true);
    setProblem(null);

    const result = await session.api.removeAccount(account.account_id);

    setBusy(false);

    if (result.kind !== "ok") {
      setProblem(describeServerFailure(result));
      return;
    }

    onRemoved(account, result.value.folder);
    await invalidateAccounts(client, envKey);
  }

  return { busy, problem, rename, remove };
}
