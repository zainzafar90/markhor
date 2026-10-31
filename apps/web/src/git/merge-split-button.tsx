import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { CaretIcon } from "../art/icon.tsx";
import { apiValue } from "../api/api-value.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { MergeMethod } from "../contract/git-action-contract.ts";
import { gitMergeOptionsKey } from "../environments/env-query-keys.ts";
import { mergeLabel, shownMethod } from "./merge-method.ts";

/* the repo's own methods; the server checks them again at merge */
export function MergeSplitButton(props: {
  conversationId: string;
  reason: string | null;
  busy: boolean;
  onMerge(method: MergeMethod): void;
}): ReactElement {
  const session = useAppSession();
  const [open, setOpen] = useState(false);
  const [picked, setPicked] = useState<MergeMethod | null>(null);
  const options = useQuery({
    queryKey: gitMergeOptionsKey(session.environment.key, props.conversationId),
    queryFn: () => apiValue(session, session.api.gitMergeOptions(props.conversationId)),
    enabled: props.reason === null,
    retry: false,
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
        </div>
      )}
    </>
  );
}
