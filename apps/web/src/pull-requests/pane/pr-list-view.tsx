import { useInfiniteQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { AppSessionContext } from "../../app/app-context.tsx";
import type { AppSession } from "../../app/app-session.ts";
import { useNow } from "../../conversations/use-now.ts";
import {
  sessionFor,
  useEnvironments,
  useEnvironmentStatuses,
} from "../../environments/environments-context.tsx";
import { PaneHeader } from "../../shell/pane-header.tsx";
import { PrProjectDetail } from "./pr-project-detail.tsx";
import { readFailureText } from "./pr-failure-text.ts";
import { PrListRowView } from "./pr-list-row.tsx";
import { NO_PR_FILTER, type PrListFilter } from "../../contract/git/pull-request-list-contract.ts";
import { prListKey } from "../../environments/env-query-keys.ts";
import { PrFilterBar } from "./filter/pr-filter-bar.tsx";
import { cachedRows, filterActive, seenLabels } from "./filter/pr-filter-model.ts";
import { PrRowFilterBar } from "./filter/pr-row-filter-bar.tsx";
import {
  applyRowFilter,
  NO_ROW_FILTER,
  rowFilterActive,
  seenAuthors,
  type PrRowFilter,
} from "./filter/pr-row-filter.ts";
import { prListQuery, refreshList, type PrListLoad } from "./pr-queries.ts";
import { filterRows, groupRows, GROUP_LABELS } from "./pr-rows.ts";
import { stackFor } from "./stack/pr-stack.ts";
import "../../styles/pr.css";
import "../../styles/pr-list.css";

type ViewProps = {
  envKey: string;
  projectId: string;
  onOpenDrawer: (() => void) | null;
};

function failedPage(pages: readonly PrListLoad[]): PrListLoad | null {
  const last = pages.at(-1);

  return last?.kind === "failed" ? last : null;
}

function List(
  props: ViewProps & { session: AppSession; envLabel: string; online: boolean },
): ReactElement {
  const { session } = props;
  const client = useQueryClient();
  const now = useNow();
  const [filter, setFilter] = useState("");
  const [listFilter, setListFilter] = useState<PrListFilter>(NO_PR_FILTER);
  const [rowFilter, setRowFilter] = useState<PrRowFilter>(NO_ROW_FILTER);
  const [selected, setSelected] = useState<number | null>(null);
  const [refreshing, setRefreshing] = useState(false);
  const query = useInfiniteQuery(prListQuery(session, props.projectId, listFilter));
  const pages = query.data?.pages ?? [];
  const rows = pages.flatMap((page) => (page.kind === "ok" ? page.list.rows : []));
  const groups = groupRows(filterRows(applyRowFilter(rows, rowFilter), filter));
  const failed = failedPage(pages);
  const known = cachedRows(
    client.getQueriesData({ queryKey: prListKey(session.environment.key, props.projectId) }),
  );
  const labels = seenLabels(known, listFilter.label);
  const authors = seenAuthors(known, rowFilter.author);
  const repo = pages.find((page) => page.kind === "ok");

  async function refresh(): Promise<void> {
    setRefreshing(true);

    try {
      await refreshList(session, client, props.projectId, listFilter);
    } finally {
      setRefreshing(false);
    }
  }

  return (
    <div className="pr-list-layout" data-selected={selected !== null ? "true" : undefined}>
      <section className="pr-list" aria-label="Pull requests">
        <div className="pr-toolbar">
          <input
            type="search"
            className="input"
            aria-label="Filter pull requests"
            placeholder="Filter by title, branch, author or label"
            value={filter}
            onChange={(event) => setFilter(event.target.value)}
          />
          <button
            type="button"
            className="button small"
            disabled={!props.online || refreshing}
            onClick={() => void refresh()}
          >
            {refreshing ? "Refreshing…" : "Refresh"}
          </button>
        </div>
        <PrFilterBar filter={listFilter} labels={labels} onChange={setListFilter} />
        <PrRowFilterBar filter={rowFilter} authors={authors} onChange={setRowFilter} />
        {repo?.kind === "ok" && <p className="panel-muted panel-mono">{repo.list.repo}</p>}
        {query.isPending && <p className="view-note">Reading GitHub…</p>}
        {failed?.kind === "failed" && (
          <p className="pr-failure" role="alert">
            {readFailureText(failed.result, { envLabel: props.envLabel, now })}{" "}
            <button type="button" className="button small" onClick={() => void query.refetch()}>
              Try again
            </button>
          </p>
        )}
        {!query.isPending && failed === null && rows.length === 0 && (
          <p className="view-note">
            {filterActive(listFilter)
              ? "No pull request matches these filters."
              : "No open pull requests."}
          </p>
        )}
        {rows.length > 0 && groups.length === 0 && (
          <p className="view-note">
            {rowFilterActive(rowFilter)
              ? "No pull request matches these filters."
              : "No pull request matches that filter."}
          </p>
        )}
        {groups.map((group) => (
          <div key={group.group} className="pr-group">
            <h3 className="label">
              {GROUP_LABELS[group.group]} <span className="tabular">{group.rows.length}</span>
            </h3>
            <ul className="pr-rows">
              {group.rows.map((row) => (
                <PrListRowView
                  key={row.number}
                  row={row}
                  now={now}
                  selected={row.number === selected}
                  onOpen={() => setSelected(row.number)}
                />
              ))}
            </ul>
          </div>
        ))}
        {query.hasNextPage && (
          <button
            type="button"
            className="button"
            disabled={query.isFetchingNextPage}
            onClick={() => void query.fetchNextPage()}
          >
            {query.isFetchingNextPage ? "Loading…" : "Load more"}
          </button>
        )}
      </section>
      {selected !== null && (
        <PrProjectDetail
          key={selected}
          projectId={props.projectId}
          number={selected}
          envLabel={props.envLabel}
          online={props.online}
          stack={selected === null ? null : stackFor(pages, selected)}
          onOpenPr={setSelected}
          onBack={() => setSelected(null)}
        />
      )}
    </div>
  );
}

export function PrListView(props: ViewProps): ReactElement {
  const environments = useEnvironments();
  const statuses = useEnvironmentStatuses();
  const session = sessionFor(environments, props.envKey);
  const label = session?.environment.label ?? "unknown server";

  return (
    <>
      <PaneHeader title={`Pull requests · ${label}`} onOpenDrawer={props.onOpenDrawer} />
      <div className="view-body pr-view">
        {session ? (
          <AppSessionContext.Provider value={session}>
            <List
              {...props}
              session={session}
              envLabel={label}
              online={(statuses.get(props.envKey) ?? "connecting") === "online"}
            />
          </AppSessionContext.Provider>
        ) : (
          <p className="view-note" role="alert">
            That server isn't paired in this browser.
          </p>
        )}
      </div>
    </>
  );
}
