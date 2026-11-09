import { useId, useSyncExternalStore, type ReactElement } from "react";
import { useQuery } from "@tanstack/react-query";

import { accountsQuery } from "../accounts/accounts-queries.ts";
import type { AppSession } from "../app/app-session.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { SelectChoice } from "../ui/select-choices.ts";
import { SelectField } from "../ui/select-field.tsx";

export type ChatDefaults = { acpAgent: string | null; accountId: string | null };

/* acp: agent; others: account */
export function ProjectChatDefaults(props: {
  session: AppSession;
  harness: Harness;
  value: ChatDefaults;
  onChange(next: ChatDefaults): void;
}): ReactElement | null {
  if (props.harness === "acp") {
    return <AcpAgentField {...props} />;
  }

  return <AccountField {...props} />;
}

function AcpAgentField(props: {
  session: AppSession;
  value: ChatDefaults;
  onChange(next: ChatDefaults): void;
}): ReactElement {
  const id = useId();
  const { environment } = useSyncExternalStore(
    props.session.sync.subscribe,
    props.session.sync.snapshot,
  );
  const choices: SelectChoice<string>[] = (environment?.acp_agents ?? []).map((agent) => ({
    value: agent.id,
    label: agent.label,
  }));

  return (
    <div className="form-field">
      <label htmlFor={id}>ACP agent</label>
      <SelectField
        id={id}
        label="ACP agent"
        value={props.value.acpAgent ?? ""}
        choices={[{ value: "", label: "Choose an agent", disabled: true }, ...choices]}
        onChange={(acpAgent) => props.onChange({ ...props.value, acpAgent: acpAgent || null })}
      />
    </div>
  );
}

function AccountField(props: {
  session: AppSession;
  harness: Harness;
  value: ChatDefaults;
  onChange(next: ChatDefaults): void;
}): ReactElement | null {
  const id = useId();
  const query = useQuery(accountsQuery(props.session));
  const own = (query.data?.accounts ?? []).filter((each) => each.harness === props.harness);

  if (own.length === 0 && props.value.accountId === null) {
    return null;
  }

  const choices: SelectChoice<string>[] = [
    { value: "", label: "Default account" },
    ...own.map((each) => ({ value: each.account_id, label: each.label })),
  ];

  return (
    <div className="form-field">
      <label htmlFor={id}>Account</label>
      <SelectField
        id={id}
        label="Account"
        value={props.value.accountId ?? ""}
        choices={choices}
        onChange={(accountId) => props.onChange({ ...props.value, accountId: accountId || null })}
      />
    </div>
  );
}
