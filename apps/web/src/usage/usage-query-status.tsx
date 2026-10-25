import type { ReactElement } from "react";

import { CRACKED_GARDEN, StateArt } from "../art/state-art.tsx";
import { refreshLine, type RefreshState } from "./usage-refresh-model.ts";

export type UsageQuery = RefreshState & {
  isPending: boolean;
  dataUpdatedAt: number;
  refetch(): unknown;
};

export function RetryButton(props: { query: UsageQuery }): ReactElement {
  return (
    <button
      type="button"
      className="button small"
      disabled={props.query.isFetching}
      onClick={() => void props.query.refetch()}
    >
      {props.query.isFetching ? "Trying…" : "Try again"}
    </button>
  );
}

export function UsageLoadFailed(props: { what: string; query: UsageQuery }): ReactElement {
  return (
    <StateArt art={CRACKED_GARDEN} className="view-state" role="alert">
      <p>
        {props.what} didn't load: {props.query.error?.message ?? "unknown error"}
      </p>
      <RetryButton query={props.query} />
    </StateArt>
  );
}

/* nothing cached yet: say why it waits */
export function UsageLoading(props: { query: UsageQuery; text: string }): ReactElement | null {
  if (!props.query.isPending) {
    return null;
  }

  return (
    <p className="view-note usage-loading">
      {props.query.isPaused ? "Offline: loading waits for the connection." : props.text}
    </p>
  );
}

/* shown data stays when a refresh fails */
export function UsageRefreshLine(props: {
  query: UsageQuery;
  shown: string;
  updatedAt?: number;
}): ReactElement {
  const { query } = props;
  const line = refreshLine(query, props.updatedAt ?? query.dataUpdatedAt, props.shown);

  if (line.failed) {
    return (
      <p className="usage-status usage-status-failed" role="alert">
        <span>{line.text}</span>
        <RetryButton query={query} />
      </p>
    );
  }

  return (
    <p className="usage-status" aria-live="polite">
      <span className="tabular">{line.text}</span>
    </p>
  );
}
