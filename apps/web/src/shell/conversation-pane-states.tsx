import { useQueryClient } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { StateArt } from "../art/state-art.tsx";
import type { ProjectNewChats } from "../contract/git/worktree-settings-contract.ts";
import { newChatsKey } from "../worktrees/worktree-queries.ts";
import type { CreationState } from "../conversations/use-conversation-creator.ts";
import { PaneHeader } from "./pane-header.tsx";
import { changeBaseView, type MainView } from "./use-main-view.ts";

export function EmptyPane(props: {
  onCreate(): void;
  onAddProject(): void;
  onOpenDrawer: (() => void) | null;
}): ReactElement {
  return (
    <>
      <PaneHeader title="Markhor" onOpenDrawer={props.onOpenDrawer} />
      <StateArt title="No chat open" className="pane-empty">
        <p>Start one with a local coding agent, or add a project.</p>
        <div className="empty-actions">
          <button type="button" className="button primary" onClick={props.onCreate}>
            New chat
          </button>
          <button type="button" className="button" onClick={props.onAddProject}>
            Add project
          </button>
        </div>
      </StateArt>
    </>
  );
}

export function NotFound(props: {
  onCreate(): void;
  onOpenDrawer: (() => void) | null;
}): ReactElement {
  return (
    <>
      <PaneHeader title="Not found" onOpenDrawer={props.onOpenDrawer} />
      <StateArt title="This chat isn't here" className="pane-empty">
        <p>The link may be old, or the chat lives on another server.</p>
        <button type="button" className="button primary" onClick={props.onCreate}>
          New chat
        </button>
      </StateArt>
    </>
  );
}

export function Creating(props: {
  conversationId: string;
  creation: CreationState;
  onRetryCreate(conversationId: string): void;
  onOpenView(view: MainView): void;
  onOpenDrawer: (() => void) | null;
}): ReactElement {
  const { creation, conversationId } = props;
  const client = useQueryClient();
  const saved =
    creation.projectId === null
      ? undefined
      : client.getQueryData<ProjectNewChats>(newChatsKey(creation.envKey, creation.projectId));
  const baseFix = changeBaseView(creation, saved?.start_in ?? null);

  return (
    <>
      <PaneHeader title="New chat" harness={creation.harness} onOpenDrawer={props.onOpenDrawer} />
      <section className="pane-empty" role={creation.kind === "failed" ? "alert" : "status"}>
        {creation.kind === "creating" ? (
          <p>
            {creation.mode === "worktree" ? "Making a worktree…" : "Creating the conversation…"}
          </p>
        ) : (
          <>
            <p>The conversation was not created: {creation.message}</p>
            <button
              type="button"
              className="button"
              onClick={() => props.onRetryCreate(conversationId)}
            >
              Try again
            </button>
            {baseFix !== null && (
              <button type="button" className="button" onClick={() => props.onOpenView(baseFix)}>
                Change base branch
              </button>
            )}
          </>
        )}
      </section>
    </>
  );
}
