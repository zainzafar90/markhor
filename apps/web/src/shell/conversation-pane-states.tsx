import type { ReactElement } from "react";

import { EMPTY_FRAME, StateArt } from "../art/state-art.tsx";
import type { CreationState } from "../conversations/use-conversation-creator.ts";
import { PaneHeader } from "./pane-header.tsx";

export function EmptyPane(props: {
  onCreate(): void;
  onOpenDrawer: (() => void) | null;
}): ReactElement {
  return (
    <>
      <PaneHeader title="Markhor" onOpenDrawer={props.onOpenDrawer} />
      <StateArt art={EMPTY_FRAME} title="No chat open" className="pane-empty">
        <p>Start one with a local coding agent, or pick a project on the left.</p>
        <button type="button" className="button primary" onClick={props.onCreate}>
          New chat
        </button>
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
      <StateArt art={EMPTY_FRAME} title="This chat isn't here" className="pane-empty">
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
  onOpenDrawer: (() => void) | null;
}): ReactElement {
  const { creation, conversationId } = props;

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
          </>
        )}
      </section>
    </>
  );
}
