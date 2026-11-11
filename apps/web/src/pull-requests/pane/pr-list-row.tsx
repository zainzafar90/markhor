import type { ReactElement } from "react";

import type { ListGroup } from "./filter/pr-review-group.ts";

import { ArrowIcon } from "../../art/arrow-icons.tsx";
import type { ChecksSummary } from "../../contract/git/git-status-contract.ts";
import type { PrListRow } from "../../contract/git/pull-request-list-contract.ts";
import type { PrReason } from "../../contract/git/pull-request-facts-contract.ts";
import { ageText, decisionText, reasonText } from "./pr-format.ts";

const CHECKS: Record<ChecksSummary, string> = {
  passing: "Checks passing",
  failing: "Checks failing",
  pending: "Checks pending",
  none: "No checks",
};

const REASON_TONE: Record<PrReason, string> = {
  checks_failing: "bad",
  changes_requested: "bad",
  conflicts_with_base: "bad",
  review_requested: "warn",
  ready_to_merge: "good",
};

const CHECK_TONE: Record<ChecksSummary, string> = {
  passing: "good",
  failing: "bad",
  pending: "muted",
  none: "muted",
};

function statusOf(row: PrListRow): { text: string; tone: string } {
  const reason = reasonText(row.reason);

  if (reason !== null && row.reason !== null) {
    return { text: reason, tone: REASON_TONE[row.reason] };
  }

  return row.checks === null
    ? { text: "No checks reported", tone: "muted" }
    : { text: CHECKS[row.checks], tone: CHECK_TONE[row.checks] };
}

function metaParts(row: PrListRow, now: number): string[] {
  const changes =
    row.additions === null || row.deletions === null ? null : `+${row.additions} −${row.deletions}`;

  return [
    row.review === null ? null : decisionText(row.review),
    changes,
    ageText(row.updated_at, now),
  ].filter((part): part is string => part !== null && part !== "");
}

export function PrListRowView(props: {
  row: PrListRow;
  selected: boolean;
  now: number;
  onOpen(): void;
}): ReactElement {
  const { row } = props;
  const status = statusOf(row);

  return (
    <li>
      <button
        type="button"
        className="pr-row"
        data-testid="pr-row"
        aria-current={props.selected ? "true" : undefined}
        onClick={props.onOpen}
      >
        <span className="pr-row-title">
          {row.title} <span className="panel-muted">#{row.number}</span>
          {row.draft && <span className="pr-tag">draft</span>}
          {(row.state === "merged" || row.state === "closed") && (
            <span className="pr-tag">{row.state}</span>
          )}
          {row.labels.map((name) => (
            <span key={name} className="pr-tag">
              {name}
            </span>
          ))}
        </span>
        <span className="pr-row-meta panel-muted">
          {row.author} · <span className="panel-mono">{row.head_branch}</span>{" "}
          <ArrowIcon to="right" size={11} /> {row.base_branch}
          {metaParts(row, props.now).map((part) => ` · ${part}`)}
        </span>
        <span className="pr-reason" data-tone={status.tone}>
          {status.text}
        </span>
      </button>
    </li>
  );
}

export function PrListGroups(props: {
  groups: readonly ListGroup[];
  now: number;
  selected: number | null;
  onOpen(number: number): void;
}): ReactElement {
  return (
    <>
      {props.groups.map((group) => (
        <div key={group.key} className="pr-group">
          <h3 className="label">
            {group.label} <span className="tabular">{group.rows.length}</span>
          </h3>
          <ul className="pr-rows">
            {group.rows.map((row) => (
              <PrListRowView
                key={row.number}
                row={row}
                now={props.now}
                selected={row.number === props.selected}
                onOpen={() => props.onOpen(row.number)}
              />
            ))}
          </ul>
        </div>
      ))}
    </>
  );
}
