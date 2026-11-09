import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { apiValue } from "../../api/api-value.ts";
import type { AppSession } from "../../app/app-session.ts";
import { SettingsProblem, SettingsRow } from "../../settings/page/settings-row.tsx";
import { SettingsSelect } from "../../settings/page/settings-select.tsx";
import { asIdleHours, idleChoices } from "./terminal-idle-choice.ts";
import { terminalSettingsKey, terminalSettingsQuery } from "../terminal-queries.ts";

/* per server; applies to terminals opened after */
export function TerminalIdleSetting(props: { session: AppSession }): ReactElement {
  const { session } = props;
  const client = useQueryClient();
  const query = useQuery(terminalSettingsQuery(session));
  const [saving, setSaving] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const reply = query.data;
  const shown = problem ?? (query.isError ? query.error.message : null);

  async function choose(value: string): Promise<void> {
    const hours = asIdleHours(value);

    if (hours === null) {
      return;
    }

    setSaving(true);
    setProblem(null);

    try {
      const saved = await apiValue(session, session.api.setTerminalSettings({ idle_hours: hours }));

      client.setQueryData(terminalSettingsKey(session.environment.key), saved);
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
    } finally {
      setSaving(false);
    }
  }

  return (
    <>
      <SettingsRow
        title="Terminal idle timeout"
        note="A terminal nobody watches or types in ends after this. New terminals only."
      >
        {reply === undefined ? (
          <span className="settings-unit">{query.isError ? "Unavailable" : "…"}</span>
        ) : (
          <SettingsSelect
            label="Terminal idle timeout"
            value={String(reply.idle_hours)}
            choices={idleChoices(reply.idle_hours)}
            onChange={(value) => !saving && void choose(value)}
          />
        )}
      </SettingsRow>
      {shown && <SettingsProblem>{shown}</SettingsProblem>}
    </>
  );
}
