import { useCallback, useRef, useState, type ReactElement } from "react";

import { SelectField } from "../../ui/select-field.tsx";
import { useDismiss } from "../../ui/use-dismiss.ts";
import type { MockApi } from "../mock-api.ts";
import type { MockNetworkMode } from "../mock-api-stream.ts";
import { MockCommands } from "./mock-commands.tsx";
import { MockSwitch } from "./mock-switch.tsx";
import { MockWorkspaceControls } from "../workspace/mock-workspace-controls.tsx";

const MODES: Array<{ value: MockNetworkMode; label: string }> = [
  { value: "online", label: "Online" },
  { value: "offline", label: "Offline" },
  { value: "drop_before_commit", label: "Drop before commit" },
  { value: "drop_after_commit", label: "Drop reply after commit" },
];

/* dev-only knobs for the in-memory server */
export function MockControls(props: { mock: MockApi; extras: readonly MockApi[] }): ReactElement {
  const root = useRef<HTMLElement>(null);
  const [network, setNetwork] = useState(props.mock.network());
  const [open, setOpen] = useState(false);
  const close = useCallback(() => setOpen(false), []);

  /* bubble, so an open menu's Escape wins */
  useDismiss(open, close, root, false);

  function patch(next: Partial<typeof network>): void {
    props.mock.setNetwork(next);
    setNetwork(props.mock.network());
  }

  return (
    <aside ref={root} className="mock-controls" aria-label="Mock server controls">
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
          <span className="mock-caption">Network</span>
          <SelectField
            compact
            label="Network"
            choices={MODES}
            value={network.mode}
            onChange={(mode) => patch({ mode })}
          />
          <MockSwitch
            label="Slow network (1.5 s)"
            checked={network.latencyMs > 500}
            onChange={(slow) => patch({ latencyMs: slow ? 1_500 : 40 })}
          />
          <MockWorkspaceControls mock={props.mock} extras={props.extras} />
          <button
            type="button"
            className="button small"
            onClick={() => props.mock.restoreJournal()}
          >
            Restore journal (resync)
          </button>
          <MockCommands />
        </div>
      )}
    </aside>
  );
}
