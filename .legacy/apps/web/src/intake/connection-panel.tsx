import { useId, useState, type FormEvent } from "react";
import { checkTarget, loadSavedTarget, saveTarget } from "./target";
import { browserStorage, newConnection, type Connection } from "./use-intake";

export function ConnectionPanel({
  connection,
  environment,
  onConnect,
  onDisconnect,
}: {
  connection: Connection | null;
  /** Server-reported environment: an ID, a pending lookup, or a problem. */
  environment: { id: string | null; pending: boolean; problem: string | null };
  onConnect: (connection: Connection) => void;
  onDisconnect: () => void;
}) {
  const saved = loadSavedTarget(browserStorage("localStorage"));
  const [apiBase, setApiBase] = useState(saved.apiBase);
  const [conversationId, setConversationId] = useState(saved.conversationId);
  const [token, setToken] = useState("");
  const [problem, setProblem] = useState<string | null>(null);
  const ids = useId();

  if (connection) {
    return (
      <section className="intake-card intake-connection" aria-label="Connection">
        <div>
          <strong>{connection.target.apiOrigin}</strong>
          <span className="intake-muted"> · conversation {connection.target.conversationId}</span>
          <p className="intake-muted" role="status">
            {environment.id
              ? `Environment ${environment.id}`
              : environment.pending
                ? "Identifying the server environment…"
                : `Could not identify the server environment: ${environment.problem ?? "unknown"}`}
          </p>
          <p className="intake-muted">Device token is held in this tab only and is not saved.</p>
        </div>
        <button type="button" onClick={onDisconnect}>
          Change
        </button>
      </section>
    );
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    const checked = checkTarget(apiBase, conversationId);
    if (!checked.ok) {
      setProblem(checked.problem);
      return;
    }
    if (!token.trim()) {
      setProblem("Enter the device token for this server");
      return;
    }
    setProblem(null);
    saveTarget(browserStorage("localStorage"), { apiBase, conversationId });
    onConnect(newConnection(checked.target, token.trim()));
    setToken("");
  }

  return (
    <form
      className="intake-card intake-form"
      onSubmit={submit}
      aria-label="Connect to intake server"
    >
      <label htmlFor={`${ids}-base`}>Server address</label>
      <input
        id={`${ids}-base`}
        value={apiBase}
        onChange={(e) => setApiBase(e.target.value)}
        inputMode="url"
        spellCheck={false}
        autoComplete="off"
      />
      <label htmlFor={`${ids}-conversation`}>Conversation</label>
      <input
        id={`${ids}-conversation`}
        value={conversationId}
        onChange={(e) => setConversationId(e.target.value)}
        spellCheck={false}
        autoComplete="off"
      />
      <label htmlFor={`${ids}-token`}>Device token</label>
      <input
        id={`${ids}-token`}
        type="password"
        value={token}
        onChange={(e) => setToken(e.target.value)}
        autoComplete="off"
        aria-describedby={`${ids}-token-hint`}
      />
      <p id={`${ids}-token-hint`} className="intake-muted">
        Kept in memory for this tab only. Loopback servers on this computer only.
      </p>
      {problem && (
        <p className="intake-problem" role="alert">
          {problem}
        </p>
      )}
      <button type="submit" className="intake-primary">
        Connect
      </button>
    </form>
  );
}
