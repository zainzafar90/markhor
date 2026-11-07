import { useState, type ReactElement } from "react";

import { DiffIcon } from "../art/details-icons.tsx";
import type { DiffReply } from "../contract/git/git-contract.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import { diffTotals } from "../git/diff-summary.ts";
import { shipActions } from "../git/ship-actions.ts";
import type { DiffLoad } from "../git/use-diff.ts";
import { useShip } from "../git/use-ship.ts";
import type { GitBar } from "../git/use-git-status.ts";
import type { PrSummary } from "../contract/git/git-status-contract.ts";
import { prDetail } from "./pr-detail.ts";
import { setPrTarget } from "../pull-requests/pane/pr-target-store.ts";
import { ChangesMoreMenu, type Tray } from "./changes-more-menu.tsx";
import { ChangesTray } from "./changes-tray.tsx";
import { DetailsRow } from "./details-row.tsx";
import { DetailsSection } from "./details-section.tsx";
import { nextShipStep, stepActionId, type ShipStep } from "./next-ship-step.ts";

export type ChangesProps = {
  conversationId: string;
  title: string;
  envLabel: string;
  online: boolean;
  canSwitch: boolean;
  bar: GitBar;
  load: DiffLoad | undefined;
  onOpenDiff(): void;
  onOpenPr(): void;
};

function stepLabel(step: ShipStep): string {
  switch (step.kind) {
    case "commit": {
      return "Commit";
    }
    case "push": {
      return "Push";
    }
    case "create_pr": {
      return "Create PR";
    }
    case "open_pr": {
      return `PR #${step.number}`;
    }
  }
}

function Counts(props: { diff: DiffReply }): ReactElement {
  const totals = diffTotals(props.diff.files);

  return (
    <span className="diff-counts tabular">
      <span className="diff-add">+{totals.additions}</span>
      <span className="diff-del">−{totals.deletions}</span>
    </span>
  );
}

function ChangesDetail(props: { files: number; pr: PrSummary | null }): ReactElement | null {
  const extra = props.pr === null ? null : prDetail(props.pr);
  const count = props.files === 1 ? "1 file" : `${props.files} files`;

  return (
    <>
      {props.files > 0 && `· ${count}`}
      {extra && (
        <>
          {props.files > 0 ? " · " : "· "}
          <span className="details-tone-dot" data-tone={extra.tone} aria-hidden="true" />
          {extra.text}
        </>
      )}
    </>
  );
}

type ShipState = { ship: ReturnType<typeof useShip>; tray: Tray; setTray(tray: Tray): void };

function ChangesBody(props: ChangesProps & ShipState & { diff: DiffReply }): ReactElement {
  const { diff, bar, ship, tray, setTray } = props;
  const step = nextShipStep(bar);
  const files = diff.files.length;
  const context = { envLabel: props.envLabel, online: props.online };
  const stepId = step === null ? null : stepActionId(step);
  const reason =
    ship.status === null || stepId === null
      ? null
      : (shipActions(ship.status, context).find((each) => each.id === stepId)?.reason ?? null);

  function openPr(): void {
    const pr = ship.status?.pr;

    if (pr) {
      setPrTarget(props.conversationId, { number: pr.number, head: pr.head });
      props.onOpenPr();
    }
  }

  function pressStep(): void {
    if (stepId !== null) {
      ship.press(stepId);
    } else {
      openPr();
    }
  }

  return (
    <DetailsSection title="Changes">
      <DetailsRow
        icon={<DiffIcon size={16} />}
        label={
          files === 0 ? <span className="details-faint">No changes</span> : <Counts diff={diff} />
        }
        detail={<ChangesDetail files={files} pr={ship.status?.pr ?? null} />}
        onPress={files === 0 ? undefined : props.onOpenDiff}
        action={
          <>
            {step && (
              <button
                type="button"
                className="details-pill"
                disabled={ship.busy || reason !== null}
                title={reason ?? undefined}
                onClick={pressStep}
              >
                {stepLabel(step)}
              </button>
            )}
            {ship.status !== null && (
              <ChangesMoreMenu
                status={ship.status}
                step={step}
                busy={ship.busy}
                canSwitch={props.canSwitch}
                {...context}
                press={ship.press}
                openPr={openPr}
                openTray={setTray}
              />
            )}
          </>
        }
      />
      {bar.status === null && (
        <p className="details-faint details-note" role="status">
          {bar.error ?? "Reading git…"}
        </p>
      )}
      <ChangesTray
        conversationId={props.conversationId}
        ship={ship}
        tray={tray}
        title={props.title}
        {...context}
        setTray={setTray}
      />
    </DetailsSection>
  );
}

/* ship state outlives a failed diff refresh */
export function DetailsChanges(props: ChangesProps): ReactElement | null {
  const { load } = props;
  const ship = useShip({
    conversationId: props.conversationId,
    envLabel: props.envLabel,
    bar: props.bar,
  });
  const [tray, setTray] = useState<Tray>("none");

  if (load === undefined) {
    return null;
  }

  if (load.kind === "failed") {
    return (
      <DetailsSection title="Changes">
        <p className="details-faint details-note" role="status">
          {workspaceErrorCopy(load.result, { envLabel: props.envLabel })}
        </p>
        <ChangesTray
          conversationId={props.conversationId}
          ship={ship}
          tray={tray}
          title={props.title}
          envLabel={props.envLabel}
          online={props.online}
          setTray={setTray}
        />
      </DetailsSection>
    );
  }

  return <ChangesBody {...props} diff={load.diff} ship={ship} tray={tray} setTray={setTray} />;
}
