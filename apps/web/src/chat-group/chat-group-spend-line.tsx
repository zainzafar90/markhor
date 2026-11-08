import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { GroupPlacement } from "../contract/conversation/chat-group-request-contract.ts";
import { useNow } from "../conversations/use-now.ts";
import { projectScriptsQuery } from "../scripts/script-queries.ts";
import { usageLimitsQuery } from "../usage/usage-queries.ts";
import { countedForSetup, setupRunsText, spendLines } from "./chat-group-spend.ts";
import type { ChatGroupTarget } from "./chat-group-target.ts";
import type { OpenSeat } from "./chat-group-targets.ts";

export function ChatGroupSpendLine(props: {
  targets: readonly ChatGroupTarget[];
  open: OpenSeat;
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
  const setup = setupRunsText(
    countedForSetup(props.targets.length, props.open),
    props.placement,
    scripts.data ?? [],
  );

  return (
    <div className="chat-group-spend" aria-live="polite">
      {setup !== null && <p className="chat-group-spend-line">{setup}</p>}
      {hasWorktrees && scripts.isPending && (
        <p className="chat-group-spend-line">Checking setup runs…</p>
      )}
      {hasWorktrees && scripts.isError && (
        <p className="chat-group-spend-line">
          Setup runs couldn't be checked: {scripts.error.message}
        </p>
      )}
      {lines.map((line) => (
        <p key={line} className="chat-group-spend-line">
          {line}
        </p>
      ))}
      {query.isError && (
        <p className="chat-group-spend-line">Limits didn't load: {query.error.message}</p>
      )}
    </div>
  );
}
