import type { ReactElement } from "react";

import { CRACKED_GARDEN, StateArt } from "../art/state-art.tsx";
import { exactTime } from "../conversations/relative-time.ts";

export type UsageQuery = {
  isError: boolean;
  isFetching: boolean;
  error: Error | null;
  dataUpdatedAt: number;
  refetch(): unknown;
};

function RetryButton(props: { query: UsageQuery }): ReactElement {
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

/* shown data stays when a refresh fails */
export function UsageRefreshLine(props: { query: UsageQuery }): ReactElement {
  const { query } = props;
  const updated = exactTime(new Date(query.dataUpdatedAt).toISOString());

  if (query.isError) {
    return (
      <p className="usage-status usage-status-failed" role="alert">
        <span>
          Couldn't refresh: {query.error?.message ?? "unknown error"}. Showing {updated}.
        </span>
        <RetryButton query={query} />
      </p>
    );
  }

  return (
    <p className="usage-status" aria-live="polite">
      <span className="tabular">{query.isFetching ? "Refreshing…" : `Updated ${updated}`}</span>
    </p>
  );
}
