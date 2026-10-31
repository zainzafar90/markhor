import { useState, type ReactElement } from "react";

import { AgentsBody } from "../../agents/agents-body.tsx";
import { useEnvironments } from "../../environments/environments-context.tsx";
import { SettingsGroup, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSelect } from "../page/settings-select.tsx";
import type { SettingsScope } from "../page/settings-scope.ts";
import { pickServer } from "../page/settings-target.ts";
import "../../styles/agents.css";
import "../../styles/usage-summary.css";
import "./agents-section.css";

/* the agent CLIs on one server: status, sign in, update, install */
export function AgentsSection(props: { scope: SettingsScope }): ReactElement {
  const { sessions } = useEnvironments();
  const [picked, setPicked] = useState<string | null>(null);
  const found = pickServer(
    sessions.map((session) => ({ key: session.environment.key, session })),
    picked,
    props.scope.envKey,
  );

  if (found.kind === "none") {
    return <p className="settings-note">No server is paired.</p>;
  }

  if (found.kind === "unavailable") {
    return <p className="settings-note">That server isn't available. It may be switched off.</p>;
  }

  const { session } = found.server;

  return (
    <>
      {sessions.length > 1 && (
        <SettingsGroup>
          <SettingsRow title="Server" note="Each server has its own agent CLIs.">
            <SettingsSelect
              label="Server"
              value={session.environment.key}
              choices={sessions.map((each) => ({
                value: each.environment.key,
                label: each.environment.label,
              }))}
              onChange={setPicked}
            />
          </SettingsRow>
        </SettingsGroup>
      )}
      <div className="settings-agents" key={session.environment.key}>
        <AgentsBody
          session={session}
          chatId={props.scope.chat?.envKey === session.environment.key ? props.scope.chat.id : null}
          onShowTerminal={props.scope.showTerminal}
        />
      </div>
    </>
  );
}
