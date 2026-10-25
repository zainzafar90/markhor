import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { StateArt, ZEN_GARDEN } from "../art/state-art.tsx";
import type { SummaryRange, UsageSummaryReply } from "../contract/usage-summary-contract.ts";
import { exactTime } from "../conversations/relative-time.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { Segmented, type SegmentOption } from "../ui/segmented.tsx";
import { usageSummaryKey, usageSummaryQuery } from "./usage-queries.ts";
import { UsageLoadFailed, UsageLoading, UsageRefreshLine } from "./usage-query-status.tsx";
import { isLowerBound, lowerBoundNote, subAgentsMaybeMissing } from "./usage-summary-model.ts";
import { UsageSummaryTable } from "./usage-summary-table.tsx";

const RANGE_OPTIONS: readonly SegmentOption<SummaryRange>[] = [
  { value: "day", label: "24 hours" },
  { value: "week", label: "7 days" },
  { value: "month", label: "30 days" },
];

const RANGE_TEXT: Record<SummaryRange, string> = {
  day: "the last 24 hours",
  week: "the last 7 days",
  month: "the last 30 days",
};

function SummaryBody(props: { reply: UsageSummaryReply; busy: boolean }): ReactElement {
  const { reply } = props;
  const partial = reply.agents.filter(isLowerBound);

  if (reply.agents.length === 0) {
    return (
      <StateArt art={ZEN_GARDEN} title="No runs yet" className="view-state">
        <p>Nothing started in {RANGE_TEXT[reply.range]}.</p>
      </StateArt>
    );
  }

  return (
    <>
      <UsageSummaryTable
        agents={reply.agents}
        caption={`Token use in ${RANGE_TEXT[reply.range]}, by agent and model`}
        busy={props.busy}
      />
      <ul className="usage-notes">
        {partial.map((agent) => (
          <li key={agent.harness}>
            <strong>{HARNESS_LABEL[agent.harness]}:</strong> {lowerBoundNote(agent)}
          </li>
        ))}
        <li>
          Sums each run's own tokens.
          {subAgentsMaybeMissing(reply.agents) &&
            " Sub-agent tokens are missing when an agent doesn't report them."}{" "}
          Costs are what the agent reported.
        </li>
      </ul>
    </>
  );
}

export function UsageSummarySection(props: { session: AppSession }): ReactElement {
  const [range, setRange] = useState<SummaryRange>("week");
  const query = useQuery(usageSummaryQuery(props.session, range));
  const queryClient = useQueryClient();
  const reply = query.data;
  /* placeholder data carries no time of its own */
  const shownAt =
    reply !== undefined && query.isPlaceholderData
      ? (queryClient.getQueryState(usageSummaryKey(props.session.environment.key, reply.range))
          ?.dataUpdatedAt ?? 0)
      : query.dataUpdatedAt;

  return (
    <section
      className="usage-section"
      aria-labelledby="usage-summary-title"
      aria-busy={query.isPending}
    >
      <div className="usage-section-head">
        <h2 id="usage-summary-title" className="view-subtitle">
          Token use
        </h2>
        <Segmented<SummaryRange>
          label="Period"
          options={RANGE_OPTIONS}
          value={range}
          onChange={setRange}
        />
      </div>
      <p className="view-note usage-since tabular">
        {reply === undefined ? " " : `Runs started since ${exactTime(reply.since)}`}
      </p>
      <UsageLoading query={query} text="Adding up runs…" />
      {query.isError && reply === undefined && <UsageLoadFailed what="Token use" query={query} />}
      {reply !== undefined && (
        <>
          <SummaryBody reply={reply} busy={query.isPlaceholderData} />
          <UsageRefreshLine query={query} shown={RANGE_TEXT[reply.range]} updatedAt={shownAt} />
        </>
      )}
    </section>
  );
}
