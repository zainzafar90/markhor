import { useQueryClient } from "@tanstack/react-query";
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
  loginProblem,
  reviewerWrite,
  suggestions,
} from "./pr-people-model.ts";
import { PrPeopleRow } from "./pr-people-row.tsx";
import "../../../styles/pr-manage.css";

export function PrPeoplePanel(props: { writer: PrWriter }): ReactElement {
  const scope = usePrScope();
  const session = useAppSession();
  const client = useQueryClient();
  const ids = useId();
  const { header } = scope.detail;
  const { writer } = props;
  const [problem, setProblem] = useState<string | null>(null);
  const locked = !prWriteAllowed(scope.online, writer.state.kind === "sending");
  const reviewable = header.state === "open" || header.state === "draft";
  const rows = cachedRows(
    client.getQueriesData({ queryKey: prListKey(session.environment.key, scope.projectId) }),
  );
  const seenLabels = [...new Set(rows.flatMap((row) => row.labels))].toSorted();
  const seenPeople = [...new Set(rows.map((row) => row.author))].toSorted();

  async function change(problemOf: string | null, write: Parameters<PrWriter["send"]>[0]) {
    setProblem(problemOf);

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
          options={suggestions(seenPeople, header.reviewers)}
          locked={locked}
          onAdd={(text) =>
            change(loginProblem(text, header.reviewers, header.author), reviewerWrite(text, true))
          }
          onRemove={(login) => change(null, reviewerWrite(login, false))}
        />
      )}
      {problem !== null && (
        <p className="pr-failure" role="alert">
          {problem}
        </p>
      )}
    </div>
  );
}
