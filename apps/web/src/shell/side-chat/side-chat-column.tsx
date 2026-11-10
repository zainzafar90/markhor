import type { ReactElement, ReactNode } from "react";

import type { CreationState } from "../../conversations/use-conversation-creator.ts";
import { chatWorkspace } from "../chat-workspace.ts";
import { useDrawerScope } from "../use-shell-width.ts";
import type { WorkspaceIndex } from "../use-workspace-index.ts";
import { shownSide } from "./side-chat-model.ts";
import { useSideChat } from "./side-chat-store.ts";
import { SideChat } from "./side-chat.tsx";
import "./side-chat.css";

/* wraps the open chat for a side column */
export function SideChatColumn(props: {
  selected: string | null;
  index: WorkspaceIndex;
  creations: ReadonlyMap<string, CreationState>;
  fallbackEnv: string;
  inert: boolean;
  children: ReactNode;
}): ReactElement {
  const side = shownSide(useSideChat(), props.selected, useDrawerScope() === null);
  const workspace =
    side === null ? null : chatWorkspace(props.index, props.creations, side, props.fallbackEnv);

  return (
    <div className="chat-split" data-side={side === null ? undefined : "open"} inert={props.inert}>
      {props.children}
      {side !== null && workspace !== null && (
        <SideChat key={`${workspace.envKey}:${side}`} conversationId={side} workspace={workspace} />
      )}
    </div>
  );
}
