import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { GroupPlacement } from "../contract/chat-group-request-contract.ts";
import { useNow } from "../conversations/use-now.ts";
import { projectScriptsQuery } from "../scripts/script-queries.ts";
import { usageLimitsQuery } from "../usage/usage-queries.ts";
import { runAtOnceText, setupRunsText, spendLines } from "./fan-out-spend.ts";
import type { FanOutTarget } from "./fan-out-target.ts";

export function FanOutSpendLine(props: {
  targets: readonly FanOutTarget[];
  projectId: string | null;
  placement: GroupPlacement | null;
}): ReactElement {
  const session = useAppSession();
  const query = useQuery(usageLimitsQuery(session));
  const hasWorktrees = props.placement === "worktree" && props.projectId !== null;
  const scripts = useQuery({
    ...projectScriptsQuery(session, props.projectId),
    enabled: hasWorktrees,
  });
  const now = useNow();
  const lines = query.data === undefined ? [] : spendLines(props.targets, query.data.agents, now);
  const setup = setupRunsText(props.targets.length, props.placement, scripts.data ?? []);

  return (
    <div className="fan-out-spend" aria-live="polite">
      <p className="fan-out-spend-line">{runAtOnceText(props.targets.length)}</p>
      {setup !== null && <p className="fan-out-spend-line">{setup}</p>}
      {hasWorktrees && scripts.isPending && (
        <p className="fan-out-spend-line">Checking setup runs…</p>
      )}
      {hasWorktrees && scripts.isError && (
        <p className="fan-out-spend-line">
          Setup runs couldn't be checked: {scripts.error.message}
        </p>
      )}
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
