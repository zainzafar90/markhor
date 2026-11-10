import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useId, useState, type ReactElement } from "react";

import { useAppSession } from "../../../app/app-context.tsx";
import { prListKey } from "../../../environments/env-query-keys.ts";
import { cachedRows } from "../../pane/filter/pr-filter-model.ts";
import { usePrScope } from "../../pane/pr-scope.ts";
import { prWriteAllowed } from "../pr-write-allowed.ts";
import type { PrWriter } from "../pr-write-state.ts";
import {
  labelProblem,
  labelWrite,
  repoOwner,
  reviewerProblem,
  reviewerWrite,
  suggestions,
  teamOptions,
} from "./pr-people-model.ts";
import { PrPeopleRow } from "./pr-people-row.tsx";
import { prTeamsQuery } from "./pr-team-queries.ts";
import "../../../styles/pr-manage.css";

export function PrPeoplePanel(props: {
  writer: PrWriter;
  onProblem(problem: string | null): void;
}): ReactElement {
  const scope = usePrScope();
  const session = useAppSession();
  const client = useQueryClient();
  const ids = useId();
  const [pickerOpened, setPickerOpened] = useState(false);
  const { header } = scope.detail;
  const { writer } = props;
  const locked = !prWriteAllowed(scope.online, writer.state.kind === "sending");
  const reviewable = header.state === "open" || header.state === "draft";
  const teams = useQuery(prTeamsQuery(session, scope.projectId, pickerOpened && reviewable)).data;
  const rows = cachedRows(
    client.getQueriesData({ queryKey: prListKey(session.environment.key, scope.projectId) }),
  );
  const seenLabels = [...new Set(rows.flatMap((row) => row.labels))].toSorted();
  const seenPeople = [...new Set(rows.map((row) => row.author))].toSorted();
  const org = teams !== undefined && teams.org !== "" ? teams.org : null;
  const teamNames = org === null ? [] : teamOptions(org, teams?.teams ?? []);

  async function change(problemOf: string | null, write: Parameters<PrWriter["send"]>[0]) {
    props.onProblem(problemOf);

    return problemOf === null && (await writer.send(write, scope.head));
  }

  return (
    <div className="pr-people">
      <PrPeopleRow
        title="Labels"
        noun="label"
        listId={`${ids}-labels`}
        have={header.labels}
        options={suggestions(seenLabels, header.labels)}
        locked={locked}
        onAdd={(text) => change(labelProblem(text, header.labels), labelWrite(text, true))}
        onRemove={(name) => change(null, labelWrite(name, false))}
      />
      {reviewable && (
        <PrPeopleRow
          title="Reviewers"
          noun="reviewer"
          listId={`${ids}-people`}
          have={header.reviewers}
          teams={header.review_teams}
          options={suggestions([...teamNames, ...seenPeople], header.reviewers)}
          onOpen={() => setPickerOpened(true)}
          locked={locked}
          onAdd={(text) =>
            change(
              reviewerProblem(text, header.reviewers, header.author, org),
              reviewerWrite(text, true, org),
            )
          }
          onRemove={(name) => change(null, reviewerWrite(name, false, repoOwner(header.repo)))}
        />
      )}
    </div>
  );
}
