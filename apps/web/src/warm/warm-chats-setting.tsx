import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useId, useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { warmChatsKey } from "../environments/env-query-keys.ts";
import {
  WARM_CHOICES,
  WARM_CHOICE_LABEL,
  asWarmChoice,
  settingsFor,
  warmChoice,
} from "./warm-choice.ts";
import { warmChatsQuery, warmValue } from "./warm-queries.ts";

/* per server: each environment has its own */
export function WarmChatsSetting(props: { session: AppSession }): ReactElement {
  const { session } = props;
  const id = useId();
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
      const saved = await warmValue(session, session.api.setWarmChats(next));

      client.setQueryData(warmChatsKey(session.environment.key), saved);
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="env-warm">
      <label htmlFor={id}>Warm chats</label>
      <select
        id={id}
        value={reply ? warmChoice(reply) : ""}
        disabled={reply === undefined || saving}
        onChange={(event) => void choose(event.target.value)}
      >
        {reply === undefined && <option value="">{query.isError ? "Unavailable" : "…"}</option>}
        {WARM_CHOICES.map((choice) => (
          <option key={choice} value={choice}>
            {WARM_CHOICE_LABEL[choice]}
          </option>
        ))}
      </select>
      <p className="env-meta">
        {reply
          ? `Keeps agents running between messages; idle ones stop after ${reply.idle_minutes} min.`
          : "Keeps agents running between messages."}
      </p>
      {shown && (
        <p className="form-error" role="alert">
          {shown}
        </p>
      )}
    </div>
  );
}
