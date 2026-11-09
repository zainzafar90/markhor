import { useQuery } from "@tanstack/react-query";
import { useEffect, type ReactElement } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { useNow } from "../../conversations/use-now.ts";
import type { MergeMethod } from "../../contract/git/git-action-contract.ts";
import { progressLabel } from "../../git/git-progress.ts";
import { MergeSplitButton } from "../../git/merge-split-button.tsx";
import { ShipResult } from "../../git/ship-result.tsx";
import { mergeRequest } from "../../git/ship-request.ts";
import { useGitAction } from "../../git/use-git-action.ts";
import { gitStatusQuery } from "../../git/use-git-status.ts";
import { useGitProgress } from "../../git/use-git-progress.ts";
import { useLatest } from "../../ui/use-latest.ts";
import { PrAutoMergeButtons } from "./pr-auto-merge-buttons.tsx";
import { MERGE_ELSEWHERE, mergeBlock, staleMergeCode } from "./pr-manage-model.ts";
import { usePrScope } from "../pane/pr-scope.ts";

function MergeBody(props: { conversationId: string }): ReactElement | null {
  const { conversationId } = props;
  const scope = usePrScope();
  const session = useAppSession();
  const status = useQuery(gitStatusQuery(session, conversationId));
  const { header } = scope.detail;
  const { state, run, answer, reset } = useGitAction(session, conversationId, {
    envLabel: scope.envLabel,
    baseBranch: status.data?.base_branch,
  });
  const now = useNow(15_000);
  const progress = progressLabel(useGitProgress(conversationId), now);
  const busy = state.kind === "running" || progress !== null;
  const reload = useLatest(scope.reload);
  const stale = state.kind === "failed" && staleMergeCode(state.code);
  const merged = state.kind === "done";

  /* reread the PR after merge or refusal */
  useEffect(() => {
    if (stale || merged) {
      reload.current();
    }
  }, [stale, merged, reload]);

  const open = header.state === "open";

  if (status.isPending || (!open && state.kind === "idle")) {
    return null;
  }

  const block = mergeBlock({
    state: header.state,
    online: scope.online,
    envLabel: scope.envLabel,
    chatPrNumber: status.data?.pr?.number ?? null,
    number: scope.number,
  });

  if (open && block === MERGE_ELSEWHERE) {
    return <p className="panel-muted">{block}</p>;
  }

  function merge(method: MergeMethod): void {
    const request = mergeRequest(
      {
        number: scope.number,
        url: header.url,
        state: header.state,
        checks: null,
        head: scope.head,
      },
      method,
    );

    if (request) {
      run(request);
    }
  }

  return (
    <div className="pr-merge">
      {open && (
        <MergeSplitButton
          conversationId={conversationId}
          projectId={scope.projectId}
          reason={block}
          busy={busy}
          onMerge={merge}
        />
      )}
      {open && block === null && <PrAutoMergeButtons />}
      <ShipResult state={state} progress={progress} onAnswer={answer} onDismiss={reset} />
    </div>
  );
}

export function PrMergeSection(): ReactElement | null {
  const { conversationId } = usePrScope();

  return conversationId === null ? null : <MergeBody conversationId={conversationId} />;
}
