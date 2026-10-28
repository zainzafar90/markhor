import { useQueries } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useEnvironments } from "../environments/environments-context.tsx";
import { groupListFailure } from "./fan-out-list-failure.ts";
import { chatGroupsQuery } from "./fan-out-queries.ts";
import "./fan-out-group-failures.css";

export function FanOutGroupFailures(): ReactElement {
  const { sessions } = useEnvironments();
  const results = useQueries({ queries: sessions.map(chatGroupsQuery) });

  return (
    <div className="fan-out-group-failures">
      {results.map((result, index) => {
        const session = sessions[index];

        if (session === undefined) {
          return null;
        }

        const message = groupListFailure(session.environment.label, result.data, result.error);

        if (message === null) {
          return null;
        }

        return (
          <div key={session.environment.key} role="alert" className="fan-out-group-failure">
            <p>{message}</p>
            <button
              type="button"
              className="button small"
              disabled={result.isFetching}
              onClick={() => void result.refetch()}
            >
              Retry comparisons
            </button>
          </div>
        );
      })}
    </div>
  );
}
