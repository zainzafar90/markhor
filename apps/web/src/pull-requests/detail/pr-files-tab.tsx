import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, type ReactElement } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import type { PrThread } from "../../contract/git/pull-request-conversation-contract.ts";
import type { PrFile, PrFiles } from "../../contract/git/pull-request-detail-contract.ts";
import type { PrSection } from "../../contract/git/pull-request-facts-contract.ts";
import { prPatchesKey } from "../../environments/env-query-keys.ts";
import { DiffFileList } from "../../git/diff-file-list.tsx";
import { openAtFirstCounts } from "../../git/diff-summary.ts";
import { PrFileView } from "./pr-file-view.tsx";
import { CutNote, SectionFailure, StaleNote } from "./pr-notices.tsx";
import { sectionIsStale } from "../pane/pr-poll.ts";
import { usePrViewed } from "../review/viewed/use-pr-viewed.ts";

type Props = {
  projectId: string;
  number: number;
  files: PrSection<PrFiles>;
  threads: readonly PrThread[];
  boundHead: string;
  url: string;
  envLabel: string;
  onReload(): void;
};

const NO_THREADS: PrThread[] = [];

function threadsByPath(threads: readonly PrThread[]): Map<string, PrThread[]> {
  const byPath = new Map<string, PrThread[]>();

  for (const thread of threads) {
    byPath.set(thread.path, [...(byPath.get(thread.path) ?? []), thread]);
  }

  return byPath;
}

/* patches are cached for this tab's life only */
function useDropPatches(projectId: string, number: number): void {
  const client = useQueryClient();
  const envKey = useAppSession().environment.key;

  useEffect(() => {
    const key = prPatchesKey(envKey, projectId, number);

    return () => client.removeQueries({ queryKey: key });
  }, [client, envKey, projectId, number]);
}

export function PrFilesTab(props: Props): ReactElement {
  const { files } = props;

  const byPath = useMemo(() => threadsByPath(props.threads), [props.threads]);

  useDropPatches(props.projectId, props.number);
  const viewed = usePrViewed(
    props.projectId,
    props.number,
    files.state === "failed" ? "" : files.data.head_sha,
  );

  if (files.state === "failed") {
    return <SectionFailure label="Files" failure={files.data} envLabel={props.envLabel} />;
  }

  if (sectionIsStale(files.data.head_sha, props.boundHead)) {
    return <StaleNote what="files" onReload={props.onReload} />;
  }

  const { head_sha: head } = files.data;

  return (
    <div className="pr-files-tab">
      <CutNote label="files" cut={files.data.cut} url={props.url} />
      {files.data.files.length === 0 ? (
        <p className="panel-muted">No files changed.</p>
      ) : (
        <DiffFileList<PrFile>
          key={head}
          files={files.data.files}
          initialOpen={openAtFirstCounts}
          viewed={{
            viewed: files.data.files.filter((file) => viewed.paths.has(file.path)).length,
            total: files.data.files.length,
          }}
          renderFile={(file, view) => (
            <PrFileView
              projectId={props.projectId}
              number={props.number}
              head={head}
              file={file}
              view={view}
              viewed={{
                on: viewed.paths.has(file.path),
                onChange: (on) => {
                  viewed.mark(file.path, on);

                  if (on) {
                    view.onToggle(false);
                  }
                },
              }}
              threads={byPath.get(file.path) ?? NO_THREADS}
              url={props.url}
              envLabel={props.envLabel}
              onReload={props.onReload}
            />
          )}
        />
      )}
    </div>
  );
}
