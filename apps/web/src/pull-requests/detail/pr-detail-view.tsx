import { useMemo, useState, type ReactElement } from "react";

import { useNow } from "../../conversations/use-now.ts";
import type { PrThread } from "../../contract/git/pull-request-conversation-contract.ts";
import type { PrDetail } from "../../contract/git/pull-request-detail-contract.ts";
import { Segmented } from "../../ui/segmented.tsx";
import { PrChecksTab } from "./pr-checks-tab.tsx";
import { usePrDetail, type PrDetailState } from "./pr-detail-state.ts";
import { readFailureText } from "../pane/pr-failure-text.ts";
import { PrFilesTab } from "./pr-files-tab.tsx";
import { ageText } from "../pane/pr-format.ts";
import { PrHeaderView } from "./pr-header.tsx";
import { MovedBanner } from "./pr-notices.tsx";
import { PrHandoffBar } from "../handoff/pr-handoff-bar.tsx";
import { PrManageBar } from "../write/pr-manage-bar.tsx";
import { PrOpenChatButton } from "../chat/pr-open-chat-button.tsx";
import { PrOverview } from "./pr-overview.tsx";
import { PrReviewProvider } from "../review/pr-review-state.tsx";
import { PrReviewTray } from "../review/pr-review-tray.tsx";
import { PrScopeContext, type PrScope } from "../pane/pr-scope.ts";
import "../../styles/pr.css";
import "../../styles/pr-timeline.css";

const NO_THREADS: PrThread[] = [];

type Tab = "overview" | "checks" | "files";

const TABS = [
  { value: "overview", label: "Overview" },
  { value: "checks", label: "Checks" },
  { value: "files", label: "Files" },
] as const;

type PrDetailViewProps = {
  projectId: string;
  number: number;
  head: string | null;
  envLabel: string;
  online: boolean;
  /* null in the project list: no chat */
  conversationId?: string | null;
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
    const threads =
      detail.conversation.state === "ready" ? detail.conversation.data.threads : NO_THREADS;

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

function Loaded(props: {
  detail: PrDetail;
  state: PrDetailState;
  view: PrDetailViewProps;
  now: number;
  tab: Tab;
  onTab(tab: Tab): void;
}): ReactElement {
  const { detail, state, view, now, tab } = props;
  const { projectId, number, envLabel, online, conversationId = null } = view;
  const { reload } = state;
  const head = state.bound ?? detail.header.head_sha;
  const scope: PrScope = useMemo(
    () => ({ projectId, number, head, detail, envLabel, online, conversationId, reload }),
    [projectId, number, head, detail, envLabel, online, conversationId, reload],
  );

  return (
    <PrScopeContext value={scope}>
      <div className="pr-detail" data-testid="pr-detail">
        <PrHeaderView header={detail.header} now={now} />
        <PrHandoffBar />
        {conversationId === null && <PrOpenChatButton />}
        <PrManageBar />
        {state.moved && <MovedBanner onReload={state.reload} />}
        <div className="pr-toolbar">
          <Segmented<Tab>
            label="Pull request view"
            options={TABS}
            value={tab}
            onChange={props.onTab}
          />
          <button
            type="button"
            className="button small"
            disabled={!online || state.refreshing}
            onClick={state.refresh}
          >
            {state.refreshing ? "Refreshing…" : "Refresh"}
          </button>
          {!online && (
            <span className="panel-muted">
              offline · as of {ageText(new Date(state.readAt).toISOString(), now)}
            </span>
          )}
        </div>
        <PrReviewProvider>
          <PrReviewTray />
          <Body tab={tab} detail={detail} state={state} view={view} />
        </PrReviewProvider>
      </div>
    </PrScopeContext>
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

  return (
    <Loaded detail={load.detail} state={state} view={props} now={now} tab={tab} onTab={setTab} />
  );
}
