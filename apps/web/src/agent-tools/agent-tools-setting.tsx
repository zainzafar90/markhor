import { useId, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { useAgentTools } from "./use-agent-tools.ts";
import "../styles/agent-tools.css";

export const AGENT_TOOLS_LABEL = "Agents can start chats";

export const AGENT_TOOLS_HELP =
  "Off by default. Lets Claude Code and Codex in this project start child chats, message them and read their answers. You still approve everything. Not available to OpenCode or pi yet.";

export function AgentToolsSetting(props: { session: AppSession; projectId: string }): ReactElement {
  const id = useId();
  const helpId = useId();
  const { view, change } = useAgentTools(props.session, props.projectId);

  return (
    <div className="agent-tools">
      <label htmlFor={id}>{AGENT_TOOLS_LABEL}</label>
      <input
        id={id}
        type="checkbox"
        role="switch"
        aria-describedby={helpId}
        checked={view.checked}
        disabled={view.disabled}
        onChange={(event) => change(event.target.checked)}
      />
      <p id={helpId} className="agent-tools-note">
        {AGENT_TOOLS_HELP}
      </p>
      {view.status && (
        <p className="agent-tools-note" role="status">
          {view.status}
        </p>
      )}
      {view.problem && (
        <p className="form-error" role="alert">
          {view.problem}
        </p>
      )}
    </div>
  );
}
