import { useState, type ReactElement } from "react";

import { AgentsBody } from "../../agents/agents-body.tsx";
import { useEnvironments } from "../../environments/environments-context.tsx";
import { SettingsGroup, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSelect } from "../page/settings-select.tsx";
import type { SettingsScope } from "../page/settings-scope.ts";
import "../../styles/agents.css";
import "../../styles/usage-summary.css";
import "./agents-section.css";

/* the agent CLIs on one server: status, sign in, update, install */
export function AgentsSection(props: { scope: SettingsScope }): ReactElement {
  const { sessions } = useEnvironments();
  const [picked, setPicked] = useState<string | null>(null);
  const key = picked ?? props.scope.envKey;
  const session = sessions.find((each) => each.environment.key === key) ?? sessions[0];

  if (session === undefined) {
    return <p className="settings-note">No server is paired.</p>;
  }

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
          chatId={props.scope.chatId}
          onShowTerminal={props.scope.showTerminal}
        />
      </div>
    </>
  );
}
