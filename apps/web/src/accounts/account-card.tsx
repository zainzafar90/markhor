import { useId, useState, type ReactElement } from "react";

import type { TerminalAnswer } from "../agents/agent-card-model.ts";
import type { AppSession } from "../app/app-session.ts";
import type { AccountView } from "../contract/agent/account-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { accountSignInPlan, chatsLine, signInLabel, signInTone } from "./accounts-model.ts";
import { useAccountCard } from "./use-account-card.ts";
import { LoginTerminalPanel } from "../agents/login-terminal-panel.tsx";
import { useAccountLoginTerminal } from "./use-account-login-terminal.ts";

function RenameForm(props: {
  label: string;
  busy: boolean;
  save(label: string): Promise<boolean>;
  cancel(): void;
}): ReactElement {
  const id = useId();
  const [draft, setDraft] = useState(props.label);

  return (
    <form
      className="accounts-rename"
      onSubmit={(event) => {
        event.preventDefault();
        void props.save(draft).then((saved) => saved && props.cancel());
      }}
    >
      <label htmlFor={id} className="accounts-rename-label">
        Name
      </label>
      <input
        id={id}
        value={draft}
        autoComplete="off"
        spellCheck={false}
        onChange={(event) => setDraft(event.target.value)}
      />
      <button type="submit" className="button small primary" disabled={props.busy}>
        Save
      </button>
      <button type="button" className="button small" onClick={props.cancel}>
        Cancel
      </button>
    </form>
  );
}

function Facts(props: { account: AccountView }): ReactElement {
  const { account } = props;

  return (
    <dl className="agents-facts">
      <div>
        <dt>Agent</dt>
        <dd>{HARNESS_LABEL[account.harness]}</dd>
      </div>
      <div>
        <dt>Folder</dt>
        <dd className="agents-path">{account.folder}</dd>
      </div>
      <div>
        <dt>Chats</dt>
        <dd>{chatsLine(account.chats)}</dd>
      </div>
    </dl>
  );
}

export function AccountCard(props: {
  session: AppSession;
  account: AccountView;
  /* null: no reading for this account yet */
  limitLine: string | null;
  permission: TerminalAnswer | null;
  onRemoved(account: AccountView, folder: string): void;
}): ReactElement {
  const { account } = props;
  const control = useAccountCard(props.session, account, props.onRemoved);
  const plan = accountSignInPlan(account, props.permission);
  const signing = useAccountLoginTerminal(
    props.session,
    plan.kind === "login" ? plan.command : null,
  );
  const [renaming, setRenaming] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const problem = control.problem ?? signing.problem;

  return (
    <li
      className="agents-card"
      aria-label={`${HARNESS_LABEL[account.harness]} account ${account.label}`}
    >
      <div className="agents-card-head">
        <h4 className="agents-name">{account.label}</h4>
        <span className={`status-chip agents-chip agents-chip-${signInTone(account.sign_in)}`}>
          {signInLabel(account)}
        </span>
      </div>
      <Facts account={account} />
      {props.limitLine !== null && <p className="accounts-limit">{props.limitLine}</p>}
      {renaming && (
        <RenameForm
          label={account.label}
          busy={control.busy}
          save={control.rename}
          cancel={() => setRenaming(false)}
        />
      )}
      <div className="agents-actions">
        {plan.kind === "login" && (
          <button
            type="button"
            className="button small primary"
            disabled={signing.busy}
            onClick={signing.run}
          >
            {signing.busy ? "Opening…" : "Sign in"}
          </button>
        )}
        {!renaming && (
          <button type="button" className="button small" onClick={() => setRenaming(true)}>
            Rename
          </button>
        )}
        {!confirming && (
          <button type="button" className="button small danger" onClick={() => setConfirming(true)}>
            Remove
          </button>
        )}
        {confirming && (
          <span className="accounts-confirm" role="group" aria-label="Confirm remove">
            Remove {account.label}? Its folder stays on disk.
            <button
              type="button"
              className="button small danger"
              disabled={control.busy}
              onClick={() => void control.remove()}
            >
              Remove
            </button>
            <button type="button" className="button small" onClick={() => setConfirming(false)}>
              Keep
            </button>
          </span>
        )}
        {problem !== null && (
          <p className="form-error agents-problem" role="alert">
            {problem}
          </p>
        )}
        {plan.kind === "host" && (
          <p className="agents-host-line">
            {plan.why} Run <code>{plan.command}</code> on the host.
          </p>
        )}
      </div>
      <LoginTerminalPanel login={signing} />
    </li>
  );
}
