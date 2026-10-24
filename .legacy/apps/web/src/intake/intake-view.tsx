import { useState, type ReactNode } from "react";
import { ConnectionPanel } from "./connection-panel";
import { IntakeComposer } from "./intake-composer";
import { PendingList } from "./pending-list";
import { ServerQueue } from "./server-queue";
import { checkTarget, loadSavedTarget, type Target } from "./target";
import { browserStorage, useIntake, type Connection } from "./use-intake";
import "./intake.css";

function savedTarget(): Target | null {
  const saved = loadSavedTarget(browserStorage("localStorage"));
  const checked = checkTarget(saved.apiBase, saved.conversationId);
  return checked.ok ? checked.target : null;
}

/**
 * Durable intake against a real loopback server. A stored receipt means
 * queued, never running or completed: no native runner exists in this build.
 */
export function IntakeView({
  onToggleNavigation,
  headerActions,
}: {
  onToggleNavigation: () => void;
  headerActions: ReactNode;
}) {
  const [connection, setConnection] = useState<Connection | null>(null);
  // The selected target survives reloads (no token), so local drafts and
  // unconfirmed messages stay visible even while the server is unreachable.
  const [selected, setSelected] = useState<Target | null>(savedTarget);
  // Copied text for a new draft; the count remounts the composer to apply it.
  const [seed, setSeed] = useState<string | null>(null);
  const [seedCount, setSeedCount] = useState(0);
  const target = connection?.target ?? selected;
  const intake = useIntake(target, connection);
  const targetKey = target?.key;
  const sendBlocked = !connection
    ? "Connect to send. Drafts and unconfirmed messages are kept here."
    : !intake.environmentId
      ? "Waiting for the server environment to be verified before sending."
      : null;

  return (
    <main className="conversation intake">
      <header className="conversation-header">
        <button
          className="mobile-nav"
          aria-label="Toggle conversations"
          onClick={onToggleNavigation}
        >
          ☰
        </button>
        <div>
          <h1>Queue intake</h1>
          <p>
            Local intake server <span>·</span> No runner connected
          </p>
        </div>
        <div className="header-actions">
          <span className="fixture-badge">Loopback</span>
          {headerActions}
        </div>
      </header>
      <div className="intake-body">
        <ConnectionPanel
          connection={connection}
          environment={{
            id: intake.environmentId,
            pending: intake.environment.isPending,
            problem: intake.environment.error?.message ?? null,
          }}
          onConnect={(next) => {
            setSelected(next.target);
            setConnection(next);
          }}
          onDisconnect={() => setConnection(null)}
        />
        {intake.error && (
          <div className="intake-card intake-problem" role="alert">
            <span>{intake.error}</span>
            <button type="button" onClick={intake.clearError}>
              Dismiss
            </button>
          </div>
        )}
        {targetKey && (
          <>
            <IntakeComposer
              key={`${targetKey}:${seedCount}`}
              targetKey={targetKey}
              seed={seed}
              sendBlocked={sendBlocked}
              onSeedConsumed={() => setSeed(null)}
              onQueue={intake.queueNew}
            />
            <PendingList
              records={intake.records}
              unreadable={intake.unreadable}
              environmentId={intake.environmentId}
              activity={intake.activity}
              onRetry={intake.retry}
              onCheck={intake.checkNow}
              onDismiss={intake.dismiss}
              onReuseText={(text) => {
                setSeed(text);
                setSeedCount((count) => count + 1);
              }}
            />
            {intake.client && intake.environmentId && (
              <ServerQueue
                client={intake.client}
                records={intake.records}
                environmentId={intake.environmentId}
              />
            )}
          </>
        )}
      </div>
    </main>
  );
}
