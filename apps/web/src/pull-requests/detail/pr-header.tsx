import type { ReactElement } from "react";

import { ArrowIcon, ExternalIcon } from "../../art/arrow-icons.tsx";
import type { PrHeader } from "../../contract/git/pull-request-detail-contract.ts";
import { safeWebHref } from "../../markdown/parse/markdown-href.ts";
import {
  ageText,
  countsText,
  decisionText,
  mergeableText,
  reasonText,
  shortSha,
  stateText,
} from "../pane/pr-format.ts";

/* unknown fields say unknown; nothing here guesses */
export function PrHeaderView(props: { header: PrHeader; now: number }): ReactElement {
  const { header } = props;
  const href = safeWebHref(header.url);
  const reason = reasonText(header.reason);

  return (
    <header className="pr-header" data-testid="pr-header">
      <h3 className="pr-title">
        {header.title} <span className="panel-muted">#{header.number}</span>
      </h3>
      <p className="pr-branches panel-mono">
        {header.head_branch} <ArrowIcon to="right" size={11} /> {header.base_branch}
        <span className="panel-muted"> · {shortSha(header.head_sha)}</span>
      </p>
      <p className="pr-facts">
        <span className="pr-tag" data-state={header.state}>
          {stateText(header.state)}
        </span>
        <span>{header.author}</span>
        <span>{decisionText(header.review)}</span>
        <span>{mergeableText(header.mergeable)}</span>
        {header.auto_merge && <span className="pr-tag">Auto-merge on</span>}
        <span className="tabular">
          {countsText(header.additions, header.deletions, header.changed_files)}
        </span>
        <span className="panel-muted">updated {ageText(header.updated_at, props.now)}</span>
      </p>
      {reason && (
        <p className="pr-reason" data-reason={header.reason}>
          {reason}
        </p>
      )}
      {href && (
        <a href={href} target="_blank" rel="noreferrer">
          Open on GitHub <ExternalIcon />
        </a>
      )}
    </header>
  );
}
