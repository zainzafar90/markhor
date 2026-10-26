import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { useNow } from "../conversations/use-now.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { UsageLimitCard } from "./usage-limit-card.tsx";
import { agentLimitsView } from "./usage-limit-model.ts";
import { usageLimitsQuery } from "./usage-queries.ts";
import { UsageLoadFailed, UsageLoading, UsageRefreshLine } from "./usage-query-status.tsx";

export function UsageLimitsSection(props: { session: AppSession }): ReactElement {
  const query = useQuery(usageLimitsQuery(props.session));
  const now = useNow();

  return (
    <section
      className="usage-section"
      aria-labelledby="usage-limits-title"
      aria-busy={query.isPending}
    >
      <h2 id="usage-limits-title" className="view-subtitle">
        Subscription limits
      </h2>
      <UsageLoading query={query} text="Asking the agents…" />
      {query.isError && query.data === undefined && <UsageLoadFailed what="Limits" query={query} />}
      {query.data !== undefined && (
        <>
          {query.data.agents.length === 0 ? (
            <p className="view-note">No agents are enabled on this server.</p>
          ) : (
            <ul className="usage-cards">
              {query.data.agents.map((agent) => (
                <UsageLimitCard key={agent.harness} view={agentLimitsView(agent, now)} now={now} />
              ))}
              {query.data.accounts.map((account) => (
                <UsageLimitCard
                  key={account.account_id}
                  title={`${HARNESS_LABEL[account.harness]} · ${account.label}`}
                  view={agentLimitsView(
                    { harness: account.harness, latest: account.latest, source: "reported" },
                    now,
                  )}
                  now={now}
                />
              ))}
            </ul>
          )}
          <UsageRefreshLine query={query} shown="these limits" />
        </>
      )}
    </section>
  );
}
