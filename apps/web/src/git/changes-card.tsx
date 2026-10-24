import { useId, useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { DiffReply } from "../contract/git-contract.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import { diffTotals } from "./diff-summary.ts";
import { PanelCard } from "./panel-card.tsx";
import { commitTemplate, messageToSend, publishLabel } from "./publish-copy.ts";
import { usePublish } from "./use-publish.ts";
import type { DiffLoad } from "./use-diff.ts";

export function DiffCounts(props: { diff: Pick<DiffReply, "files"> }): ReactElement {
  const totals = diffTotals(props.diff.files);

  return (
    <span className="diff-counts tabular">
      <span className="diff-add">+{totals.additions}</span>
      <span className="diff-del">−{totals.deletions}</span>
      <span className="muted">
        {totals.files} {totals.files === 1 ? "file" : "files"}
      </span>
    </span>
  );
}

function PublishBox(props: {
  diff: DiffReply;
  title: string;
  prUrl: string | null;
  envLabel: string;
}): ReactElement {
  const session = useAppSession();
  const messageId = useId();
  const { diff } = props;
  const template = commitTemplate(props.title, diff.files);
  const [edited, setEdited] = useState<string | null>(null);
  const message = edited ?? template;
  const { state, publish } = usePublish(session, diff.conversation_id, {
    envLabel: props.envLabel,
    baseBranch: diff.base_branch,
  });
  const prUrl = state.kind === "published" ? state.reply.pr_url : props.prUrl;
  const busy = state.kind === "publishing";

  return (
    <div className="publish-box">
      <details className="publish-message">
        <summary>Commit message</summary>
        <label htmlFor={messageId} className="visually-hidden">
          Commit message
        </label>
        <textarea
          id={messageId}
          rows={4}
          value={message}
          spellCheck={false}
          onChange={(event) => setEdited(event.target.value)}
        />
      </details>
      <button
        type="button"
        className="button primary publish-button"
        disabled={busy}
        aria-busy={busy}
        onClick={() => publish(messageToSend(message, template))}
      >
        {busy ? "Publishing…" : publishLabel(diff.has_remote)}
      </button>
      {state.kind === "failed" && (
        <p className="publish-error" role="alert">
          {state.message}
        </p>
      )}
      {state.kind === "published" && state.reply.published_repo_url && (
        <p className="publish-note">
          Made a private repo:{" "}
          <a href={state.reply.published_repo_url} target="_blank" rel="noreferrer">
            {state.reply.published_repo_url.replace("https://", "")}
          </a>
        </p>
      )}
      {prUrl && (
        <a className="pr-link" href={prUrl} target="_blank" rel="noreferrer">
          View pull request
          {state.kind === "published" && state.reply.pr_number
            ? ` #${state.reply.pr_number}`
            : ""}{" "}
          ↗
        </a>
      )}
    </div>
  );
}

export function ChangesCard(props: {
  load: DiffLoad | undefined;
  loading: boolean;
  title: string;
  prUrl: string | null;
  envLabel: string;
  onOpenDiff(): void;
}): ReactElement {
  const { load } = props;

  if (load === undefined) {
    return (
      <PanelCard title="Changes">
        <p className="panel-muted">
          {props.loading ? "Reading git…" : "No git folder for this chat."}
        </p>
      </PanelCard>
    );
  }

  if (load.kind === "failed") {
    return (
      <PanelCard title="Changes">
        <p className="panel-muted" role="status">
          {workspaceErrorCopy(load.result, { envLabel: props.envLabel })}
        </p>
      </PanelCard>
    );
  }

  const { diff } = load;
  const empty = diff.files.length === 0;

  return (
    <PanelCard title="Changes" aside={empty ? null : <DiffCounts diff={diff} />}>
      {empty ? (
        <p className="panel-muted">No changes against {diff.base_branch} yet.</p>
      ) : (
        <button type="button" className="changed-files" onClick={props.onOpenDiff}>
          <span>
            {diff.files.length} changed {diff.files.length === 1 ? "file" : "files"}
          </span>
          <span className="muted">View diff →</span>
        </button>
      )}
      <PublishBox diff={diff} title={props.title} prUrl={props.prUrl} envLabel={props.envLabel} />
    </PanelCard>
  );
}
