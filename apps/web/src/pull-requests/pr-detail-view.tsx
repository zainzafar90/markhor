import { useState, type ReactElement } from "react";

import { useNow } from "../conversations/use-now.ts";
import type { PrDetail } from "../contract/pull-request-detail-contract.ts";
import { Segmented } from "../ui/segmented.tsx";
import { PrChecksTab } from "./pr-checks-tab.tsx";
import { usePrDetail, type PrDetailState } from "./pr-detail-state.ts";
import { readFailureText } from "./pr-failure-text.ts";
import { PrFilesTab } from "./pr-files-tab.tsx";
import { ageText } from "./pr-format.ts";
import { PrHeaderView } from "./pr-header.tsx";
import { MovedBanner } from "./pr-notices.tsx";
import { PrOverview } from "./pr-overview.tsx";
import "../styles/pr.css";

type Tab = "overview" | "checks" | "files";

const TABS = [
  { value: "overview", label: "Overview" },
  { value: "checks", label: "Checks" },
  { value: "files", label: "Files" },
] as const;

export type PrDetailViewProps = {
  projectId: string;
  number: number;
  head: string | null;
  envLabel: string;
  online: boolean;
  onRebound?: () => void;
};

function Body(props: {
  tab: Tab;
  detail: PrDetail;
  state: PrDetailState;
  view: PrDetailViewProps;
}): ReactElement {
  const { detail, state, view } = props;
  const bound = state.bound ?? detail.header.head_sha;

  if (props.tab === "checks") {
    return (
      <PrChecksTab
        checks={state.checks ?? detail.checks}
        boundHead={bound}
        envLabel={view.envLabel}
        url={detail.header.url}
        onReload={state.reload}
      />
    );
  }

  if (props.tab === "files") {
    const threads = detail.conversation.state === "ready" ? detail.conversation.data.threads : [];

    return (
      <PrFilesTab
        projectId={view.projectId}
        number={view.number}
        files={detail.files}
        threads={threads}
        boundHead={bound}
        url={detail.header.url}
        envLabel={view.envLabel}
        onReload={state.reload}
      />
    );
  }

  return (
    <PrOverview
      header={detail.header}
      conversation={detail.conversation}
      envLabel={view.envLabel}
    />
  );
}

export function PrDetailView(props: PrDetailViewProps): ReactElement {
  const state = usePrDetail(props.projectId, props.number, props.head, props.onRebound);
  const [tab, setTab] = useState<Tab>("overview");
  const now = useNow();
  const { load } = state;

  if (load === undefined) {
    return (
      <p className="panel-muted" role="status">
        Reading GitHub…
      </p>
    );
  }

  if (load.kind === "failed") {
    return (
      <p className="pr-failure" role="alert">
        {readFailureText(load.result, { envLabel: props.envLabel, now })}{" "}
        <button type="button" className="button small" onClick={state.refresh}>
          Try again
        </button>
      </p>
    );
  }

  const { detail } = load;

  return (
    <div className="pr-detail" data-testid="pr-detail">
      <PrHeaderView header={detail.header} now={now} />
      {state.moved && <MovedBanner onReload={state.reload} />}
      <div className="pr-toolbar">
        <Segmented<Tab> label="Pull request view" options={TABS} value={tab} onChange={setTab} />
        <button
          type="button"
          className="button small"
          disabled={!props.online || state.refreshing}
          onClick={state.refresh}
        >
          {state.refreshing ? "Refreshing…" : "Refresh"}
        </button>
        {!props.online && (
          <span className="panel-muted">
            offline · as of {ageText(new Date(state.readAt).toISOString(), now)}
          </span>
        )}
      </div>
      <Body tab={tab} detail={detail} state={state} view={props} />
    </div>
  );
}
