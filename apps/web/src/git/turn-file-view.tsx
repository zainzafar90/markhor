import { useQuery } from "@tanstack/react-query";
import { useRef, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { TurnFile } from "../contract/git/turn-patch-contract.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import { useDiffChat } from "./diff-chat-context.ts";
import { DiffFileView } from "./diff-file-view.tsx";
import type { FileView } from "./diff-file-list.tsx";
import { patchWanted, withPatch } from "./turn-patch-want.ts";
import { turnPatchQuery, type PatchSpan } from "./turn-patch-queries.ts";
import { useInView } from "./use-in-view.ts";

/* one listed file; its patch loads when it is open and near the screen, and stops when it is not */
export function TurnFileView(props: {
  span: PatchSpan;
  file: TurnFile;
  view: FileView;
}): ReactElement {
  const { file, view } = props;
  const session = useAppSession();
  const { conversationId, envLabel } = useDiffChat();
  const box = useRef<HTMLDivElement>(null);
  const near = useInView(box);
  const query = useQuery({
    ...turnPatchQuery(session, conversationId, props.span, file),
    enabled: patchWanted({ open: view.open, visible: near }, file),
  });
  const load = query.data;
  const patch = load?.kind === "ok" ? load.patch : null;
  const failed = load?.kind === "failed";

  return (
    <div ref={box}>
      <DiffFileView
        file={withPatch(file, patch)}
        open={view.open}
        onToggle={view.onToggle}
        status={
          failed ? (
            <p className="diff-note" role="alert">
              {workspaceErrorCopy(load.result, { envLabel })}{" "}
              <button
                type="button"
                className="button small quiet"
                onClick={() => void query.refetch()}
              >
                Retry
              </button>
            </p>
          ) : (
            query.isFetching && <p className="diff-note">Loading patch…</p>
          )
        }
      />
    </div>
  );
}
