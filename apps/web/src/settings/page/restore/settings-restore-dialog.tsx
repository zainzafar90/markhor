import { useState, type ReactElement } from "react";

import { ModalDialog } from "../../../shell/modal-dialog.tsx";
import { restoreRows } from "../../registry/settings-restore.ts";
import { SETTINGS_ROWS, rowsOf } from "../../registry/settings-registry.ts";
import { sectionOf, type SettingsSectionId } from "../settings-sections.ts";

type Phase = { kind: "ask" } | { kind: "busy" } | { kind: "failed"; labels: readonly string[] };

/* null section: every section */
export function SettingsRestoreDialog(props: {
  section: SettingsSectionId | null;
  onClose(): void;
  onRestored(): void;
}): ReactElement {
  const [phase, setPhase] = useState<Phase>({ kind: "ask" });
  const rows = props.section === null ? SETTINGS_ROWS : rowsOf(props.section);
  const title =
    props.section === null
      ? "Restore all defaults"
      : `Restore ${sectionOf(props.section).label} defaults`;

  async function confirm(): Promise<void> {
    setPhase({ kind: "busy" });

    const labels = await restoreRows(rows);

    props.onRestored();

    if (labels.length === 0) {
      props.onClose();
    } else {
      setPhase({ kind: "failed", labels });
    }
  }

  return (
    <ModalDialog title={title} onClose={props.onClose}>
      <p className="form-hint">
        Settings kept on this device go back to their original values. Servers, projects and
        worktree rules are not changed.
      </p>
      {phase.kind === "failed" && (
        <p className="form-error" role="alert">
          This browser would not reset: {phase.labels.join(", ")}.
        </p>
      )}
      <div className="modal-actions">
        <button type="button" className="button" onClick={props.onClose}>
          {phase.kind === "failed" ? "Close" : "Cancel"}
        </button>
        {phase.kind !== "failed" && (
          <button
            type="button"
            className="button primary"
            disabled={phase.kind === "busy"}
            onClick={() => void confirm()}
          >
            Restore defaults
          </button>
        )}
      </div>
    </ModalDialog>
  );
}
