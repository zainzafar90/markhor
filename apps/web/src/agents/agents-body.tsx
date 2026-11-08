import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { AccountsSection } from "../accounts/accounts-section.tsx";
import type { AppSession } from "../app/app-session.ts";
import { terminalAccessQuery } from "../terminal/terminal-queries.ts";
import { UsageLoadFailed, UsageLoading, UsageRefreshLine } from "../usage/usage-query-status.tsx";
import { AntigravityCard } from "../antigravity/antigravity-card.tsx";
import { AcpSignInCards } from "./acp-sign-in-card.tsx";
import { AgentCard } from "./agent-card.tsx";
import type { TerminalAnswer } from "./agent-card-model.ts";
import { agentCardQuery, refreshAgentCard } from "./agents-queries.ts";

function answerOf(access: {
  data?: { permission: TerminalAnswer };
  isError: boolean;
}): TerminalAnswer | null {
  if (access.data !== undefined) {
    return access.data.permission;
  }

  return access.isError ? "unavailable" : null;
}

export function AgentsBody(props: {
  session: AppSession;
  chatId: string | null;
  onShowTerminal(chatId: string): void;
}): ReactElement {
  const { session } = props;
  const client = useQueryClient();
  const query = useQuery(agentCardQuery(session));
  const access = useQuery(terminalAccessQuery(session));
  const [refreshing, setRefreshing] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const agents = query.data?.agents;

  async function refresh(): Promise<void> {
    setRefreshing(true);
    setProblem(null);

    try {
      await refreshAgentCard(session, client);
    } catch (error) {
      setProblem(error instanceof Error ? error.message : "Refresh failed.");
    } finally {
      setRefreshing(false);
    }
  }

  return (
    <>
      <section aria-labelledby="agents-title" aria-busy={query.isPending || refreshing}>
        <div className="agents-bar">
          <h2 id="agents-title" className="view-subtitle">
            Agent CLIs on this server
          </h2>
          <button
            type="button"
            className="button small"
            disabled={refreshing || query.isPending}
            onClick={() => void refresh()}
          >
            {refreshing ? "Checking…" : "Refresh"}
          </button>
        </div>
        {problem !== null && (
          <p className="form-error" role="alert">
            {problem}
          </p>
        )}
        <UsageLoading query={query} text="Checking the agent CLIs…" />
        {query.isError && agents === undefined && (
          <UsageLoadFailed what="The agent list" query={query} />
        )}
        {agents !== undefined && (
          <ul className="agents-list">
            {agents.map((view) => (
              <AgentCard
                key={view.harness}
                session={session}
                view={view}
                permission={answerOf(access)}
                chatId={props.chatId}
                onShowTerminal={props.onShowTerminal}
              />
            ))}
            <AntigravityCard session={session} />
            <AcpSignInCards session={session} />
          </ul>
        )}
        {agents !== undefined && <UsageRefreshLine query={query} shown="these agents" />}
      </section>
      <AccountsSection
        session={session}
        permission={answerOf(access)}
        chatId={props.chatId}
        onShowTerminal={props.onShowTerminal}
      />
    </>
  );
}
