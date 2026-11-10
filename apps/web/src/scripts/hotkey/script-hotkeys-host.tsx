import type { ReactElement } from "react";

import type { AppSession } from "../../app/app-session.ts";
import { sessionFor, useEnvironments } from "../../environments/environments-context.tsx";
import type { ChatWorkspace } from "../../shell/chat-workspace.ts";
import { useScriptHotkeys } from "./use-script-hotkeys.ts";

/* idle without an open chat */
export function ScriptHotkeysHost(props: {
  selected: string | null;
  workspace: ChatWorkspace | null;
}): ReactElement | null {
  const { selected, workspace } = props;
  const session = sessionFor(useEnvironments(), workspace?.envKey ?? "");

  return selected && workspace && session ? (
    <ChatScriptHotkeys
      session={session}
      conversationId={selected}
      projectId={workspace.summary?.project_id ?? null}
    />
  ) : null;
}

function ChatScriptHotkeys(props: {
  session: AppSession;
  conversationId: string;
  projectId: string | null;
}): null {
  useScriptHotkeys(props.session, props.conversationId, props.projectId);

  return null;
}
