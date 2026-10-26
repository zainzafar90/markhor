import { useId, useState, type ReactElement } from "react";

import type { MockApi, MockNetworkMode } from "./mock-api.ts";
import { MockWorkspaceControls } from "./workspace/mock-workspace-controls.tsx";

const MODES: Array<{ value: MockNetworkMode; label: string }> = [
  { value: "online", label: "Online" },
  { value: "offline", label: "Offline" },
  { value: "drop_before_commit", label: "Drop before commit" },
  { value: "drop_after_commit", label: "Drop reply after commit" },
];

/* dev-only knobs for the in-memory server */
export function MockControls(props: { mock: MockApi; extras: readonly MockApi[] }): ReactElement {
  const modeId = useId();
  const slowId = useId();
  const [network, setNetwork] = useState(props.mock.network());
  const [open, setOpen] = useState(false);

  function patch(next: Partial<typeof network>): void {
    props.mock.setNetwork(next);
    setNetwork(props.mock.network());
  }

  return (
    <aside className="mock-controls" aria-label="Mock server controls">
      <button
        type="button"
        className="mock-toggle"
        aria-expanded={open}
        onClick={() => setOpen(!open)}
      >
        Mock · {MODES.find((mode) => mode.value === network.mode)?.label}
      </button>
      {open && (
        <div className="mock-panel">
          <label htmlFor={modeId}>Network</label>
          <select
            id={modeId}
            value={network.mode}
            onChange={(event) =>
              patch({
                mode: MODES.find((mode) => mode.value === event.target.value)?.value ?? "online",
              })
            }
          >
            {MODES.map((mode) => (
              <option key={mode.value} value={mode.value}>
                {mode.label}
              </option>
            ))}
          </select>
          <label className="mock-check" htmlFor={slowId}>
            <input
              id={slowId}
              type="checkbox"
              checked={network.latencyMs > 500}
              onChange={(event) => patch({ latencyMs: event.target.checked ? 1_500 : 40 })}
            />
            Slow network (1.5 s)
          </label>
          <MockWorkspaceControls mock={props.mock} extras={props.extras} />
          <button
            type="button"
            className="button small"
            onClick={() => props.mock.restoreJournal()}
          >
            Restore journal (resync)
          </button>
          <p className="mock-hint">
            Put <code>/fail</code>, <code>/unknown</code>, <code>/tool</code>, <code>/approve</code>{" "}
            or <code>/approve-hang</code> in a message to script the run.
          </p>
          <p className="mock-hint">
            <code>/question</code>, <code>/question-text</code> or <code>/question-hang</code> ask
            the user.
          </p>
          <p className="mock-hint">
            Retry and Edit sit under a finished message. The newest turn in a project chat goes in
            one click; earlier turns, and chats outside a project, confirm first.
          </p>
          <p className="mock-hint">
            <code>/recover-not-started</code>, <code>/recover-completed</code>,{" "}
            <code>/recover-interrupted</code> or <code>/recover-unknown</code> simulate a crash and
            its recovery.
          </p>
        </div>
      )}
    </aside>
  );
}
