import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement, type ReactNode } from "react";

import { describeServerFailure } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import { SettingsGroup, SettingsProblem, SettingsRow } from "../settings/page/settings-row.tsx";
import { versionNote } from "./update-notice-model.ts";
import { updateKey, updateQuery } from "./update-queries.ts";

function monoVersion(text: string): ReactNode {
  const match = /^(v?\d[\w.-]*)(.*)$/.exec(text);

  return match === null ? (
    text
  ) : (
    <>
      <span className="settings-mono">{match[1]}</span>
      {match[2]}
    </>
  );
}

function ServerVersionRow(props: { session: AppSession }): ReactElement {
  const { session } = props;
  const client = useQueryClient();
  const query = useQuery(updateQuery(session));
  const [checking, setChecking] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const checkable = query.data !== undefined && query.data.current !== null;

  async function check(): Promise<void> {
    setChecking(true);
    setProblem(null);

    const result = await session.api.checkUpdate();

    setChecking(false);

    if (result.kind !== "ok") {
      setProblem(describeServerFailure(result));
      return;
    }

    client.setQueryData(updateKey(session.environment.key), result.value);
  }

  return (
    <>
      <SettingsRow
        title={`Markhor on ${session.environment.label}`}
        note={monoVersion(versionNote(query.data, query.isError))}
      >
        {checkable && (
          <button
            type="button"
            className="button small"
            disabled={checking}
            onClick={() => void check()}
          >
            {checking ? "Checking…" : "Check for updates"}
          </button>
        )}
      </SettingsRow>
      {problem && <SettingsProblem>{problem}</SettingsProblem>}
    </>
  );
}

export function UpdateSettingsGroup(): ReactElement {
  const { sessions } = useEnvironments();

  return (
    <SettingsGroup title="Servers">
      {sessions.map((session) => (
        <ServerVersionRow key={session.environment.key} session={session} />
      ))}
    </SettingsGroup>
  );
}
