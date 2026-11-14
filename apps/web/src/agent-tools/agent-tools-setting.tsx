import { useId, type ReactElement } from "react";

import { SettingsSwitch } from "../settings/page/settings-switch.tsx";
import type { AppSession } from "../app/app-session.ts";
import { useAgentTools } from "./use-agent-tools.ts";
import "../styles/agent-tools.css";

const AGENT_TOOLS_LABEL = "Agents can start chats";

const AGENT_TOOLS_HELP =
  "Off by default. Lets Claude Code and Codex in this project start child chats, message them and read their answers. You still approve everything. Not available to OpenCode or pi yet.";

const SHOW_LABEL = "Agents can show files and suggest a next step";

const SHOW_HELP =
  "On by default. Lets Claude Code and Codex in this project put files in the chat and end a turn with a recap and reply buttons. A new chat can start a few seconds slower while it is on. Not available to OpenCode or pi yet.";

type RowProps = {
  label: string;
  help: string;
  checked: boolean;
  disabled: boolean;
  onChange(next: boolean): void;
};

function AgentToolsRow(props: RowProps): ReactElement {
  const helpId = useId();

  return (
    <>
      <span className="agent-tools-label">{props.label}</span>
      <SettingsSwitch
        label={props.label}
        describedBy={helpId}
        checked={props.checked}
        disabled={props.disabled}
        onChange={props.onChange}
      />
      <p id={helpId} className="agent-tools-note">
        {props.help}
      </p>
    </>
  );
}

export function AgentToolsSetting(props: { session: AppSession; projectId: string }): ReactElement {
  const { view, change } = useAgentTools(props.session, props.projectId);

  return (
    <div className="agent-tools">
      <AgentToolsRow
        label={AGENT_TOOLS_LABEL}
        help={AGENT_TOOLS_HELP}
        checked={view.enabled}
        disabled={view.disabled}
        onChange={(enabled) => change({ enabled })}
      />
      <AgentToolsRow
        label={SHOW_LABEL}
        help={SHOW_HELP}
        checked={view.show}
        disabled={view.disabled}
        onChange={(show) => change({ show })}
      />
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
