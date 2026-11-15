import { useQuery, useQueryClient } from "@tanstack/react-query";
import type { DiffPaneProps } from "./diff-pane-props.ts";
import { useEffect, useMemo, useSyncExternalStore, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { RefreshIcon } from "../art/arrow-icons.tsx";
import { StateArt } from "../art/state-art.tsx";
import type { DiffReply } from "../contract/git/git-contract.ts";
import { diffKey, turnDiffsKey, turnPatchesKey } from "../environments/env-query-keys.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import { DiffCounts } from "./diff-counts.tsx";
import { CommentTargetContext } from "../reply-comments/comment-target-context.ts";
import { DiffChatContext } from "./diff-chat-context.ts";
import { DiffFiles } from "./diff-files.tsx";
import { DiffScopePicker } from "./diff-scope-picker.tsx";
import { useDiffScope, setDiffScope } from "./diff-scope-store.ts";
import { resolveScope, shownTurns, visibleScope } from "./diff-scope.ts";
import { diffNotices } from "./diff-summary.ts";
import { TurnScopeBody } from "./turn-scope-body.tsx";
import { diffQuery } from "./use-diff.ts";
import { turnListQuery } from "./use-turn-diffs.ts";
import { PanelClose } from "../shell/panel-close.tsx";
import { PanelTabStrip } from "../shell/panel-tabs.tsx";

const NO_HIDDEN: ReadonlySet<string> = new Set();

function DiffBody(props: {
  diff: DiffReply;
  revision: number;
  file: string | undefined;
}): ReactElement {
  const { diff } = props;
  const notices = diffNotices(diff);

  if (diff.files.length === 0) {
    return (
      <StateArt title="No changes" className="diff-empty">
        <p>Nothing differs from {diff.base_branch} yet.</p>
      </StateArt>
    );
  }

  return (
    <>
      <p className="diff-summary">
        <span className="panel-mono">
          {diff.branch ?? "detached HEAD"} → {diff.base_branch}
        </span>
        <DiffCounts diff={diff} />
      </p>
      {notices.map((notice) => (
        <p key={notice} className="diff-notice" role="note">
          {notice}
        </p>
      ))}
      <DiffFiles
        key={`${diff.conversation_id}:${props.file ?? ""}`}
        conversationId={diff.conversation_id}
        files={diff.files}
        revision={props.revision}
        target={props.file}
      />
    </>
  );
}

function AllChanges(props: {
  conversationId: string;
  envLabel: string;
  file: string | undefined;
}): ReactElement {
  const session = useAppSession();
  const query = useQuery(diffQuery(session, props.conversationId));
  const load = query.data;

  return (
    <>
      {query.isPending && <p className="panel-muted">Reading git…</p>}
      {load?.kind === "failed" && (
        <p className="panel-muted" role="alert">
          {workspaceErrorCopy(load.result, { envLabel: props.envLabel })}
        </p>
      )}
      {load?.kind === "ok" && (
        <DiffBody
          key={load.diff.base_commit}
          diff={load.diff}
          revision={query.dataUpdatedAt}
          file={props.file}
        />
      )}
    </>
  );
}

export function DiffPane(props: DiffPaneProps): ReactElement {
  const session = useAppSession();
  const client = useQueryClient();
  const scope = useDiffScope(props.conversationId);
  const turnRows = useQuery(turnListQuery(session, props.conversationId));
  const blocks = session.sync.peek(props.conversationId)?.blocks;
  const hidden = useSyncExternalStore(
    (listener) => blocks?.subscribeRewound(listener) ?? (() => {}),
    () => blocks?.rewoundIds() ?? NO_HIDDEN,
  );
  const hiddenRuns = useMemo(
    () => new Set([...hidden].flatMap((id) => blocks?.get(id)?.run_id ?? [])),
    [hidden, blocks],
  );
  const turns = useMemo(
    () => shownTurns(turnRows.data?.kind === "ok" ? turnRows.data.turns : [], hiddenRuns),
    [turnRows.data, hiddenRuns],
  );
  const { conversationId, envLabel } = props;
  const diffChat = useMemo(() => ({ conversationId, envLabel }), [conversationId, envLabel]);
  const resolved = resolveScope(scope, turns);
  const envKey = session.environment.key;

  useEffect(() => {
    if (turnRows.data?.kind !== "ok") {
      return;
    }

    const next = visibleScope(scope, turns);

    if (next !== scope) {
      setDiffScope(props.conversationId, next);
    }
  }, [scope, turns, turnRows.data, props.conversationId]);

  /* patches are cached for this pane's life only */
  useEffect(() => {
    const key = turnPatchesKey(envKey, props.conversationId);

    return () => client.removeQueries({ queryKey: key });
  }, [client, envKey, props.conversationId]);

  function refresh(): void {
    void client.invalidateQueries({ queryKey: diffKey(envKey, props.conversationId) });
    void client.invalidateQueries({ queryKey: turnDiffsKey(envKey, props.conversationId) });
  }

  return (
    <aside className="diff-pane" aria-label="Diff">
      <header className="session-panel-head">
        <PanelTabStrip />
        <button
          type="button"
          className="icon-button"
          aria-label="Refresh diff"
          title="Refresh"
          onClick={refresh}
        >
          <RefreshIcon />
        </button>
        <PanelClose />
      </header>
      <CommentTargetContext value={props.conversationId}>
        <div className="diff-pane-body">
          {turns.length > 0 && (
            <DiffScopePicker
              scope={scope}
              turns={turns}
              onChange={(next) => setDiffScope(props.conversationId, next)}
            />
          )}
          {resolved.kind === "all" && (
            <AllChanges
              conversationId={props.conversationId}
              envLabel={props.envLabel}
              file={resolved.file}
            />
          )}
          {resolved.kind === "turn" && (
            <DiffChatContext value={diffChat}>
              <TurnScopeBody
                key={resolved.turn.run_id}
                turn={resolved.turn}
                until={resolved.until}
                chat={resolved.chat}
                file={resolved.file}
              />
            </DiffChatContext>
          )}
          {resolved.kind === "none" && turnRows.isPending && (
            <p className="panel-muted">Reading the turns…</p>
          )}
          {resolved.kind === "none" && turnRows.data?.kind === "failed" && (
            <p className="panel-muted" role="alert">
              {workspaceErrorCopy(turnRows.data.result, { envLabel: props.envLabel })}
            </p>
          )}
          {resolved.kind === "none" && turnRows.data?.kind === "ok" && (
            <p className="panel-muted" role="note">
              That turn is not in this chat's list. Pick another scope.
            </p>
          )}
        </div>
      </CommentTargetContext>
    </aside>
  );
}
