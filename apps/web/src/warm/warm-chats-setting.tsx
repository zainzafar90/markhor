import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import { warmChatsKey } from "../environments/env-query-keys.ts";
import { SettingsProblem, SettingsRow } from "../settings/page/settings-row.tsx";
import { SettingsSelect } from "../settings/page/settings-select.tsx";
import {
  WARM_CHOICES,
  WARM_CHOICE_LABEL,
  asWarmChoice,
  settingsFor,
  warmChoice,
} from "./warm-choice.ts";
import { warmChatsQuery } from "./warm-queries.ts";

/* per server: each environment has its own */
export function WarmChatsSetting(props: { session: AppSession }): ReactElement {
  const { session } = props;
  const client = useQueryClient();
  const query = useQuery(warmChatsQuery(session));
  const [saving, setSaving] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const reply = query.data;
  const shown = problem ?? (query.isError ? query.error.message : null);

  async function choose(value: string): Promise<void> {
    const choice = asWarmChoice(value);

    if (choice === null || reply === undefined) {
      return;
    }

    setSaving(true);
    setProblem(null);

    try {
      const next = settingsFor(choice, reply);
      const saved = await apiValue(session, session.api.setWarmChats(next));

      client.setQueryData(warmChatsKey(session.environment.key), saved);
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
    } finally {
      setSaving(false);
    }
  }

  const note = reply
    ? `Keeps agents running between messages; idle ones stop after ${reply.idle_minutes} min.`
    : "Keeps agents running between messages.";

  return (
    <>
      <SettingsRow title="Warm chats" note={note}>
        {reply === undefined ? (
          <span className="settings-unit">{query.isError ? "Unavailable" : "…"}</span>
        ) : (
          <SettingsSelect
            label="Warm chats"
            value={warmChoice(reply)}
            choices={WARM_CHOICES.map((choice) => ({
              value: choice,
              label: WARM_CHOICE_LABEL[choice],
            }))}
            onChange={(value) => !saving && void choose(value)}
          />
        )}
      </SettingsRow>
      {shown && <SettingsProblem>{shown}</SettingsProblem>}
    </>
  );
}
