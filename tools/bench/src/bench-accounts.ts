import { serverGroup } from "./bench-composer.ts";
import { accountsGates, accountsNotes } from "./bench-gates-accounts.ts";
import { accountsSizes } from "./bench-sizes-accounts.ts";
import { runAccounts } from "./scenario-accounts.ts";

export const accountsRun = serverGroup(
  "S52 agent accounts",
  ({ artifacts, quick }) => runAccounts(artifacts, accountsSizes(quick)),
  accountsGates,
  accountsNotes,
);
