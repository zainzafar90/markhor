import type { ReactElement } from "react";

import type { ListGroup } from "./filter/pr-review-group.ts";

import { ArrowIcon } from "../../art/arrow-icons.tsx";
import type { ChecksSummary } from "../../contract/git/git-status-contract.ts";
import type { PrListRow } from "../../contract/git/pull-request-list-contract.ts";
import { ageText, decisionText, reasonText } from "./pr-format.ts";

const CHECKS: Record<ChecksSummary, string> = {
  passing: "checks passing",
  failing: "checks failing",
  pending: "checks pending",
  none: "no checks",
};

function changes(row: PrListRow): string {
  return row.additions === null || row.deletions === null
    ? "unknown changes"
    : `+${row.additions} −${row.deletions}`;
}

export function PrListRowView(props: {
  row: PrListRow;
  selected: boolean;
  now: number;
  onOpen(): void;
}): ReactElement {
  const { row } = props;
  const reason = reasonText(row.reason);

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
        </span>
        <span className="pr-row-meta panel-muted">
          {row.checks === null ? "checks unknown" : CHECKS[row.checks]} · {decisionText(row.review)}{" "}
          · <span className="tabular">{changes(row)}</span> · {ageText(row.updated_at, props.now)}
        </span>
        {reason && (
          <span className="pr-reason" data-reason={row.reason}>
            {reason}
          </span>
        )}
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
