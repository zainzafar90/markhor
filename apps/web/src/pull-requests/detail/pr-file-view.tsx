import { useQuery } from "@tanstack/react-query";
import { useMemo, useRef, type ReactElement, type ReactNode } from "react";

import { ExternalIcon } from "../../art/arrow-icons.tsx";
import { useAppSession } from "../../app/app-context.tsx";
import { useNow } from "../../conversations/use-now.ts";
import type { PrThread } from "../../contract/git/pull-request-conversation-contract.ts";
import type { PrFile } from "../../contract/git/pull-request-detail-contract.ts";
import { workspaceErrorCopy } from "../../errors/workspace-error-copy.ts";
import type { FileView } from "../../git/diff-file-list.tsx";
import type { Viewed } from "../../git/diff-view/diff-file-actions.tsx";
import { DiffFileView } from "../../git/diff-file-view.tsx";
import { patchLines } from "../../git/diff-patch.ts";
import { useInView } from "../../git/use-in-view.ts";
import { safeWebHref } from "../../markdown/parse/markdown-href.ts";
import { prFileAsDiff, prPatchWanted } from "./pr-files-model.ts";
import { prPatchQuery } from "../pane/pr-queries.ts";
import { PrThreadCard } from "../thread/pr-thread-card.tsx";
import { placeThreads } from "../thread/pr-thread-place.ts";

type Props = {
  projectId: string;
  number: number;
  head: string;
  file: PrFile;
  view: FileView;
  viewed: Viewed;
  threads: PrThread[];
  url: string;
  envLabel: string;
  onReload(): void;
};

function TooLarge(props: { url: string }): ReactElement {
  const href = safeWebHref(`${props.url}/files`);

  return (
    <p className="diff-note">
      Too large to show here.{" "}
      {href && (
        <a href={href} target="_blank" rel="noreferrer">
          Open on GitHub <ExternalIcon />
        </a>
      )}
    </p>
  );
}

export function PrFileView(props: Props): ReactElement {
  const { file, view } = props;
  const session = useAppSession();
  const box = useRef<HTMLDivElement>(null);
  const near = useInView(box);
  const now = useNow();
  const query = useQuery({
    ...prPatchQuery(session, props.projectId, props.number, props.head, file.path),
    enabled: prPatchWanted({ open: view.open, visible: near }, file),
  });
  const load = query.data;
  const patch = load?.kind === "ok" ? load.patch.patch : null;
  const text = patch?.kind === "text" ? patch.text : null;
  const placed = useMemo(
    () => placeThreads(text === null ? [] : patchLines(text), props.threads),
    [text, props.threads],
  );
  const top = placed.top.filter((each) => text !== null || each.why === "outdated");

  let status: ReactNode = query.isFetching ? <p className="diff-note">Loading patch…</p> : null;

  if (file.too_large) {
    status = <TooLarge url={props.url} />;
  }

  if (load?.kind === "failed") {
    status = (
      <p className="diff-note" role="alert">
        {workspaceErrorCopy(load.result, { envLabel: props.envLabel })}{" "}
        <button type="button" className="button small quiet" onClick={props.onReload}>
          Reload
        </button>
      </p>
    );
  }

  return (
    <div ref={box} data-testid="pr-file">
      <DiffFileView
        file={prFileAsDiff(file, patch)}
        open={view.open}
        onToggle={view.onToggle}
        status={status}
        viewed={props.viewed}
        top={
          top.length > 0 && (
            <div className="pr-thread-top">
              {top.map((each) => (
                <PrThreadCard
                  key={each.thread.id}
                  thread={each.thread}
                  now={now}
                  label={each.why === "not_shown" ? "line not in shown hunks" : undefined}
                  compact
                />
              ))}
            </div>
          )
        }
        annotate={(index) =>
          placed.inline.get(index)?.map((thread) => (
            <div key={thread.id} role="row" className="pr-thread-inline">
              <div role="cell">
                <PrThreadCard thread={thread} now={now} compact />
              </div>
            </div>
          ))
        }
      />
    </div>
  );
}
