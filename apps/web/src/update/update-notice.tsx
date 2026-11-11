import { useQueries } from "@tanstack/react-query";
import { useReducer, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { CopyButton } from "../details/details-copy-button.tsx";
import { useEnvironments } from "../environments/environments-context.tsx";
import { readDismissed } from "./update-dismissed.ts";
import { INSTALL_COMMAND, noticeView, type NoticeView } from "./update-notice-model.ts";
import { safeWebHref } from "../markdown/parse/markdown-href.ts";
import { updateQuery } from "./update-queries.ts";
import { useUpdate, type UpdateControl } from "./use-update.ts";
import { useUpdateFollow } from "./use-update-follow.ts";
import "./update-notice.css";

function ByHand(): ReactElement {
  return (
    <details className="update-notice-hand">
      <summary>Install by hand</summary>
      <p>Run this on the server:</p>
      <div className="update-notice-command">
        <code>{INSTALL_COMMAND}</code>
        <CopyButton text={INSTALL_COMMAND} label="Copy the install command" />
      </div>
    </details>
  );
}

function headline(view: NoticeView, where: string): string {
  switch (view.kind) {
    case "available":
      return `Markhor ${view.version} is out`;
    case "downloading":
      return `Downloading Markhor ${view.version}${where}…`;
    case "restarting":
      return `Restarting Markhor${where}. Chats reconnect when it is back.`;
    case "failed":
      return view.message;
    case "updated":
      return `Markhor${where} is now ${view.version}`;
  }
}

function Actions(props: { view: NoticeView; control: UpdateControl }): ReactElement | null {
  const { view, control } = props;

  if (view.kind === "downloading" || view.kind === "restarting") {
    return null;
  }

  const offer =
    (view.kind === "available" && view.canInstall) || (view.kind === "failed" && view.canRetry);
  const notesHref = view.kind === "available" ? safeWebHref(view.notesUrl) : null;

  return (
    <div className="update-notice-actions">
      {offer && (
        <button
          type="button"
          className="button small primary"
          disabled={control.sending}
          onClick={control.install}
        >
          {view.kind === "failed" ? "Try again" : "Update"}
        </button>
      )}
      <button type="button" className="button small" onClick={() => control.dismiss(view.marker)}>
        {view.kind === "available" ? "Later" : "OK"}
      </button>
      {notesHref !== null && (
        <a className="button small quiet" href={notesHref} target="_blank" rel="noreferrer">
          What's new
        </a>
      )}
    </div>
  );
}

function UpdateNotice(props: {
  session: AppSession;
  where: string;
  onDismissed(): void;
}): ReactElement | null {
  const control = useUpdate(props.session, props.onDismissed);
  const view = noticeView(control.status, control.dismissed);

  if (view === null) {
    return null;
  }

  const busy = view.kind === "downloading" || view.kind === "restarting";

  return (
    <section className="update-notice" aria-label="Markhor update" aria-busy={busy}>
      <p className="update-notice-title" role={view.kind === "failed" ? "alert" : "status"}>
        {headline(view, props.where)}
      </p>
      {view.kind === "available" && props.where !== "" && (
        <p className="update-notice-where">{props.where.trim()}</p>
      )}
      <Actions view={view} control={control} />
      {control.problem && (
        <p className="update-notice-problem" role="alert">
          {control.problem}
        </p>
      )}
      {(view.kind === "available" || view.kind === "failed") && <ByHand />}
    </section>
  );
}

/* one notice at a time: one primary action */
export function UpdateNotices(): ReactElement | null {
  const { sessions } = useEnvironments();
  const results = useQueries({ queries: sessions.map(updateQuery) });
  const [, recount] = useReducer((count: number) => count + 1, 0);

  useUpdateFollow(
    sessions,
    results.map((result) => result.data),
  );
  const index = results.findIndex((result, at) => {
    const key = sessions[at]?.environment.key ?? "";

    return noticeView(result.data, readDismissed(key)) !== null;
  });
  const session = sessions[index];

  if (session === undefined) {
    return null;
  }

  return (
    <UpdateNotice
      key={session.environment.key}
      session={session}
      where={sessions.length > 1 ? ` on ${session.environment.label}` : ""}
      onDismissed={recount}
    />
  );
}
