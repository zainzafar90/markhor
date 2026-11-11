import type { ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { AgentCliView } from "../contract/agent/agent-cli-contract.ts";
import { DetailsIcon, UpdateIcon } from "../ui/icons.tsx";
import { IconButton } from "../ui/icon-button.tsx";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { canUpdate, isUpdating, updatesHere } from "./agent-card-model.ts";
import { CopyCommandButton } from "./agent-copy.tsx";
import type { AgentRowState } from "./use-agent-row.ts";

function PrimaryAction(props: {
  view: AgentCliView;
  row: AgentRowState;
  busy: boolean;
  here: boolean;
}): ReactElement | null {
  const { view, row } = props;

  if (view.status === "too_old" && view.binary_path !== null && props.here) {
    return (
      <button
        type="button"
        className="button primary agent-button"
        disabled={props.busy || !canUpdate(view, row.control.update)}
        onClick={row.control.start}
      >
        <UpdateIcon />
        {props.busy ? "Updating…" : "Update"}
      </button>
    );
  }

  if (row.signIn.kind === "login") {
    return (
      <button
        type="button"
        className={`button agent-button${view.sign_in === "signed_out" ? " primary" : ""}`}
        disabled={row.signing.busy}
        onClick={row.signing.run}
      >
        {row.signing.busy ? "Opening…" : "Sign in"}
      </button>
    );
  }

  if (row.install.kind === "terminal") {
    return (
      <button
        type="button"
        className="button agent-button"
        disabled={row.installing.busy}
        onClick={row.installing.run}
      >
        {row.installing.busy ? "Opening…" : "Install"}
      </button>
    );
  }

  return view.status === "not_installed" && view.install_command !== null ? (
    <CopyCommandButton text={view.install_command} label="Copy install command" />
  ) : null;
}

export function AgentActions(props: {
  session: AppSession;
  view: AgentCliView;
  row: AgentRowState;
  open: boolean;
  onToggle(): void;
}): ReactElement {
  const { view, row } = props;
  const busy = isUpdating(row.control.update) || row.control.starting;
  const here = updatesHere(props.session.environment);
  const optionalUpdate = view.status !== "too_old" && view.binary_path !== null && here;

  return (
    <>
      <span className="agent-slot-primary">
        <PrimaryAction view={view} row={row} busy={busy} here={here} />
      </span>
      {optionalUpdate ? (
        <IconButton
          label={busy ? "Updating…" : `Update ${HARNESS_LABEL[view.harness]}`}
          disabled={!canUpdate(view, row.control.update) || row.control.starting}
          onClick={row.control.start}
        >
          <UpdateIcon />
        </IconButton>
      ) : (
        <span />
      )}
      <IconButton label={props.open ? "Hide details" : "Details"} onClick={props.onToggle}>
        <span className="agent-chevron" data-open={props.open}>
          <DetailsIcon />
        </span>
      </IconButton>
    </>
  );
}
