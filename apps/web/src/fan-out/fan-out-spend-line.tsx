import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { useNow } from "../conversations/use-now.ts";
import { usageLimitsQuery } from "../usage/usage-queries.ts";
import { runAtOnceText, spendLines } from "./fan-out-spend.ts";
import type { FanOutTarget } from "./fan-out-target.ts";

export function FanOutSpendLine(props: { targets: readonly FanOutTarget[] }): ReactElement {
  const query = useQuery(usageLimitsQuery(useAppSession()));
  const now = useNow();
  const lines = query.data === undefined ? [] : spendLines(props.targets, query.data.agents, now);

  return (
    <div className="fan-out-spend" aria-live="polite">
      <p className="fan-out-spend-line">{runAtOnceText(props.targets.length)}</p>
      {lines.map((line) => (
        <p key={line} className="fan-out-spend-line">
          {line}
        </p>
      ))}
      {query.isError && (
        <p className="fan-out-spend-line">Limits didn't load: {query.error.message}</p>
      )}
    </div>
  );
}
