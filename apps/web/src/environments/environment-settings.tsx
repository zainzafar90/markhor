import { useId, useState, type FormEvent, type ReactElement } from "react";

import { useSidebarActions } from "../conversations/sidebar-actions.ts";
import { DevicesSection } from "../devices/devices-section.tsx";
import { FileEditsSetting } from "../file-editor/file-edits-setting.tsx";
import { WarmChatsSetting } from "../warm/warm-chats-setting.tsx";
import { ENV_STATUS_LABEL } from "./environment-status.ts";
import { useEnvironments, useEnvironmentStatuses } from "./environments-context.tsx";

function PairForm(): ReactElement {
  const { pairing } = useEnvironments();
  const id = useId();
  const [link, setLink] = useState("");
  const [problem, setProblem] = useState<string | null>(null);
  const [pending, setPending] = useState(false);

  async function submit(event: FormEvent): Promise<void> {
    event.preventDefault();
    setPending(true);

    const result = await pairing.pair(link);

    setPending(false);
    setProblem(result);

    if (result === null) {
      setLink("");
    }
  }

  return (
    <form className="pair-form" onSubmit={(event) => void submit(event)}>
      <label htmlFor={id}>Pair another server</label>
      <input
        id={id}
        type="url"
        inputMode="url"
        autoComplete="off"
        spellCheck={false}
        placeholder="http://mac.tailnet.ts.net:7420/#pair=…"
        value={link}
        onChange={(event) => setLink(event.target.value)}
      />
      <p className="sidebar-hint">
        Paste the link zenro pair printed there. It works once; this browser keeps its own token.
      </p>
      {problem && (
        <p className="form-error" role="alert">
          {problem}
        </p>
      )}
      <button type="submit" className="button small" disabled={pending || link.trim() === ""}>
        Pair
      </button>
    </form>
  );
}

export function EnvironmentSettings(props: {
  onOpenWorktrees(envKey: string): void;
}): ReactElement {
  const { sessions, pairing } = useEnvironments();
  const statuses = useEnvironmentStatuses();
  const actions = useSidebarActions();
  const paired = new Set(pairing.pairings.map((each) => each.url));

  return (
    <section className="env-settings" aria-labelledby="env-settings-title">
      <h2 id="env-settings-title" className="sidebar-section-title">
        Environments
      </h2>
      <ul className="env-list">
        {sessions.map((session) => {
          const { key, label, current } = session.environment;
          const status = statuses.get(key) ?? "connecting";

          return (
            <li key={key} className="env-item">
              <span className={`env-dot env-dot-${status}`} aria-hidden="true" />
              <span className="env-name">
                {label}
                <span className="env-meta">
                  {current ? "this page · " : ""}
                  {ENV_STATUS_LABEL[status]}
                </span>
              </span>
              <button
                type="button"
                className="button small quiet"
                onClick={() => props.onOpenWorktrees(key)}
              >
                Worktrees
              </button>
              <button
                type="button"
                className="button small quiet"
                onClick={() => actions.openView({ kind: "usage", envKey: key })}
              >
                Usage
              </button>
              <button
                type="button"
                className="button small quiet"
                onClick={() => actions.openView({ kind: "schedule", envKey: key })}
              >
                Schedule
              </button>
              <button
                type="button"
                className="button small quiet"
                onClick={() => actions.openView({ kind: "agents", envKey: key })}
              >
                Agents
              </button>
              {paired.has(key) && (
                <button
                  type="button"
                  className="button small quiet"
                  onClick={() => pairing.unpair(key)}
                >
                  Unpair
                </button>
              )}
              <WarmChatsSetting session={session} />
              <FileEditsSetting session={session} />
              <DevicesSection
                session={session}
                serverUrl={current ? window.location.origin : undefined}
              />
            </li>
          );
        })}
      </ul>
      {pairing.problem && (
        <p className="form-error" role="alert">
          {pairing.problem}
        </p>
      )}
      <PairForm />
    </section>
  );
}
