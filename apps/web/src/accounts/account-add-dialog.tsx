import { useQueryClient } from "@tanstack/react-query";
import { useId, useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { ACCOUNT_HARNESSES, type AccountHarness } from "../contract/account-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { SelectField } from "../ui/select-field.tsx";
import { accountFailure } from "./accounts-failure.ts";
import {
  addRequest,
  folderProblem,
  freshFolderNotice,
  labelProblem,
  type AddForm,
} from "./accounts-form.ts";
import { invalidateAccounts } from "./accounts-queries.ts";

const EMPTY: AddForm = { harness: "claude", label: "", folder: "" };

function harnessOf(value: string): AccountHarness {
  return ACCOUNT_HARNESSES.find((each) => each === value) ?? "claude";
}

export function AccountAddDialog(props: {
  session: AppSession;
  initial?: AddForm;
  onClose(): void;
  onAdded(label: string): void;
}): ReactElement {
  const client = useQueryClient();
  const ids = { agent: useId(), label: useId(), folder: useId() };
  const [form, setForm] = useState<AddForm>(props.initial ?? EMPTY);
  const [problem, setProblem] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const notice = freshFolderNotice(form.harness);
  const invalid = labelProblem(form.label) ?? folderProblem(form.folder);

  async function add(): Promise<void> {
    if (invalid !== null) {
      setProblem(invalid);
      return;
    }

    setBusy(true);
    setProblem(null);

    const result = await props.session.api.addAccount(addRequest(form));

    setBusy(false);

    if (result.kind !== "ok") {
      setProblem(accountFailure(result));
      return;
    }

    await invalidateAccounts(client, props.session.environment.key);
    props.onAdded(result.value.account.label);
  }

  return (
    <ModalDialog title="Add account" onClose={props.onClose}>
      <form
        className="project-form"
        onSubmit={(event) => {
          event.preventDefault();
          void add();
        }}
      >
        <div className="form-field">
          <label htmlFor={ids.agent}>Agent</label>
          <SelectField
            id={ids.agent}
            label="Agent"
            value={form.harness}
            choices={ACCOUNT_HARNESSES.map((harness) => ({
              value: harness,
              label: HARNESS_LABEL[harness],
            }))}
            onChange={(value) => setForm({ ...form, harness: harnessOf(value) })}
          />
        </div>
        <div className="form-field">
          <label htmlFor={ids.label}>Name</label>
          <input
            id={ids.label}
            value={form.label}
            placeholder="Work"
            autoComplete="off"
            spellCheck={false}
            autoFocus
            onChange={(event) => setForm({ ...form, label: event.target.value })}
          />
        </div>
        <div className="form-field">
          <label htmlFor={ids.folder}>Existing folder (optional)</label>
          <input
            id={ids.folder}
            value={form.folder}
            placeholder="Leave empty to make a new one"
            autoComplete="off"
            spellCheck={false}
            onChange={(event) => setForm({ ...form, folder: event.target.value })}
          />
        </div>
        {notice !== null && (
          <p className="form-hint" role="note">
            {notice}
          </p>
        )}
        {problem !== null && (
          <p className="form-error" role="alert">
            {problem}
          </p>
        )}
        <div className="modal-actions">
          <button type="button" className="button" onClick={props.onClose}>
            Cancel
          </button>
          <button type="submit" className="button primary" disabled={busy || invalid !== null}>
            {busy ? "Adding…" : "Add account"}
          </button>
        </div>
      </form>
    </ModalDialog>
  );
}
