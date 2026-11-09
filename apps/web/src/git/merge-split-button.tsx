import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { CaretIcon } from "../art/icon.tsx";
import { useAppSession } from "../app/app-context.tsx";
import type { MergeMethod } from "../contract/git/git-action-contract.ts";
import { failureMessage } from "../api/markhor-api.ts";
import { gitMergeOptionsQuery, projectMergeMethodQuery } from "./git-queries.ts";
import { mergeLabel, nextProjectMethod, shownMethod } from "./merge-method.ts";

/* the server reads this when none is named */
function MergeProjectDefault(props: {
  projectId: string;
  shown: MergeMethod;
  onSaved(): void;
}): ReactElement {
  const session = useAppSession();
  const client = useQueryClient();
  const query = projectMergeMethodQuery(session, props.projectId);
  const saved = useQuery(query);
  const [problem, setProblem] = useState<string | null>(null);
  const next = nextProjectMethod(saved.data?.method ?? null, props.shown);

  async function save(): Promise<void> {
    const result = await session.api.setMergeMethod(props.projectId, { method: next });

    if (result.kind !== "ok") {
      setProblem(failureMessage(result, session.reportUnauthorized));
      return;
    }

    setProblem(null);
    client.setQueryData(query.queryKey, result.value);
    props.onSaved();
  }

  return (
    <>
      <button
        type="button"
        className="split-item"
        disabled={saved.isPending}
        onClick={() => void save()}
      >
        {next === null
          ? `Stop defaulting to ${mergeLabel(props.shown)}`
          : `Default to ${mergeLabel(next)} for this project`}
      </button>
      {problem && (
        <span className="ship-note" role="status">
          {problem}
        </span>
      )}
    </>
  );
}

/* server rechecks methods at merge */
export function MergeSplitButton(props: {
  conversationId: string;
  reason: string | null;
  busy: boolean;
  projectId?: string;
  onMerge(method: MergeMethod): void;
}): ReactElement {
  const session = useAppSession();
  const [open, setOpen] = useState(false);
  const [picked, setPicked] = useState<MergeMethod | null>(null);
  const options = useQuery({
    ...gitMergeOptionsQuery(session, props.conversationId),
    enabled: props.reason === null,
  });
  const method = options.data ? shownMethod(options.data, picked) : null;
  const blocked = props.reason ?? (options.isError ? options.error.message : null);
  const disabled = props.busy || blocked !== null || method === null;

  return (
    <>
      <span className="split-buttons">
        <button
          type="button"
          className="button split-main"
          disabled={disabled}
          title={blocked ?? undefined}
          onClick={() => method && props.onMerge(method)}
        >
          {method ? mergeLabel(method) : "Merge PR"}
        </button>
        <button
          type="button"
          className="button split-caret"
          aria-label="Choose merge method"
          aria-haspopup="true"
          aria-expanded={open}
          disabled={disabled}
          onClick={() => {
            if (!open) {
              void options.refetch();
            }

            setOpen(!open);
          }}
        >
          <CaretIcon size={11} />
        </button>
      </span>
      {blocked && options.isError && (
        <span className="ship-note" role="status">
          {blocked}
        </span>
      )}
      {open && options.data && (
        <div
          className="split-menu"
          role="group"
          aria-label="Merge method"
          onKeyDown={(event) => event.key === "Escape" && setOpen(false)}
        >
          {options.data.allowed.map((each) => (
            <button
              key={each}
              type="button"
              className="split-item"
              aria-pressed={each === method}
              onClick={() => {
                setPicked(each);
                setOpen(false);
              }}
            >
              {mergeLabel(each)}
            </button>
          ))}
          {props.projectId !== undefined && method !== null && (
            <MergeProjectDefault
              projectId={props.projectId}
              shown={method}
              onSaved={() => {
                void options.refetch();
                setOpen(false);
              }}
            />
          )}
        </div>
      )}
    </>
  );
}
