import type { ReactElement } from "react";

import { ExternalIcon } from "../../art/arrow-icons.tsx";
import type { PrChecks } from "../../contract/git/pull-request-checks-contract.ts";
import type { PrSection } from "../../contract/git/pull-request-facts-contract.ts";
import { safeWebHref } from "../../markdown/parse/markdown-href.ts";
import { checkSummaryLine, orderChecks, requiredText } from "./pr-checks-order.ts";
import { durationText } from "../pane/pr-format.ts";
import { CutNote, SectionFailure, StaleNote } from "./pr-notices.tsx";
import { sectionIsStale } from "../pane/pr-poll.ts";
import { PrRerunButton } from "../write/pr-rerun-button.tsx";
import "../../styles/pr-timeline.css";

function CheckList(props: { checks: PrChecks }): ReactElement {
  return (
    <ul className="pr-checks" aria-label="Checks">
      {orderChecks(props.checks.checks).map((check, index) => {
        const href = safeWebHref(check.details_url);

        return (
          <li key={`${check.name}-${index}`} className="pr-check" data-state={check.state}>
            <span className="pr-check-state">{check.state}</span>
            <span className="pr-check-name">{check.name}</span>
            <span className="panel-muted">{requiredText(check.required)}</span>
            <span className="panel-muted tabular">{durationText(check.duration_ms)}</span>
            {href && (
              <a href={href} target="_blank" rel="noreferrer">
                Details <ExternalIcon />
              </a>
            )}
          </li>
        );
      })}
    </ul>
  );
}

export function PrChecksTab(props: {
  checks: PrSection<PrChecks>;
  boundHead: string;
  envLabel: string;
  url: string;
  onReload(): void;
}): ReactElement {
  const { checks } = props;

  if (checks.state === "failed") {
    return <SectionFailure label="Checks" failure={checks.data} envLabel={props.envLabel} />;
  }

  if (sectionIsStale(checks.data.head_sha, props.boundHead)) {
    return <StaleNote what="checks" onReload={props.onReload} />;
  }

  return (
    <div className="pr-checks-tab">
      <p className="diff-summary" role="status">
        <span>{checkSummaryLine(checks.data.checks)}</span>
      </p>
      <CutNote label="checks" cut={checks.data.cut} url={props.url} />
      <PrRerunButton checks={checks.data} />
      <CheckList checks={checks.data} />
    </div>
  );
}
